use crate::app::prelude::*;

impl App {
    pub(crate) fn tap_library(&mut self, action: Action) -> bool {
        match action {
            Action::OpenPath(path) => {
                let before = self.screen;
                let _ = self.open_path(&path);
                self.screen != before || self.reader.is_some()
            }
            Action::OpenLibrary => {
                self.screen = Screen::Library;
                self.library_page = 0;
                self.library_filter_open = false;
                self.reset_scroll();
                true
            }
            Action::OpenEntry(index) => {
                let before = self.screen;
                let _ = self.open_entry(index);
                self.screen != before || self.reader.is_some()
            }
            Action::CycleLibrarySort => {
                self.settings.library_sort = self.settings.library_sort.next();
                let _ = self.save_settings();
                self.library_page = 0;
                self.reset_scroll();
                true
            }
            Action::ToggleLibraryView => {
                self.settings.library_view = self.settings.library_view.next();
                let _ = self.save_settings();
                self.library_page = 0;
                self.reset_scroll();
                true
            }
            Action::OpenLibraryFilter if self.screen == Screen::Library => {
                self.library_filter_open = true;
                self.keyboard_shift = false;
                self.keyboard_symbols = false;
                self.library_page = 0;
                self.reset_scroll();
                true
            }
            Action::CloseLibraryFilter if self.library_filter_open => {
                self.library_filter_open = false;
                self.library_page = 0;
                self.reset_scroll();
                true
            }
            Action::HomeCarouselPrev => {
                if self.home_carousel_page == 0 {
                    return false;
                }
                self.home_carousel_page -= 1;
                true
            }
            Action::HomeCarouselNext => {
                let total = self.entries.len().div_ceil(HOME_CAROUSEL_PER_PAGE).max(1);
                if self.home_carousel_page + 1 >= total {
                    return false;
                }
                self.home_carousel_page += 1;
                true
            }
            Action::BackHome => {
                self.screen = Screen::Home;
                true
            }
            Action::BackLibrary => {
                self.quick_open = false;
                self.screen = Screen::Library;
                true
            }
            Action::RescanLibrary => {
                self.entries = scan_library(&self.config.library_dir);
                self.library_page = 0;
                self.home_carousel_page = 0;
                self.reset_scroll();
                true
            }
            _ => false,
        }
    }
}
