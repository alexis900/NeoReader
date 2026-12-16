use crate::app::prelude::*;

impl App {
    pub(crate) fn tap_notes(&mut self, action: Action) -> bool {
        match action {
            Action::OpenNotes if self.reader.is_some() => {
                self.notes_open = true;
                self.notes_page = 0;
                self.note_edit_index = None;
                self.note_buffer.clear();
                self.toc_open = false;
                self.search_open = false;
                self.bookmarks_open = false;
                self.quick_open = false;
                self.highlight_mode = false;
                self.selection_drag = None;
                self.selection_preview = None;
                self.search_highlight = None;
                true
            }
            Action::CloseNotes if self.notes_open => {
                self.notes_open = false;
                self.notes_page = 0;
                self.note_edit_index = None;
                self.note_buffer.clear();
                true
            }
            Action::GotoHighlight(index) => {
                let Some(reader) = self.reader.as_ref() else {
                    return false;
                };
                let key = reader.path.to_string_lossy().to_string();
                let Some(highlight) = self
                    .highlights
                    .get(&key)
                    .and_then(|list| list.get(index))
                    .cloned()
                else {
                    return false;
                };
                let total = reader.document.page_count();
                let page = reader
                    .document
                    .page_for_position(highlight.block_index, highlight.char_start)
                    .clamp(1, total);
                let Some(reader) = self.reader.as_mut() else {
                    return false;
                };
                reader.page = page;
                self.progress.insert(
                    key,
                    ProgressRecord {
                        page,
                        total_pages: total,
                    },
                );
                self.search_highlight = Some(SearchHighlight {
                    block_index: highlight.block_index,
                    char_start: highlight.char_start,
                    char_end: highlight.char_end,
                });
                self.notes_open = false;
                self.notes_page = 0;
                self.highlight_mode = false;
                let _ = self.save_state();
                true
            }
            Action::RemoveHighlight(index) => {
                let Some(reader) = self.reader.as_ref() else {
                    return false;
                };
                let key = reader.path.to_string_lossy().to_string();
                let Some(list) = self.highlights.get_mut(&key) else {
                    return false;
                };
                if index >= list.len() {
                    return false;
                }
                list.remove(index);
                if list.is_empty() {
                    self.highlights.remove(&key);
                }
                let total = self.notes_total_pages();
                if self.notes_page >= total {
                    self.notes_page = total.saturating_sub(1);
                }
                let _ = self.save_highlights();
                true
            }
            Action::EditHighlightNote(index) => {
                let Some(reader) = self.reader.as_ref() else {
                    return false;
                };
                let key = reader.path.to_string_lossy().to_string();
                let Some(highlight) = self.highlights.get(&key).and_then(|list| list.get(index))
                else {
                    return false;
                };
                self.note_buffer = highlight.note.clone();
                self.note_edit_index = Some(index);
                self.keyboard_shift = false;
                self.keyboard_symbols = false;
                true
            }
            Action::CancelNoteEdit if self.note_edit_index.take().is_some() => {
                self.note_buffer.clear();
                true
            }
            Action::NotesPagePrev => {
                if self.notes_page == 0 {
                    return false;
                }
                self.notes_page -= 1;
                true
            }
            Action::NotesPageNext => {
                let total = self.notes_total_pages();
                if self.notes_page + 1 >= total {
                    return false;
                }
                self.notes_page += 1;
                true
            }
            _ => false,
        }
    }
}
