use super::types::*;
use crate::i18n;
use crate::i18n::Language;
use crate::icons::Icon;
use crate::platform::diag::DiagStatus;
use crate::platform::ssh::SshMode;
use crate::platform::wifi::WifiStatus;
use neoreader_engine::read_book_metadata;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

pub(crate) fn bool_flag(value: bool) -> u8 {
    if value {
        1
    } else {
        0
    }
}

pub(crate) fn enabled_label(lang: Language, enabled: bool) -> &'static str {
    i18n::tr(
        lang,
        if enabled {
            "common.enabled"
        } else {
            "common.disabled"
        },
    )
}

pub(crate) fn format_uptime(lang: Language, minutes: u64) -> String {
    if minutes >= 1440 {
        i18n::fmt(
            lang,
            "time.days_hours",
            &[
                &(minutes / 1440).to_string(),
                &((minutes % 1440) / 60).to_string(),
            ],
        )
    } else if minutes >= 60 {
        i18n::fmt(
            lang,
            "time.hours_minutes",
            &[&(minutes / 60).to_string(), &(minutes % 60).to_string()],
        )
    } else {
        i18n::fmt(lang, "time.minutes", &[&minutes.to_string()])
    }
}

fn parse_finite_f32(value: &str) -> Option<f32> {
    value.trim().parse::<f32>().ok().filter(|v| v.is_finite())
}

pub(crate) fn load_settings(data_dir: &Path) -> AppSettings {
    let mut settings = AppSettings::default();
    let mut loaded_ssh_mode: Option<SshMode> = None;
    if let Ok(text) = fs::read_to_string(data_dir.join("settings.tsv")) {
        for line in text.lines() {
            let Some((key, value)) = line.split_once('\t') else {
                continue;
            };
            match key {
                "autostart" => settings.autostart = value.trim() == "1",
                "night_mode" => settings.night_mode = value.trim() == "1",
                "ssh_mode" => {
                    loaded_ssh_mode = SshMode::from_code(value);
                }
                // Legacy 0.12.0 boolean: never auto-enable the insecure mode
                // during an upgrade. New installs and legacy upgrades start
                // disabled until the user explicitly chooses a mode.
                "ssh_server" => {}
                "sleep_timeout" => {
                    if let Ok(minutes) = value.trim().parse::<u32>() {
                        settings.sleep_timeout_minutes = minutes;
                    }
                }
                "touch_zones" => settings.invert_touch_zones = value.trim() == "inverted",
                "language" => {
                    if let Some(language) = Language::from_code(value) {
                        settings.language = language;
                    }
                }
                "font_size" => {
                    if let Some(size) = parse_finite_f32(value) {
                        settings.font_size = size.clamp(24.0, 64.0);
                    }
                }
                "margin" => {
                    if let Some(margin) = parse_finite_f32(value) {
                        settings.margin = margin.clamp(24.0, 180.0);
                    }
                }
                "margin_top" => {
                    if let Some(margin) = parse_finite_f32(value) {
                        settings.margin_top = margin.clamp(24.0, 240.0);
                    }
                }
                "margin_bottom" => {
                    if let Some(margin) = parse_finite_f32(value) {
                        settings.margin_bottom = margin.clamp(24.0, 240.0);
                    }
                }
                "line_height" => {
                    if let Some(line_height) = parse_finite_f32(value) {
                        settings.line_height = line_height.clamp(1.0, 2.4);
                    }
                }
                "keyboard_layout" => {
                    settings.keyboard_layout = KeyboardLayout::from_code(value);
                }
                "refresh_mode" => {
                    settings.refresh_mode = RefreshMode::from_code(value);
                }
                "full_refresh_every" => {
                    if let Ok(every) = value.trim().parse::<u32>() {
                        if matches!(every, 0 | 4 | 8 | 16 | 32) {
                            settings.full_refresh_every = every;
                        }
                    }
                }
                "reading_profile" => {
                    settings.reading_profile = ReadingProfile::from_code(value);
                }
                "font_family" => {
                    settings.font_family = font_family_from_code(value);
                }
                "justify_text" => settings.justify_text = value.trim() == "1",
                "paragraph_indent" => {
                    if let Some(indent) = parse_finite_f32(value) {
                        settings.paragraph_indent = indent.clamp(0.0, 4.0);
                    }
                }
                "paragraph_gap" => {
                    if let Some(gap) = parse_finite_f32(value) {
                        settings.paragraph_gap = gap.clamp(0.0, 3.0);
                    }
                }
                "library_sort" => {
                    settings.library_sort = LibrarySort::from_code(value);
                }
                "library_view" => {
                    settings.library_view = LibraryView::from_code(value);
                }
                "show_reader_header" => settings.show_reader_header = value.trim() == "1",
                "show_reader_footer" => settings.show_reader_footer = value.trim() == "1",
                "show_reader_progress" => settings.show_reader_progress = value.trim() == "1",
                "show_status_indicators" => settings.show_status_indicators = value.trim() == "1",
                "show_clock" => settings.show_clock = value.trim() == "1",
                "clock_24h" => settings.clock_24h = value.trim() == "1",
                "clock_manual_enabled" => {
                    settings.clock_manual_enabled = value.trim() == "1";
                }
                "clock_manual_hour" => {
                    if let Ok(hour) = value.trim().parse::<u8>() {
                        if hour < 24 {
                            settings.clock_manual_hour = hour;
                        }
                    }
                }
                "clock_manual_minute" => {
                    if let Ok(minute) = value.trim().parse::<u8>() {
                        if minute < 60 {
                            settings.clock_manual_minute = minute;
                        }
                    }
                }
                "clock_manual_epoch" => {
                    if let Ok(epoch) = value.trim().parse::<i64>() {
                        settings.clock_manual_epoch = epoch.max(0);
                    }
                }
                "sleep_screen" => settings.sleep_screen = SleepScreen::from_code(value),
                _ => {}
            }
        }
    }
    // Only an explicit new `ssh_mode` key enables SSH. A legacy
    // `ssh_server=1` is intentionally ignored, so upgrades cannot silently
    // reactivate no-password SSH.
    settings.ssh_mode = loaded_ssh_mode.unwrap_or(SshMode::Disabled);
    settings
}

