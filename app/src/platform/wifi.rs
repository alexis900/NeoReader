//! Read Wi-Fi status and toggle the Kindle Wi-Fi service via LIPC.

use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WifiNetwork {
    pub ssid: String,
    pub signal: u8,
    pub max_signal: u8,
    pub secured: bool,
    pub known: bool,
    pub netid: Option<u32>,
    pub key_mgmt: String,
    pub in_range: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedNetwork {
    pub netid: u32,
    pub ssid: String,
    pub secured: bool,
}

fn lipc_get_string(property: &str) -> Option<String> {
    if !Path::new("/usr/bin/lipc-get-prop").exists() {
        return None;
    }
    let output = Command::new("/usr/bin/lipc-get-prop")
        .args(["-s", "com.lab126.wifid", property])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn lipc_set_string(property: &str, value: &str) -> Result<(), String> {
    if !Path::new("/usr/bin/lipc-set-prop").exists() {
        return Err("lipc-set-prop not available".into());
    }
    let status = Command::new("/usr/bin/lipc-set-prop")
        .args(["-s", "com.lab126.wifid", property, value])
        .status()
        .map_err(|err| format!("set Wi-Fi {property}: {err}"))?;
    if !status.success() {
        return Err(format!("lipc-set-prop {property} exited with {status}"));
    }
    Ok(())
}

fn hash_read(property: &str) -> Option<String> {
    if !Path::new("/usr/bin/lipc-hash-prop").exists() {
        return None;
    }
    let output = Command::new("/usr/bin/lipc-hash-prop")
        .args(["-n", "com.lab126.wifid", property])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&output.stdout).to_string())
}

