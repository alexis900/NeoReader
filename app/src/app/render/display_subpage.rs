use crate::app::prelude::*;

impl App {
    pub(crate) fn render_display_subpage(&self, bmp: &mut Bitmap, targets: &mut Vec<HitTarget>) {
        let content_w = PAGE_W - 2 * MARGIN;
        self.draw_subpage_back(bmp, targets);
        self.draw_section_title(bmp, Icon::Refresh, self.t("settings.eink_section"), 486);

        let refresh_rect = Rect {
            x: MARGIN,
            y: 540,
            w: content_w,
            h: 84,
        };
        let refresh_label = self.tf(
            "settings.refresh_mode",
            &[&refresh_mode_label(
                self.settings.language,
                self.settings.refresh_mode,
            )],
        );
        self.draw_icon_button(
            bmp,
            refresh_rect,
            &refresh_label,
            Icon::Refresh,
            Action::CycleRefreshMode,
            targets,
        );
        let every_rect = Rect {
            x: MARGIN,
            y: 640,
            w: content_w,
            h: 84,
        };
        let every_label = self.tf(
            "settings.refresh_every",
            &[&full_refresh_label(
                self.settings.language,
                self.settings.full_refresh_every,
            )],
        );
        self.draw_icon_button(
            bmp,
            every_rect,
            &every_label,
            Icon::Refresh,
            Action::CycleFullRefreshEvery,
            targets,
        );

        let gap = 16;
        let half = (content_w - gap) / 2;
        let toggles = [
            (
                0,
                760,
                self.tf(
                    "settings.display_header",
                    &[enabled_label(
                        self.settings.language,
                        self.settings.show_reader_header,
                    )],
                ),
                Icon::List,
                self.settings.show_reader_header,
                Action::ToggleReaderHeader,
            ),
            (
                1,
                760,
                self.tf(
                    "settings.display_footer",
                    &[enabled_label(
                        self.settings.language,
                        self.settings.show_reader_footer,
                    )],
                ),
                Icon::ChevronRight,
                self.settings.show_reader_footer,
                Action::ToggleReaderFooter,
            ),
            (
                0,
                872,
                self.tf(
                    "settings.display_progress",
                    &[enabled_label(
                        self.settings.language,
                        self.settings.show_reader_progress,
                    )],
                ),
                Icon::Sliders,
                self.settings.show_reader_progress,
                Action::ToggleReaderProgress,
            ),
            (
                1,
                872,
                self.tf(
                    "settings.display_indicators",
                    &[enabled_label(
                        self.settings.language,
                        self.settings.show_status_indicators,
                    )],
                ),
                Icon::Battery,
                self.settings.show_status_indicators,
                Action::ToggleStatusIndicators,
            ),
        ];
        for (col, y, label, icon, active, action) in toggles {
            let rect = Rect {
                x: MARGIN + col * (half + gap),
                y,
                w: half,
                h: 96,
            };
            self.draw_icon_toggle_button(bmp, rect, &label, icon, active, action, targets);
        }

        let clock_toggles = [
            (
                0,
                self.tf(
                    "settings.display_clock",
                    &[enabled_label(
                        self.settings.language,
                        self.settings.show_clock,
                    )],
                ),
                Icon::Clock,
                self.settings.show_clock,
                Action::ToggleClock,
            ),
            (
                1,
                self.tf(
                    "settings.clock_24h",
                    &[enabled_label(
                        self.settings.language,
                        self.settings.clock_24h,
                    )],
                ),
                Icon::Clock,
                self.settings.clock_24h,
                Action::ToggleClock24h,
            ),
        ];
        for (col, label, icon, active, action) in clock_toggles {
            let rect = Rect {
                x: MARGIN + col * (half + gap),
                y: 992,
                w: half,
                h: 96,
            };
            self.draw_icon_toggle_button(bmp, rect, &label, icon, active, action, targets);
        }
        let sleep_rect = Rect {
            x: MARGIN,
            y: 1104,
            w: content_w,
            h: 96,
        };
        let sleep_label = self.tf(
            "settings.sleep_screen",
            &[&sleep_screen_label(
                self.settings.language,
                self.settings.sleep_screen,
            )],
        );
        self.draw_icon_button(
            bmp,
            sleep_rect,
            &sleep_label,
            Icon::Moon,
            Action::CycleSleepScreen,
            targets,
        );

        let help = self
            .t("settings.display_help")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        for (index, line) in self
            .wrap_text_lines(&help, content_w as f32, 22.0, false, 3)
            .iter()
            .enumerate()
        {
            self.draw_text(bmp, line, MARGIN, 1240 + index as i32 * 32, 22.0, false, 0);
        }
    }
}