pub(crate) fn refresh_mode_label(lang: Language, mode: RefreshMode) -> String {
    let key = match mode {
        RefreshMode::Auto => "settings.refresh_auto",
        RefreshMode::Full => "settings.refresh_full",
        RefreshMode::Partial => "settings.refresh_partial",
    };
    i18n::tr(lang, key).to_string()
}

pub(crate) fn sleep_timeout_label(lang: Language, minutes: u32) -> String {
    if minutes == 0 {
        i18n::tr(lang, "common.off").to_string()
    } else {
        i18n::fmt(lang, "common.minutes", &[&minutes.to_string()])
    }
}

pub(crate) fn full_refresh_label(lang: Language, every: u32) -> String {
    if every == 0 {
        i18n::tr(lang, "settings.refresh_every_never").to_string()
    } else {
        i18n::fmt(lang, "settings.refresh_every_pages", &[&every.to_string()])
    }
}

pub(crate) fn sleep_screen_label(lang: Language, screen: SleepScreen) -> String {
    let key = match screen {
        SleepScreen::Current => "settings.sleep_current",
        SleepScreen::Cover => "settings.sleep_cover",
        SleepScreen::Minimal => "settings.sleep_minimal",
    };
    i18n::tr(lang, key).to_string()
}

pub(crate) fn ssh_mode_label(lang: Language, mode: SshMode) -> String {
    let key = match mode {
        SshMode::Disabled => "settings.ssh_mode_disabled",
        SshMode::PublicKey => "settings.ssh_mode_public_key",
        SshMode::AllowNoPassword => "settings.ssh_mode_no_password",
    };
    i18n::tr(lang, key).to_string()
}

pub(crate) fn wifi_summary(lang: Language, status: &WifiStatus) -> String {
    if !status.enabled {
        i18n::tr(lang, "common.off").to_string()
    } else if status.connected {
        match &status.ssid {
            Some(ssid) if !ssid.is_empty() => i18n::fmt(lang, "settings.wifi_connected", &[ssid]),
            _ => i18n::tr(lang, "common.connected").to_string(),
        }
    } else {
        i18n::tr(lang, "common.no_connection").to_string()
    }
}

pub(crate) fn wifi_state_label(lang: Language, status: &WifiStatus) -> String {
    if !status.enabled {
        i18n::tr(lang, "common.off").to_string()
    } else if status.connected {
        i18n::tr(lang, "common.connected").to_string()
    } else {
        i18n::tr(lang, "common.disconnected").to_string()
    }
}

pub(crate) fn battery_icon(diag: &DiagStatus) -> Icon {
    if diag.charging {
        return Icon::BatteryCharging;
    }
    match diag.battery {
        Some(level) if level >= 75 => Icon::BatteryFull,
        Some(level) if level >= 35 => Icon::BatteryMedium,
        Some(_) => Icon::BatteryLow,
        None => Icon::Battery,
    }
}

pub(crate) fn percent(page: usize, total: usize) -> usize {
    page.saturating_mul(100)
        .saturating_add(total / 2)
        .checked_div(total)
        .unwrap_or(0)
}

pub(crate) fn file_modified(path: &Path) -> u64 {
    fs::metadata(path)
        .ok()
        .and_then(|meta| meta.modified().ok())
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

pub(crate) fn file_title(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .or_else(|| path.file_stem().and_then(|stem| stem.to_str()))
        .filter(|title| !title.is_empty())
        .unwrap_or("Libro")
        .to_string()
}

pub(crate) fn is_supported_book(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| ext.to_ascii_lowercase())
            .as_deref(),
        Some("txt" | "text" | "html" | "htm" | "xhtml" | "epub")
    )
}

