use crate::app::prelude::*;

impl App {
    pub(crate) fn render_search(&self, targets: &mut Vec<HitTarget>) -> Bitmap {
        let mut bmp = Bitmap::new(PAGE_W as u32, PAGE_H as u32, 255);
        let content_w = PAGE_W - 2 * MARGIN;
        let Some(reader) = self.reader.as_ref() else {
            return bmp;
        };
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
            Action::CloseSearch,
            targets,
        );
        self.draw_status_indicators(&mut bmp, PAGE_W - MARGIN, 22, false);

        let input_rect = Rect {
            x: MARGIN,
            y: 92,
            w: content_w,
            h: 92,
        };
        self.draw_frame(&mut bmp, input_rect, 2, 0);
        let clear_rect = Rect {
            x: input_rect.x + input_rect.w - 156,
            y: input_rect.y + 16,
            w: 140,
            h: 60,
        };
        let input_max = (clear_rect.x - 16 - (input_rect.x + 28)) as f32;
        if self.search_query.is_empty() {
            let placeholder =
                self.truncate_text(self.t("search.placeholder"), input_max, 32.0, false);
            self.draw_text(
                &mut bmp,
                &placeholder,
                input_rect.x + 28,
                input_rect.y + 58,
                32.0,
                false,
                0,
            );
        } else {
            let query = self.truncate_text(&self.search_query, input_max, 34.0, true);
            self.draw_text(
                &mut bmp,
                &query,
                input_rect.x + 28,
                input_rect.y + 60,
                34.0,
                true,
                0,
            );
        }
        self.draw_key(
            &mut bmp,
            clear_rect,
            self.t("search.clear"),
            Action::SearchClear,
            targets,
        );

        let hits = if self.search_query.is_empty() {
            Vec::new()
        } else {
            reader.book.search(&self.search_query)
        };
        if !self.search_query.is_empty() {
            let status = if hits.is_empty() {
                self.t("search.no_results").to_string()
            } else if hits.len() == 1 {
                self.t("search.result_one").to_string()
            } else {
                self.tf("search.results", &[&hits.len().to_string()])
            };
            self.draw_text(&mut bmp, &status, MARGIN, 232, 24.0, true, 0);
        }
        let row_h = 132;
        let row_start_y = 252;
        for (row, hit) in hits.iter().take(4).enumerate() {
            let rect = Rect {
                x: MARGIN,
                y: row_start_y + row as i32 * row_h,
                w: content_w,
                h: 120,
            };
            self.draw_frame(&mut bmp, rect, 2, 0);
            let preview = self.truncate_text(&hit.preview, (content_w - 64) as f32, 26.0, false);
            self.draw_text(&mut bmp, &preview, rect.x + 32, rect.y + 50, 26.0, false, 0);
            let page = reader.document.page_for_block(hit.block_index);
            let page_label = self.tf("reader.toc_page_label", &[&page.to_string()]);
            self.draw_text(
                &mut bmp,
                &page_label,
                rect.x + 32,
                rect.y + 88,
                22.0,
                false,
                0,
            );
            icons::draw(
                &mut bmp,
                Icon::ChevronRight,
                rect.x + rect.w - 60,
                rect.y + (rect.h - 34) / 2,
                34,
                0,
            );
            targets.push(HitTarget {
                rect,
                action: Action::GotoSearchHit {
                    block_index: hit.block_index,
                    char_start: hit.char_start,
                    char_end: hit.char_end,
                },
            });
        }

        self.draw_keyboard(&mut bmp, targets, self.t("reader.search"));
        bmp
    }
}
