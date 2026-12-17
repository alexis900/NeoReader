use crate::app::prelude::*;

impl App {
    pub(crate) fn render_clock_subpage(&self, bmp: &mut Bitmap, targets: &mut Vec<HitTarget>) {
        let content_w = PAGE_W - 2 * MARGIN;
        self.draw_subpage_back(bmp, targets);
        self.draw_section_title(bmp, Icon::Clock, self.t("settings.clock_section"), 486);

        let manual_rect = Rect {
            x: MARGIN,
            y: 540,
            w: content_w,
            h: 100,
        };
        let manual_label = self.tf(
            "settings.clock_manual",
            &[enabled_label(
                self.settings.language,
                self.settings.clock_manual_enabled,
            )],
        );
        self.draw_icon_toggle_button(
            bmp,
            manual_rect,
            &manual_label,
            Icon::Clock,
            self.settings.clock_manual_enabled,
            Action::ToggleClockManual,
            targets,
        );

        let side = 140;
        let gap = 14;
        let rows = [
            (
                self.t("settings.clock_hour"),
                format!("{:02}", self.settings.clock_manual_hour),
                Action::ClockHourDown,
                Action::ClockHourUp,
                690,
                702,
            ),
            (
                self.t("settings.clock_minute"),
                format!("{:02}", self.settings.clock_manual_minute),
                Action::ClockMinuteDown,
                Action::ClockMinuteUp,
                802,
                814,
            ),
        ];
        for (label, value, down, up, label_y, y) in rows {
            self.draw_text(bmp, label, MARGIN, label_y, 24.0, true, 0);
            let h = 72;
            self.draw_icon_only_button(
                bmp,
                Rect {
                    x: MARGIN,
                    y,
                    w: side,
                    h,
                },
                Icon::Minus,
                down,
                targets,
            );
            let value_rect = Rect {
                x: MARGIN + side + gap,
                y,
                w: content_w - 2 * (side + gap),
                h,
            };
            self.draw_frame(bmp, value_rect, 2, 0);
            self.draw_text_centered(bmp, &value, value_rect, 34.0, true, 0);
            self.draw_icon_only_button(
                bmp,
                Rect {
                    x: PAGE_W - MARGIN - side,
                    y,
                    w: side,
                    h,
                },
                Icon::Plus,
                up,
                targets,
            );
        }

        let manual = if self.settings.clock_manual_enabled {
            Some((
                self.settings.clock_manual_hour,
                self.settings.clock_manual_minute,
                self.settings.clock_manual_epoch,
            ))
        } else {
            None
        };
        let now = crate::platform::clock::now_text(self.settings.clock_24h, manual)
            .unwrap_or_else(|| "—".to_string());
        self.draw_text(
            bmp,
            &self.tf("settings.clock_preview", &[&now]),
            MARGIN,
            960,
            28.0,
            true,
            0,
        );
        for (index, line) in self
            .wrap_text_lines(
                self.t("settings.clock_help"),
                content_w as f32,
                22.0,
                false,
                3,
            )
            .iter()
            .enumerate()
        {
            self.draw_text(bmp, line, MARGIN, 1030 + index as i32 * 32, 22.0, false, 0);
        }
    }
}
