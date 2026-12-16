use crate::app::prelude::*;

impl App {
    pub(crate) fn render_home(&mut self, targets: &mut Vec<HitTarget>) -> Bitmap {
        let mut bmp = Bitmap::new(PAGE_W as u32, PAGE_H as u32, 255);
        let content_w = PAGE_W - 2 * MARGIN;
        self.draw_text(&mut bmp, "NeoReader", MARGIN, 112, 52.0, true, 0);
        self.draw_text(
            &mut bmp,
            &format!(
                "{} {APP_VERSION} · {}",
                self.t("home.engine"),
                self.t("home.no_koreader")
            ),
            MARGIN,
            158,
            24.0,
            false,
            0,
        );
        bmp.fill_rect(MARGIN, 186, content_w as u32, 2, 0);

        if let Some(last_path) = &self.last_read {
            if last_path.is_file() {
                let total = self
                    .progress_for(last_path)
                    .map(|record| record.total_pages)
                    .unwrap_or(1);
                let page = self
                    .progress_for(last_path)
                    .map(|record| record.page)
                    .unwrap_or(1)
                    .min(total.max(1));
                let percent = percent(page, total);
                self.draw_text(
                    &mut bmp,
                    self.t("home.continue"),
                    MARGIN,
                    244,
                    20.0,
                    true,
                    0,
                );
                let card = Rect {
                    x: MARGIN,
                    y: 270,
                    w: content_w,
                    h: 300,
                };
                self.draw_frame(&mut bmp, card, 2, 0);
                let title = file_title(last_path);
                let title = self.truncate_text(&title, (content_w - 70) as f32, 32.0, true);
                self.draw_text(&mut bmp, &title, card.x + 32, card.y + 78, 32.0, true, 0);
                self.draw_text(
                    &mut bmp,
                    &self.tf(
                        "home.page_of",
                        &[&page.to_string(), &total.to_string(), &percent.to_string()],
                    ),
                    card.x + 32,
                    card.y + 126,
                    22.0,
                    false,
                    0,
                );
                let open_rect = Rect {
                    x: card.x + 40,
                    y: card.y + 188,
                    w: card.w - 80,
                    h: 76,
                };
                self.draw_button(
                    &mut bmp,
                    open_rect,
                    self.t("home.open"),
                    Action::OpenPath(last_path.clone()),
                    targets,
                );
            }
        }
        if self
            .last_read
            .as_ref()
            .map(|p| !p.is_file())
            .unwrap_or(true)
        {
            self.draw_text(
                &mut bmp,
                self.t("home.no_recent"),
                MARGIN,
                280,
                26.0,
                false,
                0,
            );
        }

        if let Some(message) = &self.message {
            let text = self.truncate_text(message, content_w as f32, 20.0, false);
            self.draw_text(&mut bmp, &text, MARGIN, 620, 20.0, false, 0);
        }

        self.draw_text(&mut bmp, self.t("home.library"), MARGIN, 720, 20.0, true, 0);
        let library_rect = Rect {
            x: MARGIN,
            y: 750,
            w: content_w,
            h: 104,
        };
        self.draw_icon_button(
            &mut bmp,
            library_rect,
            &self.tf("home.library_button", &[&self.entries.len().to_string()]),
            Icon::Folder,
            Action::OpenLibrary,
            targets,
        );
        let settings_rect = Rect {
            x: MARGIN,
            y: 878,
            w: content_w,
            h: 104,
        };
        self.draw_icon_button(
            &mut bmp,
            settings_rect,
            self.t("home.settings_button"),
            Icon::Settings,
            Action::OpenSettings,
            targets,
        );

        let total_carousel_pages = self.entries.len().div_ceil(HOME_CAROUSEL_PER_PAGE).max(1);
        let carousel_page = self
            .home_carousel_page
            .min(total_carousel_pages.saturating_sub(1));
        self.draw_text(
            &mut bmp,
            self.t("home.carousel"),
            MARGIN,
            1044,
            20.0,
            true,
            0,
        );
        if !self.entries.is_empty() {
            let pager = format!("{} / {}", carousel_page + 1, total_carousel_pages);
            let pager_w = self.engine.measure_text(&pager, 20.0, true);
            self.draw_text(
                &mut bmp,
                &pager,
                PAGE_W - MARGIN - pager_w as i32,
                1044,
                20.0,
                true,
                0,
            );
        }
        let card_y = 1066;
        let card_w = 302;
        let card_h = 386;
        let card_gap = 16;
        let cards_left = 148;
        let cards_area_w = 938;
        if self.entries.is_empty() {
            self.draw_text(
                &mut bmp,
                self.t("home.carousel_empty"),
                MARGIN,
                card_y + 96,
                24.0,
                false,
                0,
            );
        } else {
            let start = carousel_page * HOME_CAROUSEL_PER_PAGE;
            let end = (start + HOME_CAROUSEL_PER_PAGE).min(self.entries.len());
            let visible = end - start;
            let row_w = visible as i32 * card_w + visible.saturating_sub(1) as i32 * card_gap;
            let row_x = cards_left + (cards_area_w - row_w) / 2;
            for (offset, index) in (start..end).enumerate() {
                let entry = self.entries[index].clone();
                let card = Rect {
                    x: row_x + offset as i32 * (card_w + card_gap),
                    y: card_y,
                    w: card_w,
                    h: card_h,
                };
                self.draw_frame(&mut bmp, card, 2, 0);
                let cover = Rect {
                    x: card.x + (card_w - 200) / 2,
                    y: card.y + 16,
                    w: 200,
                    h: 242,
                };
                let real_cover = self.cover_for(&entry.path);
                self.draw_cover_art(
                    &mut bmp,
                    cover,
                    &entry.title,
                    &entry.format,
                    real_cover.as_deref(),
                );

                let text_w = (card_w - 32) as f32;
                let title = self.truncate_text(&entry.title, text_w, 25.0, true);
                self.draw_text(&mut bmp, &title, card.x + 16, card.y + 292, 25.0, true, 0);
                let author = entry
                    .author
                    .clone()
                    .unwrap_or_else(|| self.t("library.no_author").to_string());
                let author = self.truncate_text(&author, text_w, 21.0, false);
                self.draw_text(&mut bmp, &author, card.x + 16, card.y + 326, 21.0, false, 0);
                let meta = match self.progress_for(&entry.path) {
                    Some(record) => self.tf(
                        "home.carousel_meta_progress",
                        &[
                            &entry.format,
                            &percent(record.page, record.total_pages).to_string(),
                        ],
                    ),
                    None => self.tf("library.meta_unopened", &[&entry.format]),
                };
                let meta = self.truncate_text(&meta, text_w, 19.0, false);
                self.draw_text(&mut bmp, &meta, card.x + 16, card.y + 356, 19.0, false, 0);
                targets.push(HitTarget {
                    rect: card,
                    action: Action::OpenEntry(index),
                });
            }
            let arrow_y = card_y + (card_h - 68) / 2;
            if carousel_page > 0 {
                self.draw_icon_only_button(
                    &mut bmp,
                    Rect {
                        x: MARGIN,
                        y: arrow_y,
                        w: 64,
                        h: 68,
                    },
                    Icon::ChevronLeft,
                    Action::HomeCarouselPrev,
                    targets,
                );
            }
            if carousel_page + 1 < total_carousel_pages {
                self.draw_icon_only_button(
                    &mut bmp,
                    Rect {
                        x: PAGE_W - MARGIN - 64,
                        y: arrow_y,
                        w: 64,
                        h: 68,
                    },
                    Icon::ChevronRight,
                    Action::HomeCarouselNext,
                    targets,
                );
            }
        }

        let footer = self.tf(
            "home.footer",
            &[APP_VERSION, &PAGE_W.to_string(), &PAGE_H.to_string()],
        );
        self.draw_text(&mut bmp, &footer, MARGIN, PAGE_H - 56, 18.0, false, 0);
        let battery_left = self.draw_battery_indicator(&mut bmp, PAGE_W - MARGIN, 56);
        self.draw_wifi_indicator(&mut bmp, battery_left - 28, 56);
        bmp
    }
}
