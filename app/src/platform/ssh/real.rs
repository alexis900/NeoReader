//! Production Kindle Dropbear/iptables backend for the SSH manager.

use std::fs::{self, OpenOptions};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

use super::{dropbear_args, proc_table_listens, SshMode, PORT};

const ROOT: &str = "/mnt/us/neoreader";
const DROPBEAR: &str = "/mnt/us/neoreader/bin/dropbear";
const PID_FILE: &str = "/tmp/dropbear_neoreader.pid";
const LOG_FILE: &str = "/mnt/us/neoreader/sshd.log";
const AUTHORIZED_KEYS: &str = "/mnt/us/neoreader/settings/SSH/authorized_keys";

pub(super) struct KindleOps {
    root: PathBuf,
    dropbear: PathBuf,
    pid_file: PathBuf,
    log_file: PathBuf,
    authorized_keys: PathBuf,
    port: u16,
}

impl KindleOps {
    pub(super) fn new() -> Self {
        Self {
            root: PathBuf::from(ROOT),
            dropbear: PathBuf::from(DROPBEAR),
            pid_file: PathBuf::from(PID_FILE),
            log_file: PathBuf::from(LOG_FILE),
            authorized_keys: PathBuf::from(AUTHORIZED_KEYS),
            port: PORT,
        }
    }
}

fn proc_cmdline(pid: i32) -> Vec<String> {
    let Ok(bytes) = fs::read(format!("/proc/{pid}/cmdline")) else {
        return Vec::new();
    };
    bytes
        .split(|byte| *byte == 0)
        .filter(|part| !part.is_empty())
        .map(|part| String::from_utf8_lossy(part).into_owned())
        .collect()
}

pub(super) fn cmdline_is_managed(args: &[String], expected: &Path) -> bool {
    args.first()
        .is_some_and(|first| Path::new(first) == expected)
}

fn proc_alive_with(pid: i32, expected: &Path) -> bool {
    if pid <= 1 {
        return false;
    }
    cmdline_is_managed(&proc_cmdline(pid), expected)
}

fn mode_from_args(args: &[String]) -> SshMode {
    if args.iter().any(|arg| arg == "-n") {
        SshMode::AllowNoPassword
    } else {
        SshMode::PublicKey
    }
}

fn read_pid(path: &Path) -> Option<i32> {
    fs::read_to_string(path)
        .ok()
        .and_then(|text| text.trim().parse::<i32>().ok())
}

fn scan_managed_pids(dropbear: &Path) -> Vec<i32> {
    let Ok(entries) = fs::read_dir("/proc") else {
        return Vec::new();
    };
    let mut pids: Vec<i32> = entries
        .flatten()
        .filter_map(|entry| entry.file_name().to_string_lossy().parse::<i32>().ok())
        .filter(|pid| proc_alive_with(*pid, dropbear))
        .collect();
    pids.sort_unstable();
    pids
}

fn find_iptables() -> Option<PathBuf> {
    for candidate in ["/usr/sbin/iptables", "/sbin/iptables", "/usr/bin/iptables"] {
        if Path::new(candidate).is_file() {
            return Some(PathBuf::from(candidate));
        }
    }
    let output = Command::new("iptables").arg("--version").output().ok()?;
    output.status.success().then(|| PathBuf::from("iptables"))
}

