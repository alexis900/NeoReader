//! Managed Dropbear SSH service with three explicit authentication modes:
//! disabled (default), public-key only, and explicit no-password (Kindle `-n`).
//!
//! The service owns its Dropbear process, PID file, host keys under the app
//! working directory, and the iptables rules for port 2222.

mod real;

#[cfg(test)]
mod tests;

use std::thread;
use std::time::Duration;

pub const PORT: u16 = 2222;
pub const AUTHORIZED_KEYS_PATH: &str = "/mnt/us/neoreader/settings/SSH/authorized_keys";
pub const SERVICE_ACTIVE: &str = "active";
pub const SERVICE_DISABLED: &str = "disabled";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SshMode {
    #[default]
    Disabled,
    PublicKey,
    AllowNoPassword,
}

impl SshMode {
    pub fn code(self) -> &'static str {
        match self {
            SshMode::Disabled => "disabled",
            SshMode::PublicKey => "public_key",
            SshMode::AllowNoPassword => "no_password",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code.trim().to_ascii_lowercase().replace('-', "_").as_str() {
            "disabled" | "off" | "none" => Some(SshMode::Disabled),
            "public_key" | "publickey" | "pubkey" | "key" => Some(SshMode::PublicKey),
            "no_password" | "nopassword" | "allow_no_password" | "insecure" => {
                Some(SshMode::AllowNoPassword)
            }
            _ => None,
        }
    }

