//! Read-only device diagnostics for the System settings section.

use std::fs;
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DiagStatus {
    pub battery: Option<u8>,
    pub charging: bool,
    pub uptime_minutes: u64,
    pub mem_available_mb: u64,
    pub mem_total_mb: u64,
}

fn powerd_int(name: &str) -> Option<i32> {
    if !Path::new("/usr/bin/lipc-get-prop").exists() {
        return None;
    }
    let output = Command::new("/usr/bin/lipc-get-prop")
        .args(["-i", "com.lab126.powerd", name])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8_lossy(&output.stdout).trim().parse().ok()
}

fn memory_mb() -> (u64, u64) {
    let Ok(text) = fs::read_to_string("/proc/meminfo") else {
        return (0, 0);
    };
    let mut total = 0u64;
    let mut available = 0u64;
    for line in text.lines() {
        let Some((key, rest)) = line.split_once(':') else {
            continue;
        };
        let kb = rest
            .split_whitespace()
            .next()
            .and_then(|value| value.parse::<u64>().ok())
            .unwrap_or(0);
        match key {
            "MemTotal" => total = kb / 1024,
            "MemAvailable" => available = kb / 1024,
            _ => {}
        }
    }
    (available, total)
}

pub fn status() -> DiagStatus {
    let battery = powerd_int("battLevel")
        .filter(|value| (0..=100).contains(value))
        .map(|value| value as u8);
    let charging = powerd_int("isCharging")
        .map(|value| value != 0)
        .unwrap_or(false);
    let uptime_minutes = fs::read_to_string("/proc/uptime")
        .ok()
        .and_then(|text| text.split_whitespace().next()?.parse::<f64>().ok())
        .map(|seconds| (seconds / 60.0) as u64)
        .unwrap_or(0);
    let (mem_available_mb, mem_total_mb) = memory_mb();
    DiagStatus {
        battery,
        charging,
        uptime_minutes,
        mem_available_mb,
        mem_total_mb,
    }
}