fn hash_write(property: &str, input: &str) -> Result<String, String> {
    if !Path::new("/usr/bin/lipc-hash-prop").exists() {
        return Err("lipc-hash-prop not available".into());
    }
    let mut child = Command::new("/usr/bin/lipc-hash-prop")
        .args(["com.lab126.wifid", property])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|err| format!("run lipc-hash-prop {property}: {err}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(input.as_bytes())
            .map_err(|err| format!("write {property}: {err}"))?;
    }
    let output = child
        .wait_with_output()
        .map_err(|err| format!("wait lipc-hash-prop {property}: {err}"))?;
    if !output.status.success() {
        return Err(format!(
            "lipc-hash-prop {property}: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

fn parse_hash_blocks(text: &str) -> Vec<HashMap<String, String>> {
    let mut blocks = Vec::new();
    let mut current: Option<HashMap<String, String>> = None;
    for raw in text.lines() {
        let line = raw.trim();
        if line.starts_with("Hash Index:") {
            if let Some(map) = current.take() {
                blocks.push(map);
            }
            current = Some(HashMap::new());
            continue;
        }
        let Some(map) = current.as_mut() else {
            continue;
        };
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        if key.is_empty() {
            continue;
        }
        let mut value = value.trim().to_string();
        if value.starts_with('"') && value.ends_with('"') && value.len() >= 2 {
            value = value[1..value.len() - 1]
                .replace("\\\"", "\"")
                .replace("\\\\", "\\");
        } else if value.starts_with('(') && value.ends_with(')') && value.len() >= 2 {
            value = value[1..value.len() - 1].to_string();
        }
        map.insert(key.to_string(), value);
    }
    if let Some(map) = current {
        blocks.push(map);
    }
    blocks
}

fn parse_networks(output: &str) -> Vec<WifiNetwork> {
    let mut networks: Vec<WifiNetwork> = Vec::new();
    for block in parse_hash_blocks(output) {
        let ssid = block.get("essid").cloned().unwrap_or_default();
        if ssid.is_empty() {
            continue;
        }
        let signal = block
            .get("signal")
            .and_then(|value| value.parse::<u8>().ok())
            .unwrap_or(0);
        let max_signal = block
            .get("signal_max")
            .and_then(|value| value.parse::<u8>().ok())
            .unwrap_or(5)
            .max(1);
        let network = WifiNetwork {
            ssid,
            signal: signal.min(max_signal),
            max_signal,
            secured: block.get("secured").is_some_and(|value| value == "yes"),
            known: block.get("known").is_some_and(|value| value == "yes"),
            netid: block
                .get("netid")
                .and_then(|value| value.parse::<u32>().ok()),
            key_mgmt: block.get("key_mgmt").cloned().unwrap_or_default(),
            in_range: true,
        };
        if let Some(existing) = networks.iter_mut().find(|item| item.ssid == network.ssid) {
            if network.signal > existing.signal {
                let netid = network.netid.or(existing.netid);
                *existing = network;
                existing.netid = netid;
            }
        } else {
            networks.push(network);
        }
    }
    networks.sort_by(|a, b| {
        b.signal
            .cmp(&a.signal)
            .then_with(|| a.ssid.to_lowercase().cmp(&b.ssid.to_lowercase()))
    });
    networks
}

fn parse_saved_profiles(output: &str) -> Vec<SavedNetwork> {
    let mut profiles: Vec<SavedNetwork> = Vec::new();
    for block in parse_hash_blocks(output) {
        let ssid = block.get("essid").cloned().unwrap_or_default();
        let Some(netid) = block
            .get("netid")
            .and_then(|value| value.parse::<u32>().ok())
        else {
            continue;
        };
        if ssid.is_empty() {
            continue;
        }
        profiles.push(SavedNetwork {
            netid,
            ssid,
            secured: block.get("secured").is_some_and(|value| value == "yes"),
        });
    }
    profiles.sort_by(|a, b| {
        a.ssid
            .to_lowercase()
            .cmp(&b.ssid.to_lowercase())
            .then_with(|| a.netid.cmp(&b.netid))
    });
    profiles.dedup_by(|a, b| a.ssid.eq_ignore_ascii_case(&b.ssid));
    profiles
}

/// Read saved Wi-Fi profiles from `wifid` (without exposing PSKs).
pub fn saved_networks() -> Result<Vec<SavedNetwork>, String> {
    if !Path::new("/usr/bin/lipc-hash-prop").exists() {
        return Ok(Vec::new());
    }
    let output = hash_read("profileData").ok_or_else(|| "no profileData from wifid".to_string())?;
    Ok(parse_saved_profiles(&output))
}

/// Trigger a wifid scan and return deduplicated visible networks sorted by signal.
pub fn scan_networks() -> Result<Vec<WifiNetwork>, String> {
    if lipc_enabled() == Some(false) {
        return Ok(Vec::new());
    }
    lipc_set_string("scan", "")?;
    // wifid flips scanState to "scanning" and back to "idle". Give it a moment
    // to start, then wait up to ~8 seconds for completion.
    let mut saw_active = false;
    for attempt in 0..50 {
        thread::sleep(Duration::from_millis(160));
        let state = lipc_get_string("scanState");
        if state.as_deref().is_some_and(|value| value != "idle") {
            saw_active = true;
        }
        if saw_active && state.as_deref() == Some("idle") {
            break;
        }
        if !saw_active && attempt >= 4 {
            break;
        }
    }
    let output = hash_read("scanList").ok_or_else(|| "no scanList from wifid".to_string())?;
    Ok(parse_networks(&output))
}

fn quote_hash(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}

fn psk_for(ssid: &str, password: &str) -> Result<String, String> {
    let password = password.trim();
    if password.len() == 64 && password.chars().all(|ch| ch.is_ascii_hexdigit()) {
        return Ok(password.to_ascii_lowercase());
    }
    let output = Command::new("/usr/bin/wpa_passphrase")
        .args([ssid, password])
        .output()
        .map_err(|err| format!("wpa_passphrase: {err}"))?;
    if !output.status.success() {
        return Err("wpa_passphrase failed".into());
    }
    let text = String::from_utf8_lossy(&output.stdout);
    text.lines()
        .find_map(|line| line.trim().strip_prefix("psk="))
        .map(|value| value.trim().to_string())
        .ok_or_else(|| "wpa_passphrase returned no psk".to_string())
}

fn profile_smethod(open: bool, key_mgmt: &str) -> &'static str {
    if open {
        return "open";
    }
    let upper = key_mgmt.to_ascii_uppercase();
    if upper.contains("WPA3") || (upper.contains("SAE") && !upper.contains("WPA2")) {
        "sae"
    } else if upper.contains("WPA") && !upper.contains("WPA2") && !upper.contains("SAE") {
        "wpa"
    } else {
        "wpa2"
    }
}

/// Create/connect a network profile through the Kindle wifid service and wait
/// for the association + DHCP to complete.
pub fn connect(
    ssid: &str,
    password: Option<&str>,
    open: bool,
    known: bool,
    key_mgmt: &str,
) -> Result<(), String> {
    if lipc_enabled() == Some(false) {
        set_enabled(true)?;
    }
    if !known {
        let profile = if open {
            format!(
                "{{ essid = \"{}\", secured = \"no\", smethod = \"open\" }}",
                quote_hash(ssid)
            )
        } else {
            let password = password.ok_or_else(|| "missing Wi-Fi password".to_string())?;
            let psk = psk_for(ssid, password)?;
            format!(
                "{{ essid = \"{}\", smethod = \"{}\", secured = \"yes\", psk = \"{}\" }}",
                quote_hash(ssid),
                profile_smethod(false, key_mgmt),
                quote_hash(&psk)
            )
        };
        hash_write("createProfile", &profile)?;
    }
    lipc_set_string("cmConnect", ssid)?;
    for _ in 0..80 {
        thread::sleep(Duration::from_millis(250));
        let status = status();
        if status.connected && status.ssid.as_deref() == Some(ssid) {
            return Ok(());
        }
    }
    Err(format!("could not connect to {ssid}"))
}

/// Remove a saved Wi-Fi profile from `wifid` using its numeric `netid`.
pub fn forget_network(netid: u32) -> Result<(), String> {
    if !Path::new("/usr/bin/lipc-set-prop").exists() {
        return Err("lipc-set-prop not available".into());
    }
    let netid = netid.to_string();
    let status = Command::new("/usr/bin/lipc-set-prop")
        .args(["com.lab126.wifid", "deleteProfile", &netid])
        .status()
        .map_err(|err| format!("delete Wi-Fi profile {netid}: {err}"))?;
    if !status.success() {
        return Err(format!("deleteProfile {netid} exited with {status}"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_profile_smethod_from_key_mgmt() {
        assert_eq!(profile_smethod(true, ""), "open");
        assert_eq!(profile_smethod(false, "WPA2 PSK"), "wpa2");
        assert_eq!(profile_smethod(false, "WPA-PSK"), "wpa");
        assert_eq!(profile_smethod(false, "WPA3-PSK"), "sae");
        assert_eq!(profile_smethod(false, "SAE WPA2-PSK"), "wpa2");
        assert_eq!(profile_smethod(false, ""), "wpa2");
    }

    #[test]
    fn parses_saved_profiles_without_psk() {
        let text = r#"Hash Index: 0
    netid = (2)
    essid = "AMP_Home"
    secured = "yes"
    smethod = "wpa2"
    psk = "deadbeef"

Hash Index: 1
    netid = (5)
    essid = "Café"
    secured = "no"
    smethod = "open"
"#;
        let profiles = parse_saved_profiles(text);
        assert_eq!(profiles.len(), 2);
        assert_eq!(profiles[0].ssid, "AMP_Home");
        assert_eq!(profiles[0].netid, 2);
        assert!(profiles[0].secured);
        assert_eq!(profiles[1].ssid, "Café");
        assert_eq!(profiles[1].netid, 5);
        assert!(!profiles[1].secured);
    }

    #[test]
    fn parses_and_dedupes_scan_list() {
        let text = r#"Hash Index: 0
    bssid = "aa:bb:cc:dd:ee:01"
    essid = "Casa"
    secured = "yes"
    known = "yes"
    netid = (4)
    signal = (3)
    signal_max = (5)
    key_mgmt = "WPA2 PSK"

Hash Index: 1
    essid = "Casa"
    secured = "yes"
    known = "yes"
    signal = (5)
    signal_max = (5)
    key_mgmt = "WPA2 PSK"

Hash Index: 2
    essid = "Abierta"
    secured = "no"
    known = "no"
    signal = (2)
    signal_max = (5)
    key_mgmt = ""
"#;
        let networks = parse_networks(text);
        assert_eq!(networks.len(), 2);
        assert_eq!(networks[0].ssid, "Casa");
        assert_eq!(networks[0].signal, 5);
        assert!(networks[0].secured);
        assert!(networks[0].known);
        assert_eq!(networks[0].netid, Some(4));
        assert_eq!(networks[1].ssid, "Abierta");
        assert_eq!(networks[1].netid, None);
        assert!(!networks[1].secured);
        assert!(!networks[1].known);
    }
}