    pub fn enabled(self) -> bool {
        !matches!(self, SshMode::Disabled)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SshStatus {
    pub listening: bool,
    pub pid: Option<i32>,
    pub running_mode: Option<SshMode>,
}

impl SshStatus {
    /// True only when a managed process is alive and the port is listening.
    pub fn active(&self) -> bool {
        self.listening && self.pid.is_some()
    }
}

/// Dropbear arguments for an enabled mode. Only explicit no-password mode
/// receives Kindle's `-n`; public-key mode uses `-s` to disable passwords.
pub(crate) fn dropbear_args(mode: SshMode, port: u16) -> Result<Vec<String>, String> {
    match mode {
        SshMode::Disabled => Err("SSH is disabled; Dropbear must not be started".into()),
        SshMode::PublicKey => Ok(vec![
            "-E".into(),
            "-R".into(),
            "-s".into(),
            "-p".into(),
            port.to_string(),
            "-P".into(),
            "PID_FILE".into(),
        ]),
        SshMode::AllowNoPassword => Ok(vec![
            "-E".into(),
            "-R".into(),
            "-p".into(),
            port.to_string(),
            "-P".into(),
            "PID_FILE".into(),
            "-n".into(),
        ]),
    }
}

/// Validate that an authorized_keys file contains at least one syntactically
/// plausible OpenSSH public key for Dropbear.
pub(crate) fn validate_authorized_keys(text: &str) -> Result<(), String> {
    const KEY_TYPES: &[&str] = &[
        "ssh-rsa",
        "ssh-dss",
        "ssh-ed25519",
        "ecdsa-sha2-nistp256",
        "ecdsa-sha2-nistp384",
        "ecdsa-sha2-nistp521",
        "sk-ssh-ed25519@openssh.com",
        "sk-ecdsa-sha2-nistp256@openssh.com",
    ];
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let tokens: Vec<&str> = line.split_whitespace().collect();
        let Some(type_index) = tokens.iter().position(|t| KEY_TYPES.contains(t)) else {
            continue;
        };
        let Some(blob) = tokens.get(type_index + 1) else {
            continue;
        };
        if !valid_base64(blob) {
            continue;
        }
        if blob.len() < 32 {
            continue;
        }
        return Ok(());
    }
    Err(format!(
        "no valid SSH public key found in {AUTHORIZED_KEYS_PATH}"
    ))
}

fn valid_base64(value: &str) -> bool {
    if value.is_empty() || !value.len().is_multiple_of(4) {
        return false;
    }
    let bytes = value.as_bytes();
    let mut saw_padding = false;
    for (index, &byte) in bytes.iter().enumerate() {
        if byte == b'=' {
            saw_padding = true;
            if index + 2 < bytes.len() {
                return false;
            }
        } else if saw_padding || !byte.is_ascii_alphanumeric() && byte != b'+' && byte != b'/' {
            return false;
        }
    }
    true
}

trait SshOps {
    fn read_authorized_keys(&self) -> Result<String, String>;
    fn running(&self) -> Option<(i32, SshMode)>;
    fn port_listening(&self) -> bool;
    fn spawn_dropbear(&self, mode: SshMode) -> Result<(), String>;
    fn stop_pid(&self, pid: i32) -> Result<(), String>;
    fn ensure_firewall(&self) -> Result<(), String>;
    fn remove_firewall(&self) -> Result<(), String>;
}

fn stop_managed(ops: &dyn SshOps) -> Result<(), String> {
    if let Some((pid, _)) = ops.running() {
        ops.stop_pid(pid)?;
    }
    Ok(())
}

fn wait_until_ready(ops: &dyn SshOps, mode: SshMode) -> bool {
    for attempt in 0..20 {
        if ops.port_listening()
            && ops
                .running()
                .is_some_and(|(_, running_mode)| running_mode == mode)
        {
            return true;
        }
        if attempt < 19 {
            thread::sleep(Duration::from_millis(25));
        }
    }
    false
}

fn apply_mode_with(ops: &dyn SshOps, mode: SshMode, wait_ready: bool) -> Result<(), String> {
    if mode == SshMode::Disabled {
        stop_managed(ops)?;
        ops.remove_firewall()?;
        if ops.running().is_some() {
            return Err("SSH process is still running after stop".into());
        }
        if ops.port_listening() {
            return Err(format!(
                "port {PORT} is still listening after disabling SSH"
            ));
        }
        return Ok(());
    }

    if mode == SshMode::PublicKey {
        let keys = ops.read_authorized_keys()?;
        validate_authorized_keys(&keys)?;
    }

    if let Some((pid, running_mode)) = ops.running() {
        if running_mode == mode && ops.port_listening() {
            ops.ensure_firewall()?;
            return Ok(());
        }
        ops.stop_pid(pid)?;
        ops.remove_firewall()?;
    }
    if ops.running().is_some() {
        return Err("another managed SSH process is still running".into());
    }
    if ops.port_listening() {
        return Err(format!(
            "port {PORT} is already listening before starting SSH"
        ));
    }

    if let Err(err) = ops.spawn_dropbear(mode) {
        let _ = stop_managed(ops);
        let _ = ops.remove_firewall();
        return Err(err);
    }
    let ready = if wait_ready {
        wait_until_ready(ops, mode)
    } else {
        ops.port_listening()
            && ops
                .running()
                .is_some_and(|(_, running_mode)| running_mode == mode)
    };
    if !ready {
        let _ = stop_managed(ops);
        let _ = ops.remove_firewall();
        return Err(format!(
            "Dropbear did not start listening on port {PORT} in the selected mode"
        ));
    }
    if let Err(err) = ops.ensure_firewall() {
        let _ = stop_managed(ops);
        let _ = ops.remove_firewall();
        return Err(format!("configure SSH firewall: {err}"));
    }
    Ok(())
}

pub fn status() -> SshStatus {
    let ops = real::KindleOps::new();
    let running = ops.running();
    SshStatus {
        listening: ops.port_listening(),
        pid: running.map(|(pid, _)| pid),
        running_mode: running.map(|(_, mode)| mode),
    }
}

pub fn is_running() -> bool {
    real::KindleOps::new().running().is_some()
}

pub fn is_listening() -> bool {
    real::KindleOps::new().port_listening()
}

pub fn apply(mode: SshMode) -> Result<(), String> {
    let ops = real::KindleOps::new();
    apply_mode_with(&ops, mode, true)
}

/// Parse `/proc/net/tcp`-style tables and report whether `port` is LISTEN.
pub(crate) fn proc_table_listens(text: &str, port: u16) -> bool {
    let expected_local = format!(":{port:04X}");
    for line in text.lines().skip(1) {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() < 4 {
            continue;
        }
        let local = fields[1];
        let state = fields[3];
        if state.eq_ignore_ascii_case("0A") && local.to_ascii_uppercase().ends_with(&expected_local)
        {
            return true;
        }
    }
    false
}
