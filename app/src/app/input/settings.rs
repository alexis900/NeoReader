use crate::app::prelude::*;

impl App {
    pub(crate) fn tap_settings(&mut self, action: Action) -> bool {
        match action {
            Action::OpenSettings => {
                self.screen = Screen::Settings;
                self.settings_section = SettingsSection::General;
                self.subpage = None;
                true
            }
            Action::ToggleAutostart => {
                self.settings.autostart = !self.settings.autostart;
                let _ = self.save_settings();
                true
            }
            Action::ToggleNightMode => {
                self.settings.night_mode = !self.settings.night_mode;
                let _ = self.save_settings();
                true
            }
            Action::SetSshMode(mode) => self.set_ssh_mode(mode),
            Action::CycleSshMode => {
                let next = match self.settings.ssh_mode {
                    SshMode::Disabled => SshMode::PublicKey,
                    SshMode::PublicKey => SshMode::AllowNoPassword,
                    SshMode::AllowNoPassword => SshMode::Disabled,
                };
                self.set_ssh_mode(next)
            }
            Action::SelectSettingsSection(section) => {
                let changed = self.settings_section != section || self.subpage.is_some();
                self.settings_section = section;
                self.subpage = None;
                changed
            }
            Action::OpenSubpage(page) => {
                self.subpage = Some(page);
                self.ssh_message = None;
                if page == SettingsSubpage::Wifi {
                    self.wifi_status = platform::wifi::status();
                } else if page == SettingsSubpage::Ssh {
                    self.refresh_ssh_status();
                }
                true
            }
            Action::BackToRoot if self.subpage.is_some() => {
                self.subpage = None;
                true
            }
            Action::SetLightLevel(level) => {
                let max = self.light_status.max.max(1);
                let new_level = level.min(max);
                if new_level == self.light_status.level {
                    return false;
                }
                self.light_status.level = new_level;
                self.light_change = Some(new_level);
                self.partial_next = true;
                true
            }
            Action::CycleSleepTimeout => {
                const OPTIONS: [u32; 5] = [0, 1, 5, 15, 30];
                let index = OPTIONS
                    .iter()
                    .position(|minutes| *minutes == self.settings.sleep_timeout_minutes)
                    .unwrap_or(2);
                self.settings.sleep_timeout_minutes = OPTIONS[(index + 1) % OPTIONS.len()];
                let _ = self.save_settings();
                true
            }
            Action::SleepNow => {
                self.sleeping = true;
                true
            }
            Action::ToggleTouchZones => {
                self.settings.invert_touch_zones = !self.settings.invert_touch_zones;
                let _ = self.save_settings();
                true
            }
            Action::RefreshDiagnostics => {
                self.refresh_diag();
                true
            }
            Action::ToggleLanguage => {
                self.settings.language = self.settings.language.toggled();
                let _ = self.save_settings();
                true
            }
            Action::CycleRefreshMode => {
                self.settings.refresh_mode = self.settings.refresh_mode.next();
                let _ = self.save_settings();
                true
            }
            Action::CycleReadingProfile => {
                let next = match self.settings.reading_profile {
                    ReadingProfile::Compact => ReadingProfile::Normal,
                    ReadingProfile::Normal => ReadingProfile::Large,
                    ReadingProfile::Large => ReadingProfile::Compact,
                    ReadingProfile::Custom => ReadingProfile::Normal,
                };
                self.apply_reading_profile(next)
            }
            Action::SelectReadingProfile(profile) => self.apply_reading_profile(profile),
            Action::SelectFontFamily(family) => {
                if self.settings.font_family == family {
                    return false;
                }
                self.settings.font_family = family;
                self.apply_reading_settings();
                true
            }
            Action::ToggleJustifyText => {
                self.settings.justify_text = !self.settings.justify_text;
                self.apply_reading_settings();
                true
            }
            Action::CycleParagraphIndent => {
                const OPTIONS: [f32; 3] = [0.0, 1.0, 2.0];
                let index = OPTIONS
                    .iter()
                    .position(|value| (value - self.settings.paragraph_indent).abs() < 0.01)
                    .unwrap_or(0);
                let next = OPTIONS[(index + 1) % OPTIONS.len()];
                if (next - self.settings.paragraph_indent).abs() < 0.01 {
                    return false;
                }
                self.settings.paragraph_indent = next;
                self.settings.reading_profile = ReadingProfile::Custom;
                self.apply_reading_settings();
                true
            }
            Action::CycleParagraphGap => {
                const OPTIONS: [f32; 4] = [0.0, 0.5, 1.0, 1.5];
                let index = OPTIONS
                    .iter()
                    .position(|value| (value - self.settings.paragraph_gap).abs() < 0.02)
                    .unwrap_or(1);
                let next = OPTIONS[(index + 1) % OPTIONS.len()];
                if (next - self.settings.paragraph_gap).abs() < 0.02 {
                    return false;
                }
                self.settings.paragraph_gap = next;
                self.settings.reading_profile = ReadingProfile::Custom;
                self.apply_reading_settings();
                true
            }
            Action::FontDown | Action::FontUp => {
                let delta = if matches!(action, Action::FontDown) {
                    -2.0
                } else {
                    2.0
                };
                let next = (self.settings.font_size + delta).clamp(24.0, 64.0);
                if (next - self.settings.font_size).abs() < f32::EPSILON {
                    return false;
                }
                self.settings.font_size = next;
                self.settings.reading_profile = ReadingProfile::Custom;
                self.apply_reading_settings();
                true
            }
            Action::MarginDown | Action::MarginUp => {
                let delta = if matches!(action, Action::MarginDown) {
                    -12.0
                } else {
                    12.0
                };
                let next = (self.settings.margin + delta).clamp(24.0, 180.0);
                if (next - self.settings.margin).abs() < f32::EPSILON {
                    return false;
                }
                self.settings.margin = next;
                self.settings.reading_profile = ReadingProfile::Custom;
                self.apply_reading_settings();
                true
            }
            Action::LineHeightDown | Action::LineHeightUp => {
                let delta = if matches!(action, Action::LineHeightDown) {
                    -0.1
                } else {
                    0.1
                };
                let next =
                    ((self.settings.line_height + delta).clamp(1.0, 2.4) * 100.0).round() / 100.0;
                if (next - self.settings.line_height).abs() < f32::EPSILON {
                    return false;
                }
                self.settings.line_height = next;
                self.settings.reading_profile = ReadingProfile::Custom;
                self.apply_reading_settings();
                true
            }
            Action::ExitToKindle => {
                self.exit_requested = true;
                true
            }
            _ => false,
        }
    }
}
