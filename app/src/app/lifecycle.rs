use crate::app::prelude::*;

impl App {
    pub fn new(mut config: AppConfig) -> Result<Self, String> {
        platform::atomic::cleanup_orphaned_temps(&config.data_dir);
        let settings = load_settings(&config.data_dir);
        let defaults = LayoutConfig::default();
        if (config.layout.body_size - defaults.body_size).abs() < f32::EPSILON {
            config.layout.body_size = settings.font_size;
        }
        if (config.layout.margin_left - defaults.margin_left).abs() < f32::EPSILON {
            config.layout.margin_left = settings.margin;
            config.layout.margin_right = settings.margin;
        }
        if (config.layout.margin_top - defaults.margin_top).abs() < f32::EPSILON {
            config.layout.margin_top = settings.margin_top;
        }
        if (config.layout.margin_bottom - defaults.margin_bottom).abs() < f32::EPSILON {
            config.layout.margin_bottom = settings.margin_bottom;
        }
        if (config.layout.line_height - defaults.line_height).abs() < f32::EPSILON {
            config.layout.line_height = settings.line_height;
        }
        if (config.layout.paragraph_gap - defaults.paragraph_gap).abs() < f32::EPSILON {
            config.layout.paragraph_gap = settings.paragraph_gap;
        }
        if config.layout.font_family == defaults.font_family {
            config.layout.font_family = settings.font_family;
        }
        if config.layout.justify_text == defaults.justify_text {
            config.layout.justify_text = settings.justify_text;
        }
        if (config.layout.paragraph_indent - defaults.paragraph_indent).abs() < f32::EPSILON {
            config.layout.paragraph_indent = settings.paragraph_indent;
        }
        config
            .layout
            .validate()
            .map_err(|err| format!("invalid layout: {err}"))?;
        let engine = Engine::new().map_err(|err| err.to_string())?;
        let entries = scan_library(&config.library_dir);
        let (progress, last_read) = load_state(&config.data_dir);
        let bookmarks = load_bookmarks(&config.data_dir);
        let highlights = load_highlights(&config.data_dir);
        let wifi_status = platform::wifi::status();
        let ssh_status = platform::ssh::status();
        let light_status = platform::light::status();
        let diag = platform::diag::status();
        Ok(Self {
            config,
            engine,
            screen: Screen::Home,
            entries,
            progress,
            bookmarks,
            highlights,
            last_read,
            reader: None,
            library_page: 0,
            library_filter: String::new(),
            library_filter_open: false,
            cover_cache: HashMap::new(),
            home_carousel_page: 0,
            hit_targets: Vec::new(),
            settings,
            settings_section: SettingsSection::General,
            subpage: None,
            settings_confirm: None,
            settings_message: None,
            wifi_status,
            wifi_change: None,
            wifi_networks: Vec::new(),
            wifi_scan_page: 0,
            wifi_target_ssid: None,
            wifi_target_key_mgmt: String::new(),
            wifi_password: String::new(),
            wifi_message: None,
            wifi_connect_request: None,
            wifi_forget_request: None,
            ssh_change: None,
            ssh_status,
            ssh_message: None,
            light_status,
            light_change: None,
            diag,
            sleeping: false,
            toc_open: false,
            toc_page: 0,
            search_open: false,
            search_query: String::new(),
            search_highlight: None,
            bookmarks_open: false,
            bookmarks_page: 0,
            highlight_mode: false,
            selection_drag: None,
            selection_preview: None,
            notes_open: false,
            notes_page: 0,
            note_edit_index: None,
            note_buffer: String::new(),
            quick_open: false,
            scroll_y: 0,
            scroll_max: 0,
            scroll_drag: None,
            suppress_tap: false,
            keyboard_shift: false,
            keyboard_symbols: false,
            exit_requested: false,
            page_cache: HashMap::new(),
            page_cache_order: Vec::new(),
            page_cache_hits: 0,
            page_cache_misses: 0,
            last_refresh_signature: None,
            last_refresh_full: true,
            partial_refresh_streak: 0,
            partial_next: false,
            force_full_next: false,
            message: None,
        })
    }

    pub(crate) fn reset_scroll(&mut self) {
        self.scroll_y = 0;
        self.scroll_max = 0;
        self.scroll_drag = None;
        self.suppress_tap = false;
    }

