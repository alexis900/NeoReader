use crate::app::prelude::*;

impl App {
    pub(crate) fn tap_reader(&mut self, action: Action) -> bool {
        match action {
            Action::OpenToc if self.reader.is_some() => {
                self.toc_open = true;
                self.toc_page = 0;
                self.search_open = false;
                self.bookmarks_open = false;
                self.highlight_mode = false;
                self.search_highlight = None;
                true
            }
            Action::CloseToc if self.toc_open => {
                self.toc_open = false;
                true
            }
            Action::GotoTocEntry(index) => {
                let Some(reader) = self.reader.as_mut() else {
                    return false;
                };
                let Some(entry) = reader.book.toc.get(index) else {
                    return false;
                };
                let total = reader.document.page_count();
                let page = reader.document.page_for_block(entry.block).clamp(1, total);
                reader.page = page;
                let key = reader.path.to_string_lossy().to_string();
                self.progress.insert(
                    key,
                    ProgressRecord {
                        page,
                        total_pages: total,
                    },
                );
                self.toc_open = false;
                self.toc_page = 0;
                self.search_highlight = None;
                self.highlight_mode = false;
                let _ = self.save_state();
                true
            }
            Action::TocPagePrev => {
                if self.toc_page == 0 {
                    return false;
                }
                self.toc_page -= 1;
                true
            }
            Action::TocPageNext => {
                let total = self.toc_total_pages();
                if self.toc_page + 1 >= total {
                    return false;
                }
                self.toc_page += 1;
                true
            }
            Action::OpenSearch if self.reader.is_some() => {
                self.search_open = true;
                self.search_query.clear();
                self.keyboard_shift = false;
                self.keyboard_symbols = false;
                self.toc_open = false;
                self.bookmarks_open = false;
                self.notes_open = false;
                self.note_edit_index = None;
                self.highlight_mode = false;
                self.selection_drag = None;
                self.selection_preview = None;
                self.search_highlight = None;
                true
            }
            Action::CloseSearch if self.search_open => {
                self.search_open = false;
                true
            }
            Action::SearchKey(ch) => {
                if self.note_edit_index.is_some() {
                    if self.note_buffer.chars().count() >= 240 {
                        return false;
                    }
                    self.note_buffer.push(ch);
                    true
                } else if self.subpage == Some(SettingsSubpage::WifiPassword) {
                    if self.wifi_password.chars().count() >= 64 {
                        return false;
                    }
                    self.wifi_password.push(ch);
                    self.wifi_message = None;
                    true
                } else if self.library_filter_open {
                    if self.library_filter.chars().count() >= 28 {
                        return false;
                    }
                    self.library_filter.push(ch);
                    self.library_page = 0;
                    true
                } else {
                    if self.search_query.chars().count() >= 28 {
                        return false;
                    }
                    self.search_query.push(ch);
                    true
                }
            }
            Action::SearchBackspace => {
                if self.note_edit_index.is_some() {
                    self.note_buffer.pop().is_some()
                } else if self.subpage == Some(SettingsSubpage::WifiPassword) {
                    let changed = self.wifi_password.pop().is_some();
                    if changed {
                        self.wifi_message = None;
                    }
                    changed
                } else if self.library_filter_open {
                    let changed = self.library_filter.pop().is_some();
                    if changed {
                        self.library_page = 0;
                    }
                    changed
                } else {
                    self.search_query.pop().is_some()
                }
            }
            Action::SearchClear => {
                if self.note_edit_index.is_some() {
                    if self.note_buffer.is_empty() {
                        return false;
                    }
                    self.note_buffer.clear();
                    true
                } else if self.subpage == Some(SettingsSubpage::WifiPassword) {
                    if self.wifi_password.is_empty() {
                        return false;
                    }
                    self.wifi_password.clear();
                    self.wifi_message = None;
                    true
                } else if self.library_filter_open {
                    if self.library_filter.is_empty() {
                        return false;
                    }
                    self.library_filter.clear();
                    self.library_page = 0;
                    true
                } else {
                    if self.search_query.is_empty() {
                        return false;
                    }
                    self.search_query.clear();
                    true
                }
            }
            Action::SetKeyboardLayout(layout) => {
                if self.settings.keyboard_layout == layout {
                    return false;
                }
                self.settings.keyboard_layout = layout;
                let _ = self.save_settings();
                true
            }
            Action::ToggleKeyboardShift => {
                self.keyboard_shift = !self.keyboard_shift;
                true
            }
            Action::ToggleKeyboardSymbols => {
                self.keyboard_symbols = !self.keyboard_symbols;
                true
            }
            Action::SearchSubmit => {
                if let Some(index) = self.note_edit_index.take() {
                    if let Some(reader) = self.reader.as_ref() {
                        let key = reader.path.to_string_lossy().to_string();
                        if let Some(list) = self.highlights.get_mut(&key) {
                            if let Some(highlight) = list.get_mut(index) {
                                highlight.note = self.note_buffer.trim().to_string();
                            }
                        }
                        let _ = self.save_highlights();
                    }
                    self.note_buffer.clear();
                    return true;
                }
                if self.subpage == Some(SettingsSubpage::WifiPassword) {
                    let password = self.wifi_password.trim().to_string();
                    if password.chars().count() < 8 {
                        self.wifi_message =
                            Some(self.t("settings.wifi_password_short").to_string());
                        return true;
                    }
                    if self.wifi_target_ssid.is_none() {
                        return false;
                    }
                    self.wifi_connect_request = Some(WifiConnectRequest {
                        ssid: self.wifi_target_ssid.clone().unwrap_or_default(),
                        password: Some(password),
                        open: false,
                        known: false,
                        key_mgmt: self.wifi_target_key_mgmt.clone(),
                    });
                    self.wifi_message = None;
                    return true;
                }
                if self.library_filter_open {
                    self.library_filter_open = false;
                    self.library_page = 0;
                    return true;
                }
                let Some(reader) = self.reader.as_ref() else {
                    return false;
                };
                let Some(hit) = reader.book.search(&self.search_query).into_iter().next() else {
                    return false;
                };
                let Some(reader) = self.reader.as_mut() else {
                    return false;
                };
                let total = reader.document.page_count();
                let page = reader
                    .document
                    .page_for_position(hit.block_index, hit.char_start)
                    .clamp(1, total);
                reader.page = page;
                let key = reader.path.to_string_lossy().to_string();
                self.progress.insert(
                    key,
                    ProgressRecord {
                        page,
                        total_pages: total,
                    },
                );
                self.search_highlight = Some(SearchHighlight {
                    block_index: hit.block_index,
                    char_start: hit.char_start,
                    char_end: hit.char_end,
                });
                self.search_open = false;
                self.highlight_mode = false;
                let _ = self.save_state();
                true
            }
            Action::GotoSearchHit {
                block_index,
                char_start,
                char_end,
            } => {
                let Some(reader) = self.reader.as_mut() else {
                    return false;
                };
                let total = reader.document.page_count();
                let page = reader
                    .document
                    .page_for_position(block_index, char_start)
                    .clamp(1, total);
                reader.page = page;
                let key = reader.path.to_string_lossy().to_string();
                self.progress.insert(
                    key,
                    ProgressRecord {
                        page,
                        total_pages: total,
                    },
                );
                self.search_highlight = Some(SearchHighlight {
                    block_index,
                    char_start,
                    char_end,
                });
                self.search_open = false;
                self.highlight_mode = false;
                let _ = self.save_state();
                true
            }
            Action::ToggleBookmark => {
                let Some(position) = self.current_bookmark() else {
                    return false;
                };
                let Some(reader) = self.reader.as_ref() else {
                    return false;
                };
                let key = reader.path.to_string_lossy().to_string();
                let list = self.bookmarks.entry(key).or_default();
                if let Some(index) = list.iter().position(|item| *item == position) {
                    list.remove(index);
                } else {
                    list.push(position);
                    list.sort();
                }
                let _ = self.save_bookmarks();
                true
            }
            Action::OpenBookmarks if self.reader.is_some() => {
                self.bookmarks_open = true;
                self.bookmarks_page = 0;
                self.toc_open = false;
                self.search_open = false;
                self.notes_open = false;
                self.note_edit_index = None;
                self.quick_open = false;
                self.highlight_mode = false;
                self.selection_drag = None;
                self.selection_preview = None;
                self.search_highlight = None;
                true
            }
            Action::CloseBookmarks if self.bookmarks_open => {
                self.bookmarks_open = false;
                true
            }
            Action::GotoBookmark(index) => {
                let Some(reader) = self.reader.as_ref() else {
                    return false;
                };
                let key = reader.path.to_string_lossy().to_string();
                let Some(bookmark) = self
                    .bookmarks
                    .get(&key)
                    .and_then(|list| list.get(index))
                    .copied()
                else {
                    return false;
                };
                let total = reader.document.page_count();
                let page = reader
                    .document
                    .page_for_position(bookmark.block_index, bookmark.char_index)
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
                self.bookmarks_open = false;
                self.bookmarks_page = 0;
                self.search_highlight = None;
                self.highlight_mode = false;
                let _ = self.save_state();
                true
            }
            Action::RemoveBookmark(index) => {
                let Some(reader) = self.reader.as_ref() else {
                    return false;
                };
                let key = reader.path.to_string_lossy().to_string();
                let Some(list) = self.bookmarks.get_mut(&key) else {
                    return false;
                };
                if index >= list.len() {
                    return false;
                }
                list.remove(index);
                if list.is_empty() {
                    self.bookmarks.remove(&key);
                }
                let total = self.bookmark_total_pages();
                if self.bookmarks_page >= total {
                    self.bookmarks_page = total.saturating_sub(1);
                }
                let _ = self.save_bookmarks();
                true
            }
            Action::BookmarksPagePrev => {
                if self.bookmarks_page == 0 {
                    return false;
                }
                self.bookmarks_page -= 1;
                true
            }
            Action::BookmarksPageNext => {
                let total = self.bookmark_total_pages();
                if self.bookmarks_page + 1 >= total {
                    return false;
                }
                self.bookmarks_page += 1;
                true
            }
            _ => false,
        }
    }
}