pub(crate) fn scan_dir(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if depth > 4 {
        return;
    }
    let Ok(read_dir) = fs::read_dir(dir) else {
        return;
    };
    for entry in read_dir.flatten() {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if name.starts_with('.') {
            continue;
        }
        if path.is_dir() {
            scan_dir(&path, depth + 1, out);
        } else if path.is_file() && is_supported_book(&path) {
            out.push(path);
        }
    }
}

pub fn scan_library(dir: &Path) -> Vec<LibraryEntry> {
    let mut paths = Vec::new();
    scan_dir(dir, 0, &mut paths);
    let mut entries: Vec<LibraryEntry> = paths
        .into_iter()
        .map(|path| {
            let modified = file_modified(&path);
            if let Ok(metadata) = read_book_metadata(&path) {
                LibraryEntry {
                    title: metadata.title,
                    author: metadata.author.filter(|author| !author.trim().is_empty()),
                    format: metadata.format.to_string(),
                    path,
                    modified,
                }
            } else {
                let format = path
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .map(|ext| ext.to_ascii_uppercase())
                    .unwrap_or_else(|| "TXT".to_string());
                LibraryEntry {
                    title: file_title(&path),
                    author: None,
                    format,
                    path,
                    modified,
                }
            }
        })
        .collect();
    entries.sort_by(|a, b| {
        a.title
            .to_lowercase()
            .cmp(&b.title.to_lowercase())
            .then_with(|| a.path.cmp(&b.path))
    });
    entries
}

pub(crate) fn load_bookmarks(data_dir: &Path) -> HashMap<String, Vec<BookmarkPosition>> {
    let mut bookmarks: HashMap<String, Vec<BookmarkPosition>> = HashMap::new();
    if let Ok(text) = fs::read_to_string(data_dir.join("bookmarks.tsv")) {
        for line in text.lines() {
            let mut parts = line.split('\t');
            let (Some(path), Some(block), Some(char_index)) =
                (parts.next(), parts.next(), parts.next())
            else {
                continue;
            };
            if let (Ok(block_index), Ok(char_index)) =
                (block.parse::<usize>(), char_index.parse::<usize>())
            {
                let list = bookmarks.entry(path.to_string()).or_default();
                let position = BookmarkPosition {
                    block_index,
                    char_index,
                };
                if !list.contains(&position) {
                    list.push(position);
                }
            }
        }
    }
    for list in bookmarks.values_mut() {
        list.sort();
        list.dedup();
    }
    bookmarks
}

pub(crate) fn load_highlights(data_dir: &Path) -> HashMap<String, Vec<TextHighlight>> {
    let mut highlights: HashMap<String, Vec<TextHighlight>> = HashMap::new();
    if let Ok(text) = fs::read_to_string(data_dir.join("highlights.tsv")) {
        for line in text.lines() {
            let parts: Vec<&str> = line.splitn(5, '\t').collect();
            if parts.len() < 2 {
                continue;
            }
            let path = parts[0].to_string();
            let Ok(block_index) = parts[1].parse::<usize>() else {
                continue;
            };
            let (char_start, char_end, note) = if parts.len() >= 4 {
                (
                    parts[2].parse::<usize>().unwrap_or(0),
                    parts[3].parse::<usize>().unwrap_or(usize::MAX),
                    parts.get(4).copied().unwrap_or("").to_string(),
                )
            } else {
                // Legacy 0.5–0.7 format: path<TAB>block (whole paragraph).
                (0, usize::MAX, String::new())
            };
            if char_end <= char_start {
                continue;
            }
            let list = highlights.entry(path).or_default();
            let highlight = TextHighlight {
                block_index,
                char_start,
                char_end,
                note: note.trim_end_matches(['\r', '\n']).to_string(),
            };
            if !list.contains(&highlight) {
                list.push(highlight);
            }
        }
    }
    for list in highlights.values_mut() {
        list.sort_by_key(|h| (h.block_index, h.char_start, h.char_end));
        list.dedup();
    }
    highlights
}

pub(crate) fn load_state(data_dir: &Path) -> (HashMap<String, ProgressRecord>, Option<PathBuf>) {
    let mut progress = HashMap::new();
    if let Ok(text) = fs::read_to_string(data_dir.join("progress.tsv")) {
        for line in text.lines() {
            let mut parts = line.split('\t');
            let (Some(path), Some(page), Some(total)) = (parts.next(), parts.next(), parts.next())
            else {
                continue;
            };
            if let (Ok(page), Ok(total_pages)) = (page.parse(), total.parse()) {
                progress.insert(path.to_string(), ProgressRecord { page, total_pages });
            }
        }
    }
    let last = fs::read_to_string(data_dir.join("last_read.txt"))
        .ok()
        .map(|text| PathBuf::from(text.trim()))
        .filter(|path| !path.as_os_str().is_empty());
    (progress, last)
}
