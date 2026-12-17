use crate::app::prelude::*;

impl App {
    pub(crate) fn render_reader(&mut self, targets: &mut Vec<HitTarget>) -> Bitmap {
        let Some(reader) = self.reader.as_ref() else {
            return self.render_home(targets);
        };
        let key = reader.path.to_string_lossy().to_string();
        let page_number = reader.page;
        let search_highlight = self.selection_preview.or_else(|| {
            self.search_highlight.map(|highlight| HighlightRange {
                block_index: highlight.block_index,
                char_start: highlight.char_start,
                char_end: highlight.char_end,
            })
        });
        let book_highlights: Vec<HighlightRange> = self
            .highlights
            .get(&key)
            .map(|items| {
                items
                    .iter()
                    .map(|highlight| HighlightRange {
                        block_index: highlight.block_index,
                        char_start: highlight.char_start,
                        char_end: highlight.char_end,
                    })
                    .collect()
            })
            .unwrap_or_default();
        let mut bmp = if let Some(cached) = self.page_cache.get(&page_number) {
            self.page_cache_hits += 1;
            self.page_cache_order.retain(|page| *page != page_number);
            self.page_cache_order.push(page_number);
            cached.clone()
        } else {
            self.page_cache_misses += 1;
            let base = match self.engine.render_page(&reader.document, page_number) {
                Ok(bitmap) => bitmap,
                Err(_) => Bitmap::new(PAGE_W as u32, PAGE_H as u32, 255),
            };
            if self.page_cache.len() >= PAGE_CACHE_CAPACITY {
                if let Some(oldest) = self.page_cache_order.first().copied() {
                    self.page_cache_order.remove(0);
                    self.page_cache.remove(&oldest);
                }
            }
            self.page_cache.insert(page_number, base.clone());
            self.page_cache_order.push(page_number);
            base
        };
        if search_highlight.is_some() || !book_highlights.is_empty() {
            let _ = self.engine.apply_page_marks(
                &mut bmp,
                &reader.document,
                page_number,
                search_highlight.as_ref(),
                &book_highlights,
            );
        }

        if self.settings.show_reader_header {
            let top_buttons = [
                (
                    Rect {
                        x: MARGIN,
                        y: 18,
                        w: 210,
                        h: 52,
                    },
                    self.t("reader.library"),
                    Icon::ChevronLeft,
                    Action::BackLibrary,
                ),
                (
                    Rect {
                        x: 296,
                        y: 18,
                        w: 210,
                        h: 52,
                    },
                    self.t("reader.toc"),
                    Icon::List,
                    Action::OpenToc,
                ),
                (
                    Rect {
                        x: 520,
                        y: 18,
                        w: 230,
                        h: 52,
                    },
                    self.t("reader.search"),
                    Icon::Search,
                    Action::OpenSearch,
                ),
            ];
            for (rect, label, icon, action) in top_buttons {
                self.draw_icon_button(&mut bmp, rect, label, icon, action, targets);
            }
            let bookmark_rect = Rect {
                x: 764,
                y: 18,
                w: 210,
                h: 52,
            };
            let bookmarked = self.current_page_is_bookmarked();
            let bookmark_label = if bookmarked {
                self.t("reader.bookmark_on")
            } else {
                self.t("reader.bookmark_add")
            };
            self.draw_icon_toggle_button(
                &mut bmp,
                bookmark_rect,
                bookmark_label,
                Icon::Bookmark,
                bookmarked,
                Action::ToggleBookmark,
                targets,
            );
            let quick_rect = Rect {
                x: 978,
                y: 18,
                w: 44,
                h: 52,
            };
            self.draw_icon_only_button(
                &mut bmp,
                quick_rect,
                Icon::Settings,
                Action::OpenQuickSettings,
                targets,
            );
            self.draw_status_indicators_no_clock(&mut bmp, PAGE_W - MARGIN, 22);
        }

        let top_bar_h = if self.settings.show_reader_header {
            88
        } else {
            0
        };
        let (left_action, right_action) = if self.settings.invert_touch_zones {
            (Action::NextPage, Action::PrevPage)
        } else {
            (Action::PrevPage, Action::NextPage)
        };
        targets.push(HitTarget {
            rect: Rect {
                x: 0,
                y: top_bar_h,
                w: PAGE_W / 3,
                h: PAGE_H - top_bar_h,
            },
            action: left_action,
        });
        targets.push(HitTarget {
            rect: Rect {
                x: PAGE_W * 2 / 3,
                y: top_bar_h,
                w: PAGE_W - PAGE_W * 2 / 3,
                h: PAGE_H - top_bar_h,
            },
            action: right_action,
        });
        if !self.settings.show_reader_header {
            targets.push(HitTarget {
                rect: Rect {
                    x: PAGE_W / 3,
                    y: 0,
                    w: PAGE_W - 2 * (PAGE_W / 3),
                    h: PAGE_H,
                },
                action: Action::OpenQuickSettings,
            });
        }

        let total = reader.document.page_count();
        let percent = percent(reader.page, total);
        if self.settings.show_reader_footer {
            let bar_top = 1554;
            bmp.fill_rect(MARGIN, bar_top, (PAGE_W - 2 * MARGIN) as u32, 2, 0);
            let bookmarks_count = self.bookmarks.get(&key).map(Vec::len).unwrap_or(0);
            let notes_count = self.highlights.get(&key).map(Vec::len).unwrap_or(0);
            let bookmarks_rect = Rect {
                x: 488,
                y: 1564,
                w: 220,
                h: 66,
            };
            let bookmarks_label =
                self.tf("reader.bookmarks_count", &[&bookmarks_count.to_string()]);
            self.draw_button(
                &mut bmp,
                bookmarks_rect,
                &bookmarks_label,
                Action::OpenBookmarks,
                targets,
            );
            let highlight_rect = Rect {
                x: 722,
                y: 1564,
                w: 190,
                h: 66,
            };
            self.draw_choice_button(
                &mut bmp,
                highlight_rect,
                self.t("reader.highlight"),
                self.highlight_mode,
                Action::ToggleHighlightMode,
                targets,
            );
            let notes_rect = Rect {
                x: 926,
                y: 1564,
                w: 238,
                h: 66,
            };
            let notes_label = self.tf("reader.notes_count", &[&notes_count.to_string()]);
            self.draw_button(
                &mut bmp,
                notes_rect,
                &notes_label,
                Action::OpenNotes,
                targets,
            );
            if self.highlight_mode {
                let hint = self.truncate_text(self.t("reader.highlight_hint"), 400.0, 20.0, false);
                self.draw_text(&mut bmp, &hint, MARGIN, 1608, 20.0, false, 0);
            } else if self.settings.show_reader_progress {
                let label = self.tf(
                    "reader.progress",
                    &[
                        &reader.page.to_string(),
                        &total.to_string(),
                        &percent.to_string(),
                    ],
                );
                self.draw_text(&mut bmp, &label, MARGIN, 1584, 22.0, true, 0);
                let track_x = MARGIN;
                let track_y = 1596;
                let track_w = 400;
                let track_h = 24;
                self.draw_frame(
                    &mut bmp,
                    Rect {
                        x: track_x,
                        y: track_y,
                        w: track_w,
                        h: track_h,
                    },
                    2,
                    0,
                );
                let fill_w = (((track_w - 4) as f32) * (reader.page as f32 / total.max(1) as f32))
                    .round() as i32;
                if fill_w > 0 {
                    bmp.fill_rect(
                        track_x + 2,
                        track_y + 2,
                        fill_w as u32,
                        (track_h - 4) as u32,
                        0,
                    );
                }
                let segments = 20;
                let segment_w = track_w / segments;
                for index in 0..segments {
                    let percent = ((index + 1) * 5) as u32;
                    targets.push(HitTarget {
                        rect: Rect {
                            x: track_x + index * segment_w,
                            y: track_y - 6,
                            w: if index + 1 == segments {
                                track_w - index * segment_w
                            } else {
                                segment_w
                            },
                            h: track_h + 12,
                        },
                        action: Action::JumpPercent(percent),
                    });
                }
            }
        }
        bmp
    }
}