fn run_iptables(program: &Path, args: &[&str]) -> bool {
    Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

fn input_rule(port: u16) -> Vec<String> {
    vec![
        "INPUT".into(),
        "-p".into(),
        "tcp".into(),
        "--dport".into(),
        port.to_string(),
        "-m".into(),
        "conntrack".into(),
        "--ctstate".into(),
        "NEW,ESTABLISHED".into(),
        "-j".into(),
        "ACCEPT".into(),
    ]
}

fn output_rule(port: u16) -> Vec<String> {
    vec![
        "OUTPUT".into(),
        "-p".into(),
        "tcp".into(),
        "--sport".into(),
        port.to_string(),
        "-m".into(),
        "conntrack".into(),
        "--ctstate".into(),
        "ESTABLISHED".into(),
        "-j".into(),
        "ACCEPT".into(),
    ]
}

fn rule_args(action: &str, rule: &[String]) -> Vec<String> {
    let mut args = vec![action.to_string()];
    args.extend(rule.iter().cloned());
    args
}

fn rule_present(program: &Path, rule: &[String]) -> bool {
    let args = rule_args("-C", rule);
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    run_iptables(program, &refs)
}

fn ensure_rule(program: &Path, rule: &[String]) -> Result<(), String> {
    if rule_present(program, rule) {
        return Ok(());
    }
    let args = rule_args("-A", rule);
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    if !run_iptables(program, &refs) {
        return Err(format!("iptables -A {} failed", rule[0]));
    }
    if !rule_present(program, rule) {
        return Err(format!("iptables rule for {} was not installed", rule[0]));
    }
    Ok(())
}

fn remove_rule(program: &Path, rule: &[String]) -> Result<(), String> {
    for _ in 0..8 {
        if !rule_present(program, rule) {
            return Ok(());
        }
        let args = rule_args("-D", rule);
        let refs: Vec<&str> = args.iter().map(String::as_str).collect();
        if !run_iptables(program, &refs) {
            break;
        }
    }
    if rule_present(program, rule) {
        Err(format!("could not remove iptables rule for {}", rule[0]))
    } else {
        Ok(())
    }
}

pub(super) fn safe_home_mode(mode: u32) -> u32 {
    (mode & 0o7000) | (mode & 0o700)
}

fn secure_root_home() -> Result<(), String> {
    let path = Path::new("/tmp/root");
    if !path.is_dir() {
        return Ok(());
    }
    let metadata = fs::metadata(path)
        .map_err(|err| format!("inspect {} for SSH key auth: {err}", path.display()))?;
    let current = metadata.permissions().mode();
    let safe = safe_home_mode(current);
    if safe != current {
        fs::set_permissions(path, fs::Permissions::from_mode(safe))
            .map_err(|err| format!("secure {} for SSH key auth: {err}", path.display()))?;
    }
    Ok(())
}

impl super::SshOps for KindleOps {
    fn read_authorized_keys(&self) -> Result<String, String> {
        fs::read_to_string(&self.authorized_keys).map_err(|err| {
            format!(
                "read {} (add an SSH public key there): {err}",
                self.authorized_keys.display()
            )
        })
    }

    fn running(&self) -> Option<(i32, SshMode)> {
        if let Some(pid) = read_pid(&self.pid_file) {
            if proc_alive_with(pid, &self.dropbear) {
                let args = proc_cmdline(pid);
                return Some((pid, mode_from_args(&args)));
            }
        }
        let pids = scan_managed_pids(&self.dropbear);
        let pid = *pids.first()?;
        let args = proc_cmdline(pid);
        Some((pid, mode_from_args(&args)))
    }

    fn port_listening(&self) -> bool {
        for path in ["/proc/net/tcp", "/proc/net/tcp6"] {
            if let Ok(text) = fs::read_to_string(path) {
                if proc_table_listens(&text, self.port) {
                    return true;
                }
            }
        }
        false
    }

    fn spawn_dropbear(&self, mode: SshMode) -> Result<(), String> {
        if mode == SshMode::PublicKey {
            secure_root_home()?;
        }
        if !self.dropbear.is_file() {
            return Err(format!(
                "SSH server binary not found: {}",
                self.dropbear.display()
            ));
        }
        fs::create_dir_all(self.root.join("settings/SSH"))
            .map_err(|err| format!("create SSH settings dir: {err}"))?;
        if let Some(parent) = self.log_file.parent() {
            fs::create_dir_all(parent).map_err(|err| format!("create SSH log dir: {err}"))?;
        }
        let log = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.log_file)
            .map_err(|err| format!("open {}: {err}", self.log_file.display()))?;
        let log_err = log
            .try_clone()
            .map_err(|err| format!("clone SSH log: {err}"))?;
        let mut args = dropbear_args(mode, self.port)?;
        let pid_arg_index = args
            .iter()
            .position(|arg| arg == "PID_FILE")
            .ok_or_else(|| "internal SSH argument template error".to_string())?;
        args[pid_arg_index] = self.pid_file.to_string_lossy().into_owned();
        let status = Command::new(&self.dropbear)
            .current_dir(&self.root)
            .args(&args)
            .stdin(Stdio::null())
            .stdout(Stdio::from(log))
            .stderr(Stdio::from(log_err))
            .status()
            .map_err(|err| format!("spawn Dropbear: {err}"))?;
        if !status.success() {
            return Err(format!("Dropbear exited with {status}"));
        }
        Ok(())
    }

    fn stop_pid(&self, pid: i32) -> Result<(), String> {
        if proc_alive_with(pid, &self.dropbear) {
            unsafe {
                libc::kill(pid, libc::SIGTERM);
            }
            for _ in 0..20 {
                if !proc_alive_with(pid, &self.dropbear) {
                    break;
                }
                thread::sleep(Duration::from_millis(25));
            }
            if proc_alive_with(pid, &self.dropbear) {
                unsafe {
                    libc::kill(pid, libc::SIGKILL);
                }
                for _ in 0..20 {
                    if !proc_alive_with(pid, &self.dropbear) {
                        break;
                    }
                    thread::sleep(Duration::from_millis(25));
                }
            }
        }
        if proc_alive_with(pid, &self.dropbear) {
            return Err(format!("could not stop Dropbear process {pid}"));
        }
        if read_pid(&self.pid_file) == Some(pid) {
            let _ = fs::remove_file(&self.pid_file);
        }
        Ok(())
    }

    fn ensure_firewall(&self) -> Result<(), String> {
        let program = find_iptables().ok_or_else(|| "iptables not available".to_string())?;
        ensure_rule(&program, &input_rule(self.port))?;
        ensure_rule(&program, &output_rule(self.port))?;
        Ok(())
    }

    fn remove_firewall(&self) -> Result<(), String> {
        let Some(program) = find_iptables() else {
            return Ok(());
        };
        remove_rule(&program, &input_rule(self.port))?;
        remove_rule(&program, &output_rule(self.port))?;
        if rule_present(&program, &input_rule(self.port))
            || rule_present(&program, &output_rule(self.port))
        {
            return Err("SSH iptables rules are still present".into());
        }
        Ok(())
    }
}
