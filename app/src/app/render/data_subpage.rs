use crate::app::prelude::*;

impl App {
    pub(crate) fn render_data_subpage(&self, bmp: &mut Bitmap, targets: &mut Vec<HitTarget>) {
        let content_w = PAGE_W - 2 * MARGIN;
        self.draw_subpage_back(bmp, targets);
        self.draw_section_title(bmp, Icon::Sliders, self.t("settings.data_section"), 486);

        let actions = [
            (
                self.t("settings.reset_settings"),
                Icon::Sliders,
                Action::ResetSettings,
                540,
            ),
            (
                self.t("settings.clear_reading"),
                Icon::File,
                Action::ClearReadingData,
                656,
            ),
            (
                self.t("settings.clear_covers"),
                Icon::Grid,
                Action::ClearCoverCache,
                772,
            ),
        ];
        for (label, icon, action, y) in actions {
            let rect = Rect {
                x: MARGIN,
                y,
                w: content_w,
                h: 100,
            };
            self.draw_icon_button(bmp, rect, label, icon, action, targets);
        }

        if let Some(confirm) = self.settings_confirm {
            let card = Rect {
                x: MARGIN,
                y: 900,
                w: content_w,
                h: 300,
            };
            self.draw_frame(bmp, card, 2, 0);
            self.draw_text(
                bmp,
                self.t("settings.confirm_title"),
                card.x + 28,
                card.y + 54,
                28.0,
                true,
                0,
            );
            let detail = match confirm {
                SettingsConfirm::ResetSettings => self.t("settings.confirm_reset"),
                SettingsConfirm::ClearReadingData => self.t("settings.confirm_clear"),
            };
            for (index, line) in self
                .wrap_text_lines(detail, (card.w - 56) as f32, 22.0, false, 3)
                .iter()
                .enumerate()
            {
                self.draw_text(
                    bmp,
                    line,
                    card.x + 28,
                    card.y + 100 + index as i32 * 30,
                    22.0,
                    false,
                    0,
                );
            }
            let gap = 16;
            let half = (content_w - 2 * 28 - gap) / 2;
            let confirm_rect = Rect {
                x: card.x + 28,
                y: card.y + 202,
                w: half,
                h: 76,
            };
            self.draw_icon_button(
                bmp,
                confirm_rect,
                self.t("settings.confirm"),
                Icon::ChevronRight,
                Action::ConfirmPending,
                targets,
            );
            let cancel_rect = Rect {
                x: confirm_rect.x + half + gap,
                y: confirm_rect.y,
                w: half,
                h: 76,
            };
            self.draw_icon_button(
                bmp,
                cancel_rect,
                self.t("settings.cancel"),
                Icon::ChevronLeft,
                Action::CancelPending,
                targets,
            );
        } else {
            for (index, line) in self
                .wrap_text_lines(
                    self.t("settings.data_help"),
                    content_w as f32,
                    22.0,
                    false,
                    3,
                )
                .iter()
                .enumerate()
            {
                self.draw_text(bmp, line, MARGIN, 930 + index as i32 * 32, 22.0, false, 0);
            }
        }

        if let Some(message) = &self.settings_message {
            let text = self.truncate_text(message, content_w as f32, 24.0, true);
            self.draw_text(bmp, &text, MARGIN, 1280, 24.0, true, 0);
        }
    }
}
