//! Read Wi-Fi status and toggle the Kindle Wi-Fi service via LIPC.

use std::fs;
use std::path::Path;
use std::process::Command;
use std::thread;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WifiStatus {
    pub enabled: bool,
    pub connected: bool,
    pub ssid: Option<String>,
    pub ip: Option<String>,
}

fn capture(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program).args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn lipc_enabled() -> Option<bool> {
    if !Path::new("/usr/bin/lipc-get-prop").exists() {
        return None;
    }
    let value = capture(
        "/usr/bin/lipc-get-prop",
        &["-i", "com.lab126.wifid", "enable"],
    )?;
    match value.trim() {
        "1" => Some(true),
        "0" => Some(false),
        _ => None,
    }
}

fn iw_status(status: &mut WifiStatus) {
    let Some(text) = capture("/usr/sbin/iw", &["dev", "wlan0", "link"]) else {
        return;
    };
    status.connected = text.starts_with("Connected to");
    for line in text.lines() {
        let line = line.trim();
        if let Some(ssid) = line.strip_prefix("SSID:") {
            let ssid = ssid.trim();
            if !ssid.is_empty() {
                status.ssid = Some(ssid.to_string());
            }
        }
    }
}

pub fn status() -> WifiStatus {
    let mut status = WifiStatus::default();
    if let Some(enabled) = lipc_enabled() {
        status.enabled = enabled;
    } else if Path::new("/sys/class/net/wlan0").exists() {
        status.enabled = fs::read_to_string("/sys/class/net/wlan0/operstate")
            .map(|state| state.trim() == "up")
            .unwrap_or(false);
    } else {
        return status;
    }

    let mut got_wpa = false;
    if Path::new("/usr/bin/wpa_cli").exists() {
        if let Some(text) = capture("/usr/bin/wpa_cli", &["-i", "wlan0", "status"]) {
            got_wpa = true;
            for line in text.lines() {
                let Some((key, value)) = line.split_once('=') else {
                    continue;
                };
                match key {
                    "wpa_state" => status.connected = value == "COMPLETED",
                    "ssid" if !value.is_empty() => status.ssid = Some(value.to_string()),
                    "ip_address" if !value.is_empty() => status.ip = Some(value.to_string()),
                    _ => {}
                }
            }
        }
    }
    if !got_wpa {
        iw_status(&mut status);
    }
    if !status.enabled {
        status.connected = false;
    }
    status
}

pub fn set_enabled(enabled: bool) -> Result<(), String> {
    if !Path::new("/usr/bin/lipc-set-prop").exists() {
        return Err("lipc-set-prop not available".into());
    }
    let value = if enabled { "1" } else { "0" };
    let status = Command::new("/usr/bin/lipc-set-prop")
        .args(["-i", "com.lab126.wifid", "enable", value])
        .status()
        .map_err(|err| format!("set Wi-Fi {enabled}: {err}"))?;
    if !status.success() {
        return Err(format!("lipc-set-prop Wi-Fi exited with {status}"));
    }
    for _ in 0..20 {
        if lipc_enabled() == Some(enabled) {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(100));
    }
    Ok(())
}