    pub fn screen(&self) -> Screen {
        self.screen
    }

    pub fn entries(&self) -> &[LibraryEntry] {
        &self.entries
    }

    pub fn progress_for(&self, path: &Path) -> Option<ProgressRecord> {
        self.progress
            .get(&path.to_string_lossy().to_string())
            .copied()
    }

    pub fn reader_state(&self) -> Option<&ReaderState> {
        self.reader.as_ref()
    }

    pub fn toc_open(&self) -> bool {
        self.toc_open
    }

    pub fn search_open(&self) -> bool {
        self.search_open
    }

    pub fn search_query(&self) -> &str {
        &self.search_query
    }

    pub fn bookmarks_open(&self) -> bool {
        self.bookmarks_open
    }

    pub fn page_cache_len(&self) -> usize {
        self.page_cache.len()
    }

    pub fn page_cache_hits(&self) -> u64 {
        self.page_cache_hits
    }

    pub fn page_cache_misses(&self) -> u64 {
        self.page_cache_misses
    }

    pub fn last_refresh_full(&self) -> bool {
        self.last_refresh_full
    }

    pub fn highlight_mode(&self) -> bool {
        self.highlight_mode
    }

    pub fn quick_settings_open(&self) -> bool {
        self.quick_open
    }

    pub fn bookmarks_for(&self, path: &Path) -> &[BookmarkPosition] {
        self.bookmarks
            .get(&path.to_string_lossy().to_string())
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    pub fn highlights_for(&self, path: &Path) -> &[TextHighlight] {
        self.highlights
            .get(&path.to_string_lossy().to_string())
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    pub fn last_read(&self) -> Option<&Path> {
        self.last_read.as_deref()
    }

    pub fn config(&self) -> &AppConfig {
        &self.config
    }

    pub fn settings(&self) -> AppSettings {
        self.settings
    }

    pub(crate) fn t(&self, key: &'static str) -> &'static str {
        i18n::tr(self.settings.language, key)
    }

    pub(crate) fn tf(&self, key: &'static str, args: &[&str]) -> String {
        i18n::fmt(self.settings.language, key, args)
    }

    pub fn settings_section(&self) -> SettingsSection {
        self.settings_section
    }

    pub fn subpage(&self) -> Option<SettingsSubpage> {
        self.subpage
    }

    pub fn wifi_status(&self) -> WifiStatus {
        self.wifi_status.clone()
    }

    pub fn take_wifi_change(&mut self) -> Option<bool> {
        self.wifi_change.take()
    }

    pub fn take_wifi_connect_request(&mut self) -> Option<WifiConnectRequest> {
        self.wifi_connect_request.take()
    }

    pub fn take_wifi_forget_request(&mut self) -> Option<WifiForgetRequest> {
        self.wifi_forget_request.take()
    }

    pub fn wifi_networks(&self) -> &[WifiNetwork] {
        &self.wifi_networks
    }

    pub fn wifi_message(&self) -> Option<&str> {
        self.wifi_message.as_deref()
    }

    pub fn handle_wifi_connect_result(&mut self, ssid: &str, result: Result<(), String>) {
        self.refresh_wifi();
        match result {
            Ok(()) => {
                self.wifi_message = None;
                self.wifi_target_ssid = None;
                self.wifi_password.clear();
                if self.screen == Screen::Settings {
                    self.subpage = Some(SettingsSubpage::Wifi);
                }
            }
            Err(err) => {
                self.wifi_message = Some(self.tf("error.wifi_connect_reason", &[ssid, &err]));
            }
        }
    }

    pub fn handle_wifi_forget_result(&mut self, ssid: &str, result: Result<(), String>) {
        match result {
            Ok(()) => {
                self.scan_wifi_networks();
                self.wifi_message = Some(self.tf("settings.wifi_forgotten", &[ssid]));
            }
            Err(_) => {
                self.wifi_message = Some(self.tf("error.wifi_forget", &[ssid]));
            }
        }
    }

    pub(crate) fn scan_wifi_networks(&mut self) {
        self.refresh_wifi();
        self.wifi_message = None;
        if !self.wifi_status.enabled {
            self.wifi_networks.clear();
            return;
        }
        let mut list = platform::wifi::scan_networks().unwrap_or_default();
        for profile in platform::wifi::saved_networks().unwrap_or_default() {
            if let Some(existing) = list.iter_mut().find(|item| item.ssid == profile.ssid) {
                existing.known = true;
                if existing.netid.is_none() {
                    existing.netid = Some(profile.netid);
                }
            } else {
                list.push(WifiNetwork {
                    ssid: profile.ssid,
                    signal: 0,
                    max_signal: 5,
                    secured: profile.secured,
                    known: true,
                    netid: Some(profile.netid),
                    key_mgmt: String::new(),
                    in_range: false,
                });
            }
        }
        self.wifi_networks = list;
        self.wifi_scan_page = 0;
        if self.wifi_networks.is_empty() {
            self.wifi_message = Some(self.t("settings.wifi_no_networks").to_string());
        }
    }

    pub fn refresh_wifi(&mut self) {
        self.wifi_status = platform::wifi::status();
    }

    pub fn ssh_status(&self) -> SshStatus {
        self.ssh_status
    }

    pub fn ssh_message(&self) -> Option<&str> {
        self.ssh_message.as_deref()
    }

    pub fn take_ssh_change(&mut self) -> Option<SshMode> {
        self.ssh_change.take()
    }

    pub fn refresh_ssh_status(&mut self) {
        self.ssh_status = platform::ssh::status();
    }

    pub fn set_ssh_mode(&mut self, mode: SshMode) -> bool {
        self.settings.ssh_mode = mode;
        self.ssh_message = None;
        let _ = self.save_settings();
        self.ssh_change = Some(mode);
        true
    }

    pub fn handle_ssh_result(&mut self, _mode: SshMode, result: Result<(), String>) {
        self.refresh_ssh_status();
        match result {
            Ok(()) => {
                self.ssh_message = None;
            }
            Err(err) => {
                self.ssh_message = Some(self.tf("error.ssh_apply", &[&err]));
            }
        }
    }

    pub fn light_status(&self) -> LightStatus {
        self.light_status
    }

    pub fn diag_status(&self) -> &DiagStatus {
        &self.diag
    }

    pub fn refresh_diag(&mut self) {
        self.diag = platform::diag::status();
    }

    pub fn take_light_change(&mut self) -> Option<u8> {
        self.light_change.take()
    }

    pub fn refresh_light(&mut self) {
        self.light_status = platform::light::status();
    }

    pub fn take_exit_request(&mut self) -> bool {
        let requested = self.exit_requested;
        self.exit_requested = false;
        requested
    }

    pub fn is_sleeping(&self) -> bool {
        self.sleeping
    }

    pub fn enter_sleep(&mut self) {
        self.sleeping = true;
    }

    pub fn wake(&mut self) {
        self.sleeping = false;
    }

    pub fn open_path(&mut self, path: &Path) -> Result<(), String> {
        let index = self
            .entries
            .iter()
            .position(|entry| entry.path == path)
            .unwrap_or_else(|| {
                let format = path
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .map(|ext| ext.to_ascii_uppercase())
                    .unwrap_or_else(|| "TXT".to_string());
                self.entries.push(LibraryEntry {
                    path: path.to_path_buf(),
                    title: file_title(path),
                    author: None,
                    format,
                    modified: file_modified(path),
                });
                self.entries.len() - 1
            });
        self.open_entry(index)
    }

    pub fn open_entry(&mut self, index: usize) -> Result<(), String> {
        let entry = self
            .entries
            .get(index)
            .cloned()
            .ok_or_else(|| format!("entry {index} not found"))?;
        let book = match open_book(&entry.path) {
            Ok(book) => book,
            Err(err) => {
                let msg = self.tf(
                    "error.open_book",
                    &[&entry.path.display().to_string(), &err.to_string()],
                );
                self.message = Some(msg.clone());
                return Err(msg);
            }
        };
        let document = self
            .engine
            .paginate(&book, &self.config.layout)
            .map_err(|err| err.to_string())?;
        let key = entry.path.to_string_lossy().to_string();
        let total = document.page_count();
        let page = self
            .progress
            .get(&key)
            .map(|record| record.page)
            .unwrap_or(1)
            .clamp(1, total);
        self.reader = Some(ReaderState {
            path: entry.path.clone(),
            book,
            document,
            page,
        });
        self.last_read = Some(entry.path.clone());
        self.progress.insert(
            key,
            ProgressRecord {
                page,
                total_pages: total,
            },
        );
        self.screen = Screen::Reader;
        self.page_cache.clear();
        self.page_cache_order.clear();
        self.toc_open = false;
        self.toc_page = 0;
        self.search_open = false;
        self.search_query.clear();
        self.search_highlight = None;
        self.bookmarks_open = false;
        self.bookmarks_page = 0;
        self.highlight_mode = false;
        self.selection_drag = None;
        self.selection_preview = None;
        self.notes_open = false;
        self.notes_page = 0;
        self.note_edit_index = None;
        self.note_buffer.clear();
        self.quick_open = false;
        self.library_filter_open = false;
        self.message = None;
        let _ = self.save_state();
        Ok(())
    }

    pub fn goto_page(&mut self, page: usize) -> Result<(), String> {
        let Some(reader) = self.reader.as_mut() else {
            return Err("no book is open".into());
        };
        let total = reader.document.page_count();
        let next = page.clamp(1, total);
        if next != reader.page {
            self.search_highlight = None;
        }
        reader.page = next;
        let key = reader.path.to_string_lossy().to_string();
        self.progress.insert(
            key,
            ProgressRecord {
                page: reader.page,
                total_pages: total,
            },
        );
        let _ = self.save_state();
        Ok(())
    }

    pub(crate) fn set_page(&mut self, page: usize) {
        let Some(reader) = self.reader.as_mut() else {
            return;
        };
        let total = reader.document.page_count();
        let new_page = page.clamp(1, total);
        if new_page == reader.page {
            return;
        }
        reader.page = new_page;
        self.search_highlight = None;
        let key = reader.path.to_string_lossy().to_string();
        self.progress.insert(
            key,
            ProgressRecord {
                page: new_page,
                total_pages: total,
            },
        );
        let _ = self.save_state();
    }

    pub(crate) fn apply_reading_profile(&mut self, profile: ReadingProfile) -> bool {
        let Some((size, margin, line_height, paragraph_gap, margin_top, margin_bottom)) =
            profile.preset()
        else {
            return false;
        };
        if self.settings.reading_profile == profile
            && (self.settings.font_size - size).abs() < f32::EPSILON
            && (self.settings.margin - margin).abs() < f32::EPSILON
            && (self.settings.line_height - line_height).abs() < f32::EPSILON
            && (self.settings.paragraph_gap - paragraph_gap).abs() < f32::EPSILON
            && (self.settings.margin_top - margin_top).abs() < f32::EPSILON
            && (self.settings.margin_bottom - margin_bottom).abs() < f32::EPSILON
        {
            return false;
        }
        self.settings.reading_profile = profile;
        self.settings.font_size = size;
        self.settings.margin = margin;
        self.settings.line_height = line_height;
        self.settings.paragraph_gap = paragraph_gap;
        self.settings.margin_top = margin_top;
        self.settings.margin_bottom = margin_bottom;
        self.apply_reading_settings();
        true
    }

    pub fn apply_reading_settings(&mut self) {
        self.config.layout.body_size = self.settings.font_size;
        self.config.layout.margin_left = self.settings.margin;
        self.config.layout.margin_right = self.settings.margin;
        self.config.layout.margin_top = self.settings.margin_top;
        self.config.layout.margin_bottom = self.settings.margin_bottom;
        self.config.layout.line_height = self.settings.line_height;
        self.config.layout.paragraph_gap = self.settings.paragraph_gap;
        self.config.layout.font_family = self.settings.font_family;
        self.config.layout.justify_text = self.settings.justify_text;
        self.config.layout.paragraph_indent = self.settings.paragraph_indent;
        let _ = self.save_settings();
        let Some(mut reader) = self.reader.take() else {
            return;
        };
        self.search_highlight = None;
        let old_page = reader.page;
        let anchor = reader.document.first_block_on_page(old_page).unwrap_or(0);
        if let Ok(document) = self.engine.paginate(&reader.book, &self.config.layout) {
            let total = document.page_count();
            let page = document.page_for_block(anchor).clamp(1, total);
            reader.document = document;
            reader.page = page;
            self.page_cache.clear();
            self.page_cache_order.clear();
            let key = reader.path.to_string_lossy().to_string();
            self.progress.insert(
                key,
                ProgressRecord {
                    page,
                    total_pages: total,
                },
            );
        }
        self.reader = Some(reader);
        let _ = self.save_state();
    }
}
