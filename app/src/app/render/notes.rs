use crate::app::prelude::*;

impl App {
    pub(crate) fn render_notes(&self, targets: &mut Vec<HitTarget>) -> Bitmap {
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
            Action::CloseNotes,
            targets,
        );
        self.draw_text(&mut bmp, self.t("notes.title"), MARGIN, 148, 46.0, true, 0);
        let subtitle = self.truncate_text(
            &reader.book.metadata.title,
            (content_w - 180) as f32,
            24.0,
            false,
        );
        self.draw_text(&mut bmp, &subtitle, MARGIN, 192, 24.0, false, 0);
        bmp.fill_rect(MARGIN, 216, content_w as u32, 2, 0);
        self.draw_status_indicators(&mut bmp, PAGE_W - MARGIN, 44, false);

        let highlights = self.highlights.get(&key).map(Vec::as_slice).unwrap_or(&[]);
        if highlights.is_empty() {
            self.draw_text(
                &mut bmp,
                self.t("reader.notes_empty"),
                MARGIN,
                300,
                28.0,
                false,
                0,
            );
            return bmp;
        }
        let total_pages = highlights.len().div_ceil(NOTES_PER_PAGE).max(1);
        let page = self.notes_page.min(total_pages - 1);
        let start = page * NOTES_PER_PAGE;
        let row_h = 206;
        let row_start_y = 248;
        for (row, index) in (start..highlights.len().min(start + NOTES_PER_PAGE)).enumerate() {
            let highlight = &highlights[index];
            let rect = Rect {
                x: MARGIN,
                y: row_start_y + row as i32 * row_h,
                w: content_w,
                h: 188,
            };
            self.draw_frame(&mut bmp, rect, 2, 0);
            let text_w = (content_w - 370) as f32;
            let selected = self.highlight_text(highlight);
            let selected = self.truncate_text(&selected, text_w, 26.0, true);
            self.draw_text(&mut bmp, &selected, rect.x + 28, rect.y + 44, 26.0, true, 0);
            let note_text = if highlight.note.trim().is_empty() {
                self.t("notes.no_note").to_string()
            } else {
                highlight.note.clone()
            };
            let note_text = self.truncate_text(&note_text, text_w, 22.0, false);
            self.draw_text(
                &mut bmp,
                &note_text,
                rect.x + 28,
                rect.y + 84,
                22.0,
                false,
                0,
            );
            let target_page = reader
                .document
                .page_for_position(highlight.block_index, highlight.char_start);
            let page_label = self.tf("reader.toc_page_label", &[&target_page.to_string()]);
            self.draw_text(
                &mut bmp,
                &page_label,
                rect.x + 28,
                rect.y + 124,
                22.0,
                false,
                0,
            );
            targets.push(HitTarget {
                rect,
                action: Action::GotoHighlight(index),
            });
            let note_rect = Rect {
                x: rect.x + rect.w - 156,
                y: rect.y + 22,
                w: 136,
                h: 68,
            };
            self.draw_button(
                &mut bmp,
                note_rect,
                self.t("notes.edit"),
                Action::EditHighlightNote(index),
                targets,
            );
            let remove_rect = Rect {
                x: rect.x + rect.w - 156,
                y: rect.y + 102,
                w: 136,
                h: 68,
            };
            self.draw_button(
                &mut bmp,
                remove_rect,
                self.t("common.remove"),
                Action::RemoveHighlight(index),
                targets,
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
                    Action::NotesPagePrev,
                    targets,
                );
            }
            if page + 1 < total_pages {
                self.draw_button(
                    &mut bmp,
                    next_rect,
                    self.t("library.next"),
                    Action::NotesPageNext,
                    targets,
                );
            }
            let pager = format!("{} / {}", page + 1, total_pages);
            self.draw_text(&mut bmp, &pager, MARGIN, PAGE_H - 58, 22.0, false, 0);
        }
        bmp
    }

    pub(crate) fn render_note_editor(&self, targets: &mut Vec<HitTarget>) -> Bitmap {
        let mut bmp = Bitmap::new(PAGE_W as u32, PAGE_H as u32, 255);
        let content_w = PAGE_W - 2 * MARGIN;
        let Some(reader) = self.reader.as_ref() else {
            return bmp;
        };
        let key = reader.path.to_string_lossy().to_string();
        let Some(index) = self.note_edit_index else {
            return bmp;
        };
        let Some(highlight) = self.highlights.get(&key).and_then(|list| list.get(index)) else {
            return bmp;
        };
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
            Action::CancelNoteEdit,
            targets,
        );
        self.draw_status_indicators(&mut bmp, PAGE_W - MARGIN, 44, false);
        self.draw_text(
            &mut bmp,
            self.t("notes.edit_title"),
            MARGIN,
            140,
            44.0,
            true,
            0,
        );
        let card = Rect {
            x: MARGIN,
            y: 176,
            w: content_w,
            h: 156,
        };
        self.draw_frame(&mut bmp, card, 2, 0);
        let selected = self.highlight_text(highlight);
        let lines = self.wrap_text_lines(&selected, (content_w - 48) as f32, 24.0, false, 2);
        for (line_index, line) in lines.iter().enumerate() {
            self.draw_text(
                &mut bmp,
                line,
                card.x + 24,
                card.y + 44 + line_index as i32 * 34,
                24.0,
                false,
                0,
            );
        }
        let input = Rect {
            x: MARGIN,
            y: 356,
            w: content_w,
            h: 130,
        };
        self.draw_frame(&mut bmp, input, 2, 0);
        let clear_rect = Rect {
            x: input.x + input.w - 156,
            y: input.y + 32,
            w: 140,
            h: 66,
        };
        self.draw_key(
            &mut bmp,
            clear_rect,
            self.t("search.clear"),
            Action::SearchClear,
            targets,
        );
        let input_max = (clear_rect.x - 16 - (input.x + 24)) as f32;
        if self.note_buffer.is_empty() {
            let placeholder =
                self.truncate_text(self.t("notes.note_placeholder"), input_max, 28.0, false);
            self.draw_text(
                &mut bmp,
                &placeholder,
                input.x + 24,
                input.y + 78,
                28.0,
                false,
                0,
            );
        } else {
            let note = self.truncate_text(&self.note_buffer, input_max, 32.0, true);
            self.draw_text(&mut bmp, &note, input.x + 24, input.y + 80, 32.0, true, 0);
        }
        let save_label = self.t("notes.save");
        self.draw_keyboard(&mut bmp, targets, save_label);
        bmp
    }
}
