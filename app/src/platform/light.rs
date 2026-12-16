//! Kindle frontlight control through the powerd LIPC service.

use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LightStatus {
    pub level: u8,
    pub max: u8,
}

impl Default for LightStatus {
    fn default() -> Self {
        Self { level: 0, max: 24 }
    }
}

fn read_prop(name: &str) -> Option<u8> {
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

pub fn status() -> LightStatus {
    let mut status = LightStatus::default();
    if let Some(max) = read_prop("flMaxIntensity") {
        status.max = max.max(1);
    }
    if let Some(level) = read_prop("flIntensity") {
        status.level = level.min(status.max);
    } else if !Path::new("/usr/bin/lipc-get-prop").exists() {
        status.level = 0;
    }
    status
}

pub fn set_level(level: u8) -> Result<(), String> {
    if !Path::new("/usr/bin/lipc-set-prop").exists() {
        return Err("lipc-set-prop not available".into());
    }
    let max = status().max;
    let level = level.min(max);
    let value = level.to_string();
    let status = Command::new("/usr/bin/lipc-set-prop")
        .args(["-i", "com.lab126.powerd", "flIntensity", &value])
        .status()
        .map_err(|err| format!("set frontlight {level}: {err}"))?;
    if !status.success() {
        return Err(format!("lipc-set-prop frontlight exited with {status}"));
    }
    Ok(())
}
