//! Own SSH server lifecycle for the standalone NeoReader app.
//!
//! Runs the bundled Dropbear binary with its own host key and PID file in
//! `/mnt/us/neoreader`, independent from KOReader.

use std::fs::{self, OpenOptions};
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

const ROOT: &str = "/mnt/us/neoreader";
const DROPBEAR: &str = "/mnt/us/neoreader/bin/dropbear";
const PID_FILE: &str = "/tmp/dropbear_neoreader.pid";
const LOG_FILE: &str = "/mnt/us/neoreader/sshd.log";
const PORT: &str = "2222";

fn pid_alive(pid: i32) -> bool {
    if pid <= 1 {
        return false;
    }
    let proc_dir = format!("/proc/{pid}");
    if !Path::new(&proc_dir).is_dir() {
        return false;
    }
    if let Ok(cmdline) = fs::read(format!("{proc_dir}/cmdline")) {
        let cmdline = String::from_utf8_lossy(&cmdline);
        if cmdline.contains("dropbear") {
            return true;
        }
    }
    false
}

fn read_pid() -> Option<i32> {
    fs::read_to_string(PID_FILE)
        .ok()
        .and_then(|text| text.trim().parse().ok())
}

fn running_pid() -> Option<i32> {
    read_pid().filter(|pid| pid_alive(*pid))
}

fn iptables(args: &[&str]) -> bool {
    let run = |program: &str| {
        Command::new(program)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|status| status.success())
            .unwrap_or(false)
    };
    run("/usr/sbin/iptables") || run("iptables")
}

fn ensure_firewall() {
    let input = [
        "-C",
        "INPUT",
        "-p",
        "tcp",
        "--dport",
        PORT,
        "-m",
        "conntrack",
        "--ctstate",
        "NEW,ESTABLISHED",
        "-j",
        "ACCEPT",
    ];
    if !iptables(&input) {
        let mut add = input;
        add[0] = "-A";
        let _ = iptables(&add);
    }
    let output = [
        "-C",
        "OUTPUT",
        "-p",
        "tcp",
        "--sport",
        PORT,
        "-m",
        "conntrack",
        "--ctstate",
        "ESTABLISHED",
        "-j",
        "ACCEPT",
    ];
    if !iptables(&output) {
        let mut add = output;
        add[0] = "-A";
        let _ = iptables(&add);
    }
}

fn remove_firewall() {
    for _ in 0..8 {
        if !iptables(&[
            "-D",
            "INPUT",
            "-p",
            "tcp",
            "--dport",
            PORT,
            "-m",
            "conntrack",
            "--ctstate",
            "NEW,ESTABLISHED",
            "-j",
            "ACCEPT",
        ]) {
            break;
        }
    }
    for _ in 0..8 {
        if !iptables(&[
            "-D",
            "OUTPUT",
            "-p",
            "tcp",
            "--sport",
            PORT,
            "-m",
            "conntrack",
            "--ctstate",
            "ESTABLISHED",
            "-j",
            "ACCEPT",
        ]) {
            break;
        }
    }
}

pub fn is_running() -> bool {
    running_pid().is_some()
}

pub fn start() -> Result<(), String> {
    if is_running() {
        return Ok(());
    }
    if !Path::new(DROPBEAR).is_file() {
        return Err(format!("SSH server binary not found: {DROPBEAR}"));
    }
    fs::create_dir_all(format!("{ROOT}/settings/SSH"))
        .map_err(|err| format!("create SSH settings dir: {err}"))?;
    ensure_firewall();
    let log = OpenOptions::new()
        .create(true)
        .append(true)
        .open(LOG_FILE)
        .map_err(|err| format!("open {LOG_FILE}: {err}"))?;
    let log_err = log
        .try_clone()
        .map_err(|err| format!("clone SSH log: {err}"))?;
    let status = Command::new(DROPBEAR)
        .current_dir(ROOT)
        .args(["-E", "-R", "-p", PORT, "-P", PID_FILE, "-n"])
        .stdin(Stdio::null())
        .stdout(Stdio::from(log))
        .stderr(Stdio::from(log_err))
        .status()
        .map_err(|err| format!("spawn Dropbear: {err}"))?;
    if !status.success() {
        remove_firewall();
        return Err(format!("Dropbear exited with {status}"));
    }
    for _ in 0..20 {
        if is_running() {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(25));
    }
    remove_firewall();
    Err("Dropbear did not start listening".into())
}

pub fn stop() -> Result<(), String> {
    if let Some(pid) = read_pid() {
        if pid_alive(pid) {
            unsafe {
                libc::kill(pid, libc::SIGTERM);
            }
            for _ in 0..20 {
                if !pid_alive(pid) {
                    break;
                }
                thread::sleep(Duration::from_millis(25));
            }
            if pid_alive(pid) {
                unsafe {
                    libc::kill(pid, libc::SIGKILL);
                }
            }
        }
    }
    let _ = fs::remove_file(PID_FILE);
    remove_firewall();
    Ok(())
}

pub fn apply(enabled: bool) -> Result<(), String> {
    if enabled {
        start()
    } else {
        stop()
    }
}
