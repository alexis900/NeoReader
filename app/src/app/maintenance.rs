use crate::app::prelude::*;

impl App {
    pub(crate) fn reset_user_settings(&mut self) {
        let keep_ssh = self.settings.ssh_mode;
        let keep_autostart = self.settings.autostart;
        let keep_language = self.settings.language;
        self.settings = AppSettings::default();
        self.settings.ssh_mode = keep_ssh;
        self.settings.autostart = keep_autostart;
        self.settings.language = keep_language;
        self.settings_confirm = None;
        self.apply_reading_settings();
        self.settings_message = Some(self.t("settings.reset_done").to_string());
    }

    pub(crate) fn clear_reading_data(&mut self) {
        self.progress.clear();
        self.bookmarks.clear();
        self.highlights.clear();
        self.last_read = None;
        self.reader = None;
        self.page_cache.clear();
        self.page_cache_order.clear();
        self.toc_open = false;
        self.search_open = false;
        self.search_query.clear();
        self.search_highlight = None;
        self.bookmarks_open = false;
        self.notes_open = false;
        self.note_edit_index = None;
        self.note_buffer.clear();
        self.highlight_mode = false;
        self.selection_drag = None;
        self.selection_preview = None;
        let _ = self.save_state();
        let _ = self.save_bookmarks();
        let _ = self.save_highlights();
        let _ = fs::remove_file(self.config.data_dir.join("last_read.txt"));
        self.settings_confirm = None;
        self.settings_message = Some(self.t("settings.reading_cleared").to_string());
    }

    pub(crate) fn ensure_manual_clock(&mut self) {
        if self.settings.clock_manual_enabled {
            return;
        }
        if let Some((hour, minute)) = platform::clock::local_hm() {
            self.settings.clock_manual_hour = hour;
            self.settings.clock_manual_minute = minute;
        }
        self.settings.clock_manual_epoch = platform::clock::unix_now().unwrap_or(0);
        self.settings.clock_manual_enabled = true;
    }

    pub(crate) fn clear_cover_cache(&mut self) {
        self.cover_cache.clear();
        self.settings_confirm = None;
        self.settings_message = Some(self.t("settings.covers_cleared").to_string());
    }
}
