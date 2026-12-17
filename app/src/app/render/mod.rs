use crate::app::prelude::*;

mod bookmarks;
mod clock_subpage;
mod data_subpage;
mod display_subpage;
mod home;
mod keyboard;
mod library;
mod library_info;
mod network;
mod notes;
mod primitives;
mod quick_settings;
mod reader;
mod search;
mod settings;
mod sleep;
mod text_subpage;
mod toc;

impl App {
    pub fn render(&mut self) -> Bitmap {
        if self.sleeping {
            self.hit_targets.clear();
            return self.render_sleep_screen();
        }
        let scrollable = self.screen == Screen::Settings
            || (self.screen == Screen::Library && !self.library_filter_open);
        if !scrollable {
            self.scroll_y = 0;
            self.scroll_max = 0;
            self.scroll_drag = None;
            self.suppress_tap = false;
        }
        let mut targets = Vec::new();
        let mut bitmap = match self.screen {
            Screen::Home => self.render_home(&mut targets),
            Screen::Library => {
                if self.library_filter_open {
                    self.render_library_filter(&mut targets)
                } else {
                    self.render_library(&mut targets)
                }
            }
            Screen::Reader => {
                if self.quick_open {
                    self.render_quick_settings(&mut targets)
                } else if self.note_edit_index.is_some() {
                    self.render_note_editor(&mut targets)
                } else if self.notes_open {
                    self.render_notes(&mut targets)
                } else if self.search_open {
                    self.render_search(&mut targets)
                } else if self.toc_open {
                    self.render_toc(&mut targets)
                } else if self.bookmarks_open {
                    self.render_bookmarks(&mut targets)
                } else {
                    self.render_reader(&mut targets)
                }
            }
            Screen::Settings => self.render_settings(&mut targets),
        };
        if self.settings.night_mode {
            for pixel in &mut bitmap.pixels {
                *pixel = 255 - *pixel;
            }
        }
        self.hit_targets = targets;
        self.update_refresh_plan();
        bitmap
    }

    pub(crate) fn refresh_signature(&self) -> RefreshSignature {
        let overlay = if self.search_open {
            1
        } else if self.toc_open {
            2
        } else if self.bookmarks_open {
            3
        } else {
            0
        };
        let reader = if self.screen == Screen::Reader && overlay == 0 {
            self.reader
                .as_ref()
                .map(|state| (state.path.clone(), state.page))
        } else {
            None
        };
        RefreshSignature {
            screen: self.screen,
            sleeping: self.sleeping,
            overlay,
            reader,
        }
    }

    pub(crate) fn update_refresh_plan(&mut self) {
        let current = self.refresh_signature();
        let previous = self.last_refresh_signature.as_ref();
        let force_full = std::mem::take(&mut self.force_full_next);
        let force_partial = std::mem::take(&mut self.partial_next);
        let full = if force_full {
            true
        } else if force_partial && self.settings.refresh_mode != RefreshMode::Full {
            false
        } else {
            match self.settings.refresh_mode {
                RefreshMode::Full => true,
                RefreshMode::Partial => {
                    previous.is_none()
                        || current.sleeping
                        || previous.is_some_and(|prev| prev.sleeping)
                }
                RefreshMode::Auto => {
                    if current.sleeping || previous.is_some_and(|prev| prev.sleeping) {
                        true
                    } else {
                        let page_turn = previous.is_some_and(|prev| {
                            prev.screen == Screen::Reader
                                && current.screen == Screen::Reader
                                && prev.overlay == 0
                                && current.overlay == 0
                                && match (&prev.reader, &current.reader) {
                                    (Some((prev_path, prev_page)), Some((path, page))) => {
                                        prev_path == path && prev_page != page
                                    }
                                    _ => false,
                                }
                        });
                        let periodic = self.settings.full_refresh_every > 0
                            && self.partial_refresh_streak + 1 >= self.settings.full_refresh_every;
                        !page_turn || periodic
                    }
                }
            }
        };
        if full {
            self.partial_refresh_streak = 0;
        } else {
            self.partial_refresh_streak += 1;
        }
        self.last_refresh_full = full;
        self.last_refresh_signature = Some(current);
    }

    /// Convert the current screen to PGM bytes without requiring a display.
    pub fn snapshot_bytes(&mut self) -> Vec<u8> {
        self.render().to_pgm()
    }
}
