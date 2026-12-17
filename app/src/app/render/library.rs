use crate::app::prelude::*;

impl App {
    pub(crate) fn render_library(&mut self, targets: &mut Vec<HitTarget>) -> Bitmap {
        let mut bmp = Bitmap::new(PAGE_W as u32, PAGE_H as u32, 255);
        let content_w = PAGE_W - 2 * MARGIN;
        self.draw_text(
            &mut bmp,
            self.t("library.title"),
            MARGIN,
            104,
            46.0,
            true,
            0,
        );
        let subtitle = self.tf(
            "library.subtitle",
            &[
                &self.entries.len().to_string(),
                &self.config.library_dir.display().to_string(),
            ],
        );
        let subtitle = self.truncate_text(&subtitle, (content_w - 280) as f32, 20.0, false);
        self.draw_text(&mut bmp, &subtitle, MARGIN, 146, 20.0, false, 0);
        let home_rect = Rect {
            x: PAGE_W - MARGIN - 220,
            y: 44,
            w: 220,
            h: 60,
        };
        self.draw_button(
            &mut bmp,
            home_rect,
            self.t("library.home"),
            Action::BackHome,
            targets,
        );
        bmp.fill_rect(MARGIN, 176, content_w as u32, 2, 0);
        self.draw_status_indicators(&mut bmp, PAGE_W - MARGIN - 240, 56);

        if self.entries.is_empty() {
            self.scroll_max = 0;
            self.scroll_y = 0;
            self.draw_text(
                &mut bmp,
                self.t("library.empty_title"),
                MARGIN,
                260,
                26.0,
                false,
                0,
            );
            self.draw_text(
                &mut bmp,
                self.t("library.empty_hint"),
                MARGIN,
                304,
                22.0,
                false,
                0,
            );
            return bmp;
        }

        let sort_label = self.tf(
            "library.sort_label",
            &[&library_sort_label(
                self.settings.language,
                self.settings.library_sort,
            )],
        );
        self.draw_button(
            &mut bmp,
            Rect {
                x: MARGIN,
                y: 194,
                w: 400,
                h: 74,
            },
            &sort_label,
            Action::CycleLibrarySort,
            targets,
        );
        let view_label = self.tf(
            "library.view_label",
            &[&library_view_label(
                self.settings.language,
                self.settings.library_view,
            )],
        );
        self.draw_button(
            &mut bmp,
            Rect {
                x: 482,
                y: 194,
                w: 300,
                h: 74,
            },
            &view_label,
            Action::ToggleLibraryView,
            targets,
        );
        let filter_label = if self.library_filter.trim().is_empty() {
            self.t("library.filter").to_string()
        } else {
            let query = self.truncate_text(&self.library_filter, 250.0, 24.0, true);
            self.tf("library.filter_active", &[&query])
        };
        self.draw_button(
            &mut bmp,
            Rect {
                x: 792,
                y: 194,
                w: 372,
                h: 74,
            },
            &filter_label,
            Action::OpenLibraryFilter,
            targets,
        );

        let visible = self.library_visible_indices();
        if visible.is_empty() {
            self.scroll_max = 0;
            self.scroll_y = 0;
            self.draw_text(
                &mut bmp,
                self.t("library.filter_empty"),
                MARGIN,
                340,
                26.0,
                false,
                0,
            );
            return bmp;
        }
        let view_top = 286;
        let view_bottom = PAGE_H - 64;
        let view_h = view_bottom - view_top;
        let row_h = match self.settings.library_view {
            LibraryView::List => 224,
            LibraryView::Grid => 352,
        };
        let rows = match self.settings.library_view {
            LibraryView::List => visible.len(),
            LibraryView::Grid => visible.len().div_ceil(3),
        };
        let total_h = rows as i32 * row_h;
        let scroll_max = (total_h - view_h).max(0);
        self.scroll_max = scroll_max;
        self.scroll_y = self.scroll_y.clamp(0, scroll_max);
        let scroll = self.scroll_y;
        let mut list_bmp = Bitmap::new(PAGE_W as u32, view_h as u32, 255);
        let first_row = (scroll / row_h).max(0) as usize;
        let last_row = ((((scroll + view_h - 1) / row_h).max(0) as usize) + 1).min(rows);
        let gap_x = 14;
        let card_w = (content_w - 2 * gap_x) / 3;
        let card_h = 340;

        for row_idx in first_row..last_row {
            let row_local_y = row_idx as i32 * row_h - scroll;
            match self.settings.library_view {
                LibraryView::List => {
                    let index = visible[row_idx];
                    let entry = self.entries[index].clone();
                    let cover = self.cover_for(&entry.path);
                    let rect = Rect {
                        x: MARGIN,
                        y: row_local_y,
                        w: content_w,
                        h: 208,
                    };
                    self.draw_frame(&mut list_bmp, rect, 2, 0);
                    let thumb = Rect {
                        x: rect.x + 18,
                        y: rect.y + 16,
                        w: 144,
                        h: 176,
                    };
                    self.draw_cover_art(
                        &mut list_bmp,
                        thumb,
                        &entry.title,
                        &entry.format,
                        cover.as_deref(),
                    );
                    let text_x = rect.x + 190;
                    let text_width = (content_w - 190 - 84) as f32;
                    let title = self.truncate_text(&entry.title, text_width, 34.0, true);
                    self.draw_text(&mut list_bmp, &title, text_x, rect.y + 66, 34.0, true, 0);
                    let author = entry
                        .author
                        .clone()
                        .unwrap_or_else(|| self.t("library.no_author").to_string());
                    let author = self.truncate_text(&author, text_width, 24.0, false);
                    self.draw_text(&mut list_bmp, &author, text_x, rect.y + 112, 24.0, false, 0);
                    let meta = match self.progress_for(&entry.path) {
                        Some(record) => self.tf(
                            "library.meta_opened",
                            &[
                                &entry.format,
                                &record.page.to_string(),
                                &record.total_pages.to_string(),
                                &percent(record.page, record.total_pages).to_string(),
                            ],
                        ),
                        None => self.tf("library.meta_unopened", &[&entry.format]),
                    };
                    let meta = self.truncate_text(&meta, text_width, 24.0, false);
                    self.draw_text(&mut list_bmp, &meta, text_x, rect.y + 158, 24.0, false, 0);
                    icons::draw(
                        &mut list_bmp,
                        Icon::ChevronRight,
                        rect.x + rect.w - 62,
                        rect.y + (rect.h - 36) / 2,
                        36,
                        0,
                    );
                    let top = rect.y.max(0);
                    let bottom = (rect.y + rect.h).min(view_h);
                    if bottom > top {
                        targets.push(HitTarget {
                            rect: Rect {
                                x: rect.x,
                                y: view_top + top,
                                w: rect.w,
                                h: bottom - top,
                            },
                            action: Action::OpenEntry(index),
                        });
                    }
                }
                LibraryView::Grid => {
                    for col in 0..3 {
                        let index = match visible.get(row_idx * 3 + col) {
                            Some(index) => *index,
                            None => break,
                        };
                        let entry = self.entries[index].clone();
                        let cover = self.cover_for(&entry.path);
                        let rect = Rect {
                            x: MARGIN + col as i32 * (card_w + gap_x),
                            y: row_local_y,
                            w: card_w,
                            h: card_h,
                        };
                        self.draw_frame(&mut list_bmp, rect, 2, 0);
                        let cover_rect = Rect {
                            x: rect.x + (card_w - 190) / 2,
                            y: rect.y + 14,
                            w: 190,
                            h: 230,
                        };
                        self.draw_cover_art(
                            &mut list_bmp,
                            cover_rect,
                            &entry.title,
                            &entry.format,
                            cover.as_deref(),
                        );
                        let text_w = (card_w - 28) as f32;
                        let title = self.truncate_text(&entry.title, text_w, 23.0, true);
                        self.draw_text(
                            &mut list_bmp,
                            &title,
                            rect.x + 14,
                            rect.y + 274,
                            23.0,
                            true,
                            0,
                        );
                        let author = entry
                            .author
                            .clone()
                            .unwrap_or_else(|| self.t("library.no_author").to_string());
                        let author = self.truncate_text(&author, text_w, 20.0, false);
                        self.draw_text(
                            &mut list_bmp,
                            &author,
                            rect.x + 14,
                            rect.y + 302,
                            20.0,
                            false,
                            0,
                        );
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
                        let meta = self.truncate_text(&meta, text_w, 18.0, false);
                        self.draw_text(
                            &mut list_bmp,
                            &meta,
                            rect.x + 14,
                            rect.y + 328,
                            18.0,
                            false,
                            0,
                        );
                        let top = rect.y.max(0);
                        let bottom = (rect.y + rect.h).min(view_h);
                        if bottom > top {
                            targets.push(HitTarget {
                                rect: Rect {
                                    x: rect.x,
                                    y: view_top + top,
                                    w: rect.w,
                                    h: bottom - top,
                                },
                                action: Action::OpenEntry(index),
                            });
                        }
                    }
                }
            }
        }
        let row_bytes = PAGE_W as usize;
        for y in 0..view_h as usize {
            let src = y * row_bytes;
            let dst = (view_top as usize + y) * row_bytes;
            bmp.pixels[dst..dst + row_bytes]
                .copy_from_slice(&list_bmp.pixels[src..src + row_bytes]);
        }
        if scroll_max > 0 {
            let track_x = PAGE_W - 34;
            let track_w = 8;
            bmp.fill_rect(track_x, view_top, track_w as u32, view_h as u32, 220);
            let thumb_h = ((view_h as i64 * view_h as i64) / total_h.max(1) as i64).max(36) as i32;
            let thumb_y = view_top
                + ((scroll as i64 * (view_h - thumb_h).max(1) as i64) / scroll_max.max(1) as i64)
                    as i32;
            bmp.fill_rect(track_x, thumb_y, track_w as u32, thumb_h as u32, 0);
        }
        bmp
    }

