use crate::app::prelude::*;

impl App {
    pub(crate) fn draw_subpage_back(&self, bmp: &mut Bitmap, targets: &mut Vec<HitTarget>) {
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
            Action::BackToRoot,
            targets,
        );
    }

    pub(crate) fn render_library_subpage(&self, bmp: &mut Bitmap, targets: &mut Vec<HitTarget>) {
        let content_w = PAGE_W - 2 * MARGIN;
        self.draw_subpage_back(bmp, targets);
        self.draw_section_title(bmp, Icon::Folder, self.t("settings.library_section"), 516);
        let card = Rect {
            x: MARGIN,
            y: 540,
            w: content_w,
            h: 236,
        };
        self.draw_frame(bmp, card, 2, 0);
        let rows = [
            (
                Icon::Folder,
                self.t("settings.folder"),
                self.config.library_dir.display().to_string(),
            ),
            (
                Icon::Grid,
                self.t("settings.books"),
                self.tf("settings.books_found", &[&self.entries.len().to_string()]),
            ),
        ];
        for (index, (icon, label, value)) in rows.iter().enumerate() {
            let row_y = card.y + 20 + index as i32 * 104;
            icons::draw(bmp, *icon, card.x + 36, row_y + 18, 50, 0);
            self.draw_text(bmp, label, card.x + 114, row_y + 38, 24.0, true, 0);
            let value = self.truncate_text(value, (content_w - 160) as f32, 32.0, false);
            self.draw_text(bmp, &value, card.x + 114, row_y + 82, 32.0, false, 0);
        }
        let open_rect = Rect {
            x: MARGIN,
            y: 804,
            w: content_w,
            h: 112,
        };
        self.draw_icon_button(
            bmp,
            open_rect,
            self.t("settings.open_library"),
            Icon::Folder,
            Action::OpenLibrary,
            targets,
        );
        let rescan_rect = Rect {
            x: MARGIN,
            y: 932,
            w: content_w,
            h: 112,
        };
        self.draw_icon_button(
            bmp,
            rescan_rect,
            self.t("settings.rescan_library"),
            Icon::Refresh,
            Action::RescanLibrary,
            targets,
        );
        self.draw_text(
            bmp,
            self.t("settings.library_help"),
            MARGIN,
            1098,
            24.0,
            false,
            0,
        );
    }

    pub(crate) fn render_info_subpage(&self, bmp: &mut Bitmap, targets: &mut Vec<HitTarget>) {
        let content_w = PAGE_W - 2 * MARGIN;
        self.draw_subpage_back(bmp, targets);
        self.draw_section_title(bmp, Icon::Info, self.t("settings.info"), 516);
        let card = Rect {
            x: MARGIN,
            y: 540,
            w: content_w,
            h: 452,
        };
        self.draw_frame(bmp, card, 2, 0);
        let rows = [
            (
                Icon::Info,
                self.t("settings.device"),
                "KindlePaperWhite5".to_string(),
            ),
            (
                Icon::Grid,
                self.t("settings.screen"),
                format!(
                    "{} × {}",
                    self.config.layout.page_width, self.config.layout.page_height
                ),
            ),
            (
                Icon::Sliders,
                self.t("settings.engine"),
                format!("neoreader-engine {ENGINE_VERSION}"),
            ),
            (
                Icon::Eye,
                self.t("settings.theme"),
                self.t("settings.theme_value").to_string(),
            ),
        ];
        for (index, (icon, label, value)) in rows.iter().enumerate() {
            let row_y = card.y + 20 + index as i32 * 104;
            icons::draw(bmp, *icon, card.x + 36, row_y + 18, 50, 0);
            self.draw_text(bmp, label, card.x + 114, row_y + 38, 24.0, true, 0);
            self.draw_text(bmp, value, card.x + 114, row_y + 82, 34.0, false, 0);
        }
        self.draw_text(
            bmp,
            &format!(
                "{}: {}",
                self.t("settings.credits"),
                self.t("settings.credits_value")
            ),
            MARGIN,
            1056,
            24.0,
            false,
            0,
        );
    }
}
