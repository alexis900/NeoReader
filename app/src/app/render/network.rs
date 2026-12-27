use crate::app::prelude::*;

impl App {
    pub(crate) fn render_network_page(&self, bmp: &mut Bitmap, targets: &mut Vec<HitTarget>) {
        let content_w = PAGE_W - 2 * MARGIN;
        self.draw_subpage_back(bmp, targets);
        match self.subpage {
            Some(SettingsSubpage::Wifi) => {
                self.draw_section_title(
                    bmp,
                    if self.wifi_status.enabled {
                        Icon::Wifi
                    } else {
                        Icon::WifiOff
                    },
                    self.t("settings.wifi_section"),
                    516,
                );
                let wifi_rect = Rect {
                    x: MARGIN,
                    y: 540,
                    w: content_w,
                    h: 112,
                };
                self.draw_icon_button(
                    bmp,
                    wifi_rect,
                    &self.tf(
                        "settings.wifi_toggle",
                        &[enabled_label(
                            self.settings.language,
                            self.wifi_status.enabled,
                        )],
                    ),
                    if self.wifi_status.enabled {
                        Icon::Wifi
                    } else {
                        Icon::WifiOff
                    },
                    Action::ToggleWifi,
                    targets,
                );
                let card = Rect {
                    x: MARGIN,
                    y: 684,
                    w: content_w,
                    h: 332,
                };
                self.draw_frame(bmp, card, 2, 0);
                let rows = [
                    (
                        Icon::Info,
                        self.t("settings.state"),
                        wifi_state_label(self.settings.language, &self.wifi_status),
                    ),
                    (
                        Icon::Wifi,
                        self.t("settings.network_name"),
                        self.wifi_status
                            .ssid
                            .clone()
                            .unwrap_or_else(|| "—".to_string()),
                    ),
                    (
                        Icon::Grid,
                        self.t("settings.ip"),
                        self.wifi_status
                            .ip
                            .clone()
                            .unwrap_or_else(|| "—".to_string()),
                    ),
                ];
                for (index, (icon, label, value)) in rows.iter().enumerate() {
                    let row_y = card.y + 20 + index as i32 * 100;
                    icons::draw(bmp, *icon, card.x + 36, row_y + 18, 50, 0);
                    self.draw_text(bmp, label, card.x + 114, row_y + 38, 24.0, true, 0);
                    self.draw_text(bmp, value, card.x + 114, row_y + 82, 32.0, false, 0);
                }
                let networks_rect = Rect {
                    x: MARGIN,
                    y: 1040,
                    w: content_w,
                    h: 112,
                };
                self.draw_icon_button(
                    bmp,
                    networks_rect,
                    self.t("settings.wifi_networks"),
                    Icon::Wifi,
                    Action::OpenWifiNetworks,
                    targets,
                );
                let refresh_rect = Rect {
                    x: MARGIN,
                    y: 1168,
                    w: content_w,
                    h: 96,
                };
                self.draw_icon_button(
                    bmp,
                    refresh_rect,
                    self.t("settings.refresh_status"),
                    Icon::Refresh,
                    Action::RefreshWifi,
                    targets,
                );
                self.draw_text(
                    bmp,
                    self.t("settings.wifi_help"),
                    MARGIN,
                    1320,
                    22.0,
                    false,
                    0,
                );
            }
            Some(SettingsSubpage::WifiNetworks) => {
                let back_rect = Rect {
                    x: MARGIN,
                    y: 382,
                    w: 300,
                    h: 68,
                };
                self.draw_icon_button(
                    bmp,
                    back_rect,
                    self.t("common.back"),
                    Icon::ChevronLeft,
                    Action::BackToWifi,
                    targets,
                );
                self.draw_section_title(
                    bmp,
                    if self.wifi_status.enabled {
                        Icon::Wifi
                    } else {
                        Icon::WifiOff
                    },
                    self.t("settings.wifi_networks"),
                    516,
                );
                let scan_rect = Rect {
                    x: PAGE_W - MARGIN - 260,
                    y: 452,
                    w: 260,
                    h: 68,
                };
                self.draw_icon_button(
                    bmp,
                    scan_rect,
                    self.t("settings.wifi_scan"),
                    Icon::Refresh,
                    Action::ScanWifi,
                    targets,
                );
                if !self.wifi_status.enabled {
                    self.draw_text(
                        bmp,
                        self.t("settings.wifi_off_hint"),
                        MARGIN,
                        620,
                        28.0,
                        false,
                        0,
                    );
                    let enable_rect = Rect {
                        x: MARGIN,
                        y: 676,
                        w: 420,
                        h: 104,
                    };
                    self.draw_icon_button(
                        bmp,
                        enable_rect,
                        self.t("settings.wifi_turn_on"),
                        Icon::Wifi,
                        Action::ToggleWifi,
                        targets,
                    );
                } else if self.wifi_networks.is_empty() {
                    let message = self
                        .wifi_message
                        .clone()
                        .unwrap_or_else(|| self.t("settings.wifi_no_networks").to_string());
                    let message = self.truncate_text(&message, content_w as f32, 26.0, false);
                    self.draw_text(bmp, &message, MARGIN, 620, 26.0, false, 0);
                } else {
                    let total_pages = self
                        .wifi_networks
                        .len()
                        .div_ceil(WIFI_NETWORKS_PER_PAGE)
                        .max(1);
                    let page = self.wifi_scan_page.min(total_pages - 1);
                    let start = page * WIFI_NETWORKS_PER_PAGE;
                    let mut list_y = 556;
                    if let Some(message) = &self.wifi_message {
                        let message = self.truncate_text(message, content_w as f32, 22.0, false);
                        self.draw_text(bmp, &message, MARGIN, 560, 22.0, false, 0);
                        list_y = 584;
                    }
                    let row_h = 146;
                    for (row, index) in (start
                        ..self.wifi_networks.len().min(start + WIFI_NETWORKS_PER_PAGE))
                        .enumerate()
                    {
                        let network = &self.wifi_networks[index];
                        let rect = Rect {
                            x: MARGIN,
                            y: list_y + row as i32 * row_h,
                            w: content_w,
                            h: 128,
                        };
                        self.draw_frame(bmp, rect, 2, 0);
                        let can_forget = network.known && network.netid.is_some();
                        let text_width = content_w - if can_forget { 290 } else { 150 };
                        let ssid = self.truncate_text(&network.ssid, text_width as f32, 30.0, true);
                        self.draw_text(bmp, &ssid, rect.x + 28, rect.y + 48, 30.0, true, 0);
                        let signal = if network.in_range {
                            self.tf(
                                "settings.wifi_signal",
                                &[&network.signal.to_string(), &network.max_signal.to_string()],
                            )
                        } else {
                            self.t("settings.wifi_no_signal").to_string()
                        };
                        let security = if !network.in_range {
                            self.t("settings.wifi_saved")
                        } else if network.known {
                            self.t("settings.wifi_known")
                        } else if network.secured {
                            self.t("settings.wifi_secured")
                        } else {
                            self.t("settings.wifi_open")
                        };
                        let meta = format!("{signal} · {security}");
                        let meta = self.truncate_text(&meta, text_width as f32, 22.0, false);
                        self.draw_text(bmp, &meta, rect.x + 28, rect.y + 90, 22.0, false, 0);
                        if !can_forget {
                            icons::draw(
                                bmp,
                                Icon::ChevronRight,
                                rect.x + rect.w - 58,
                                rect.y + (rect.h - 34) / 2,
                                34,
                                0,
                            );
                        }
                        targets.push(HitTarget {
                            rect,
                            action: Action::SelectWifiNetwork(index),
                        });
                        if can_forget {
                            let forget_rect = Rect {
                                x: rect.x + rect.w - 230,
                                y: rect.y + (rect.h - 64) / 2,
                                w: 200,
                                h: 64,
                            };
                            self.draw_key(
                                bmp,
                                forget_rect,
                                self.t("settings.wifi_forget"),
                                Action::ForgetWifiNetwork(index),
                                targets,
                            );
                        }
                    }
                    if total_pages > 1 {
                        let y = 1316;
                        let prev_rect = Rect {
                            x: MARGIN,
                            y,
                            w: 250,
                            h: 64,
                        };
                        let next_rect = Rect {
                            x: PAGE_W - MARGIN - 250,
                            y,
                            w: 250,
                            h: 64,
                        };
                        if page > 0 {
                            self.draw_button(
                                bmp,
                                prev_rect,
                                self.t("library.previous"),
                                Action::WifiPagePrev,
                                targets,
                            );
                        }
                        if page + 1 < total_pages {
                            self.draw_button(
                                bmp,
                                next_rect,
                                self.t("library.next"),
                                Action::WifiPageNext,
                                targets,
                            );
                        }
                        let pager = format!("{} / {}", page + 1, total_pages);
                        self.draw_text(bmp, &pager, MARGIN, 1420, 22.0, false, 0);
                    }
                }
            }
            Some(SettingsSubpage::WifiPassword) => {
                let back_rect = Rect {
                    x: MARGIN,
                    y: 382,
                    w: 300,
                    h: 68,
                };
                self.draw_icon_button(
                    bmp,
                    back_rect,
                    self.t("common.back"),
                    Icon::ChevronLeft,
                    Action::BackToWifiNetworks,
                    targets,
                );
                self.draw_section_title(
                    bmp,
                    Icon::Lock,
                    self.t("settings.wifi_password_title"),
                    516,
                );
                let target = self.wifi_target_ssid.clone().unwrap_or_default();
                let target_label = self.tf("settings.wifi_password_label", &[&target]);
                let target_label = self.truncate_text(&target_label, content_w as f32, 26.0, true);
                self.draw_text(bmp, &target_label, MARGIN, 574, 26.0, true, 0);
                if let Some(message) = &self.wifi_message {
                    let message = self.truncate_text(message, content_w as f32, 22.0, false);
                    self.draw_text(bmp, &message, MARGIN, 612, 22.0, false, 0);
                }
                let input = Rect {
                    x: MARGIN,
                    y: 636,
                    w: content_w,
                    h: 104,
                };
                self.draw_frame(bmp, input, 2, 0);
                let clear_rect = Rect {
                    x: input.x + input.w - 156,
                    y: input.y + 18,
                    w: 140,
                    h: 68,
                };
                self.draw_key(
                    bmp,
                    clear_rect,
                    self.t("search.clear"),
                    Action::SearchClear,
                    targets,
                );
                let input_max = (clear_rect.x - 16 - (input.x + 24)) as f32;
                if self.wifi_password.is_empty() {
                    let placeholder = self.truncate_text(
                        self.t("settings.wifi_password_placeholder"),
                        input_max,
                        28.0,
                        false,
                    );
                    self.draw_text(
                        bmp,
                        &placeholder,
                        input.x + 24,
                        input.y + 62,
                        28.0,
                        false,
                        0,
                    );
                } else {
                    let masked = "•".repeat(self.wifi_password.chars().count());
                    let masked = self.truncate_text(&masked, input_max, 32.0, true);
                    self.draw_text(bmp, &masked, input.x + 24, input.y + 64, 32.0, true, 0);
                }
                let connect_label = self.t("settings.wifi_connect");
                self.draw_keyboard(bmp, targets, connect_label);
            }
            Some(SettingsSubpage::Ssh) => {
                self.draw_section_title(
                    bmp,
                    Icon::ServerTower,
                    self.t("settings.ssh_section"),
                    516,
                );
                let modes = [
                    (SshMode::Disabled, "settings.ssh_mode_disabled"),
                    (SshMode::PublicKey, "settings.ssh_mode_public_key"),
                    (SshMode::AllowNoPassword, "settings.ssh_mode_no_password"),
                ];
                for (index, (mode, key)) in modes.iter().enumerate() {
                    let rect = Rect {
                        x: MARGIN,
                        y: 540 + index as i32 * 114,
                        w: content_w,
                        h: 100,
                    };
                    self.draw_icon_toggle_button(
                        bmp,
                        rect,
                        self.t(key),
                        Icon::ServerTower,
                        self.settings.ssh_mode == *mode,
                        Action::SetSshMode(*mode),
                        targets,
                    );
                }
                let status = if self.ssh_status.active() {
                    let pid = self.ssh_status.pid.unwrap_or(0).to_string();
                    self.tf("settings.ssh_status_active", &[&pid])
                } else {
                    self.t("settings.ssh_status_stopped").to_string()
                };
                let status = self.truncate_text(&status, content_w as f32, 24.0, true);
                self.draw_text(bmp, &status, MARGIN, 916, 24.0, true, 0);
                if let Some(message) = &self.ssh_message {
                    let message = self.truncate_text(message, content_w as f32, 22.0, false);
                    self.draw_text(bmp, &message, MARGIN, 960, 22.0, false, 0);
                }
                let help = match self.settings.ssh_mode {
                    SshMode::Disabled => vec![
                        self.t("settings.ssh_help_disabled_1"),
                        self.t("settings.ssh_help_disabled_2"),
                    ],
                    SshMode::PublicKey => vec![
                        self.t("settings.ssh_help_public_key_1"),
                        self.t("settings.ssh_help_public_key_2"),
                    ],
                    SshMode::AllowNoPassword => vec![
                        self.t("settings.ssh_help_no_password_1"),
                        self.t("settings.ssh_help_no_password_2"),
                    ],
                };
                for (index, line) in help.iter().enumerate() {
                    let line = self.truncate_text(line, content_w as f32, 24.0, false);
                    self.draw_text(bmp, &line, MARGIN, 1012 + index as i32 * 44, 24.0, false, 0);
                }
            }
            _ => {}
        }
    }
}
