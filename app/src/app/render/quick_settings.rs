use crate::app::prelude::*;

impl App {
    pub(crate) fn render_quick_settings(&self, targets: &mut Vec<HitTarget>) -> Bitmap {
        let mut bmp = Bitmap::new(PAGE_W as u32, PAGE_H as u32, 255);
        let content_w = PAGE_W - 2 * MARGIN;
        let back_rect = Rect {
            x: MARGIN,
            y: 24,
            w: 260,
            h: 56,
        };
        self.draw_icon_button(
            &mut bmp,
            back_rect,
            self.t("common.back"),
            Icon::ChevronLeft,
            Action::CloseQuickSettings,
            targets,
        );
        self.draw_status_indicators(&mut bmp, PAGE_W - MARGIN, 44);
        self.draw_text(&mut bmp, self.t("quick.title"), MARGIN, 136, 46.0, true, 0);
        bmp.fill_rect(MARGIN, 164, content_w as u32, 2, 0);

        self.draw_section_title(&mut bmp, Icon::Sun, self.t("settings.frontlight"), 220);
        self.draw_light_slider(&mut bmp, targets, 254);

        self.draw_section_title(&mut bmp, Icon::Eye, self.t("quick.display"), 420);
        let night_rect = Rect {
            x: MARGIN,
            y: 442,
            w: 538,
            h: 120,
        };
        let night_label = self.tf(
            "settings.night_mode",
            &[enabled_label(
                self.settings.language,
                self.settings.night_mode,
            )],
        );
        self.draw_icon_toggle_button(
            &mut bmp,
            night_rect,
            &night_label,
            if self.settings.night_mode {
                Icon::Moon
            } else {
                Icon::Sun
            },
            self.settings.night_mode,
            Action::ToggleNightMode,
            targets,
        );
        let refresh_rect = Rect {
            x: 626,
            y: 442,
            w: 538,
            h: 120,
        };
        let refresh_label = self.tf(
            "settings.refresh_mode",
            &[&refresh_mode_label(
                self.settings.language,
                self.settings.refresh_mode,
            )],
        );
        self.draw_icon_button(
            &mut bmp,
            refresh_rect,
            &refresh_label,
            Icon::Refresh,
            Action::CycleRefreshMode,
            targets,
        );

        self.draw_section_title(&mut bmp, Icon::Sliders, self.t("quick.reading"), 620);
        let profile_rect = Rect {
            x: MARGIN,
            y: 642,
            w: 480,
            h: 120,
        };
        let profile_label = self.tf(
            "quick.profile",
            &[&reading_profile_label(
                self.settings.language,
                self.settings.reading_profile,
            )],
        );
        self.draw_icon_button(
            &mut bmp,
            profile_rect,
            &profile_label,
            Icon::Eye,
            Action::CycleReadingProfile,
            targets,
        );
        let font_minus = Rect {
            x: 568,
            y: 642,
            w: 140,
            h: 120,
        };
        self.draw_icon_only_button(&mut bmp, font_minus, Icon::Minus, Action::FontDown, targets);
        let font_value = Rect {
            x: 720,
            y: 642,
            w: 292,
            h: 120,
        };
        self.draw_frame(&mut bmp, font_value, 2, 0);
        self.draw_text_centered(
            &mut bmp,
            &format!("{:.0} pt", self.settings.font_size),
            font_value,
            30.0,
            true,
            0,
        );
        let font_plus = Rect {
            x: 1024,
            y: 642,
            w: 140,
            h: 120,
        };
        self.draw_icon_only_button(&mut bmp, font_plus, Icon::Plus, Action::FontUp, targets);

        self.draw_section_title(&mut bmp, Icon::Router, self.t("settings.network"), 820);
        let network_gap = 14;
        let network_w = (content_w - 2 * network_gap) / 3;
        let wifi_rect = Rect {
            x: MARGIN,
            y: 842,
            w: network_w,
            h: 120,
        };
        let wifi_label = self.tf(
            "settings.wifi_toggle",
            &[enabled_label(
                self.settings.language,
                self.wifi_status.enabled,
            )],
        );
        self.draw_icon_button(
            &mut bmp,
            wifi_rect,
            &wifi_label,
            if self.wifi_status.enabled {
                Icon::Wifi
            } else {
                Icon::WifiOff
            },
            Action::ToggleWifi,
            targets,
        );
        let airplane_rect = Rect {
            x: MARGIN + network_w + network_gap,
            y: 842,
            w: network_w,
            h: 120,
        };
        let airplane_label = self.tf(
            "settings.airplane_mode",
            &[enabled_label(
                self.settings.language,
                !self.wifi_status.enabled,
            )],
        );
        self.draw_icon_button(
            &mut bmp,
            airplane_rect,
            &airplane_label,
            Icon::Airplane,
            Action::ToggleAirplaneMode,
            targets,
        );
        let ssh_rect = Rect {
            x: MARGIN + 2 * (network_w + network_gap),
            y: 842,
            w: content_w - 2 * (network_w + network_gap),
            h: 120,
        };
        let ssh_state = if self.ssh_status.active() {
            self.t("settings.ssh_active")
        } else {
            self.t("settings.ssh_inactive")
        };
        let ssh_label = format!(
            "{} · {}",
            ssh_mode_label(self.settings.language, self.settings.ssh_mode),
            ssh_state
        );
        self.draw_icon_button(
            &mut bmp,
            ssh_rect,
            &ssh_label,
            Icon::ServerTower,
            Action::CycleSshMode,
            targets,
        );

        self.draw_section_title(&mut bmp, Icon::Moon, self.t("settings.energy"), 1020);
        let sleep_rect = Rect {
            x: MARGIN,
            y: 1042,
            w: content_w,
            h: 120,
        };
        self.draw_icon_button(
            &mut bmp,
            sleep_rect,
            self.t("settings.sleep_now"),
            Icon::Moon,
            Action::SleepNow,
            targets,
        );
        let quick_help = if self.settings.ssh_mode == SshMode::AllowNoPassword {
            self.t("settings.ssh_warning_quick")
        } else {
            self.t("quick.help")
        };
        let quick_help = self.truncate_text(quick_help, content_w as f32, 22.0, false);
        self.draw_text(&mut bmp, &quick_help, MARGIN, 1228, 22.0, false, 0);
        let library_rect = Rect {
            x: MARGIN,
            y: 1280,
            w: content_w,
            h: 100,
        };
        self.draw_icon_button(
            &mut bmp,
            library_rect,
            self.t("reader.library"),
            Icon::Folder,
            Action::BackLibrary,
            targets,
        );
        let bottom_back = Rect {
            x: MARGIN,
            y: 1480,
            w: content_w,
            h: 96,
        };
        self.draw_icon_button(
            &mut bmp,
            bottom_back,
            self.t("common.back"),
            Icon::ChevronLeft,
            Action::CloseQuickSettings,
            targets,
        );
        bmp
    }
}
