use crate::app::prelude::*;

impl App {
    pub(crate) fn render_text_subpage(&self, bmp: &mut Bitmap, targets: &mut Vec<HitTarget>) {
        let content_w = PAGE_W - 2 * MARGIN;
        self.draw_subpage_back(bmp, targets);
        self.draw_section_title(bmp, Icon::Sliders, self.t("settings.text_section"), 486);

        self.draw_text(bmp, self.t("settings.profile"), MARGIN, 516, 20.0, true, 0);
        let choice_gap = 12;
        let choice_w = (content_w - 2 * choice_gap) / 3;
        let profiles = [
            (ReadingProfile::Compact, "settings.profile_compact"),
            (ReadingProfile::Normal, "settings.profile_normal"),
            (ReadingProfile::Large, "settings.profile_large"),
        ];
        for (index, (profile, key)) in profiles.iter().enumerate() {
            let rect = Rect {
                x: MARGIN + index as i32 * (choice_w + choice_gap),
                y: 526,
                w: choice_w,
                h: 60,
            };
            self.draw_choice_button(
                bmp,
                rect,
                self.t(key),
                self.settings.reading_profile == *profile,
                Action::SelectReadingProfile(*profile),
                targets,
            );
        }
        self.draw_text(
            bmp,
            self.t("settings.font_family"),
            MARGIN,
            616,
            20.0,
            true,
            0,
        );
        let families = [FontFamily::Sans, FontFamily::Serif, FontFamily::Mono];
        for (index, family) in families.iter().enumerate() {
            let rect = Rect {
                x: MARGIN + index as i32 * (choice_w + choice_gap),
                y: 626,
                w: choice_w,
                h: 60,
            };
            let label = font_family_label(self.settings.language, *family);
            self.draw_choice_button(
                bmp,
                rect,
                &label,
                self.settings.font_family == *family,
                Action::SelectFontFamily(*family),
                targets,
            );
        }

        let groups = [
            (
                self.t("settings.font_size"),
                format!("{:.0} pt", self.settings.font_size),
                Action::FontDown,
                Action::FontUp,
                724,
            ),
            (
                self.t("settings.margins"),
                format!("{:.0} px", self.settings.margin),
                Action::MarginDown,
                Action::MarginUp,
                860,
            ),
            (
                self.t("settings.margin_top"),
                format!("{:.0} px", self.settings.margin_top),
                Action::MarginTopDown,
                Action::MarginTopUp,
                996,
            ),
            (
                self.t("settings.margin_bottom"),
                format!("{:.0} px", self.settings.margin_bottom),
                Action::MarginBottomDown,
                Action::MarginBottomUp,
                1132,
            ),
            (
                self.t("settings.line_height"),
                format!("{:.2}", self.settings.line_height),
                Action::LineHeightDown,
                Action::LineHeightUp,
                1268,
            ),
        ];
        for (label, value, down, up, y) in groups {
            self.draw_text(bmp, label, MARGIN, y - 12, 22.0, true, 0);
            let side = 140;
            let gap = 14;
            let h = 72;
            let down_rect = Rect {
                x: MARGIN,
                y,
                w: side,
                h,
            };
            self.draw_icon_only_button(bmp, down_rect, Icon::Minus, down, targets);
            let value_rect = Rect {
                x: MARGIN + side + gap,
                y,
                w: content_w - 2 * (side + gap),
                h,
            };
            self.draw_frame(bmp, value_rect, 2, 0);
            self.draw_text_centered(bmp, &value, value_rect, 30.0, true, 0);
            let up_rect = Rect {
                x: PAGE_W - MARGIN - side,
                y,
                w: side,
                h,
            };
            self.draw_icon_only_button(bmp, up_rect, Icon::Plus, up, targets);
        }

        let half_gap = 16;
        let half_w = (content_w - half_gap) / 2;
        let justify_rect = Rect {
            x: MARGIN,
            y: 1404,
            w: half_w,
            h: 56,
        };
        let justify_label = self.tf(
            "settings.justify",
            &[enabled_label(
                self.settings.language,
                self.settings.justify_text,
            )],
        );
        self.draw_choice_button(
            bmp,
            justify_rect,
            &justify_label,
            self.settings.justify_text,
            Action::ToggleJustifyText,
            targets,
        );
        let indent_rect = Rect {
            x: MARGIN + half_w + half_gap,
            y: 1404,
            w: content_w - half_w - half_gap,
            h: 56,
        };
        let indent_value = self.tf(
            "settings.em_value",
            &[&format!("{:.0}", self.settings.paragraph_indent)],
        );
        let indent_label = self.tf("settings.paragraph_indent", &[&indent_value]);
        self.draw_button(
            bmp,
            indent_rect,
            &indent_label,
            Action::CycleParagraphIndent,
            targets,
        );
        let gap_rect = Rect {
            x: MARGIN,
            y: 1496,
            w: content_w,
            h: 72,
        };
        let gap_value = self.tf(
            "settings.em_value",
            &[&format!("{:.1}", self.settings.paragraph_gap)],
        );
        let gap_label = self.tf("settings.paragraph_gap", &[&gap_value]);
        self.draw_button(
            bmp,
            gap_rect,
            &gap_label,
            Action::CycleParagraphGap,
            targets,
        );
        self.draw_text(
            bmp,
            self.t("settings.text_help"),
            MARGIN,
            1600,
            22.0,
            false,
            0,
        );
    }
}
