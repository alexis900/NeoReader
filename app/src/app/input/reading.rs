use crate::app::prelude::*;

impl App {
    pub(crate) fn tap_reading(&mut self, action: Action) -> bool {
        match action {
            Action::JumpPercent(percent) => {
                let Some(reader) = self.reader.as_ref() else {
                    return false;
                };
                let total = reader.document.page_count();
                let percent = percent.min(100) as usize;
                let target = ((percent * total + 50) / 100).clamp(1, total);
                if target == reader.page {
                    return false;
                }
                self.set_page(target);
                true
            }
            Action::ToggleHighlightMode => {
                if self.reader.is_none() {
                    return false;
                }
                self.highlight_mode = !self.highlight_mode;
                self.selection_drag = None;
                self.selection_preview = None;
                if self.highlight_mode {
                    self.toc_open = false;
                    self.search_open = false;
                    self.bookmarks_open = false;
                    self.notes_open = false;
                    self.note_edit_index = None;
                    self.quick_open = false;
                    self.search_highlight = None;
                }
                true
            }
            Action::OpenQuickSettings if self.reader.is_some() => {
                self.quick_open = true;
                self.toc_open = false;
                self.search_open = false;
                self.bookmarks_open = false;
                self.notes_open = false;
                self.note_edit_index = None;
                self.highlight_mode = false;
                self.selection_drag = None;
                self.selection_preview = None;
                self.search_highlight = None;
                true
            }
            Action::CloseQuickSettings if self.quick_open => {
                self.quick_open = false;
                true
            }
            Action::PrevPage => {
                let Some(reader) = self.reader.as_ref() else {
                    return false;
                };
                if reader.page <= 1 {
                    return false;
                }
                let target = reader.page - 1;
                self.set_page(target);
                true
            }
            Action::NextPage => {
                let Some(reader) = self.reader.as_ref() else {
                    return false;
                };
                if reader.page >= reader.document.page_count() {
                    return false;
                }
                let target = reader.page + 1;
                self.set_page(target);
                true
            }
            _ => false,
        }
    }
}
