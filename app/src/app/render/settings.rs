use crate::app::prelude::*;

const SETTINGS_VIRTUAL_HEIGHT: i32 = 2200;
const SETTINGS_CONTENT_TOP: i32 = 366;
const SETTINGS_CONTENT_BOTTOM: i32 = 1464;

impl App {
    pub(crate) fn render_settings(&mut self, targets: &mut Vec<HitTarget>) -> Bitmap {
        let mut bmp = Bitmap::new(PAGE_W as u32, SETTINGS_VIRTUAL_HEIGHT as u32, 255);
        let content_w = PAGE_W - 2 * MARGIN;
        let content_bottom = match (self.settings_section, self.subpage) {
            (SettingsSection::System, None) => 1640,
            (SettingsSection::Reading, Some(SettingsSubpage::Text)) => 1640,
            _ => SETTINGS_CONTENT_BOTTOM,
        };
        self.draw_text(
            &mut bmp,
            self.t("settings.title"),
            MARGIN,
            108,
            56.0,
            true,
            0,
        );
        self.draw_text(
            &mut bmp,
            &format!("NeoReader {APP_VERSION}"),
            MARGIN,
            152,
            26.0,
            false,
            0,
        );
        icons::draw(&mut bmp, Icon::Settings, PAGE_W - MARGIN - 58, 54, 58, 0);
        self.draw_status_indicators(&mut bmp, PAGE_W - MARGIN - 76, 62);

        let nav_gap = 14;
        let nav_w = (content_w - nav_gap) / 2;
        let nav_h = 84;
        let tabs = [
            (
                SettingsSection::General,
                "settings.tab.general",
                Icon::Settings,
                0,
                0,
            ),
            (
                SettingsSection::Reading,
                "settings.tab.reading",
                Icon::Eye,
                0,
                1,
            ),
            (
                SettingsSection::Network,
                "settings.tab.network",
                Icon::Router,
                1,
                0,
            ),
            (
                SettingsSection::System,
                "settings.tab.system",
                Icon::Sliders,
                1,
                1,
            ),
        ];
        for (section, key, icon, row, col) in tabs {
            let x = MARGIN + col * (nav_w + nav_gap);
            let y = 176 + row * (nav_h + nav_gap);
            let w = if col == 1 {
                content_w - (nav_w + nav_gap)
            } else {
                nav_w
            };
            let rect = Rect { x, y, w, h: nav_h };
            self.draw_tab(
                &mut bmp,
                rect,
                self.t(key),
                icon,
                self.settings_section == section,
                Action::SelectSettingsSection(section),
                targets,
            );
        }

        match self.settings_section {
            SettingsSection::General => {
                if self.subpage == Some(SettingsSubpage::Library) {
                    self.render_library_subpage(&mut bmp, targets);
                } else {
                    self.draw_section_title(
                        &mut bmp,
                        Icon::Refresh,
                        self.t("settings.system"),
                        430,
                    );
                    let library_rect = Rect {
                        x: MARGIN,
                        y: 448,
                        w: content_w,
                        h: 128,
                    };
                    self.draw_nav_button(
                        &mut bmp,
                        library_rect,
                        self.t("settings.open_library"),
                        &self.tf("home.library_button", &[&self.entries.len().to_string()]),
                        Icon::Folder,
                        Action::OpenSubpage(SettingsSubpage::Library),
                        targets,
                    );
                    let autostart_rect = Rect {
                        x: MARGIN,
                        y: 592,
                        w: content_w,
                        h: 112,
                    };
                    self.draw_icon_button(
                        &mut bmp,
                        autostart_rect,
                        &self.tf(
                            "settings.autostart",
                            &[enabled_label(
                                self.settings.language,
                                self.settings.autostart,
                            )],
                        ),
                        Icon::Refresh,
                        Action::ToggleAutostart,
                        targets,
                    );
                    let exit_rect = Rect {
                        x: MARGIN,
                        y: 720,
                        w: content_w,
                        h: 112,
                    };
                    self.draw_icon_button(
                        &mut bmp,
                        exit_rect,
                        self.t("settings.exit"),
                        Icon::LogOut,
                        Action::ExitToKindle,
                        targets,
                    );

                    self.draw_section_title(&mut bmp, Icon::Moon, self.t("settings.energy"), 896);
                    let timeout_rect = Rect {
                        x: MARGIN,
                        y: 916,
                        w: content_w,
                        h: 108,
                    };
                    self.draw_icon_button(
                        &mut bmp,
                        timeout_rect,
                        &self.tf(
                            "settings.sleep_auto",
                            &[&sleep_timeout_label(
                                self.settings.language,
                                self.settings.sleep_timeout_minutes,
                            )],
                        ),
                        Icon::Moon,
                        Action::CycleSleepTimeout,
                        targets,
                    );
                    let sleep_rect = Rect {
                        x: MARGIN,
                        y: 1040,
                        w: content_w,
                        h: 108,
                    };
                    self.draw_icon_button(
                        &mut bmp,
                        sleep_rect,
                        self.t("settings.sleep_now"),
                        Icon::Moon,
                        Action::SleepNow,
                        targets,
                    );
                }
            }
            SettingsSection::Reading => {
                if self.subpage == Some(SettingsSubpage::Text) {
                    self.render_text_subpage(&mut bmp, targets);
                } else if self.subpage == Some(SettingsSubpage::Display) {
                    self.render_display_subpage(&mut bmp, targets);
                } else {
                    self.draw_section_title(
                        &mut bmp,
                        Icon::Eye,
                        self.t("settings.appearance"),
                        430,
                    );
                    let text_rect = Rect {
                        x: MARGIN,
                        y: 448,
                        w: content_w,
                        h: 132,
                    };
                    self.draw_nav_button(
                        &mut bmp,
                        text_rect,
                        self.t("settings.text_nav"),
                        self.t("settings.text_subtitle"),
                        Icon::Sliders,
                        Action::OpenSubpage(SettingsSubpage::Text),
                        targets,
                    );

                    self.draw_section_title(
                        &mut bmp,
                        if self.settings.night_mode {
                            Icon::Moon
                        } else {
                            Icon::Sun
                        },
                        self.t("settings.night_section"),
                        616,
                    );
                    let night_rect = Rect {
                        x: MARGIN,
                        y: 634,
                        w: content_w,
                        h: 100,
                    };
                    self.draw_icon_button(
                        &mut bmp,
                        night_rect,
                        &self.tf(
                            "settings.night_mode",
                            &[enabled_label(
                                self.settings.language,
                                self.settings.night_mode,
                            )],
                        ),
                        if self.settings.night_mode {
                            Icon::Moon
                        } else {
                            Icon::Sun
                        },
                        Action::ToggleNightMode,
                        targets,
                    );
                    self.draw_text(
                        &mut bmp,
                        self.t("settings.night_help"),
                        MARGIN,
                        786,
                        24.0,
                        false,
                        0,
                    );

                    self.draw_section_title(
                        &mut bmp,
                        Icon::Sun,
                        self.t("settings.frontlight"),
                        850,
                    );
                    self.draw_light_slider(&mut bmp, targets, 888);

                    self.draw_section_title(
                        &mut bmp,
                        Icon::ChevronRight,
                        self.t("settings.navigation"),
                        1030,
                    );
                    let zones_rect = Rect {
                        x: MARGIN,
                        y: 1048,
                        w: content_w,
                        h: 100,
                    };
                    self.draw_icon_button(
                        &mut bmp,
                        zones_rect,
                        &self.tf(
                            "settings.touch_zones",
                            &[if self.settings.invert_touch_zones {
                                self.t("settings.touch_inverted")
                            } else {
                                self.t("settings.touch_standard")
                            }],
                        ),
                        Icon::ChevronRight,
                        Action::ToggleTouchZones,
                        targets,
                    );
                    self.draw_text(
                        &mut bmp,
                        self.t("settings.touch_help"),
                        MARGIN,
                        1202,
                        24.0,
                        false,
                        0,
                    );

                    self.draw_section_title(
                        &mut bmp,
                        Icon::Refresh,
                        self.t("settings.eink_section"),
                        1270,
                    );
                    let eink_rect = Rect {
                        x: MARGIN,
                        y: 1280,
                        w: content_w,
                        h: 120,
                    };
                    let eink_summary = format!(
                        "{} · {}",
                        refresh_mode_label(self.settings.language, self.settings.refresh_mode),
                        full_refresh_label(
                            self.settings.language,
                            self.settings.full_refresh_every,
                        )
                    );
                    self.draw_nav_button(
                        &mut bmp,
                        eink_rect,
                        self.t("settings.eink_subpage"),
                        &eink_summary,
                        Icon::Refresh,
                        Action::OpenSubpage(SettingsSubpage::Display),
                        targets,
                    );
                    let help = self.truncate_text(
                        self.t("settings.refresh_help"),
                        content_w as f32,
                        20.0,
                        false,
                    );
                    self.draw_text(&mut bmp, &help, MARGIN, 1438, 20.0, false, 0);
                }
            }
            SettingsSection::Network => {
                if matches!(
                    self.subpage,
                    Some(SettingsSubpage::Wifi)
                        | Some(SettingsSubpage::WifiNetworks)
                        | Some(SettingsSubpage::WifiPassword)
                        | Some(SettingsSubpage::Ssh)
                ) {
                    self.render_network_page(&mut bmp, targets);
                } else {
                    self.draw_section_title(
                        &mut bmp,
                        Icon::Router,
                        self.t("settings.network"),
                        430,
                    );
                    let wifi_rect = Rect {
                        x: MARGIN,
                        y: 448,
                        w: content_w,
                        h: 132,
                    };
                    let wifi_summary = wifi_summary(self.settings.language, &self.wifi_status);
                    self.draw_nav_button(
                        &mut bmp,
                        wifi_rect,
                        self.t("settings.wifi"),
                        &wifi_summary,
                        if self.wifi_status.enabled {
                            Icon::Wifi
                        } else {
                            Icon::WifiOff
                        },
                        Action::OpenSubpage(SettingsSubpage::Wifi),
                        targets,
                    );
                    let ssh_rect = Rect {
                        x: MARGIN,
                        y: 596,
                        w: content_w,
                        h: 132,
                    };
                    let ssh_state = if self.ssh_status.active() {
                        self.t("settings.ssh_active")
                    } else {
                        self.t("settings.ssh_inactive")
                    };
                    let ssh_summary = format!(
                        "{} · {}",
                        ssh_mode_label(self.settings.language, self.settings.ssh_mode),
                        ssh_state
                    );
                    self.draw_nav_button(
                        &mut bmp,
                        ssh_rect,
                        self.t("settings.ssh"),
                        &ssh_summary,
                        Icon::ServerTower,
                        Action::OpenSubpage(SettingsSubpage::Ssh),
                        targets,
                    );
                    let airplane_rect = Rect {
                        x: MARGIN,
                        y: 744,
                        w: content_w,
                        h: 124,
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
                }
            }
            SettingsSection::System => {
                if self.subpage == Some(SettingsSubpage::Info) {
                    self.render_info_subpage(&mut bmp, targets);
                } else if self.subpage == Some(SettingsSubpage::Clock) {
                    self.render_clock_subpage(&mut bmp, targets);
                } else if self.subpage == Some(SettingsSubpage::Data) {
                    self.render_data_subpage(&mut bmp, targets);
                } else {
                    self.draw_section_title(
                        &mut bmp,
                        Icon::Sliders,
                        self.t("settings.system_section"),
                        430,
                    );
                    let card = Rect {
                        x: MARGIN,
                        y: 448,
                        w: content_w,
                        h: 344,
                    };
                    self.draw_frame(&mut bmp, card, 2, 0);
                    let battery = match self.diag.battery {
                        Some(level) if self.diag.charging => {
                            self.tf("settings.battery_charging", &[&level.to_string()])
                        }
                        Some(level) => format!("{level}%"),
                        None => "—".to_string(),
                    };
                    let memory = if self.diag.mem_total_mb > 0 {
                        self.tf(
                            "settings.memory_value",
                            &[
                                &self.diag.mem_available_mb.to_string(),
                                &self.diag.mem_total_mb.to_string(),
                            ],
                        )
                    } else {
                        "—".to_string()
                    };
                    let rows = [
                        (Icon::Bolt, self.t("settings.battery"), battery),
                        (
                            Icon::Clock,
                            self.t("settings.uptime"),
                            format_uptime(self.settings.language, self.diag.uptime_minutes),
                        ),
                        (Icon::Sliders, self.t("settings.memory"), memory),
                    ];
                    for (index, (icon, label, value)) in rows.iter().enumerate() {
                        let row_y = card.y + 22 + index as i32 * 100;
                        icons::draw(&mut bmp, *icon, card.x + 36, row_y + 18, 50, 0);
                        self.draw_text(&mut bmp, label, card.x + 114, row_y + 40, 24.0, true, 0);
                        self.draw_text(&mut bmp, value, card.x + 114, row_y + 86, 34.0, false, 0);
                    }
                    let refresh_rect = Rect {
                        x: MARGIN,
                        y: 816,
                        w: content_w,
                        h: 104,
                    };
                    self.draw_icon_button(
                        &mut bmp,
                        refresh_rect,
                        self.t("settings.refresh_diag"),
                        Icon::Refresh,
                        Action::RefreshDiagnostics,
                        targets,
                    );
                    let info_rect = Rect {
                        x: MARGIN,
                        y: 948,
                        w: content_w,
                        h: 128,
                    };
                    self.draw_nav_button(
                        &mut bmp,
                        info_rect,
                        self.t("settings.info"),
                        self.t("settings.info_subtitle"),
                        Icon::Info,
                        Action::OpenSubpage(SettingsSubpage::Info),
                        targets,
                    );
                    let clock_rect = Rect {
                        x: MARGIN,
                        y: 1104,
                        w: content_w,
                        h: 128,
                    };
                    self.draw_nav_button(
                        &mut bmp,
                        clock_rect,
                        self.t("settings.clock_section"),
                        self.t("settings.clock_subtitle"),
                        Icon::Clock,
                        Action::OpenSubpage(SettingsSubpage::Clock),
                        targets,
                    );
                    let language_rect = Rect {
                        x: MARGIN,
                        y: 1260,
                        w: content_w,
                        h: 112,
                    };
                    self.draw_icon_button(
                        &mut bmp,
                        language_rect,
                        &self.tf("settings.language", &[self.settings.language.label()]),
                        Icon::Globe,
                        Action::ToggleLanguage,
                        targets,
                    );
                    self.draw_text(
                        &mut bmp,
                        self.t("settings.language_help"),
                        MARGIN,
                        1414,
                        24.0,
                        false,
                        0,
                    );
                    let data_rect = Rect {
                        x: MARGIN,
                        y: 1460,
                        w: content_w,
                        h: 120,
                    };
                    self.draw_nav_button(
                        &mut bmp,
                        data_rect,
                        self.t("settings.data_button"),
                        self.t("settings.data_subtitle"),
                        Icon::Sliders,
                        Action::OpenSubpage(SettingsSubpage::Data),
                        targets,
                    );
                }
            }
        }

        let scroll_max = (content_bottom - SETTINGS_CONTENT_BOTTOM).max(0);
        self.scroll_max = scroll_max;
        self.scroll_y = self.scroll_y.clamp(0, scroll_max);
        let offset = self.scroll_y;
        let row_bytes = PAGE_W as usize;
        let mut view = Bitmap::new(PAGE_W as u32, PAGE_H as u32, 255);
        for y in 0..SETTINGS_CONTENT_TOP as usize {
            let src = y * row_bytes;
            let dst = y * row_bytes;
            view.pixels[dst..dst + row_bytes].copy_from_slice(&bmp.pixels[src..src + row_bytes]);
        }
        let viewport_h = (SETTINGS_CONTENT_BOTTOM - SETTINGS_CONTENT_TOP) as usize;
        for y in 0..viewport_h {
            let src = (SETTINGS_CONTENT_TOP as usize + offset as usize + y) * row_bytes;
            let dst = (SETTINGS_CONTENT_TOP as usize + y) * row_bytes;
            view.pixels[dst..dst + row_bytes].copy_from_slice(&bmp.pixels[src..src + row_bytes]);
        }
        view.fill_rect(MARGIN, SETTINGS_CONTENT_BOTTOM, content_w as u32, 2, 0);
        for target in targets.iter_mut() {
            if target.rect.y >= SETTINGS_CONTENT_TOP {
                target.rect.y -= offset;
            }
        }
        let back_rect = Rect {
            x: MARGIN,
            y: 1480,
            w: content_w,
            h: 96,
        };
        self.draw_icon_button(
            &mut view,
            back_rect,
            self.t("common.back"),
            Icon::ChevronLeft,
            Action::BackHome,
            targets,
        );
        view
    }
}
