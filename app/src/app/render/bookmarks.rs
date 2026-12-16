use crate::app::prelude::*;

impl App {
    pub(crate) fn render_bookmarks(&self, targets: &mut Vec<HitTarget>) -> Bitmap {
        let mut bmp = Bitmap::new(PAGE_W as u32, PAGE_H as u32, 255);
        let content_w = PAGE_W - 2 * MARGIN;
        let Some(reader) = self.reader.as_ref() else {
            return bmp;
        };
        let key = reader.path.to_string_lossy().to_string();
        let back_rect = Rect {
            x: MARGIN,
            y: 24,
            w: 260,
            h: 56,
        };
        self.draw_icon_button(
            &mut bmp,
            back_rect,
            self.t("common.back"),
            Icon::ChevronLeft,
            Action::CloseBookmarks,
            targets,
        );
        self.draw_text(
            &mut bmp,
            self.t("reader.bookmarks"),
            MARGIN,
            148,
            46.0,
            true,
            0,
        );
        let subtitle = self.truncate_text(
            &reader.book.metadata.title,
            (content_w - 180) as f32,
            24.0,
            false,
        );
        self.draw_text(&mut bmp, &subtitle, MARGIN, 192, 24.0, false, 0);
        bmp.fill_rect(MARGIN, 216, content_w as u32, 2, 0);
        self.draw_status_indicators(&mut bmp, PAGE_W - MARGIN, 44, false);

        let bookmarks = self.bookmarks.get(&key).map(Vec::as_slice).unwrap_or(&[]);
        if bookmarks.is_empty() {
            self.draw_text(
                &mut bmp,
                self.t("reader.bookmarks_empty"),
                MARGIN,
                300,
                28.0,
                false,
                0,
            );
            return bmp;
        }
        let total_pages = bookmarks.len().div_ceil(BOOKMARKS_PER_PAGE).max(1);
        let page = self.bookmarks_page.min(total_pages - 1);
        let start = page * BOOKMARKS_PER_PAGE;
        let row_h = 132;
        let row_start_y = 248;
        for (row, index) in (start..bookmarks.len().min(start + BOOKMARKS_PER_PAGE)).enumerate() {
            let bookmark = bookmarks[index];
            let rect = Rect {
                x: MARGIN,
                y: row_start_y + row as i32 * row_h,
                w: content_w,
                h: 116,
            };
            self.draw_frame(&mut bmp, rect, 2, 0);
            let preview_source = reader
                .book
                .blocks
                .get(bookmark.block_index)
                .map(|block| block.text.as_str())
                .unwrap_or("");
            let preview = preview_source.replace('\n', " ");
            let preview = self.truncate_text(&preview, (content_w - 390) as f32, 26.0, true);
            self.draw_text(&mut bmp, &preview, rect.x + 28, rect.y + 48, 26.0, true, 0);
            let target_page = reader
                .document
                .page_for_position(bookmark.block_index, bookmark.char_index);
            let page_label = self.tf("reader.toc_page_label", &[&target_page.to_string()]);
            self.draw_text(
                &mut bmp,
                &page_label,
                rect.x + 28,
                rect.y + 86,
                22.0,
                false,
                0,
            );
            targets.push(HitTarget {
                rect,
                action: Action::GotoBookmark(index),
            });
            let remove_rect = Rect {
                x: rect.x + rect.w - 176,
                y: rect.y + 24,
                w: 150,
                h: 68,
            };
            self.draw_button(
                &mut bmp,
                remove_rect,
                self.t("common.remove"),
                Action::RemoveBookmark(index),
                targets,
            );
            icons::draw(
                &mut bmp,
                Icon::ChevronRight,
                rect.x + rect.w - 226,
                rect.y + (rect.h - 30) / 2,
                30,
                0,
            );
        }
        if total_pages > 1 {
            let y = PAGE_H - 190;
            let prev_rect = Rect {
                x: MARGIN,
                y,
                w: 250,
                h: 72,
            };
            let next_rect = Rect {
                x: PAGE_W - MARGIN - 250,
                y,
                w: 250,
                h: 72,
            };
            if page > 0 {
                self.draw_button(
                    &mut bmp,
                    prev_rect,
                    self.t("library.previous"),
                    Action::BookmarksPagePrev,
                    targets,
                );
            }
            if page + 1 < total_pages {
                self.draw_button(
                    &mut bmp,
                    next_rect,
                    self.t("library.next"),
                    Action::BookmarksPageNext,
                    targets,
                );
            }
            let pager = format!("{} / {}", page + 1, total_pages);
            self.draw_text(&mut bmp, &pager, MARGIN, PAGE_H - 58, 22.0, false, 0);
        }
        bmp
    }
}