    pub(crate) fn render_library_filter(&mut self, targets: &mut Vec<HitTarget>) -> Bitmap {
        let mut bmp = Bitmap::new(PAGE_W as u32, PAGE_H as u32, 255);
        let content_w = PAGE_W - 2 * MARGIN;
        let back_rect = Rect {
            x: MARGIN,
            y: 18,
            w: 260,
            h: 52,
        };
        self.draw_icon_button(
            &mut bmp,
            back_rect,
            self.t("common.back"),
            Icon::ChevronLeft,
            Action::CloseLibraryFilter,
            targets,
        );
        self.draw_status_indicators(&mut bmp, PAGE_W - MARGIN, 22);
        self.draw_text(
            &mut bmp,
            self.t("library.filter_title"),
            MARGIN,
            122,
            40.0,
            true,
            0,
        );
        let visible = self.library_visible_indices();
        let status = self.tf("library.filter_results", &[&visible.len().to_string()]);
        self.draw_text(&mut bmp, &status, MARGIN, 160, 22.0, false, 0);

        let input_rect = Rect {
            x: MARGIN,
            y: 176,
            w: content_w,
            h: 84,
        };
        self.draw_frame(&mut bmp, input_rect, 2, 0);
        let clear_rect = Rect {
            x: input_rect.x + input_rect.w - 156,
            y: input_rect.y + 14,
            w: 140,
            h: 56,
        };
        self.draw_key(
            &mut bmp,
            clear_rect,
            self.t("search.clear"),
            Action::SearchClear,
            targets,
        );
        let input_max = (clear_rect.x - 16 - (input_rect.x + 26)) as f32;
        if self.library_filter.is_empty() {
            let placeholder =
                self.truncate_text(self.t("library.filter_placeholder"), input_max, 28.0, false);
            self.draw_text(
                &mut bmp,
                &placeholder,
                input_rect.x + 26,
                input_rect.y + 54,
                28.0,
                false,
                0,
            );
        } else {
            let query = self.truncate_text(&self.library_filter, input_max, 32.0, true);
            self.draw_text(
                &mut bmp,
                &query,
                input_rect.x + 26,
                input_rect.y + 56,
                32.0,
                true,
                0,
            );
        }

        if visible.is_empty() {
            self.draw_text(
                &mut bmp,
                self.t("library.filter_empty"),
                MARGIN,
                330,
                26.0,
                false,
                0,
            );
        } else {
            let row_h = 144;
            for (row, index) in visible.iter().take(3).copied().enumerate() {
                let entry = self.entries[index].clone();
                let rect = Rect {
                    x: MARGIN,
                    y: 280 + row as i32 * row_h,
                    w: content_w,
                    h: 130,
                };
                self.draw_frame(&mut bmp, rect, 2, 0);
                let title = self.truncate_text(&entry.title, (content_w - 100) as f32, 28.0, true);
                self.draw_text(&mut bmp, &title, rect.x + 28, rect.y + 46, 28.0, true, 0);
                let author = entry
                    .author
                    .clone()
                    .unwrap_or_else(|| self.t("library.no_author").to_string());
                let author = self.truncate_text(&author, (content_w - 100) as f32, 22.0, false);
                self.draw_text(&mut bmp, &author, rect.x + 28, rect.y + 82, 22.0, false, 0);
                let meta = match self.progress_for(&entry.path) {
                    Some(record) => self.tf(
                        "library.meta_opened",
                        &[
                            &entry.format,
                            &record.page.to_string(),
                            &record.total_pages.to_string(),
                            &percent(record.page, record.total_pages).to_string(),
                        ],
                    ),
                    None => self.tf("library.meta_unopened", &[&entry.format]),
                };
                let meta = self.truncate_text(&meta, (content_w - 100) as f32, 20.0, false);
                self.draw_text(&mut bmp, &meta, rect.x + 28, rect.y + 112, 20.0, false, 0);
                icons::draw(
                    &mut bmp,
                    Icon::ChevronRight,
                    rect.x + rect.w - 58,
                    rect.y + (rect.h - 34) / 2,
                    34,
                    0,
                );
                targets.push(HitTarget {
                    rect,
                    action: Action::OpenEntry(index),
                });
            }
        }
        let done_label = self.t("library.done");
        self.draw_keyboard(&mut bmp, targets, done_label);
        bmp
    }
}
