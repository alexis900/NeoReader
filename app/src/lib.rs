//! Standalone NeoReader application UI (v0.9.0).
//!
//! Independent from KOReader: own screen state, own library scan, own
//! persistence, own UI painted with `neoreader-engine` primitives.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::UNIX_EPOCH;

use neoreader_engine::{
    open_book, read_book_cover, read_book_metadata, Bitmap, Book, Engine, FontFamily,
    HighlightRange, ImageData, LayoutConfig, PagedBook, ENGINE_VERSION,
};

pub mod i18n;
pub mod icons;
pub mod platform;

use crate::i18n::Language;
use crate::icons::Icon;
use crate::platform::diag::DiagStatus;
use crate::platform::light::LightStatus;
use crate::platform::wifi::{WifiNetwork, WifiStatus};

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub library_dir: PathBuf,
    pub data_dir: PathBuf,
    pub layout: LayoutConfig,
}

impl AppConfig {
    pub fn new(library_dir: impl Into<PathBuf>, data_dir: impl Into<PathBuf>) -> Self {
        Self {
            library_dir: library_dir.into(),
            data_dir: data_dir.into(),
            layout: LayoutConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Home,
    Library,
    Reader,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsSection {
    General,
    Reading,
    Network,
    System,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsSubpage {
    Library,
    Info,
    Text,
    Wifi,
    WifiNetworks,
    WifiPassword,
    Ssh,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum KeyboardLayout {
    #[default]
    Es,
    En,
}

impl KeyboardLayout {
    fn code(self) -> &'static str {
        match self {
            KeyboardLayout::Es => "es",
            KeyboardLayout::En => "en",
        }
    }

    fn from_code(code: &str) -> Self {
        if code.trim().eq_ignore_ascii_case("en") {
            KeyboardLayout::En
        } else {
            KeyboardLayout::Es
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RefreshMode {
    #[default]
    Auto,
    Full,
    Partial,
}

impl RefreshMode {
    fn code(self) -> &'static str {
        match self {
            RefreshMode::Auto => "auto",
            RefreshMode::Full => "full",
            RefreshMode::Partial => "partial",
        }
    }

    fn from_code(code: &str) -> Self {
        match code.trim().to_ascii_lowercase().as_str() {
            "full" => RefreshMode::Full,
            "partial" => RefreshMode::Partial,
            _ => RefreshMode::Auto,
        }
    }

    fn next(self) -> Self {
        match self {
            RefreshMode::Auto => RefreshMode::Full,
            RefreshMode::Full => RefreshMode::Partial,
            RefreshMode::Partial => RefreshMode::Auto,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ReadingProfile {
    Compact,
    #[default]
    Normal,
    Large,
    Custom,
}

impl ReadingProfile {
    fn code(self) -> &'static str {
        match self {
            ReadingProfile::Compact => "compact",
            ReadingProfile::Normal => "normal",
            ReadingProfile::Large => "large",
            ReadingProfile::Custom => "custom",
        }
    }

    fn from_code(code: &str) -> Self {
        match code.trim().to_ascii_lowercase().as_str() {
            "compact" => ReadingProfile::Compact,
            "large" => ReadingProfile::Large,
            "custom" => ReadingProfile::Custom,
            _ => ReadingProfile::Normal,
        }
    }

    fn preset(self) -> Option<(f32, f32, f32, f32)> {
        match self {
            ReadingProfile::Compact => Some((32.0, 48.0, 1.30, 0.35)),
            ReadingProfile::Normal => Some((38.0, 72.0, 1.45, 0.50)),
            ReadingProfile::Large => Some((46.0, 84.0, 1.60, 0.65)),
            ReadingProfile::Custom => None,
        }
    }
}

fn font_family_code(family: FontFamily) -> &'static str {
    match family {
        FontFamily::Sans => "sans",
        FontFamily::Serif => "serif",
        FontFamily::Mono => "mono",
    }
}

fn font_family_from_code(code: &str) -> FontFamily {
    match code.trim().to_ascii_lowercase().as_str() {
        "serif" => FontFamily::Serif,
        "mono" => FontFamily::Mono,
        _ => FontFamily::Sans,
    }
}

fn font_family_label(lang: Language, family: FontFamily) -> String {
    let key = match family {
        FontFamily::Sans => "settings.font_sans",
        FontFamily::Serif => "settings.font_serif",
        FontFamily::Mono => "settings.font_mono",
    };
    i18n::tr(lang, key).to_string()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LibrarySort {
    #[default]
    Title,
    Author,
    Progress,
    Date,
}

impl LibrarySort {
    fn code(self) -> &'static str {
        match self {
            LibrarySort::Title => "title",
            LibrarySort::Author => "author",
            LibrarySort::Progress => "progress",
            LibrarySort::Date => "date",
        }
    }

    fn from_code(code: &str) -> Self {
        match code.trim().to_ascii_lowercase().as_str() {
            "author" => LibrarySort::Author,
            "progress" => LibrarySort::Progress,
            "date" => LibrarySort::Date,
            _ => LibrarySort::Title,
        }
    }

    fn next(self) -> Self {
        match self {
            LibrarySort::Title => LibrarySort::Author,
            LibrarySort::Author => LibrarySort::Progress,
            LibrarySort::Progress => LibrarySort::Date,
            LibrarySort::Date => LibrarySort::Title,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LibraryView {
    #[default]
    List,
    Grid,
}

impl LibraryView {
    fn code(self) -> &'static str {
        match self {
            LibraryView::List => "list",
            LibraryView::Grid => "grid",
        }
    }

    fn from_code(code: &str) -> Self {
        if code.trim().eq_ignore_ascii_case("grid") {
            LibraryView::Grid
        } else {
            LibraryView::List
        }
    }

    fn next(self) -> Self {
        match self {
            LibraryView::List => LibraryView::Grid,
            LibraryView::Grid => LibraryView::List,
        }
    }
}

fn library_sort_label(lang: Language, sort: LibrarySort) -> String {
    let key = match sort {
        LibrarySort::Title => "library.sort_title",
        LibrarySort::Author => "library.sort_author",
        LibrarySort::Progress => "library.sort_progress",
        LibrarySort::Date => "library.sort_date",
    };
    i18n::tr(lang, key).to_string()
}

fn library_view_label(lang: Language, view: LibraryView) -> String {
    let key = match view {
        LibraryView::List => "library.view_list",
        LibraryView::Grid => "library.view_grid",
    };
    i18n::tr(lang, key).to_string()
}

fn reading_profile_label(lang: Language, profile: ReadingProfile) -> String {
    let key = match profile {
        ReadingProfile::Compact => "settings.profile_compact",
        ReadingProfile::Normal => "settings.profile_normal",
        ReadingProfile::Large => "settings.profile_large",
        ReadingProfile::Custom => "settings.profile_custom",
    };
    i18n::tr(lang, key).to_string()
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AppSettings {
    pub autostart: bool,
    pub night_mode: bool,
    pub ssh_server: bool,
    pub sleep_timeout_minutes: u32,
    pub invert_touch_zones: bool,
    pub language: Language,
    pub font_size: f32,
    pub margin: f32,
    pub line_height: f32,
    pub keyboard_layout: KeyboardLayout,
    pub refresh_mode: RefreshMode,
    pub reading_profile: ReadingProfile,
    pub font_family: FontFamily,
    pub justify_text: bool,
    pub paragraph_indent: f32,
    pub paragraph_gap: f32,
    pub library_sort: LibrarySort,
    pub library_view: LibraryView,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            autostart: true,
            night_mode: false,
            ssh_server: true,
            sleep_timeout_minutes: 5,
            invert_touch_zones: false,
            language: Language::Es,
            font_size: 38.0,
            margin: 72.0,
            line_height: 1.45,
            keyboard_layout: KeyboardLayout::Es,
            refresh_mode: RefreshMode::Auto,
            reading_profile: ReadingProfile::Normal,
            font_family: FontFamily::Sans,
            justify_text: false,
            paragraph_indent: 0.0,
            paragraph_gap: 0.5,
            library_sort: LibrarySort::Title,
            library_view: LibraryView::List,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibraryEntry {
    pub path: PathBuf,
    pub title: String,
    pub author: Option<String>,
    pub format: String,
    pub modified: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Rect {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

impl Rect {
    fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
}

#[derive(Debug, Clone)]
enum Action {
    OpenPath(PathBuf),
    OpenLibrary,
    OpenEntry(usize),
    LibraryPage(usize),
    CycleLibrarySort,
    ToggleLibraryView,
    OpenLibraryFilter,
    CloseLibraryFilter,
    HomeCarouselPrev,
    HomeCarouselNext,
    BackHome,
    BackLibrary,
    OpenSettings,
    ToggleAutostart,
    ToggleNightMode,
    ToggleSshServer,
    SelectSettingsSection(SettingsSection),
    OpenSubpage(SettingsSubpage),
    BackToRoot,
    ToggleWifi,
    RefreshWifi,
    OpenWifiNetworks,
    ScanWifi,
    SelectWifiNetwork(usize),
    WifiPagePrev,
    WifiPageNext,
    BackToWifi,
    BackToWifiNetworks,
    SetLightLevel(u8),
    CycleSleepTimeout,
    SleepNow,
    ToggleTouchZones,
    RescanLibrary,
    RefreshDiagnostics,
    ToggleLanguage,
    OpenToc,
    CloseToc,
    GotoTocEntry(usize),
    TocPagePrev,
    TocPageNext,
    OpenSearch,
    CloseSearch,
    SearchKey(char),
    SearchBackspace,
    SearchClear,
    GotoSearchHit {
        block_index: usize,
        char_start: usize,
        char_end: usize,
    },
    SetKeyboardLayout(KeyboardLayout),
    ToggleKeyboardShift,
    ToggleKeyboardSymbols,
    SearchSubmit,
    ToggleBookmark,
    OpenBookmarks,
    CloseBookmarks,
    OpenNotes,
    CloseNotes,
    GotoHighlight(usize),
    RemoveHighlight(usize),
    EditHighlightNote(usize),
    CancelNoteEdit,
    NotesPagePrev,
    NotesPageNext,
    GotoBookmark(usize),
    RemoveBookmark(usize),
    BookmarksPagePrev,
    BookmarksPageNext,
    JumpPercent(u32),
    ToggleHighlightMode,
    CycleRefreshMode,
    OpenQuickSettings,
    CloseQuickSettings,
    CycleReadingProfile,
    FontDown,
    FontUp,
    MarginDown,
    MarginUp,
    LineHeightDown,
    LineHeightUp,
    SelectReadingProfile(ReadingProfile),
    SelectFontFamily(FontFamily),
    ToggleJustifyText,
    CycleParagraphIndent,
    CycleParagraphGap,
    ExitToKindle,
    PrevPage,
    NextPage,
}

#[derive(Debug, Clone)]
struct HitTarget {
    rect: Rect,
    action: Action,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct BookmarkPosition {
    pub block_index: usize,
    pub char_index: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WifiConnectRequest {
    pub ssid: String,
    pub password: Option<String>,
    pub open: bool,
    pub known: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextHighlight {
    pub block_index: usize,
    pub char_start: usize,
    pub char_end: usize,
    pub note: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SelectionDrag {
    block_index: usize,
    anchor: usize,
    focus: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SearchHighlight {
    block_index: usize,
    char_start: usize,
    char_end: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProgressRecord {
    pub page: usize,
    pub total_pages: usize,
}

#[derive(Debug, Clone)]
pub struct ReaderState {
    pub path: PathBuf,
    pub book: Book,
    pub document: PagedBook,
    pub page: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct RefreshSignature {
    screen: Screen,
    sleeping: bool,
    overlay: u8,
    reader: Option<(PathBuf, usize)>,
}

pub struct App {
    config: AppConfig,
    engine: Engine,
    screen: Screen,
    entries: Vec<LibraryEntry>,
    progress: HashMap<String, ProgressRecord>,
    bookmarks: HashMap<String, Vec<BookmarkPosition>>,
    highlights: HashMap<String, Vec<TextHighlight>>,
    last_read: Option<PathBuf>,
    reader: Option<ReaderState>,
    library_page: usize,
    library_filter: String,
    library_filter_open: bool,
    cover_cache: HashMap<PathBuf, Option<Rc<ImageData>>>,
    home_carousel_page: usize,
    hit_targets: Vec<HitTarget>,
    settings: AppSettings,
    settings_section: SettingsSection,
    subpage: Option<SettingsSubpage>,
    wifi_status: WifiStatus,
    wifi_change: Option<bool>,
    wifi_networks: Vec<WifiNetwork>,
    wifi_scan_page: usize,
    wifi_target_ssid: Option<String>,
    wifi_password: String,
    wifi_message: Option<String>,
    wifi_connect_request: Option<WifiConnectRequest>,
    light_status: LightStatus,
    light_change: Option<u8>,
    diag: DiagStatus,
    sleeping: bool,
    toc_open: bool,
    toc_page: usize,
    search_open: bool,
    search_query: String,
    search_highlight: Option<SearchHighlight>,
    bookmarks_open: bool,
    bookmarks_page: usize,
    highlight_mode: bool,
    selection_drag: Option<SelectionDrag>,
    selection_preview: Option<HighlightRange>,
    notes_open: bool,
    notes_page: usize,
    note_edit_index: Option<usize>,
    note_buffer: String,
    quick_open: bool,
    keyboard_shift: bool,
    keyboard_symbols: bool,
    exit_requested: bool,
    page_cache: HashMap<usize, Bitmap>,
    page_cache_order: Vec<usize>,
    page_cache_hits: u64,
    page_cache_misses: u64,
    last_refresh_signature: Option<RefreshSignature>,
    last_refresh_full: bool,
    partial_refresh_streak: u32,
    partial_next: bool,
    pub message: Option<String>,
}

const MARGIN: i32 = 72;
const PAGE_W: i32 = 1236;
const PAGE_H: i32 = 1648;
const LIBRARY_PER_PAGE: usize = 5;
const LIBRARY_GRID_PER_PAGE: usize = 9;
const HOME_CAROUSEL_PER_PAGE: usize = 3;
const PAGE_CACHE_CAPACITY: usize = 8;
const AUTO_FULL_REFRESH_EVERY: u32 = 8;
const TOC_PER_PAGE: usize = 7;
const BOOKMARKS_PER_PAGE: usize = 7;
const NOTES_PER_PAGE: usize = 5;
const WIFI_NETWORKS_PER_PAGE: usize = 5;

impl App {
    pub fn new(mut config: AppConfig) -> Result<Self, String> {
        let settings = load_settings(&config.data_dir);
        let defaults = LayoutConfig::default();
        if (config.layout.body_size - defaults.body_size).abs() < f32::EPSILON {
            config.layout.body_size = settings.font_size;
        }
        if (config.layout.margin_left - defaults.margin_left).abs() < f32::EPSILON {
            config.layout.margin_left = settings.margin;
            config.layout.margin_right = settings.margin;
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
            wifi_status,
            wifi_change: None,
            wifi_networks: Vec::new(),
            wifi_scan_page: 0,
            wifi_target_ssid: None,
            wifi_password: String::new(),
            wifi_message: None,
            wifi_connect_request: None,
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
            message: None,
        })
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

    fn t(&self, key: &'static str) -> &'static str {
        i18n::tr(self.settings.language, key)
    }

    fn tf(&self, key: &'static str, args: &[&str]) -> String {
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
            Err(_) => {
                self.wifi_message = Some(self.tf("error.wifi_connect", &[ssid]));
            }
        }
    }

    fn scan_wifi_networks(&mut self) {
        self.refresh_wifi();
        self.wifi_message = None;
        if !self.wifi_status.enabled {
            self.wifi_networks.clear();
            return;
        }
        match platform::wifi::scan_networks() {
            Ok(list) => {
                self.wifi_networks = list;
                self.wifi_scan_page = 0;
                if self.wifi_networks.is_empty() {
                    self.wifi_message = Some(self.t("settings.wifi_no_networks").to_string());
                }
            }
            Err(_) => {
                self.wifi_networks.clear();
                self.wifi_message = Some(self.t("settings.wifi_no_networks").to_string());
            }
        }
    }

    pub fn refresh_wifi(&mut self) {
        self.wifi_status = platform::wifi::status();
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

    fn set_page(&mut self, page: usize) {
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

    fn apply_reading_profile(&mut self, profile: ReadingProfile) -> bool {
        let Some((size, margin, line_height, paragraph_gap)) = profile.preset() else {
            return false;
        };
        if self.settings.reading_profile == profile
            && (self.settings.font_size - size).abs() < f32::EPSILON
            && (self.settings.margin - margin).abs() < f32::EPSILON
            && (self.settings.line_height - line_height).abs() < f32::EPSILON
            && (self.settings.paragraph_gap - paragraph_gap).abs() < f32::EPSILON
        {
            return false;
        }
        self.settings.reading_profile = profile;
        self.settings.font_size = size;
        self.settings.margin = margin;
        self.settings.line_height = line_height;
        self.settings.paragraph_gap = paragraph_gap;
        self.apply_reading_settings();
        true
    }

    pub fn apply_reading_settings(&mut self) {
        self.config.layout.body_size = self.settings.font_size;
        self.config.layout.margin_left = self.settings.margin;
        self.config.layout.margin_right = self.settings.margin;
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

    fn toc_total_pages(&self) -> usize {
        self.reader
            .as_ref()
            .map(|reader| reader.book.toc.len().div_ceil(TOC_PER_PAGE).max(1))
            .unwrap_or(1)
    }

    fn bookmark_total_pages(&self) -> usize {
        self.reader
            .as_ref()
            .map(|reader| {
                let key = reader.path.to_string_lossy().to_string();
                self.bookmarks
                    .get(&key)
                    .map(|list| list.len().div_ceil(BOOKMARKS_PER_PAGE).max(1))
                    .unwrap_or(1)
            })
            .unwrap_or(1)
    }

    fn current_bookmark(&self) -> Option<BookmarkPosition> {
        let reader = self.reader.as_ref()?;
        let (block_index, char_index) = reader.document.first_position_on_page(reader.page)?;
        Some(BookmarkPosition {
            block_index,
            char_index,
        })
    }

    fn current_page_is_bookmarked(&self) -> bool {
        let Some(reader) = self.reader.as_ref() else {
            return false;
        };
        let Some(position) = self.current_bookmark() else {
            return false;
        };
        let key = reader.path.to_string_lossy().to_string();
        self.bookmarks
            .get(&key)
            .is_some_and(|list| list.contains(&position))
    }

    fn highlight_text(&self, highlight: &TextHighlight) -> String {
        let Some(reader) = self.reader.as_ref() else {
            return String::new();
        };
        let Some(block) = reader.book.blocks.get(highlight.block_index) else {
            return String::new();
        };
        let chars: Vec<char> = block.text.chars().collect();
        let start = highlight.char_start.min(chars.len());
        let end = highlight.char_end.min(chars.len()).max(start);
        let mut text: String = chars[start..end].iter().collect();
        text = text.replace('\n', " ");
        text.trim().to_string()
    }

    fn notes_total_pages(&self) -> usize {
        self.reader
            .as_ref()
            .map(|reader| {
                let key = reader.path.to_string_lossy().to_string();
                self.highlights
                    .get(&key)
                    .map(|list| list.len().div_ceil(NOTES_PER_PAGE).max(1))
                    .unwrap_or(1)
            })
            .unwrap_or(1)
    }

    fn text_cursor_at(&self, x: i32, y: i32) -> Option<(usize, usize)> {
        let reader = self.reader.as_ref()?;
        let page = reader.document.pages.get(reader.page.saturating_sub(1))?;
        let config = &reader.document.config;
        let local_y = y as f32 - config.margin_top;
        let mut best_line = None;
        let mut best_distance = f32::MAX;
        for line in &page.lines {
            if line.glyphs.is_empty() || line.block_index >= reader.book.blocks.len() {
                continue;
            }
            let distance = (local_y - line.baseline).abs();
            if distance <= line.font_size * 0.95 && distance < best_distance {
                best_distance = distance;
                best_line = Some(line);
            }
        }
        let line = best_line?;
        let local_x = x as f32 - config.margin_left;
        if local_x < -20.0 || local_x > config.content_width() + 20.0 {
            return None;
        }
        let mut boundary = line.glyphs[0].source_index;
        for (index, glyph) in line.glyphs.iter().enumerate() {
            let approx = line.font_size * 0.55;
            let width = match line.glyphs.get(index + 1) {
                Some(next) if next.x - glyph.x < line.font_size * 1.3 && next.x > glyph.x => {
                    next.x - glyph.x
                }
                _ => approx,
            };
            if local_x < glyph.x - 1.0 || local_x < glyph.x + width * 0.5 {
                boundary = glyph.source_index;
                break;
            }
            boundary = glyph.source_index + 1;
            if local_x <= glyph.x + width + 1.0 {
                break;
            }
        }
        Some((line.block_index, boundary))
    }

    fn snapped_range(
        &self,
        block_index: usize,
        anchor: usize,
        focus: usize,
    ) -> Option<HighlightRange> {
        let reader = self.reader.as_ref()?;
        let text = &reader.book.blocks.get(block_index)?.text;
        let chars: Vec<char> = text.chars().collect();
        if chars.is_empty() {
            return None;
        }
        let (mut start, mut end) = if anchor <= focus {
            (anchor.min(chars.len()), focus.min(chars.len()))
        } else {
            (focus.min(chars.len()), anchor.min(chars.len()))
        };
        if start == end {
            if start < chars.len() {
                end = start + 1;
            } else if start > 0 {
                start -= 1;
            } else {
                return None;
            }
        }
        while start < end && chars[start].is_whitespace() {
            start += 1;
        }
        while end > start && chars[end - 1].is_whitespace() {
            end -= 1;
        }
        if start >= end {
            return None;
        }
        while start > 0 && !chars[start - 1].is_whitespace() {
            start -= 1;
        }
        while end < chars.len() && !chars[end].is_whitespace() {
            end += 1;
        }
        Some(HighlightRange {
            block_index,
            char_start: start,
            char_end: end,
        })
    }

    fn current_selection_range(&self) -> Option<HighlightRange> {
        let drag = self.selection_drag?;
        self.snapped_range(drag.block_index, drag.anchor, drag.focus)
    }

    fn add_text_highlight(&mut self, range: HighlightRange) -> bool {
        let Some(reader) = self.reader.as_ref() else {
            return false;
        };
        let key = reader.path.to_string_lossy().to_string();
        let list = self.highlights.entry(key).or_default();
        let highlight = TextHighlight {
            block_index: range.block_index,
            char_start: range.char_start,
            char_end: range.char_end,
            note: String::new(),
        };
        if list.contains(&highlight) {
            return false;
        }
        list.push(highlight);
        list.sort_by_key(|item| (item.block_index, item.char_start, item.char_end));
        let _ = self.save_highlights();
        true
    }

    fn cover_for(&mut self, path: &Path) -> Option<Rc<ImageData>> {
        if let Some(cached) = self.cover_cache.get(path) {
            return cached.clone();
        }
        let cover = read_book_cover(path).map(Rc::new);
        self.cover_cache.insert(path.to_path_buf(), cover.clone());
        cover
    }

    fn library_visible_indices(&self) -> Vec<usize> {
        let filter = self.library_filter.trim().to_lowercase();
        let mut indices: Vec<usize> = self
            .entries
            .iter()
            .enumerate()
            .filter(|(_, entry)| {
                if filter.is_empty() {
                    return true;
                }
                entry.title.to_lowercase().contains(&filter)
                    || entry
                        .author
                        .as_deref()
                        .unwrap_or("")
                        .to_lowercase()
                        .contains(&filter)
                    || entry.format.to_lowercase().contains(&filter)
            })
            .map(|(index, _)| index)
            .collect();
        let entries = &self.entries;
        let progress = &self.progress;
        match self.settings.library_sort {
            LibrarySort::Title => indices.sort_by(|a, b| {
                entries[*a]
                    .title
                    .to_lowercase()
                    .cmp(&entries[*b].title.to_lowercase())
                    .then_with(|| entries[*a].path.cmp(&entries[*b].path))
            }),
            LibrarySort::Author => indices.sort_by(|a, b| {
                entries[*a]
                    .author
                    .as_deref()
                    .unwrap_or("")
                    .to_lowercase()
                    .cmp(&entries[*b].author.as_deref().unwrap_or("").to_lowercase())
                    .then_with(|| {
                        entries[*a]
                            .title
                            .to_lowercase()
                            .cmp(&entries[*b].title.to_lowercase())
                    })
            }),
            LibrarySort::Progress => indices.sort_by(|a, b| {
                let pa = progress
                    .get(&entries[*a].path.to_string_lossy().to_string())
                    .map(|record| percent(record.page, record.total_pages))
                    .unwrap_or(0);
                let pb = progress
                    .get(&entries[*b].path.to_string_lossy().to_string())
                    .map(|record| percent(record.page, record.total_pages))
                    .unwrap_or(0);
                pb.cmp(&pa).then_with(|| {
                    entries[*a]
                        .title
                        .to_lowercase()
                        .cmp(&entries[*b].title.to_lowercase())
                })
            }),
            LibrarySort::Date => indices.sort_by(|a, b| {
                entries[*b]
                    .modified
                    .cmp(&entries[*a].modified)
                    .then_with(|| {
                        entries[*a]
                            .title
                            .to_lowercase()
                            .cmp(&entries[*b].title.to_lowercase())
                    })
            }),
        }
        indices
    }

    fn library_per_page(&self) -> usize {
        match self.settings.library_view {
            LibraryView::List => LIBRARY_PER_PAGE,
            LibraryView::Grid => LIBRARY_GRID_PER_PAGE,
        }
    }

    fn draw_image_fit(&self, bitmap: &mut Bitmap, image: &ImageData, target: Rect) {
        if image.width == 0
            || image.height == 0
            || image.gray.len() < image.width as usize * image.height as usize
            || target.w <= 0
            || target.h <= 0
        {
            return;
        }
        let scale =
            (target.w as f32 / image.width as f32).min(target.h as f32 / image.height as f32);
        let draw_w = ((image.width as f32 * scale).round() as u32).max(1);
        let draw_h = ((image.height as f32 * scale).round() as u32).max(1);
        let offset_x = target.x + (target.w - draw_w as i32) / 2;
        let offset_y = target.y + (target.h - draw_h as i32) / 2;
        for y in 0..draw_h {
            let sy = ((y as u64 * image.height as u64) / draw_h as u64) as usize;
            let py = offset_y + y as i32;
            if py < 0 || py >= bitmap.height as i32 {
                continue;
            }
            for x in 0..draw_w {
                let sx = ((x as u64 * image.width as u64) / draw_w as u64) as usize;
                let px = offset_x + x as i32;
                if px < 0 || px >= bitmap.width as i32 {
                    continue;
                }
                bitmap.pixels[py as usize * bitmap.width as usize + px as usize] =
                    image.gray[sy * image.width as usize + sx];
            }
        }
    }

    fn draw_cover_art(
        &self,
        bitmap: &mut Bitmap,
        rect: Rect,
        title: &str,
        format: &str,
        cover: Option<&ImageData>,
    ) {
        self.draw_frame(bitmap, rect, 2, 0);
        if let Some(image) = cover {
            let inner = Rect {
                x: rect.x + 4,
                y: rect.y + 4,
                w: (rect.w - 8).max(1),
                h: (rect.h - 8).max(1),
            };
            self.draw_image_fit(bitmap, image, inner);
            return;
        }
        let large = rect.w >= 180;
        let lomo_w = if large { 12 } else { 10 };
        let content_x = rect.x + if large { 12 } else { 10 };
        bitmap.fill_rect(content_x, rect.y + 2, lomo_w as u32, (rect.h - 4) as u32, 0);
        let icon_size = if large { 36 } else { 28 };
        let icon_x = rect.x + if large { 38 } else { 30 };
        let icon_y = rect.y + if large { 14 } else { 12 };
        icons::draw(bitmap, Icon::File, icon_x, icon_y, icon_size, 0);
        let text_x = rect.x + if large { 38 } else { 30 };
        let text_w = (rect.w - if large { 64 } else { 46 }) as f32;
        let font_size = if large { 20.0 } else { 18.0 };
        let max_lines = if large { 4 } else { 3 };
        let start_y = rect.y + if large { 80 } else { 64 };
        let step = if large { 26 } else { 24 };
        let cover_lines = self.wrap_text_lines(title, text_w, font_size, true, max_lines);
        for (line_index, line) in cover_lines.iter().enumerate() {
            self.draw_text(
                bitmap,
                line,
                text_x,
                start_y + line_index as i32 * step,
                font_size,
                true,
                0,
            );
        }
        let format = self.truncate_text(format, text_w, 18.0, true);
        self.draw_text(
            bitmap,
            &format,
            text_x,
            rect.y + rect.h - if large { 16 } else { 14 },
            18.0,
            true,
            0,
        );
    }

    fn save_bookmarks(&self) -> std::io::Result<()> {
        fs::create_dir_all(&self.config.data_dir)?;
        let mut entries: Vec<_> = self.bookmarks.iter().collect();
        entries.sort_by(|a, b| a.0.cmp(b.0));
        let mut out = String::new();
        for (path, list) in entries {
            let mut sorted = list.clone();
            sorted.sort();
            sorted.dedup();
            for bookmark in sorted {
                out.push_str(&format!(
                    "{}\t{}\t{}\n",
                    path, bookmark.block_index, bookmark.char_index
                ));
            }
        }
        fs::write(self.config.data_dir.join("bookmarks.tsv"), out)
    }

    fn save_highlights(&self) -> std::io::Result<()> {
        fs::create_dir_all(&self.config.data_dir)?;
        let mut entries: Vec<_> = self.highlights.iter().collect();
        entries.sort_by(|a, b| a.0.cmp(b.0));
        let mut out = String::new();
        for (path, list) in entries {
            let mut sorted = list.clone();
            sorted.sort_by_key(|h| (h.block_index, h.char_start, h.char_end));
            for highlight in sorted {
                let note = highlight.note.replace(['\t', '\n', '\r'], " ");
                out.push_str(&format!(
                    "{}\t{}\t{}\t{}\t{}\n",
                    path, highlight.block_index, highlight.char_start, highlight.char_end, note
                ));
            }
        }
        fs::write(self.config.data_dir.join("highlights.tsv"), out)
    }

    fn save_state(&self) -> std::io::Result<()> {
        fs::create_dir_all(&self.config.data_dir)?;
        let mut entries: Vec<_> = self.progress.iter().collect();
        entries.sort_by(|a, b| a.0.cmp(b.0));
        let mut out = String::new();
        for (path, record) in entries {
            out.push_str(&format!(
                "{}\t{}\t{}\n",
                path, record.page, record.total_pages
            ));
        }
        fs::write(self.config.data_dir.join("progress.tsv"), out)?;
        if let Some(last) = &self.last_read {
            fs::write(
                self.config.data_dir.join("last_read.txt"),
                last.to_string_lossy().as_bytes(),
            )?;
        }
        Ok(())
    }

    fn save_settings(&self) -> std::io::Result<()> {
        fs::create_dir_all(&self.config.data_dir)?;
        let out = format!(
            "autostart\t{}\nnight_mode\t{}\nssh_server\t{}\nsleep_timeout\t{}\ntouch_zones\t{}\nlanguage\t{}\nfont_size\t{:.1}\nmargin\t{:.1}\nline_height\t{:.2}\nkeyboard_layout\t{}\nrefresh_mode\t{}\nreading_profile\t{}\nfont_family\t{}\njustify_text\t{}\nparagraph_indent\t{:.1}\nparagraph_gap\t{:.2}\nlibrary_sort\t{}\nlibrary_view\t{}\n",
            bool_flag(self.settings.autostart),
            bool_flag(self.settings.night_mode),
            bool_flag(self.settings.ssh_server),
            self.settings.sleep_timeout_minutes,
            if self.settings.invert_touch_zones {
                "inverted"
            } else {
                "standard"
            },
            self.settings.language.code(),
            self.settings.font_size,
            self.settings.margin,
            self.settings.line_height,
            self.settings.keyboard_layout.code(),
            self.settings.refresh_mode.code(),
            self.settings.reading_profile.code(),
            font_family_code(self.settings.font_family),
            bool_flag(self.settings.justify_text),
            self.settings.paragraph_indent,
            self.settings.paragraph_gap,
            self.settings.library_sort.code(),
            self.settings.library_view.code()
        );
        fs::write(self.config.data_dir.join("settings.tsv"), out)
    }

    /// Handle a tap in screen coordinates. Returns true if the UI changed.
    pub fn tap(&mut self, x: i32, y: i32) -> bool {
        if self.highlight_mode && self.reader.is_some() {
            if let Some(range) = self.current_selection_range() {
                self.selection_drag = None;
                self.selection_preview = None;
                return self.add_text_highlight(range);
            }
            if let Some((block_index, cursor)) = self.text_cursor_at(x, y) {
                if let Some(range) = self.snapped_range(block_index, cursor, cursor) {
                    self.selection_drag = None;
                    self.selection_preview = None;
                    return self.add_text_highlight(range);
                }
            }
        }
        let Some(target) = self
            .hit_targets
            .iter()
            .rev()
            .find(|target| target.rect.contains(x, y))
            .cloned()
        else {
            return false;
        };
        match target.action {
            Action::OpenPath(path) => {
                let before = self.screen;
                let _ = self.open_path(&path);
                self.screen != before || self.reader.is_some()
            }
            Action::OpenLibrary => {
                self.screen = Screen::Library;
                self.library_page = 0;
                self.library_filter_open = false;
                true
            }
            Action::OpenEntry(index) => {
                let before = self.screen;
                let _ = self.open_entry(index);
                self.screen != before || self.reader.is_some()
            }
            Action::LibraryPage(page) => {
                self.library_page = page;
                true
            }
            Action::CycleLibrarySort => {
                self.settings.library_sort = self.settings.library_sort.next();
                let _ = self.save_settings();
                self.library_page = 0;
                true
            }
            Action::ToggleLibraryView => {
                self.settings.library_view = self.settings.library_view.next();
                let _ = self.save_settings();
                self.library_page = 0;
                true
            }
            Action::OpenLibraryFilter => {
                if self.screen == Screen::Library {
                    self.library_filter_open = true;
                    self.keyboard_shift = false;
                    self.keyboard_symbols = false;
                    self.library_page = 0;
                    true
                } else {
                    false
                }
            }
            Action::CloseLibraryFilter => {
                if self.library_filter_open {
                    self.library_filter_open = false;
                    self.library_page = 0;
                    true
                } else {
                    false
                }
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
                self.screen = Screen::Library;
                true
            }
            Action::OpenSettings => {
                self.screen = Screen::Settings;
                self.settings_section = SettingsSection::General;
                self.subpage = None;
                true
            }
            Action::ToggleAutostart => {
                self.settings.autostart = !self.settings.autostart;
                let _ = self.save_settings();
                true
            }
            Action::ToggleNightMode => {
                self.settings.night_mode = !self.settings.night_mode;
                let _ = self.save_settings();
                true
            }
            Action::ToggleSshServer => {
                self.settings.ssh_server = !self.settings.ssh_server;
                let _ = self.save_settings();
                true
            }
            Action::SelectSettingsSection(section) => {
                let changed = self.settings_section != section || self.subpage.is_some();
                self.settings_section = section;
                self.subpage = None;
                changed
            }
            Action::OpenSubpage(page) => {
                self.subpage = Some(page);
                if page == SettingsSubpage::Wifi {
                    self.wifi_status = platform::wifi::status();
                }
                true
            }
            Action::BackToRoot => {
                if self.subpage.is_some() {
                    self.subpage = None;
                    true
                } else {
                    false
                }
            }
            Action::ToggleWifi => {
                let enabled = !self.wifi_status.enabled;
                self.wifi_status.enabled = enabled;
                if !enabled {
                    self.wifi_status.connected = false;
                }
                self.wifi_change = Some(enabled);
                true
            }
            Action::RefreshWifi => {
                self.wifi_status = platform::wifi::status();
                true
            }
            Action::OpenWifiNetworks => {
                if self.screen == Screen::Settings {
                    self.subpage = Some(SettingsSubpage::WifiNetworks);
                    self.wifi_scan_page = 0;
                    self.keyboard_shift = false;
                    self.keyboard_symbols = false;
                    self.scan_wifi_networks();
                    true
                } else {
                    false
                }
            }
            Action::ScanWifi => {
                self.scan_wifi_networks();
                true
            }
            Action::SelectWifiNetwork(index) => {
                let Some(network) = self.wifi_networks.get(index).cloned() else {
                    return false;
                };
                if !self.wifi_status.enabled {
                    return false;
                }
                self.wifi_message = None;
                if network.secured && !network.known {
                    self.wifi_target_ssid = Some(network.ssid);
                    self.wifi_password.clear();
                    self.subpage = Some(SettingsSubpage::WifiPassword);
                    self.keyboard_shift = false;
                    self.keyboard_symbols = false;
                    true
                } else {
                    self.wifi_connect_request = Some(WifiConnectRequest {
                        ssid: network.ssid,
                        password: None,
                        open: !network.secured,
                        known: network.known,
                    });
                    true
                }
            }
            Action::WifiPagePrev => {
                if self.wifi_scan_page == 0 {
                    return false;
                }
                self.wifi_scan_page -= 1;
                true
            }
            Action::WifiPageNext => {
                let total = self
                    .wifi_networks
                    .len()
                    .div_ceil(WIFI_NETWORKS_PER_PAGE)
                    .max(1);
                if self.wifi_scan_page + 1 >= total {
                    return false;
                }
                self.wifi_scan_page += 1;
                true
            }
            Action::BackToWifi => {
                if self.screen == Screen::Settings {
                    self.subpage = Some(SettingsSubpage::Wifi);
                    self.wifi_message = None;
                    self.refresh_wifi();
                    true
                } else {
                    false
                }
            }
            Action::BackToWifiNetworks => {
                if self.screen == Screen::Settings
                    && self.subpage == Some(SettingsSubpage::WifiPassword)
                {
                    self.subpage = Some(SettingsSubpage::WifiNetworks);
                    self.wifi_message = None;
                    self.wifi_password.clear();
                    self.wifi_target_ssid = None;
                    true
                } else {
                    false
                }
            }
            Action::SetLightLevel(level) => {
                let max = self.light_status.max.max(1);
                let new_level = level.min(max);
                if new_level == self.light_status.level {
                    return false;
                }
                self.light_status.level = new_level;
                self.light_change = Some(new_level);
                self.partial_next = true;
                true
            }
            Action::CycleSleepTimeout => {
                const OPTIONS: [u32; 5] = [0, 1, 5, 15, 30];
                let index = OPTIONS
                    .iter()
                    .position(|minutes| *minutes == self.settings.sleep_timeout_minutes)
                    .unwrap_or(2);
                self.settings.sleep_timeout_minutes = OPTIONS[(index + 1) % OPTIONS.len()];
                let _ = self.save_settings();
                true
            }
            Action::SleepNow => {
                self.sleeping = true;
                true
            }
            Action::ToggleTouchZones => {
                self.settings.invert_touch_zones = !self.settings.invert_touch_zones;
                let _ = self.save_settings();
                true
            }
            Action::RescanLibrary => {
                self.entries = scan_library(&self.config.library_dir);
                self.library_page = 0;
                self.home_carousel_page = 0;
                true
            }
            Action::RefreshDiagnostics => {
                self.refresh_diag();
                true
            }
            Action::ToggleLanguage => {
                self.settings.language = self.settings.language.toggled();
                let _ = self.save_settings();
                true
            }
            Action::OpenToc => {
                if self.reader.is_some() {
                    self.toc_open = true;
                    self.toc_page = 0;
                    self.search_open = false;
                    self.bookmarks_open = false;
                    self.highlight_mode = false;
                    self.search_highlight = None;
                    true
                } else {
                    false
                }
            }
            Action::CloseToc => {
                if self.toc_open {
                    self.toc_open = false;
                    true
                } else {
                    false
                }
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
            Action::OpenSearch => {
                if self.reader.is_some() {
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
                } else {
                    false
                }
            }
            Action::CloseSearch => {
                if self.search_open {
                    self.search_open = false;
                    true
                } else {
                    false
                }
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
                    let Some(ssid) = self.wifi_target_ssid.clone() else {
                        return false;
                    };
                    self.wifi_connect_request = Some(WifiConnectRequest {
                        ssid,
                        password: Some(password),
                        open: false,
                        known: false,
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
            Action::OpenBookmarks => {
                if self.reader.is_some() {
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
                } else {
                    false
                }
            }
            Action::CloseBookmarks => {
                if self.bookmarks_open {
                    self.bookmarks_open = false;
                    true
                } else {
                    false
                }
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
            Action::OpenNotes => {
                if self.reader.is_some() {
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
                } else {
                    false
                }
            }
            Action::CloseNotes => {
                if self.notes_open {
                    self.notes_open = false;
                    self.notes_page = 0;
                    self.note_edit_index = None;
                    self.note_buffer.clear();
                    true
                } else {
                    false
                }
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
            Action::CancelNoteEdit => {
                if self.note_edit_index.take().is_some() {
                    self.note_buffer.clear();
                    true
                } else {
                    false
                }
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
            Action::OpenQuickSettings => {
                if self.reader.is_some() {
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
                } else {
                    false
                }
            }
            Action::CloseQuickSettings => {
                if self.quick_open {
                    self.quick_open = false;
                    true
                } else {
                    false
                }
            }
            Action::CycleReadingProfile => {
                let next = match self.settings.reading_profile {
                    ReadingProfile::Compact => ReadingProfile::Normal,
                    ReadingProfile::Normal => ReadingProfile::Large,
                    ReadingProfile::Large => ReadingProfile::Compact,
                    ReadingProfile::Custom => ReadingProfile::Normal,
                };
                self.apply_reading_profile(next)
            }
            Action::CycleRefreshMode => {
                self.settings.refresh_mode = self.settings.refresh_mode.next();
                let _ = self.save_settings();
                true
            }
            Action::SelectReadingProfile(profile) => self.apply_reading_profile(profile),
            Action::SelectFontFamily(family) => {
                if self.settings.font_family == family {
                    return false;
                }
                self.settings.font_family = family;
                self.apply_reading_settings();
                true
            }
            Action::ToggleJustifyText => {
                self.settings.justify_text = !self.settings.justify_text;
                self.apply_reading_settings();
                true
            }
            Action::CycleParagraphIndent => {
                const OPTIONS: [f32; 3] = [0.0, 1.0, 2.0];
                let index = OPTIONS
                    .iter()
                    .position(|value| (value - self.settings.paragraph_indent).abs() < 0.01)
                    .unwrap_or(0);
                let next = OPTIONS[(index + 1) % OPTIONS.len()];
                if (next - self.settings.paragraph_indent).abs() < 0.01 {
                    return false;
                }
                self.settings.paragraph_indent = next;
                self.settings.reading_profile = ReadingProfile::Custom;
                self.apply_reading_settings();
                true
            }
            Action::CycleParagraphGap => {
                const OPTIONS: [f32; 4] = [0.0, 0.5, 1.0, 1.5];
                let index = OPTIONS
                    .iter()
                    .position(|value| (value - self.settings.paragraph_gap).abs() < 0.02)
                    .unwrap_or(1);
                let next = OPTIONS[(index + 1) % OPTIONS.len()];
                if (next - self.settings.paragraph_gap).abs() < 0.02 {
                    return false;
                }
                self.settings.paragraph_gap = next;
                self.settings.reading_profile = ReadingProfile::Custom;
                self.apply_reading_settings();
                true
            }
            Action::FontDown | Action::FontUp => {
                let delta = if matches!(target.action, Action::FontDown) {
                    -2.0
                } else {
                    2.0
                };
                let next = (self.settings.font_size + delta).clamp(24.0, 64.0);
                if (next - self.settings.font_size).abs() < f32::EPSILON {
                    return false;
                }
                self.settings.font_size = next;
                self.settings.reading_profile = ReadingProfile::Custom;
                self.apply_reading_settings();
                true
            }
            Action::MarginDown | Action::MarginUp => {
                let delta = if matches!(target.action, Action::MarginDown) {
                    -12.0
                } else {
                    12.0
                };
                let next = (self.settings.margin + delta).clamp(24.0, 180.0);
                if (next - self.settings.margin).abs() < f32::EPSILON {
                    return false;
                }
                self.settings.margin = next;
                self.settings.reading_profile = ReadingProfile::Custom;
                self.apply_reading_settings();
                true
            }
            Action::LineHeightDown | Action::LineHeightUp => {
                let delta = if matches!(target.action, Action::LineHeightDown) {
                    -0.1
                } else {
                    0.1
                };
                let next =
                    ((self.settings.line_height + delta).clamp(1.0, 2.4) * 100.0).round() / 100.0;
                if (next - self.settings.line_height).abs() < f32::EPSILON {
                    return false;
                }
                self.settings.line_height = next;
                self.settings.reading_profile = ReadingProfile::Custom;
                self.apply_reading_settings();
                true
            }
            Action::ExitToKindle => {
                self.exit_requested = true;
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
        }
    }

    /// Update an active slider or text selection while a finger is dragged.
    pub fn drag(&mut self, x: i32, y: i32) -> bool {
        let is_slider = self
            .hit_targets
            .iter()
            .rev()
            .find(|target| target.rect.contains(x, y))
            .is_some_and(|target| matches!(target.action, Action::SetLightLevel(_)));
        if is_slider {
            return self.tap(x, y);
        }
        if !self.highlight_mode {
            return false;
        }
        let Some((block_index, cursor)) = self.text_cursor_at(x, y) else {
            return false;
        };
        if let Some(drag) = self.selection_drag.as_mut() {
            if drag.block_index != block_index || drag.focus == cursor {
                return false;
            }
            drag.focus = cursor;
        } else {
            self.selection_drag = Some(SelectionDrag {
                block_index,
                anchor: cursor,
                focus: cursor,
            });
        }
        self.selection_preview = self.current_selection_range();
        self.partial_next = true;
        true
    }

    pub fn render(&mut self) -> Bitmap {
        if self.sleeping {
            self.hit_targets.clear();
            return self.render_sleep_screen();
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

    fn refresh_signature(&self) -> RefreshSignature {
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

    fn update_refresh_plan(&mut self) {
        let current = self.refresh_signature();
        let previous = self.last_refresh_signature.as_ref();
        let force_partial = std::mem::take(&mut self.partial_next);
        let full = if force_partial && self.settings.refresh_mode != RefreshMode::Full {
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
                        !page_turn || self.partial_refresh_streak + 1 >= AUTO_FULL_REFRESH_EVERY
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

    #[allow(clippy::too_many_arguments)]
    fn draw_text(
        &self,
        bitmap: &mut Bitmap,
        text: &str,
        x: i32,
        baseline: i32,
        size: f32,
        bold: bool,
        fg: u8,
    ) -> f32 {
        self.engine
            .draw_text(bitmap, text, x as f32, baseline as f32, size, bold, fg)
    }

    fn draw_text_centered(
        &self,
        bitmap: &mut Bitmap,
        text: &str,
        rect: Rect,
        size: f32,
        bold: bool,
        fg: u8,
    ) {
        let width = self.engine.measure_text(text, size, bold);
        let x = rect.x as f32 + (rect.w as f32 - width) / 2.0;
        let baseline = rect.y as f32 + rect.h as f32 / 2.0 + size * 0.34;
        self.engine
            .draw_text(bitmap, text, x, baseline, size, bold, fg);
    }

    fn draw_frame(&self, bitmap: &mut Bitmap, rect: Rect, thickness: i32, value: u8) {
        bitmap.fill_rect(rect.x, rect.y, rect.w as u32, thickness as u32, value);
        bitmap.fill_rect(
            rect.x,
            rect.y + rect.h - thickness,
            rect.w as u32,
            thickness as u32,
            value,
        );
        bitmap.fill_rect(rect.x, rect.y, thickness as u32, rect.h as u32, value);
        bitmap.fill_rect(
            rect.x + rect.w - thickness,
            rect.y,
            thickness as u32,
            rect.h as u32,
            value,
        );
    }

    fn draw_button(
        &self,
        bitmap: &mut Bitmap,
        rect: Rect,
        label: &str,
        action: Action,
        targets: &mut Vec<HitTarget>,
    ) {
        self.draw_frame(bitmap, rect, 2, 0);
        self.draw_text_centered(bitmap, label, rect, 24.0, true, 0);
        targets.push(HitTarget { rect, action });
    }

    fn draw_icon_button(
        &self,
        bitmap: &mut Bitmap,
        rect: Rect,
        label: &str,
        icon: Icon,
        action: Action,
        targets: &mut Vec<HitTarget>,
    ) {
        self.draw_icon_toggle_button(bitmap, rect, label, icon, false, action, targets);
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_icon_toggle_button(
        &self,
        bitmap: &mut Bitmap,
        rect: Rect,
        label: &str,
        icon: Icon,
        active: bool,
        action: Action,
        targets: &mut Vec<HitTarget>,
    ) {
        let foreground = if active {
            bitmap.fill_rect(rect.x, rect.y, rect.w as u32, rect.h as u32, 0);
            255
        } else {
            self.draw_frame(bitmap, rect, 2, 0);
            0
        };
        let icon_size = if rect.h >= 100 {
            52.min(rect.h - 20)
        } else if rect.h >= 70 {
            44.min(rect.h - 20)
        } else {
            34.min(rect.h - 18)
        };
        let icon_x = rect.x + 18;
        let icon_y = rect.y + (rect.h - icon_size) / 2;
        icons::draw(bitmap, icon, icon_x, icon_y, icon_size, foreground);
        let text_x = icon_x + icon_size + 6;
        let text_right = rect.x + rect.w - 12;
        let text_region = Rect {
            x: text_x,
            y: rect.y,
            w: (text_right - text_x).max(1),
            h: rect.h,
        };
        let base_size = if rect.h >= 100 {
            34.0
        } else if rect.h >= 90 {
            32.0
        } else if rect.h >= 70 {
            28.0
        } else {
            24.0
        };
        let mut font_size = base_size;
        while font_size > 18.0
            && self.engine.measure_text(label, font_size, true) > text_region.w as f32
        {
            font_size -= 2.0;
        }
        self.draw_text_centered(bitmap, label, text_region, font_size, true, foreground);
        targets.push(HitTarget { rect, action });
    }

    fn draw_icon_only_button(
        &self,
        bitmap: &mut Bitmap,
        rect: Rect,
        icon: Icon,
        action: Action,
        targets: &mut Vec<HitTarget>,
    ) {
        self.draw_frame(bitmap, rect, 2, 0);
        let icon_size = 52.min(rect.h - 20);
        icons::draw(
            bitmap,
            icon,
            rect.x + (rect.w - icon_size) / 2,
            rect.y + (rect.h - icon_size) / 2,
            icon_size,
            0,
        );
        targets.push(HitTarget { rect, action });
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_tab(
        &self,
        bitmap: &mut Bitmap,
        rect: Rect,
        label: &str,
        icon: Icon,
        active: bool,
        action: Action,
        targets: &mut Vec<HitTarget>,
    ) {
        let foreground = if active {
            bitmap.fill_rect(rect.x, rect.y, rect.w as u32, rect.h as u32, 0);
            255
        } else {
            self.draw_frame(bitmap, rect, 2, 0);
            0
        };
        let icon_size = 36;
        icons::draw(
            bitmap,
            icon,
            rect.x + 30,
            rect.y + (rect.h - icon_size) / 2,
            icon_size,
            foreground,
        );
        self.draw_text_centered(bitmap, label, rect, 28.0, true, foreground);
        targets.push(HitTarget { rect, action });
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_icon_key(
        &self,
        bitmap: &mut Bitmap,
        rect: Rect,
        icon: Icon,
        active: bool,
        action: Action,
        targets: &mut Vec<HitTarget>,
    ) {
        let foreground = if active {
            bitmap.fill_rect(rect.x, rect.y, rect.w as u32, rect.h as u32, 0);
            255
        } else {
            self.draw_frame(bitmap, rect, 2, 0);
            0
        };
        let size = 42.min(rect.h - 34);
        icons::draw(
            bitmap,
            icon,
            rect.x + (rect.w - size) / 2,
            rect.y + (rect.h - size) / 2,
            size,
            foreground,
        );
        targets.push(HitTarget { rect, action });
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_choice_button(
        &self,
        bitmap: &mut Bitmap,
        rect: Rect,
        label: &str,
        active: bool,
        action: Action,
        targets: &mut Vec<HitTarget>,
    ) {
        let foreground = if active {
            bitmap.fill_rect(rect.x, rect.y, rect.w as u32, rect.h as u32, 0);
            255
        } else {
            self.draw_frame(bitmap, rect, 2, 0);
            0
        };
        self.draw_text_centered(bitmap, label, rect, 26.0, true, foreground);
        targets.push(HitTarget { rect, action });
    }

    fn draw_key(
        &self,
        bitmap: &mut Bitmap,
        rect: Rect,
        label: &str,
        action: Action,
        targets: &mut Vec<HitTarget>,
    ) {
        self.draw_frame(bitmap, rect, 2, 0);
        let size = if label.chars().count() <= 2 {
            32.0
        } else {
            26.0
        };
        self.draw_text_centered(bitmap, label, rect, size, true, 0);
        targets.push(HitTarget { rect, action });
    }

    fn draw_section_title(&self, bitmap: &mut Bitmap, icon: Icon, title: &str, baseline: i32) {
        icons::draw(bitmap, icon, MARGIN, baseline - 28, 36, 0);
        self.draw_text(bitmap, title, MARGIN + 50, baseline, 26.0, true, 0);
    }

    fn draw_battery_indicator(&self, bitmap: &mut Bitmap, right_edge: i32, top: i32) {
        let text = match self.diag.battery {
            Some(level) => format!("{level}%"),
            None => "—".to_string(),
        };
        let text_size = 26.0;
        let text_width = self.engine.measure_text(&text, text_size, true);
        let icon_size = 32;
        let gap = 8;
        let icon_x = right_edge - icon_size - gap - text_width as i32;
        icons::draw(bitmap, battery_icon(&self.diag), icon_x, top, icon_size, 0);
        self.engine.draw_text(
            bitmap,
            &text,
            (icon_x + icon_size + gap) as f32,
            top as f32 + 26.0,
            text_size,
            true,
            0,
        );
    }

    fn draw_light_slider(
        &self,
        bitmap: &mut Bitmap,
        targets: &mut Vec<HitTarget>,
        label_baseline: i32,
    ) {
        let content_w = PAGE_W - 2 * MARGIN;
        let max = self.light_status.max.max(1);
        let label = self.tf(
            "settings.frontlight_level",
            &[
                &self.light_status.level.min(max).to_string(),
                &max.to_string(),
            ],
        );
        self.draw_text(bitmap, &label, MARGIN, label_baseline, 26.0, true, 0);
        let track = Rect {
            x: MARGIN,
            y: label_baseline + 18,
            w: content_w,
            h: 72,
        };
        self.draw_frame(bitmap, track, 2, 0);
        let inner_x = track.x + 4;
        let inner_y = track.y + 4;
        let inner_w = track.w - 8;
        let inner_h = track.h - 8;
        let level = self.light_status.level.min(max) as i32;
        let fill_w = ((inner_w as f32) * (level as f32 / max as f32)).round() as i32;
        if fill_w > 0 {
            bitmap.fill_rect(inner_x, inner_y, fill_w as u32, inner_h as u32, 0);
        }
        let knob_x = (inner_x + fill_w - 7).clamp(inner_x, inner_x + inner_w - 14);
        bitmap.fill_rect(knob_x, track.y - 8, 14, (track.h + 16) as u32, 0);
        let segments = max as i32 + 1;
        for index in 0..segments {
            let x0 = track.x + track.w * index / segments;
            let x1 = track.x + track.w * (index + 1) / segments;
            targets.push(HitTarget {
                rect: Rect {
                    x: x0,
                    y: track.y - 10,
                    w: (x1 - x0).max(1),
                    h: track.h + 20,
                },
                action: Action::SetLightLevel(index as u8),
            });
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_nav_button(
        &self,
        bitmap: &mut Bitmap,
        rect: Rect,
        title: &str,
        subtitle: &str,
        icon: Icon,
        action: Action,
        targets: &mut Vec<HitTarget>,
    ) {
        self.draw_frame(bitmap, rect, 2, 0);
        let icon_size = 52.min(rect.h - 20);
        icons::draw(
            bitmap,
            icon,
            rect.x + 36,
            rect.y + (rect.h - icon_size) / 2,
            icon_size,
            0,
        );
        self.draw_text(bitmap, title, rect.x + 114, rect.y + 58, 32.0, true, 0);
        let subtitle = self.truncate_text(subtitle, (rect.w - 250) as f32, 24.0, false);
        self.draw_text(
            bitmap,
            &subtitle,
            rect.x + 114,
            rect.y + 100,
            24.0,
            false,
            0,
        );
        icons::draw(
            bitmap,
            Icon::ChevronRight,
            rect.x + rect.w - 68,
            rect.y + (rect.h - 40) / 2,
            40,
            0,
        );
        targets.push(HitTarget { rect, action });
    }

    fn truncate_text(&self, text: &str, max_width: f32, size: f32, bold: bool) -> String {
        if self.engine.measure_text(text, size, bold) <= max_width {
            return text.to_string();
        }
        let mut out = String::new();
        for ch in text.chars() {
            let candidate = format!("{out}{ch}…");
            if self.engine.measure_text(&candidate, size, bold) > max_width {
                break;
            }
            out.push(ch);
        }
        if out.is_empty() {
            "…".to_string()
        } else {
            out.push('…');
            out
        }
    }

    fn wrap_text_lines(
        &self,
        text: &str,
        max_width: f32,
        size: f32,
        bold: bool,
        max_lines: usize,
    ) -> Vec<String> {
        let mut lines = Vec::new();
        let mut current = String::new();
        for word in text.split_whitespace() {
            let candidate = if current.is_empty() {
                word.to_string()
            } else {
                format!("{current} {word}")
            };
            if self.engine.measure_text(&candidate, size, bold) <= max_width {
                current = candidate;
            } else {
                if !current.is_empty() {
                    lines.push(std::mem::take(&mut current));
                    if lines.len() >= max_lines {
                        break;
                    }
                }
                if self.engine.measure_text(word, size, bold) <= max_width {
                    current = word.to_string();
                } else {
                    current = self.truncate_text(word, max_width, size, bold);
                }
            }
        }
        if lines.len() < max_lines && !current.is_empty() {
            lines.push(current);
        }
        lines
    }

    fn render_home(&mut self, targets: &mut Vec<HitTarget>) -> Bitmap {
        let mut bmp = Bitmap::new(PAGE_W as u32, PAGE_H as u32, 255);
        let content_w = PAGE_W - 2 * MARGIN;
        self.draw_text(&mut bmp, "NeoReader", MARGIN, 112, 52.0, true, 0);
        self.draw_text(
            &mut bmp,
            &format!(
                "{} {APP_VERSION} · {}",
                self.t("home.engine"),
                self.t("home.no_koreader")
            ),
            MARGIN,
            158,
            24.0,
            false,
            0,
        );
        bmp.fill_rect(MARGIN, 186, content_w as u32, 2, 0);

        if let Some(last_path) = &self.last_read {
            if last_path.is_file() {
                let total = self
                    .progress_for(last_path)
                    .map(|record| record.total_pages)
                    .unwrap_or(1);
                let page = self
                    .progress_for(last_path)
                    .map(|record| record.page)
                    .unwrap_or(1)
                    .min(total.max(1));
                let percent = percent(page, total);
                self.draw_text(
                    &mut bmp,
                    self.t("home.continue"),
                    MARGIN,
                    244,
                    20.0,
                    true,
                    0,
                );
                let card = Rect {
                    x: MARGIN,
                    y: 270,
                    w: content_w,
                    h: 300,
                };
                self.draw_frame(&mut bmp, card, 2, 0);
                let title = file_title(last_path);
                let title = self.truncate_text(&title, (content_w - 70) as f32, 32.0, true);
                self.draw_text(&mut bmp, &title, card.x + 32, card.y + 78, 32.0, true, 0);
                self.draw_text(
                    &mut bmp,
                    &self.tf(
                        "home.page_of",
                        &[&page.to_string(), &total.to_string(), &percent.to_string()],
                    ),
                    card.x + 32,
                    card.y + 126,
                    22.0,
                    false,
                    0,
                );
                let open_rect = Rect {
                    x: card.x + 40,
                    y: card.y + 188,
                    w: card.w - 80,
                    h: 76,
                };
                self.draw_button(
                    &mut bmp,
                    open_rect,
                    self.t("home.open"),
                    Action::OpenPath(last_path.clone()),
                    targets,
                );
            }
        }
        if self
            .last_read
            .as_ref()
            .map(|p| !p.is_file())
            .unwrap_or(true)
        {
            self.draw_text(
                &mut bmp,
                self.t("home.no_recent"),
                MARGIN,
                280,
                26.0,
                false,
                0,
            );
        }

        if let Some(message) = &self.message {
            let text = self.truncate_text(message, content_w as f32, 20.0, false);
            self.draw_text(&mut bmp, &text, MARGIN, 620, 20.0, false, 0);
        }

        self.draw_text(&mut bmp, self.t("home.library"), MARGIN, 720, 20.0, true, 0);
        let library_rect = Rect {
            x: MARGIN,
            y: 750,
            w: content_w,
            h: 104,
        };
        self.draw_icon_button(
            &mut bmp,
            library_rect,
            &self.tf("home.library_button", &[&self.entries.len().to_string()]),
            Icon::Folder,
            Action::OpenLibrary,
            targets,
        );
        let settings_rect = Rect {
            x: MARGIN,
            y: 878,
            w: content_w,
            h: 104,
        };
        self.draw_icon_button(
            &mut bmp,
            settings_rect,
            self.t("home.settings_button"),
            Icon::Settings,
            Action::OpenSettings,
            targets,
        );

        let total_carousel_pages = self.entries.len().div_ceil(HOME_CAROUSEL_PER_PAGE).max(1);
        let carousel_page = self
            .home_carousel_page
            .min(total_carousel_pages.saturating_sub(1));
        self.draw_text(
            &mut bmp,
            self.t("home.carousel"),
            MARGIN,
            1044,
            20.0,
            true,
            0,
        );
        if !self.entries.is_empty() {
            let pager = format!("{} / {}", carousel_page + 1, total_carousel_pages);
            let pager_w = self.engine.measure_text(&pager, 20.0, true);
            self.draw_text(
                &mut bmp,
                &pager,
                PAGE_W - MARGIN - pager_w as i32,
                1044,
                20.0,
                true,
                0,
            );
        }
        let card_y = 1066;
        let card_w = 302;
        let card_h = 386;
        let card_gap = 16;
        let cards_left = 148;
        let cards_area_w = 938;
        if self.entries.is_empty() {
            self.draw_text(
                &mut bmp,
                self.t("home.carousel_empty"),
                MARGIN,
                card_y + 96,
                24.0,
                false,
                0,
            );
        } else {
            let start = carousel_page * HOME_CAROUSEL_PER_PAGE;
            let end = (start + HOME_CAROUSEL_PER_PAGE).min(self.entries.len());
            let visible = end - start;
            let row_w = visible as i32 * card_w + visible.saturating_sub(1) as i32 * card_gap;
            let row_x = cards_left + (cards_area_w - row_w) / 2;
            for (offset, index) in (start..end).enumerate() {
                let entry = self.entries[index].clone();
                let card = Rect {
                    x: row_x + offset as i32 * (card_w + card_gap),
                    y: card_y,
                    w: card_w,
                    h: card_h,
                };
                self.draw_frame(&mut bmp, card, 2, 0);
                let cover = Rect {
                    x: card.x + (card_w - 200) / 2,
                    y: card.y + 16,
                    w: 200,
                    h: 242,
                };
                let real_cover = self.cover_for(&entry.path);
                self.draw_cover_art(
                    &mut bmp,
                    cover,
                    &entry.title,
                    &entry.format,
                    real_cover.as_deref(),
                );

                let text_w = (card_w - 32) as f32;
                let title = self.truncate_text(&entry.title, text_w, 25.0, true);
                self.draw_text(&mut bmp, &title, card.x + 16, card.y + 292, 25.0, true, 0);
                let author = entry
                    .author
                    .clone()
                    .unwrap_or_else(|| self.t("library.no_author").to_string());
                let author = self.truncate_text(&author, text_w, 21.0, false);
                self.draw_text(&mut bmp, &author, card.x + 16, card.y + 326, 21.0, false, 0);
                let meta = match self.progress_for(&entry.path) {
                    Some(record) => self.tf(
                        "home.carousel_meta_progress",
                        &[
                            &entry.format,
                            &percent(record.page, record.total_pages).to_string(),
                        ],
                    ),
                    None => self.tf("library.meta_unopened", &[&entry.format]),
                };
                let meta = self.truncate_text(&meta, text_w, 19.0, false);
                self.draw_text(&mut bmp, &meta, card.x + 16, card.y + 356, 19.0, false, 0);
                targets.push(HitTarget {
                    rect: card,
                    action: Action::OpenEntry(index),
                });
            }
            let arrow_y = card_y + (card_h - 68) / 2;
            if carousel_page > 0 {
                self.draw_icon_only_button(
                    &mut bmp,
                    Rect {
                        x: MARGIN,
                        y: arrow_y,
                        w: 64,
                        h: 68,
                    },
                    Icon::ChevronLeft,
                    Action::HomeCarouselPrev,
                    targets,
                );
            }
            if carousel_page + 1 < total_carousel_pages {
                self.draw_icon_only_button(
                    &mut bmp,
                    Rect {
                        x: PAGE_W - MARGIN - 64,
                        y: arrow_y,
                        w: 64,
                        h: 68,
                    },
                    Icon::ChevronRight,
                    Action::HomeCarouselNext,
                    targets,
                );
            }
        }

        let footer = self.tf(
            "home.footer",
            &[APP_VERSION, &PAGE_W.to_string(), &PAGE_H.to_string()],
        );
        self.draw_text(&mut bmp, &footer, MARGIN, PAGE_H - 56, 18.0, false, 0);
        self.draw_battery_indicator(&mut bmp, PAGE_W - MARGIN, 56);
        bmp
    }

    fn render_library(&mut self, targets: &mut Vec<HitTarget>) -> Bitmap {
        let mut bmp = Bitmap::new(PAGE_W as u32, PAGE_H as u32, 255);
        let content_w = PAGE_W - 2 * MARGIN;
        self.draw_text(
            &mut bmp,
            self.t("library.title"),
            MARGIN,
            104,
            46.0,
            true,
            0,
        );
        let subtitle = self.tf(
            "library.subtitle",
            &[
                &self.entries.len().to_string(),
                &self.config.library_dir.display().to_string(),
            ],
        );
        let subtitle = self.truncate_text(&subtitle, (content_w - 280) as f32, 20.0, false);
        self.draw_text(&mut bmp, &subtitle, MARGIN, 146, 20.0, false, 0);
        let home_rect = Rect {
            x: PAGE_W - MARGIN - 220,
            y: 44,
            w: 220,
            h: 60,
        };
        self.draw_button(
            &mut bmp,
            home_rect,
            self.t("library.home"),
            Action::BackHome,
            targets,
        );
        bmp.fill_rect(MARGIN, 176, content_w as u32, 2, 0);
        self.draw_battery_indicator(&mut bmp, PAGE_W - MARGIN - 240, 56);

        if self.entries.is_empty() {
            self.draw_text(
                &mut bmp,
                self.t("library.empty_title"),
                MARGIN,
                260,
                26.0,
                false,
                0,
            );
            self.draw_text(
                &mut bmp,
                self.t("library.empty_hint"),
                MARGIN,
                304,
                22.0,
                false,
                0,
            );
            return bmp;
        }

        let sort_label = self.tf(
            "library.sort_label",
            &[&library_sort_label(
                self.settings.language,
                self.settings.library_sort,
            )],
        );
        self.draw_button(
            &mut bmp,
            Rect {
                x: MARGIN,
                y: 194,
                w: 400,
                h: 74,
            },
            &sort_label,
            Action::CycleLibrarySort,
            targets,
        );
        let view_label = self.tf(
            "library.view_label",
            &[&library_view_label(
                self.settings.language,
                self.settings.library_view,
            )],
        );
        self.draw_button(
            &mut bmp,
            Rect {
                x: 482,
                y: 194,
                w: 300,
                h: 74,
            },
            &view_label,
            Action::ToggleLibraryView,
            targets,
        );
        let filter_label = if self.library_filter.trim().is_empty() {
            self.t("library.filter").to_string()
        } else {
            let query = self.truncate_text(&self.library_filter, 250.0, 24.0, true);
            self.tf("library.filter_active", &[&query])
        };
        self.draw_button(
            &mut bmp,
            Rect {
                x: 792,
                y: 194,
                w: 372,
                h: 74,
            },
            &filter_label,
            Action::OpenLibraryFilter,
            targets,
        );

        let visible = self.library_visible_indices();
        if visible.is_empty() {
            self.draw_text(
                &mut bmp,
                self.t("library.filter_empty"),
                MARGIN,
                340,
                26.0,
                false,
                0,
            );
            return bmp;
        }
        let per_page = self.library_per_page();
        let total_pages = visible.len().div_ceil(per_page).max(1);
        let page = self.library_page.min(total_pages - 1);
        let start = page * per_page;
        let end = (start + per_page).min(visible.len());

        match self.settings.library_view {
            LibraryView::List => {
                for (row, index) in (start..end).enumerate() {
                    let entry = self.entries[index].clone();
                    let cover = self.cover_for(&entry.path);
                    let rect = Rect {
                        x: MARGIN,
                        y: 286 + row as i32 * 224,
                        w: content_w,
                        h: 208,
                    };
                    self.draw_frame(&mut bmp, rect, 2, 0);
                    let thumb = Rect {
                        x: rect.x + 18,
                        y: rect.y + 16,
                        w: 144,
                        h: 176,
                    };
                    self.draw_cover_art(
                        &mut bmp,
                        thumb,
                        &entry.title,
                        &entry.format,
                        cover.as_deref(),
                    );

                    let text_x = rect.x + 190;
                    let text_width = (content_w - 190 - 84) as f32;
                    let title = self.truncate_text(&entry.title, text_width, 34.0, true);
                    self.draw_text(&mut bmp, &title, text_x, rect.y + 66, 34.0, true, 0);
                    let author = entry
                        .author
                        .clone()
                        .unwrap_or_else(|| self.t("library.no_author").to_string());
                    let author = self.truncate_text(&author, text_width, 24.0, false);
                    self.draw_text(&mut bmp, &author, text_x, rect.y + 112, 24.0, false, 0);
                    let meta = match self.progress_for(&entry.path) {
                        Some(record) => self.tf(
                            "library.meta_opened",
                            &[
                                &entry.format,
                                &record.page.to_string(),
                                &record.total_pages.to_string(),
                                &percent(record.page, record.total_pages).to_string(),
                            ],
                        ),
                        None => self.tf("library.meta_unopened", &[&entry.format]),
                    };
                    let meta = self.truncate_text(&meta, text_width, 24.0, false);
                    self.draw_text(&mut bmp, &meta, text_x, rect.y + 158, 24.0, false, 0);
                    icons::draw(
                        &mut bmp,
                        Icon::ChevronRight,
                        rect.x + rect.w - 62,
                        rect.y + (rect.h - 36) / 2,
                        36,
                        0,
                    );
                    targets.push(HitTarget {
                        rect,
                        action: Action::OpenEntry(index),
                    });
                }
            }
            LibraryView::Grid => {
                let gap_x = 14;
                let gap_y = 12;
                let card_w = (content_w - 2 * gap_x) / 3;
                let card_h = 340;
                for (offset, index) in (start..end).enumerate() {
                    let entry = self.entries[index].clone();
                    let cover = self.cover_for(&entry.path);
                    let col = (offset % 3) as i32;
                    let row = (offset / 3) as i32;
                    let rect = Rect {
                        x: MARGIN + col * (card_w + gap_x),
                        y: 286 + row * (card_h + gap_y),
                        w: card_w,
                        h: card_h,
                    };
                    self.draw_frame(&mut bmp, rect, 2, 0);
                    let cover_rect = Rect {
                        x: rect.x + (card_w - 190) / 2,
                        y: rect.y + 14,
                        w: 190,
                        h: 230,
                    };
                    self.draw_cover_art(
                        &mut bmp,
                        cover_rect,
                        &entry.title,
                        &entry.format,
                        cover.as_deref(),
                    );
                    let text_w = (card_w - 28) as f32;
                    let title = self.truncate_text(&entry.title, text_w, 23.0, true);
                    self.draw_text(&mut bmp, &title, rect.x + 14, rect.y + 274, 23.0, true, 0);
                    let author = entry
                        .author
                        .clone()
                        .unwrap_or_else(|| self.t("library.no_author").to_string());
                    let author = self.truncate_text(&author, text_w, 20.0, false);
                    self.draw_text(&mut bmp, &author, rect.x + 14, rect.y + 302, 20.0, false, 0);
                    let meta = match self.progress_for(&entry.path) {
                        Some(record) => self.tf(
                            "home.carousel_meta_progress",
                            &[
                                &entry.format,
                                &percent(record.page, record.total_pages).to_string(),
                            ],
                        ),
                        None => self.tf("library.meta_unopened", &[&entry.format]),
                    };
                    let meta = self.truncate_text(&meta, text_w, 18.0, false);
                    self.draw_text(&mut bmp, &meta, rect.x + 14, rect.y + 328, 18.0, false, 0);
                    targets.push(HitTarget {
                        rect,
                        action: Action::OpenEntry(index),
                    });
                }
            }
        }

        if total_pages > 1 {
            let y = PAGE_H - 190;
            let prev_rect = Rect {
                x: MARGIN,
                y,
                w: 250,
                h: 64,
            };
            let next_rect = Rect {
                x: PAGE_W - MARGIN - 250,
                y,
                w: 250,
                h: 64,
            };
            if page > 0 {
                self.draw_button(
                    &mut bmp,
                    prev_rect,
                    self.t("library.previous"),
                    Action::LibraryPage(page - 1),
                    targets,
                );
            }
            if page + 1 < total_pages {
                self.draw_button(
                    &mut bmp,
                    next_rect,
                    self.t("library.next"),
                    Action::LibraryPage(page + 1),
                    targets,
                );
            }
        }
        let pager = self.tf(
            "library.pager",
            &[&(page + 1).to_string(), &total_pages.max(1).to_string()],
        );
        self.draw_text(&mut bmp, &pager, MARGIN, PAGE_H - 58, 18.0, false, 0);
        bmp
    }

    fn render_library_filter(&mut self, targets: &mut Vec<HitTarget>) -> Bitmap {
        let mut bmp = Bitmap::new(PAGE_W as u32, PAGE_H as u32, 255);
        let content_w = PAGE_W - 2 * MARGIN;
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
            Action::CloseLibraryFilter,
            targets,
        );
        self.draw_battery_indicator(&mut bmp, PAGE_W - MARGIN, 22);
        self.draw_text(
            &mut bmp,
            self.t("library.filter_title"),
            MARGIN,
            122,
            40.0,
            true,
            0,
        );
        let visible = self.library_visible_indices();
        let status = self.tf("library.filter_results", &[&visible.len().to_string()]);
        self.draw_text(&mut bmp, &status, MARGIN, 160, 22.0, false, 0);

        let input_rect = Rect {
            x: MARGIN,
            y: 176,
            w: content_w,
            h: 84,
        };
        self.draw_frame(&mut bmp, input_rect, 2, 0);
        let clear_rect = Rect {
            x: input_rect.x + input_rect.w - 156,
            y: input_rect.y + 14,
            w: 140,
            h: 56,
        };
        self.draw_key(
            &mut bmp,
            clear_rect,
            self.t("search.clear"),
            Action::SearchClear,
            targets,
        );
        let input_max = (clear_rect.x - 16 - (input_rect.x + 26)) as f32;
        if self.library_filter.is_empty() {
            let placeholder =
                self.truncate_text(self.t("library.filter_placeholder"), input_max, 28.0, false);
            self.draw_text(
                &mut bmp,
                &placeholder,
                input_rect.x + 26,
                input_rect.y + 54,
                28.0,
                false,
                0,
            );
        } else {
            let query = self.truncate_text(&self.library_filter, input_max, 32.0, true);
            self.draw_text(
                &mut bmp,
                &query,
                input_rect.x + 26,
                input_rect.y + 56,
                32.0,
                true,
                0,
            );
        }

        if visible.is_empty() {
            self.draw_text(
                &mut bmp,
                self.t("library.filter_empty"),
                MARGIN,
                330,
                26.0,
                false,
                0,
            );
        } else {
            let row_h = 144;
            for (row, index) in visible.iter().take(3).copied().enumerate() {
                let entry = self.entries[index].clone();
                let rect = Rect {
                    x: MARGIN,
                    y: 280 + row as i32 * row_h,
                    w: content_w,
                    h: 130,
                };
                self.draw_frame(&mut bmp, rect, 2, 0);
                let title = self.truncate_text(&entry.title, (content_w - 100) as f32, 28.0, true);
                self.draw_text(&mut bmp, &title, rect.x + 28, rect.y + 46, 28.0, true, 0);
                let author = entry
                    .author
                    .clone()
                    .unwrap_or_else(|| self.t("library.no_author").to_string());
                let author = self.truncate_text(&author, (content_w - 100) as f32, 22.0, false);
                self.draw_text(&mut bmp, &author, rect.x + 28, rect.y + 82, 22.0, false, 0);
                let meta = match self.progress_for(&entry.path) {
                    Some(record) => self.tf(
                        "library.meta_opened",
                        &[
                            &entry.format,
                            &record.page.to_string(),
                            &record.total_pages.to_string(),
                            &percent(record.page, record.total_pages).to_string(),
                        ],
                    ),
                    None => self.tf("library.meta_unopened", &[&entry.format]),
                };
                let meta = self.truncate_text(&meta, (content_w - 100) as f32, 20.0, false);
                self.draw_text(&mut bmp, &meta, rect.x + 28, rect.y + 112, 20.0, false, 0);
                icons::draw(
                    &mut bmp,
                    Icon::ChevronRight,
                    rect.x + rect.w - 58,
                    rect.y + (rect.h - 34) / 2,
                    34,
                    0,
                );
                targets.push(HitTarget {
                    rect,
                    action: Action::OpenEntry(index),
                });
            }
        }
        let done_label = self.t("library.done");
        self.draw_keyboard(&mut bmp, targets, done_label);
        bmp
    }

    fn render_quick_settings(&self, targets: &mut Vec<HitTarget>) -> Bitmap {
        let mut bmp = Bitmap::new(PAGE_W as u32, PAGE_H as u32, 255);
        let content_w = PAGE_W - 2 * MARGIN;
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
            Action::CloseQuickSettings,
            targets,
        );
        self.draw_battery_indicator(&mut bmp, PAGE_W - MARGIN, 44);
        self.draw_text(&mut bmp, self.t("quick.title"), MARGIN, 136, 46.0, true, 0);
        bmp.fill_rect(MARGIN, 164, content_w as u32, 2, 0);

        self.draw_section_title(&mut bmp, Icon::Sun, self.t("settings.frontlight"), 220);
        self.draw_light_slider(&mut bmp, targets, 254);

        self.draw_section_title(&mut bmp, Icon::Eye, self.t("quick.display"), 420);
        let night_rect = Rect {
            x: MARGIN,
            y: 442,
            w: 538,
            h: 120,
        };
        let night_label = self.tf(
            "settings.night_mode",
            &[enabled_label(
                self.settings.language,
                self.settings.night_mode,
            )],
        );
        self.draw_icon_toggle_button(
            &mut bmp,
            night_rect,
            &night_label,
            if self.settings.night_mode {
                Icon::Moon
            } else {
                Icon::Sun
            },
            self.settings.night_mode,
            Action::ToggleNightMode,
            targets,
        );
        let refresh_rect = Rect {
            x: 626,
            y: 442,
            w: 538,
            h: 120,
        };
        let refresh_label = self.tf(
            "settings.refresh_mode",
            &[&refresh_mode_label(
                self.settings.language,
                self.settings.refresh_mode,
            )],
        );
        self.draw_icon_button(
            &mut bmp,
            refresh_rect,
            &refresh_label,
            Icon::Refresh,
            Action::CycleRefreshMode,
            targets,
        );

        self.draw_section_title(&mut bmp, Icon::Sliders, self.t("quick.reading"), 620);
        let profile_rect = Rect {
            x: MARGIN,
            y: 642,
            w: 480,
            h: 120,
        };
        let profile_label = self.tf(
            "quick.profile",
            &[&reading_profile_label(
                self.settings.language,
                self.settings.reading_profile,
            )],
        );
        self.draw_icon_button(
            &mut bmp,
            profile_rect,
            &profile_label,
            Icon::Eye,
            Action::CycleReadingProfile,
            targets,
        );
        let font_minus = Rect {
            x: 568,
            y: 642,
            w: 140,
            h: 120,
        };
        self.draw_icon_only_button(&mut bmp, font_minus, Icon::Minus, Action::FontDown, targets);
        let font_value = Rect {
            x: 720,
            y: 642,
            w: 292,
            h: 120,
        };
        self.draw_frame(&mut bmp, font_value, 2, 0);
        self.draw_text_centered(
            &mut bmp,
            &format!("{:.0} pt", self.settings.font_size),
            font_value,
            30.0,
            true,
            0,
        );
        let font_plus = Rect {
            x: 1024,
            y: 642,
            w: 140,
            h: 120,
        };
        self.draw_icon_only_button(&mut bmp, font_plus, Icon::Plus, Action::FontUp, targets);

        self.draw_section_title(&mut bmp, Icon::Router, self.t("settings.network"), 820);
        let wifi_rect = Rect {
            x: MARGIN,
            y: 842,
            w: 538,
            h: 120,
        };
        let wifi_label = self.tf(
            "settings.wifi_toggle",
            &[enabled_label(
                self.settings.language,
                self.wifi_status.enabled,
            )],
        );
        self.draw_icon_button(
            &mut bmp,
            wifi_rect,
            &wifi_label,
            if self.wifi_status.enabled {
                Icon::Wifi
            } else {
                Icon::WifiOff
            },
            Action::ToggleWifi,
            targets,
        );
        let ssh_rect = Rect {
            x: 626,
            y: 842,
            w: 538,
            h: 120,
        };
        let ssh_label = self.tf(
            "settings.ssh_server",
            &[enabled_label(
                self.settings.language,
                self.settings.ssh_server,
            )],
        );
        self.draw_icon_button(
            &mut bmp,
            ssh_rect,
            &ssh_label,
            Icon::ServerTower,
            Action::ToggleSshServer,
            targets,
        );

        self.draw_section_title(&mut bmp, Icon::Moon, self.t("settings.energy"), 1020);
        let sleep_rect = Rect {
            x: MARGIN,
            y: 1042,
            w: content_w,
            h: 120,
        };
        self.draw_icon_button(
            &mut bmp,
            sleep_rect,
            self.t("settings.sleep_now"),
            Icon::Moon,
            Action::SleepNow,
            targets,
        );
        self.draw_text(&mut bmp, self.t("quick.help"), MARGIN, 1228, 22.0, false, 0);
        let bottom_back = Rect {
            x: MARGIN,
            y: 1480,
            w: content_w,
            h: 96,
        };
        self.draw_icon_button(
            &mut bmp,
            bottom_back,
            self.t("common.back"),
            Icon::ChevronLeft,
            Action::CloseQuickSettings,
            targets,
        );
        bmp
    }

    fn render_reader(&mut self, targets: &mut Vec<HitTarget>) -> Bitmap {
        let Some(reader) = self.reader.as_ref() else {
            return self.render_home(targets);
        };
        let key = reader.path.to_string_lossy().to_string();
        let page_number = reader.page;
        let search_highlight = self.selection_preview.or_else(|| {
            self.search_highlight.map(|highlight| HighlightRange {
                block_index: highlight.block_index,
                char_start: highlight.char_start,
                char_end: highlight.char_end,
            })
        });
        let book_highlights: Vec<HighlightRange> = self
            .highlights
            .get(&key)
            .map(|items| {
                items
                    .iter()
                    .map(|highlight| HighlightRange {
                        block_index: highlight.block_index,
                        char_start: highlight.char_start,
                        char_end: highlight.char_end,
                    })
                    .collect()
            })
            .unwrap_or_default();
        let mut bmp = if let Some(cached) = self.page_cache.get(&page_number) {
            self.page_cache_hits += 1;
            self.page_cache_order.retain(|page| *page != page_number);
            self.page_cache_order.push(page_number);
            cached.clone()
        } else {
            self.page_cache_misses += 1;
            let base = match self.engine.render_page(&reader.document, page_number) {
                Ok(bitmap) => bitmap,
                Err(_) => Bitmap::new(PAGE_W as u32, PAGE_H as u32, 255),
            };
            if self.page_cache.len() >= PAGE_CACHE_CAPACITY {
                if let Some(oldest) = self.page_cache_order.first().copied() {
                    self.page_cache_order.remove(0);
                    self.page_cache.remove(&oldest);
                }
            }
            self.page_cache.insert(page_number, base.clone());
            self.page_cache_order.push(page_number);
            base
        };
        if search_highlight.is_some() || !book_highlights.is_empty() {
            let _ = self.engine.apply_page_marks(
                &mut bmp,
                &reader.document,
                page_number,
                search_highlight.as_ref(),
                &book_highlights,
            );
        }

        let top_buttons = [
            (
                Rect {
                    x: MARGIN,
                    y: 18,
                    w: 210,
                    h: 52,
                },
                self.t("reader.library"),
                Icon::ChevronLeft,
                Action::BackLibrary,
            ),
            (
                Rect {
                    x: 296,
                    y: 18,
                    w: 210,
                    h: 52,
                },
                self.t("reader.toc"),
                Icon::List,
                Action::OpenToc,
            ),
            (
                Rect {
                    x: 520,
                    y: 18,
                    w: 230,
                    h: 52,
                },
                self.t("reader.search"),
                Icon::Search,
                Action::OpenSearch,
            ),
        ];
        for (rect, label, icon, action) in top_buttons {
            self.draw_icon_button(&mut bmp, rect, label, icon, action, targets);
        }
        let bookmark_rect = Rect {
            x: 764,
            y: 18,
            w: 210,
            h: 52,
        };
        let bookmarked = self.current_page_is_bookmarked();
        let bookmark_label = if bookmarked {
            self.t("reader.bookmark_on")
        } else {
            self.t("reader.bookmark_add")
        };
        self.draw_icon_toggle_button(
            &mut bmp,
            bookmark_rect,
            bookmark_label,
            Icon::Bookmark,
            bookmarked,
            Action::ToggleBookmark,
            targets,
        );
        let quick_rect = Rect {
            x: 986,
            y: 18,
            w: 68,
            h: 52,
        };
        self.draw_icon_only_button(
            &mut bmp,
            quick_rect,
            Icon::Settings,
            Action::OpenQuickSettings,
            targets,
        );
        self.draw_battery_indicator(&mut bmp, PAGE_W - MARGIN, 22);

        let top_bar_h = 88;
        let (left_action, right_action) = if self.settings.invert_touch_zones {
            (Action::NextPage, Action::PrevPage)
        } else {
            (Action::PrevPage, Action::NextPage)
        };
        targets.push(HitTarget {
            rect: Rect {
                x: 0,
                y: top_bar_h,
                w: PAGE_W / 3,
                h: PAGE_H - top_bar_h,
            },
            action: left_action,
        });
        targets.push(HitTarget {
            rect: Rect {
                x: PAGE_W * 2 / 3,
                y: top_bar_h,
                w: PAGE_W - PAGE_W * 2 / 3,
                h: PAGE_H - top_bar_h,
            },
            action: right_action,
        });

        let total = reader.document.page_count();
        let percent = crate::percent(reader.page, total);
        let bar_top = 1554;
        bmp.fill_rect(MARGIN, bar_top, (PAGE_W - 2 * MARGIN) as u32, 2, 0);
        let bookmarks_count = self.bookmarks.get(&key).map(Vec::len).unwrap_or(0);
        let notes_count = self.highlights.get(&key).map(Vec::len).unwrap_or(0);
        let bookmarks_rect = Rect {
            x: 488,
            y: 1564,
            w: 220,
            h: 66,
        };
        let bookmarks_label = self.tf("reader.bookmarks_count", &[&bookmarks_count.to_string()]);
        self.draw_button(
            &mut bmp,
            bookmarks_rect,
            &bookmarks_label,
            Action::OpenBookmarks,
            targets,
        );
        let highlight_rect = Rect {
            x: 722,
            y: 1564,
            w: 190,
            h: 66,
        };
        self.draw_choice_button(
            &mut bmp,
            highlight_rect,
            self.t("reader.highlight"),
            self.highlight_mode,
            Action::ToggleHighlightMode,
            targets,
        );
        let notes_rect = Rect {
            x: 926,
            y: 1564,
            w: 238,
            h: 66,
        };
        let notes_label = self.tf("reader.notes_count", &[&notes_count.to_string()]);
        self.draw_button(
            &mut bmp,
            notes_rect,
            &notes_label,
            Action::OpenNotes,
            targets,
        );
        if self.highlight_mode {
            let hint = self.truncate_text(self.t("reader.highlight_hint"), 400.0, 20.0, false);
            self.draw_text(&mut bmp, &hint, MARGIN, 1608, 20.0, false, 0);
        } else {
            let label = self.tf(
                "reader.progress",
                &[
                    &reader.page.to_string(),
                    &total.to_string(),
                    &percent.to_string(),
                ],
            );
            self.draw_text(&mut bmp, &label, MARGIN, 1584, 22.0, true, 0);
            let track_x = MARGIN;
            let track_y = 1596;
            let track_w = 400;
            let track_h = 24;
            self.draw_frame(
                &mut bmp,
                Rect {
                    x: track_x,
                    y: track_y,
                    w: track_w,
                    h: track_h,
                },
                2,
                0,
            );
            let fill_w = (((track_w - 4) as f32) * (reader.page as f32 / total.max(1) as f32))
                .round() as i32;
            if fill_w > 0 {
                bmp.fill_rect(
                    track_x + 2,
                    track_y + 2,
                    fill_w as u32,
                    (track_h - 4) as u32,
                    0,
                );
            }
            let segments = 20;
            let segment_w = track_w / segments;
            for index in 0..segments {
                let percent = ((index + 1) * 5) as u32;
                targets.push(HitTarget {
                    rect: Rect {
                        x: track_x + index * segment_w,
                        y: track_y - 6,
                        w: if index + 1 == segments {
                            track_w - index * segment_w
                        } else {
                            segment_w
                        },
                        h: track_h + 12,
                    },
                    action: Action::JumpPercent(percent),
                });
            }
        }
        bmp
    }

    fn draw_keyboard(&self, bmp: &mut Bitmap, targets: &mut Vec<HitTarget>, submit_label: &str) {
        let content_w = PAGE_W - 2 * MARGIN;
        let layout_y = 800;
        let layout_h = 64;
        self.draw_text(
            bmp,
            self.t("search.layout"),
            MARGIN,
            layout_y + 42,
            26.0,
            true,
            0,
        );
        let es_rect = Rect {
            x: PAGE_W - MARGIN - 194 - 16 - 190,
            y: layout_y,
            w: 190,
            h: layout_h,
        };
        self.draw_choice_button(
            bmp,
            es_rect,
            self.t("search.layout_es"),
            self.settings.keyboard_layout == KeyboardLayout::Es,
            Action::SetKeyboardLayout(KeyboardLayout::Es),
            targets,
        );
        let en_rect = Rect {
            x: PAGE_W - MARGIN - 194,
            y: layout_y,
            w: 194,
            h: layout_h,
        };
        self.draw_choice_button(
            bmp,
            en_rect,
            self.t("search.layout_en"),
            self.settings.keyboard_layout == KeyboardLayout::En,
            Action::SetKeyboardLayout(KeyboardLayout::En),
            targets,
        );

        let gap = 8;
        let key_w = (content_w - 9 * gap) / 10;
        let key_h = 104;
        let key_step = key_h + gap;
        let keyboard_y = 900;

        if self.keyboard_symbols {
            let symbol_rows: [[char; 10]; 3] = [
                ['1', '2', '3', '4', '5', '6', '7', '8', '9', '0'],
                ['-', '_', '=', '+', '(', ')', '/', '@', '#', '€'],
                ['á', 'é', 'í', 'ó', 'ú', 'ü', 'ñ', '¿', '¡', '\''],
            ];
            for (row_index, chars) in symbol_rows.iter().enumerate() {
                let y = keyboard_y + row_index as i32 * key_step;
                for (col, ch) in chars.iter().enumerate() {
                    let rect = Rect {
                        x: MARGIN + col as i32 * (key_w + gap),
                        y,
                        w: key_w,
                        h: key_h,
                    };
                    self.draw_key(bmp, rect, &ch.to_string(), Action::SearchKey(*ch), targets);
                }
            }
            let last_y = keyboard_y + 3 * key_step;
            let letters_rect = Rect {
                x: MARGIN,
                y: last_y,
                w: 170,
                h: key_h,
            };
            self.draw_key(
                bmp,
                letters_rect,
                self.t("search.letters"),
                Action::ToggleKeyboardSymbols,
                targets,
            );
            let comma_rect = Rect {
                x: letters_rect.x + 170 + gap,
                y: last_y,
                w: 100,
                h: key_h,
            };
            self.draw_key(bmp, comma_rect, ",", Action::SearchKey(','), targets);
            let space_rect = Rect {
                x: comma_rect.x + 100 + gap,
                y: last_y,
                w: 440,
                h: key_h,
            };
            self.draw_key(
                bmp,
                space_rect,
                self.t("search.space"),
                Action::SearchKey(' '),
                targets,
            );
            let delete_rect = Rect {
                x: space_rect.x + 440 + gap,
                y: last_y,
                w: 180,
                h: key_h,
            };
            self.draw_key(
                bmp,
                delete_rect,
                self.t("search.delete"),
                Action::SearchBackspace,
                targets,
            );
            let search_rect = Rect {
                x: delete_rect.x + 180 + gap,
                y: last_y,
                w: 170,
                h: key_h,
            };
            self.draw_key(
                bmp,
                search_rect,
                submit_label,
                Action::SearchSubmit,
                targets,
            );
        } else {
            let row0 = ['q', 'w', 'e', 'r', 't', 'y', 'u', 'i', 'o', 'p'];
            let row1 = match self.settings.keyboard_layout {
                KeyboardLayout::Es => ['a', 's', 'd', 'f', 'g', 'h', 'j', 'k', 'l', 'ñ'],
                KeyboardLayout::En => ['a', 's', 'd', 'f', 'g', 'h', 'j', 'k', 'l', '\''],
            };
            let row2_letters = ['z', 'x', 'c', 'v', 'b', 'n', 'm'];
            for (row_index, chars) in [&row0[..], &row1[..]].iter().enumerate() {
                let y = keyboard_y + row_index as i32 * key_step;
                for (col, ch) in chars.iter().enumerate() {
                    let rect = Rect {
                        x: MARGIN + col as i32 * (key_w + gap),
                        y,
                        w: key_w,
                        h: key_h,
                    };
                    let upper = ch.to_uppercase().next().unwrap_or(*ch);
                    let action_ch = if self.keyboard_shift { upper } else { *ch };
                    self.draw_key(
                        bmp,
                        rect,
                        &upper.to_string(),
                        Action::SearchKey(action_ch),
                        targets,
                    );
                }
            }
            let row2_y = keyboard_y + 2 * key_step;
            let shift_rect = Rect {
                x: MARGIN,
                y: row2_y,
                w: 150,
                h: key_h,
            };
            self.draw_icon_key(
                bmp,
                shift_rect,
                Icon::ArrowUp,
                self.keyboard_shift,
                Action::ToggleKeyboardShift,
                targets,
            );
            let letter_start_x = shift_rect.x + 150 + gap;
            let third_w = (content_w - 150 - 150 - 8 * gap) / 7;
            for (col, ch) in row2_letters.iter().enumerate() {
                let rect = Rect {
                    x: letter_start_x + col as i32 * (third_w + gap),
                    y: row2_y,
                    w: third_w,
                    h: key_h,
                };
                let upper = ch.to_uppercase().next().unwrap_or(*ch);
                let action_ch = if self.keyboard_shift { upper } else { *ch };
                self.draw_key(
                    bmp,
                    rect,
                    &upper.to_string(),
                    Action::SearchKey(action_ch),
                    targets,
                );
            }
            let delete_rect = Rect {
                x: PAGE_W - MARGIN - 150,
                y: row2_y,
                w: 150,
                h: key_h,
            };
            self.draw_key(
                bmp,
                delete_rect,
                self.t("search.delete"),
                Action::SearchBackspace,
                targets,
            );
            let last_y = keyboard_y + 3 * key_step;
            let symbols_rect = Rect {
                x: MARGIN,
                y: last_y,
                w: 180,
                h: key_h,
            };
            self.draw_key(
                bmp,
                symbols_rect,
                self.t("search.symbols"),
                Action::ToggleKeyboardSymbols,
                targets,
            );
            let comma_rect = Rect {
                x: symbols_rect.x + 180 + gap,
                y: last_y,
                w: 100,
                h: key_h,
            };
            self.draw_key(bmp, comma_rect, ",", Action::SearchKey(','), targets);
            let space_rect = Rect {
                x: comma_rect.x + 100 + gap,
                y: last_y,
                w: 500,
                h: key_h,
            };
            self.draw_key(
                bmp,
                space_rect,
                self.t("search.space"),
                Action::SearchKey(' '),
                targets,
            );
            let period_rect = Rect {
                x: space_rect.x + 500 + gap,
                y: last_y,
                w: 100,
                h: key_h,
            };
            self.draw_key(bmp, period_rect, ".", Action::SearchKey('.'), targets);
            let search_rect = Rect {
                x: period_rect.x + 100 + gap,
                y: last_y,
                w: 180,
                h: key_h,
            };
            self.draw_key(
                bmp,
                search_rect,
                submit_label,
                Action::SearchSubmit,
                targets,
            );
        }
    }

    fn render_search(&self, targets: &mut Vec<HitTarget>) -> Bitmap {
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
        self.draw_battery_indicator(&mut bmp, PAGE_W - MARGIN, 22);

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

    fn render_toc(&self, targets: &mut Vec<HitTarget>) -> Bitmap {
        let mut bmp = Bitmap::new(PAGE_W as u32, PAGE_H as u32, 255);
        let content_w = PAGE_W - 2 * MARGIN;
        let Some(reader) = self.reader.as_ref() else {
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
            Action::CloseToc,
            targets,
        );
        self.draw_text(
            &mut bmp,
            self.t("reader.toc_title"),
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
        self.draw_battery_indicator(&mut bmp, PAGE_W - MARGIN, 44);

        let total_entries = reader.book.toc.len();
        if total_entries == 0 {
            self.draw_text(
                &mut bmp,
                self.t("reader.toc_empty"),
                MARGIN,
                300,
                28.0,
                false,
                0,
            );
            return bmp;
        }
        let total_pages = total_entries.div_ceil(TOC_PER_PAGE).max(1);
        let page = self.toc_page.min(total_pages - 1);
        let start = page * TOC_PER_PAGE;
        let row_h = 132;
        let row_start_y = 248;
        for (row, index) in (start..total_entries.min(start + TOC_PER_PAGE)).enumerate() {
            let entry = &reader.book.toc[index];
            let rect = Rect {
                x: MARGIN,
                y: row_start_y + row as i32 * row_h,
                w: content_w,
                h: 116,
            };
            self.draw_frame(&mut bmp, rect, 2, 0);
            let title = self.truncate_text(&entry.title, (content_w - 180) as f32, 28.0, true);
            self.draw_text(&mut bmp, &title, rect.x + 32, rect.y + 50, 28.0, true, 0);
            let target_page = reader.document.page_for_block(entry.block);
            let page_label = self.tf("reader.toc_page_label", &[&target_page.to_string()]);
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
                rect.x + rect.w - 64,
                rect.y + (rect.h - 34) / 2,
                34,
                0,
            );
            targets.push(HitTarget {
                rect,
                action: Action::GotoTocEntry(index),
            });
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
                    Action::TocPagePrev,
                    targets,
                );
            }
            if page + 1 < total_pages {
                self.draw_button(
                    &mut bmp,
                    next_rect,
                    self.t("library.next"),
                    Action::TocPageNext,
                    targets,
                );
            }
            let pager = format!("{} / {}", page + 1, total_pages);
            self.draw_text(&mut bmp, &pager, MARGIN, PAGE_H - 58, 22.0, false, 0);
        }
        bmp
    }

    fn render_notes(&self, targets: &mut Vec<HitTarget>) -> Bitmap {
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
        self.draw_battery_indicator(&mut bmp, PAGE_W - MARGIN, 44);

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

    fn render_note_editor(&self, targets: &mut Vec<HitTarget>) -> Bitmap {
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
        self.draw_battery_indicator(&mut bmp, PAGE_W - MARGIN, 44);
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

    fn render_bookmarks(&self, targets: &mut Vec<HitTarget>) -> Bitmap {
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
        self.draw_battery_indicator(&mut bmp, PAGE_W - MARGIN, 44);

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

    fn render_sleep_screen(&self) -> Bitmap {
        let mut bmp = Bitmap::new(PAGE_W as u32, PAGE_H as u32, 255);
        let content_w = PAGE_W - 2 * MARGIN;
        icons::draw(&mut bmp, Icon::Moon, MARGIN, 620, 84, 0);
        self.draw_text(&mut bmp, "NeoReader", MARGIN, 800, 64.0, true, 0);
        self.draw_text(&mut bmp, self.t("sleep.hint"), MARGIN, 858, 26.0, false, 0);
        bmp.fill_rect(MARGIN, 920, content_w as u32, 2, 0);
        self.draw_text(
            &mut bmp,
            &self.tf("sleep.footer", &[APP_VERSION]),
            MARGIN,
            970,
            20.0,
            false,
            0,
        );
        self.draw_battery_indicator(&mut bmp, PAGE_W - MARGIN, 56);
        bmp
    }

    fn render_settings(&self, targets: &mut Vec<HitTarget>) -> Bitmap {
        let mut bmp = Bitmap::new(PAGE_W as u32, PAGE_H as u32, 255);
        let content_w = PAGE_W - 2 * MARGIN;
        self.draw_text(
            &mut bmp,
            self.t("settings.title"),
            MARGIN,
            108,
            56.0,
            true,
            0,
        );
        self.draw_text(
            &mut bmp,
            &format!("NeoReader {APP_VERSION}"),
            MARGIN,
            152,
            26.0,
            false,
            0,
        );
        icons::draw(&mut bmp, Icon::Settings, PAGE_W - MARGIN - 58, 54, 58, 0);
        self.draw_battery_indicator(&mut bmp, PAGE_W - MARGIN - 76, 62);

        let nav_gap = 14;
        let nav_w = (content_w - nav_gap) / 2;
        let nav_h = 84;
        let tabs = [
            (
                SettingsSection::General,
                "settings.tab.general",
                Icon::Settings,
                0,
                0,
            ),
            (
                SettingsSection::Reading,
                "settings.tab.reading",
                Icon::Eye,
                0,
                1,
            ),
            (
                SettingsSection::Network,
                "settings.tab.network",
                Icon::Router,
                1,
                0,
            ),
            (
                SettingsSection::System,
                "settings.tab.system",
                Icon::Sliders,
                1,
                1,
            ),
        ];
        for (section, key, icon, row, col) in tabs {
            let x = MARGIN + col * (nav_w + nav_gap);
            let y = 176 + row * (nav_h + nav_gap);
            let w = if col == 1 {
                content_w - (nav_w + nav_gap)
            } else {
                nav_w
            };
            let rect = Rect { x, y, w, h: nav_h };
            self.draw_tab(
                &mut bmp,
                rect,
                self.t(key),
                icon,
                self.settings_section == section,
                Action::SelectSettingsSection(section),
                targets,
            );
        }

        match self.settings_section {
            SettingsSection::General => {
                if self.subpage == Some(SettingsSubpage::Library) {
                    self.render_library_subpage(&mut bmp, targets);
                } else {
                    self.draw_section_title(
                        &mut bmp,
                        Icon::Refresh,
                        self.t("settings.system"),
                        430,
                    );
                    let library_rect = Rect {
                        x: MARGIN,
                        y: 448,
                        w: content_w,
                        h: 128,
                    };
                    self.draw_nav_button(
                        &mut bmp,
                        library_rect,
                        self.t("settings.open_library"),
                        &self.tf("home.library_button", &[&self.entries.len().to_string()]),
                        Icon::Folder,
                        Action::OpenSubpage(SettingsSubpage::Library),
                        targets,
                    );
                    let autostart_rect = Rect {
                        x: MARGIN,
                        y: 592,
                        w: content_w,
                        h: 112,
                    };
                    self.draw_icon_button(
                        &mut bmp,
                        autostart_rect,
                        &self.tf(
                            "settings.autostart",
                            &[enabled_label(
                                self.settings.language,
                                self.settings.autostart,
                            )],
                        ),
                        Icon::Refresh,
                        Action::ToggleAutostart,
                        targets,
                    );
                    let exit_rect = Rect {
                        x: MARGIN,
                        y: 720,
                        w: content_w,
                        h: 112,
                    };
                    self.draw_icon_button(
                        &mut bmp,
                        exit_rect,
                        self.t("settings.exit"),
                        Icon::LogOut,
                        Action::ExitToKindle,
                        targets,
                    );

                    self.draw_section_title(&mut bmp, Icon::Moon, self.t("settings.energy"), 896);
                    let timeout_rect = Rect {
                        x: MARGIN,
                        y: 916,
                        w: content_w,
                        h: 108,
                    };
                    self.draw_icon_button(
                        &mut bmp,
                        timeout_rect,
                        &self.tf(
                            "settings.sleep_auto",
                            &[&sleep_timeout_label(
                                self.settings.language,
                                self.settings.sleep_timeout_minutes,
                            )],
                        ),
                        Icon::Moon,
                        Action::CycleSleepTimeout,
                        targets,
                    );
                    let sleep_rect = Rect {
                        x: MARGIN,
                        y: 1040,
                        w: content_w,
                        h: 108,
                    };
                    self.draw_icon_button(
                        &mut bmp,
                        sleep_rect,
                        self.t("settings.sleep_now"),
                        Icon::Moon,
                        Action::SleepNow,
                        targets,
                    );
                }
            }
            SettingsSection::Reading => {
                if self.subpage == Some(SettingsSubpage::Text) {
                    self.render_text_subpage(&mut bmp, targets);
                } else {
                    self.draw_section_title(
                        &mut bmp,
                        Icon::Eye,
                        self.t("settings.appearance"),
                        430,
                    );
                    let text_rect = Rect {
                        x: MARGIN,
                        y: 448,
                        w: content_w,
                        h: 132,
                    };
                    self.draw_nav_button(
                        &mut bmp,
                        text_rect,
                        self.t("settings.text_nav"),
                        self.t("settings.text_subtitle"),
                        Icon::Sliders,
                        Action::OpenSubpage(SettingsSubpage::Text),
                        targets,
                    );

                    self.draw_section_title(
                        &mut bmp,
                        if self.settings.night_mode {
                            Icon::Moon
                        } else {
                            Icon::Sun
                        },
                        self.t("settings.night_section"),
                        616,
                    );
                    let night_rect = Rect {
                        x: MARGIN,
                        y: 634,
                        w: content_w,
                        h: 100,
                    };
                    self.draw_icon_button(
                        &mut bmp,
                        night_rect,
                        &self.tf(
                            "settings.night_mode",
                            &[enabled_label(
                                self.settings.language,
                                self.settings.night_mode,
                            )],
                        ),
                        if self.settings.night_mode {
                            Icon::Moon
                        } else {
                            Icon::Sun
                        },
                        Action::ToggleNightMode,
                        targets,
                    );
                    self.draw_text(
                        &mut bmp,
                        self.t("settings.night_help"),
                        MARGIN,
                        786,
                        24.0,
                        false,
                        0,
                    );

                    self.draw_section_title(
                        &mut bmp,
                        Icon::Sun,
                        self.t("settings.frontlight"),
                        850,
                    );
                    self.draw_light_slider(&mut bmp, targets, 888);

                    self.draw_section_title(
                        &mut bmp,
                        Icon::ChevronRight,
                        self.t("settings.navigation"),
                        1030,
                    );
                    let zones_rect = Rect {
                        x: MARGIN,
                        y: 1048,
                        w: content_w,
                        h: 100,
                    };
                    self.draw_icon_button(
                        &mut bmp,
                        zones_rect,
                        &self.tf(
                            "settings.touch_zones",
                            &[if self.settings.invert_touch_zones {
                                self.t("settings.touch_inverted")
                            } else {
                                self.t("settings.touch_standard")
                            }],
                        ),
                        Icon::ChevronRight,
                        Action::ToggleTouchZones,
                        targets,
                    );
                    self.draw_text(
                        &mut bmp,
                        self.t("settings.touch_help"),
                        MARGIN,
                        1202,
                        24.0,
                        false,
                        0,
                    );

                    self.draw_section_title(
                        &mut bmp,
                        Icon::Refresh,
                        self.t("settings.eink_section"),
                        1270,
                    );
                    let refresh_rect = Rect {
                        x: MARGIN,
                        y: 1288,
                        w: content_w,
                        h: 100,
                    };
                    self.draw_icon_button(
                        &mut bmp,
                        refresh_rect,
                        &self.tf(
                            "settings.refresh_mode",
                            &[&refresh_mode_label(
                                self.settings.language,
                                self.settings.refresh_mode,
                            )],
                        ),
                        Icon::Refresh,
                        Action::CycleRefreshMode,
                        targets,
                    );
                    let help = self.truncate_text(
                        self.t("settings.refresh_help"),
                        content_w as f32,
                        20.0,
                        false,
                    );
                    self.draw_text(&mut bmp, &help, MARGIN, 1438, 20.0, false, 0);
                }
            }
            SettingsSection::Network => {
                if matches!(
                    self.subpage,
                    Some(SettingsSubpage::Wifi)
                        | Some(SettingsSubpage::WifiNetworks)
                        | Some(SettingsSubpage::WifiPassword)
                        | Some(SettingsSubpage::Ssh)
                ) {
                    self.render_network_page(&mut bmp, targets);
                } else {
                    self.draw_section_title(
                        &mut bmp,
                        Icon::Router,
                        self.t("settings.network"),
                        430,
                    );
                    let wifi_rect = Rect {
                        x: MARGIN,
                        y: 448,
                        w: content_w,
                        h: 132,
                    };
                    let wifi_summary = wifi_summary(self.settings.language, &self.wifi_status);
                    self.draw_nav_button(
                        &mut bmp,
                        wifi_rect,
                        self.t("settings.wifi"),
                        &wifi_summary,
                        if self.wifi_status.enabled {
                            Icon::Wifi
                        } else {
                            Icon::WifiOff
                        },
                        Action::OpenSubpage(SettingsSubpage::Wifi),
                        targets,
                    );
                    let ssh_rect = Rect {
                        x: MARGIN,
                        y: 596,
                        w: content_w,
                        h: 132,
                    };
                    self.draw_nav_button(
                        &mut bmp,
                        ssh_rect,
                        self.t("settings.ssh"),
                        &self.tf(
                            "settings.ssh_server",
                            &[enabled_label(
                                self.settings.language,
                                self.settings.ssh_server,
                            )],
                        ),
                        Icon::ServerTower,
                        Action::OpenSubpage(SettingsSubpage::Ssh),
                        targets,
                    );
                }
            }
            SettingsSection::System => {
                if self.subpage == Some(SettingsSubpage::Info) {
                    self.render_info_subpage(&mut bmp, targets);
                } else {
                    self.draw_section_title(
                        &mut bmp,
                        Icon::Sliders,
                        self.t("settings.system_section"),
                        430,
                    );
                    let card = Rect {
                        x: MARGIN,
                        y: 448,
                        w: content_w,
                        h: 344,
                    };
                    self.draw_frame(&mut bmp, card, 2, 0);
                    let battery = match self.diag.battery {
                        Some(level) if self.diag.charging => {
                            self.tf("settings.battery_charging", &[&level.to_string()])
                        }
                        Some(level) => format!("{level}%"),
                        None => "—".to_string(),
                    };
                    let memory = if self.diag.mem_total_mb > 0 {
                        self.tf(
                            "settings.memory_value",
                            &[
                                &self.diag.mem_available_mb.to_string(),
                                &self.diag.mem_total_mb.to_string(),
                            ],
                        )
                    } else {
                        "—".to_string()
                    };
                    let rows = [
                        (Icon::Bolt, self.t("settings.battery"), battery),
                        (
                            Icon::Clock,
                            self.t("settings.uptime"),
                            format_uptime(self.settings.language, self.diag.uptime_minutes),
                        ),
                        (Icon::Sliders, self.t("settings.memory"), memory),
                    ];
                    for (index, (icon, label, value)) in rows.iter().enumerate() {
                        let row_y = card.y + 22 + index as i32 * 100;
                        icons::draw(&mut bmp, *icon, card.x + 36, row_y + 18, 50, 0);
                        self.draw_text(&mut bmp, label, card.x + 114, row_y + 40, 24.0, true, 0);
                        self.draw_text(&mut bmp, value, card.x + 114, row_y + 86, 34.0, false, 0);
                    }
                    let refresh_rect = Rect {
                        x: MARGIN,
                        y: 816,
                        w: content_w,
                        h: 104,
                    };
                    self.draw_icon_button(
                        &mut bmp,
                        refresh_rect,
                        self.t("settings.refresh_diag"),
                        Icon::Refresh,
                        Action::RefreshDiagnostics,
                        targets,
                    );
                    let info_rect = Rect {
                        x: MARGIN,
                        y: 948,
                        w: content_w,
                        h: 128,
                    };
                    self.draw_nav_button(
                        &mut bmp,
                        info_rect,
                        self.t("settings.info"),
                        self.t("settings.info_subtitle"),
                        Icon::Info,
                        Action::OpenSubpage(SettingsSubpage::Info),
                        targets,
                    );
                    let language_rect = Rect {
                        x: MARGIN,
                        y: 1092,
                        w: content_w,
                        h: 112,
                    };
                    self.draw_icon_button(
                        &mut bmp,
                        language_rect,
                        &self.tf("settings.language", &[self.settings.language.label()]),
                        Icon::Globe,
                        Action::ToggleLanguage,
                        targets,
                    );
                    self.draw_text(
                        &mut bmp,
                        self.t("settings.language_help"),
                        MARGIN,
                        1264,
                        24.0,
                        false,
                        0,
                    );
                }
            }
        }

        let back_rect = Rect {
            x: MARGIN,
            y: 1480,
            w: content_w,
            h: 96,
        };
        self.draw_icon_button(
            &mut bmp,
            back_rect,
            self.t("common.back"),
            Icon::ChevronLeft,
            Action::BackHome,
            targets,
        );
        bmp
    }

    fn draw_subpage_back(&self, bmp: &mut Bitmap, targets: &mut Vec<HitTarget>) {
        let back_rect = Rect {
            x: MARGIN,
            y: 382,
            w: 300,
            h: 68,
        };
        self.draw_icon_button(
            bmp,
            back_rect,
            self.t("common.back"),
            Icon::ChevronLeft,
            Action::BackToRoot,
            targets,
        );
    }

    fn render_library_subpage(&self, bmp: &mut Bitmap, targets: &mut Vec<HitTarget>) {
        let content_w = PAGE_W - 2 * MARGIN;
        self.draw_subpage_back(bmp, targets);
        self.draw_section_title(bmp, Icon::Folder, self.t("settings.library_section"), 516);
        let card = Rect {
            x: MARGIN,
            y: 540,
            w: content_w,
            h: 236,
        };
        self.draw_frame(bmp, card, 2, 0);
        let rows = [
            (
                Icon::Folder,
                self.t("settings.folder"),
                self.config.library_dir.display().to_string(),
            ),
            (
                Icon::Grid,
                self.t("settings.books"),
                self.tf("settings.books_found", &[&self.entries.len().to_string()]),
            ),
        ];
        for (index, (icon, label, value)) in rows.iter().enumerate() {
            let row_y = card.y + 20 + index as i32 * 104;
            icons::draw(bmp, *icon, card.x + 36, row_y + 18, 50, 0);
            self.draw_text(bmp, label, card.x + 114, row_y + 38, 24.0, true, 0);
            let value = self.truncate_text(value, (content_w - 160) as f32, 32.0, false);
            self.draw_text(bmp, &value, card.x + 114, row_y + 82, 32.0, false, 0);
        }
        let open_rect = Rect {
            x: MARGIN,
            y: 804,
            w: content_w,
            h: 112,
        };
        self.draw_icon_button(
            bmp,
            open_rect,
            self.t("settings.open_library"),
            Icon::Folder,
            Action::OpenLibrary,
            targets,
        );
        let rescan_rect = Rect {
            x: MARGIN,
            y: 932,
            w: content_w,
            h: 112,
        };
        self.draw_icon_button(
            bmp,
            rescan_rect,
            self.t("settings.rescan_library"),
            Icon::Refresh,
            Action::RescanLibrary,
            targets,
        );
        self.draw_text(
            bmp,
            self.t("settings.library_help"),
            MARGIN,
            1098,
            24.0,
            false,
            0,
        );
    }

    fn render_info_subpage(&self, bmp: &mut Bitmap, targets: &mut Vec<HitTarget>) {
        let content_w = PAGE_W - 2 * MARGIN;
        self.draw_subpage_back(bmp, targets);
        self.draw_section_title(bmp, Icon::Info, self.t("settings.info"), 516);
        let card = Rect {
            x: MARGIN,
            y: 540,
            w: content_w,
            h: 452,
        };
        self.draw_frame(bmp, card, 2, 0);
        let rows = [
            (
                Icon::Info,
                self.t("settings.device"),
                "KindlePaperWhite5".to_string(),
            ),
            (
                Icon::Grid,
                self.t("settings.screen"),
                format!(
                    "{} × {}",
                    self.config.layout.page_width, self.config.layout.page_height
                ),
            ),
            (
                Icon::Sliders,
                self.t("settings.engine"),
                format!("neoreader-engine {ENGINE_VERSION}"),
            ),
            (
                Icon::Eye,
                self.t("settings.theme"),
                self.t("settings.theme_value").to_string(),
            ),
        ];
        for (index, (icon, label, value)) in rows.iter().enumerate() {
            let row_y = card.y + 20 + index as i32 * 104;
            icons::draw(bmp, *icon, card.x + 36, row_y + 18, 50, 0);
            self.draw_text(bmp, label, card.x + 114, row_y + 38, 24.0, true, 0);
            self.draw_text(bmp, value, card.x + 114, row_y + 82, 34.0, false, 0);
        }
        self.draw_text(
            bmp,
            &format!(
                "{}: {}",
                self.t("settings.credits"),
                self.t("settings.credits_value")
            ),
            MARGIN,
            1056,
            24.0,
            false,
            0,
        );
    }

    fn render_text_subpage(&self, bmp: &mut Bitmap, targets: &mut Vec<HitTarget>) {
        let content_w = PAGE_W - 2 * MARGIN;
        self.draw_subpage_back(bmp, targets);
        self.draw_section_title(bmp, Icon::Sliders, self.t("settings.text_section"), 486);

        self.draw_text(bmp, self.t("settings.profile"), MARGIN, 516, 20.0, true, 0);
        let choice_gap = 12;
        let choice_w = (content_w - 2 * choice_gap) / 3;
        let profiles = [
            (
                ReadingProfile::Compact,
                "settings.profile_compact",
                "profile",
            ),
            (ReadingProfile::Normal, "settings.profile_normal", "profile"),
            (ReadingProfile::Large, "settings.profile_large", "profile"),
        ];
        for (index, (profile, key, _)) in profiles.iter().enumerate() {
            let rect = Rect {
                x: MARGIN + index as i32 * (choice_w + choice_gap),
                y: 526,
                w: choice_w,
                h: 60,
            };
            self.draw_choice_button(
                bmp,
                rect,
                self.t(key),
                self.settings.reading_profile == *profile,
                Action::SelectReadingProfile(*profile),
                targets,
            );
        }
        self.draw_text(
            bmp,
            self.t("settings.font_family"),
            MARGIN,
            616,
            20.0,
            true,
            0,
        );
        let families = [FontFamily::Sans, FontFamily::Serif, FontFamily::Mono];
        for (index, family) in families.iter().enumerate() {
            let rect = Rect {
                x: MARGIN + index as i32 * (choice_w + choice_gap),
                y: 626,
                w: choice_w,
                h: 60,
            };
            let label = font_family_label(self.settings.language, *family);
            self.draw_choice_button(
                bmp,
                rect,
                &label,
                self.settings.font_family == *family,
                Action::SelectFontFamily(*family),
                targets,
            );
        }

        let groups = [
            (
                self.t("settings.font_size"),
                format!("{:.0} pt", self.settings.font_size),
                Action::FontDown,
                Action::FontUp,
                732,
            ),
            (
                self.t("settings.margins"),
                format!("{:.0} px", self.settings.margin),
                Action::MarginDown,
                Action::MarginUp,
                852,
            ),
            (
                self.t("settings.line_height"),
                format!("{:.2}", self.settings.line_height),
                Action::LineHeightDown,
                Action::LineHeightUp,
                972,
            ),
        ];
        for (label, value, down, up, y) in groups {
            self.draw_text(bmp, label, MARGIN, y - 20, 24.0, true, 0);
            let side = 140;
            let gap = 14;
            let h = 72;
            let down_rect = Rect {
                x: MARGIN,
                y,
                w: side,
                h,
            };
            self.draw_icon_only_button(bmp, down_rect, Icon::Minus, down, targets);
            let value_rect = Rect {
                x: MARGIN + side + gap,
                y,
                w: content_w - 2 * (side + gap),
                h,
            };
            self.draw_frame(bmp, value_rect, 2, 0);
            self.draw_text_centered(bmp, &value, value_rect, 28.0, true, 0);
            let up_rect = Rect {
                x: PAGE_W - MARGIN - side,
                y,
                w: side,
                h,
            };
            self.draw_icon_only_button(bmp, up_rect, Icon::Plus, up, targets);
        }

        let half_gap = 16;
        let half_w = (content_w - half_gap) / 2;
        let justify_rect = Rect {
            x: MARGIN,
            y: 1070,
            w: half_w,
            h: 64,
        };
        let justify_label = self.tf(
            "settings.justify",
            &[enabled_label(
                self.settings.language,
                self.settings.justify_text,
            )],
        );
        self.draw_choice_button(
            bmp,
            justify_rect,
            &justify_label,
            self.settings.justify_text,
            Action::ToggleJustifyText,
            targets,
        );
        let indent_rect = Rect {
            x: MARGIN + half_w + half_gap,
            y: 1070,
            w: content_w - half_w - half_gap,
            h: 64,
        };
        let indent_value = self.tf(
            "settings.em_value",
            &[&format!("{:.0}", self.settings.paragraph_indent)],
        );
        let indent_label = self.tf("settings.paragraph_indent", &[&indent_value]);
        self.draw_button(
            bmp,
            indent_rect,
            &indent_label,
            Action::CycleParagraphIndent,
            targets,
        );
        let gap_rect = Rect {
            x: MARGIN,
            y: 1150,
            w: content_w,
            h: 64,
        };
        let gap_value = self.tf(
            "settings.em_value",
            &[&format!("{:.1}", self.settings.paragraph_gap)],
        );
        let gap_label = self.tf("settings.paragraph_gap", &[&gap_value]);
        self.draw_button(
            bmp,
            gap_rect,
            &gap_label,
            Action::CycleParagraphGap,
            targets,
        );
        self.draw_text(
            bmp,
            self.t("settings.text_help"),
            MARGIN,
            1262,
            22.0,
            false,
            0,
        );
    }

    fn render_network_page(&self, bmp: &mut Bitmap, targets: &mut Vec<HitTarget>) {
        let content_w = PAGE_W - 2 * MARGIN;
        self.draw_subpage_back(bmp, targets);
        match self.subpage {
            Some(SettingsSubpage::Wifi) => {
                self.draw_section_title(
                    bmp,
                    if self.wifi_status.enabled {
                        Icon::Wifi
                    } else {
                        Icon::WifiOff
                    },
                    self.t("settings.wifi_section"),
                    516,
                );
                let wifi_rect = Rect {
                    x: MARGIN,
                    y: 540,
                    w: content_w,
                    h: 112,
                };
                self.draw_icon_button(
                    bmp,
                    wifi_rect,
                    &self.tf(
                        "settings.wifi_toggle",
                        &[enabled_label(
                            self.settings.language,
                            self.wifi_status.enabled,
                        )],
                    ),
                    if self.wifi_status.enabled {
                        Icon::Wifi
                    } else {
                        Icon::WifiOff
                    },
                    Action::ToggleWifi,
                    targets,
                );
                let card = Rect {
                    x: MARGIN,
                    y: 684,
                    w: content_w,
                    h: 332,
                };
                self.draw_frame(bmp, card, 2, 0);
                let rows = [
                    (
                        Icon::Info,
                        self.t("settings.state"),
                        wifi_state_label(self.settings.language, &self.wifi_status),
                    ),
                    (
                        Icon::Wifi,
                        self.t("settings.network_name"),
                        self.wifi_status
                            .ssid
                            .clone()
                            .unwrap_or_else(|| "—".to_string()),
                    ),
                    (
                        Icon::Grid,
                        self.t("settings.ip"),
                        self.wifi_status
                            .ip
                            .clone()
                            .unwrap_or_else(|| "—".to_string()),
                    ),
                ];
                for (index, (icon, label, value)) in rows.iter().enumerate() {
                    let row_y = card.y + 20 + index as i32 * 100;
                    icons::draw(bmp, *icon, card.x + 36, row_y + 18, 50, 0);
                    self.draw_text(bmp, label, card.x + 114, row_y + 38, 24.0, true, 0);
                    self.draw_text(bmp, value, card.x + 114, row_y + 82, 32.0, false, 0);
                }
                let networks_rect = Rect {
                    x: MARGIN,
                    y: 1040,
                    w: content_w,
                    h: 112,
                };
                self.draw_icon_button(
                    bmp,
                    networks_rect,
                    self.t("settings.wifi_networks"),
                    Icon::Wifi,
                    Action::OpenWifiNetworks,
                    targets,
                );
                let refresh_rect = Rect {
                    x: MARGIN,
                    y: 1168,
                    w: content_w,
                    h: 96,
                };
                self.draw_icon_button(
                    bmp,
                    refresh_rect,
                    self.t("settings.refresh_status"),
                    Icon::Refresh,
                    Action::RefreshWifi,
                    targets,
                );
                self.draw_text(
                    bmp,
                    self.t("settings.wifi_help"),
                    MARGIN,
                    1320,
                    22.0,
                    false,
                    0,
                );
            }
            Some(SettingsSubpage::WifiNetworks) => {
                let back_rect = Rect {
                    x: MARGIN,
                    y: 382,
                    w: 300,
                    h: 68,
                };
                self.draw_icon_button(
                    bmp,
                    back_rect,
                    self.t("common.back"),
                    Icon::ChevronLeft,
                    Action::BackToWifi,
                    targets,
                );
                self.draw_section_title(
                    bmp,
                    if self.wifi_status.enabled {
                        Icon::Wifi
                    } else {
                        Icon::WifiOff
                    },
                    self.t("settings.wifi_networks"),
                    516,
                );
                let scan_rect = Rect {
                    x: PAGE_W - MARGIN - 260,
                    y: 452,
                    w: 260,
                    h: 68,
                };
                self.draw_icon_button(
                    bmp,
                    scan_rect,
                    self.t("settings.wifi_scan"),
                    Icon::Refresh,
                    Action::ScanWifi,
                    targets,
                );
                if !self.wifi_status.enabled {
                    self.draw_text(
                        bmp,
                        self.t("settings.wifi_off_hint"),
                        MARGIN,
                        620,
                        28.0,
                        false,
                        0,
                    );
                    let enable_rect = Rect {
                        x: MARGIN,
                        y: 676,
                        w: 420,
                        h: 104,
                    };
                    self.draw_icon_button(
                        bmp,
                        enable_rect,
                        self.t("settings.wifi_turn_on"),
                        Icon::Wifi,
                        Action::ToggleWifi,
                        targets,
                    );
                } else if self.wifi_networks.is_empty() {
                    let message = self
                        .wifi_message
                        .clone()
                        .unwrap_or_else(|| self.t("settings.wifi_no_networks").to_string());
                    let message = self.truncate_text(&message, content_w as f32, 26.0, false);
                    self.draw_text(bmp, &message, MARGIN, 620, 26.0, false, 0);
                } else {
                    let total_pages = self
                        .wifi_networks
                        .len()
                        .div_ceil(WIFI_NETWORKS_PER_PAGE)
                        .max(1);
                    let page = self.wifi_scan_page.min(total_pages - 1);
                    let start = page * WIFI_NETWORKS_PER_PAGE;
                    let mut list_y = 556;
                    if let Some(message) = &self.wifi_message {
                        let message = self.truncate_text(message, content_w as f32, 22.0, false);
                        self.draw_text(bmp, &message, MARGIN, 560, 22.0, false, 0);
                        list_y = 584;
                    }
                    let row_h = 146;
                    for (row, index) in (start
                        ..self.wifi_networks.len().min(start + WIFI_NETWORKS_PER_PAGE))
                        .enumerate()
                    {
                        let network = &self.wifi_networks[index];
                        let rect = Rect {
                            x: MARGIN,
                            y: list_y + row as i32 * row_h,
                            w: content_w,
                            h: 128,
                        };
                        self.draw_frame(bmp, rect, 2, 0);
                        let ssid =
                            self.truncate_text(&network.ssid, (content_w - 150) as f32, 30.0, true);
                        self.draw_text(bmp, &ssid, rect.x + 28, rect.y + 48, 30.0, true, 0);
                        let signal = self.tf(
                            "settings.wifi_signal",
                            &[&network.signal.to_string(), &network.max_signal.to_string()],
                        );
                        let security = if network.known {
                            self.t("settings.wifi_known")
                        } else if network.secured {
                            self.t("settings.wifi_secured")
                        } else {
                            self.t("settings.wifi_open")
                        };
                        let meta = format!("{signal} · {security}");
                        let meta = self.truncate_text(&meta, (content_w - 150) as f32, 22.0, false);
                        self.draw_text(bmp, &meta, rect.x + 28, rect.y + 90, 22.0, false, 0);
                        icons::draw(
                            bmp,
                            Icon::ChevronRight,
                            rect.x + rect.w - 58,
                            rect.y + (rect.h - 34) / 2,
                            34,
                            0,
                        );
                        targets.push(HitTarget {
                            rect,
                            action: Action::SelectWifiNetwork(index),
                        });
                    }
                    if total_pages > 1 {
                        let y = 1316;
                        let prev_rect = Rect {
                            x: MARGIN,
                            y,
                            w: 250,
                            h: 64,
                        };
                        let next_rect = Rect {
                            x: PAGE_W - MARGIN - 250,
                            y,
                            w: 250,
                            h: 64,
                        };
                        if page > 0 {
                            self.draw_button(
                                bmp,
                                prev_rect,
                                self.t("library.previous"),
                                Action::WifiPagePrev,
                                targets,
                            );
                        }
                        if page + 1 < total_pages {
                            self.draw_button(
                                bmp,
                                next_rect,
                                self.t("library.next"),
                                Action::WifiPageNext,
                                targets,
                            );
                        }
                        let pager = format!("{} / {}", page + 1, total_pages);
                        self.draw_text(bmp, &pager, MARGIN, 1420, 22.0, false, 0);
                    }
                }
            }
            Some(SettingsSubpage::WifiPassword) => {
                let back_rect = Rect {
                    x: MARGIN,
                    y: 382,
                    w: 300,
                    h: 68,
                };
                self.draw_icon_button(
                    bmp,
                    back_rect,
                    self.t("common.back"),
                    Icon::ChevronLeft,
                    Action::BackToWifiNetworks,
                    targets,
                );
                self.draw_section_title(
                    bmp,
                    Icon::Lock,
                    self.t("settings.wifi_password_title"),
                    516,
                );
                let target = self.wifi_target_ssid.clone().unwrap_or_default();
                let target_label = self.tf("settings.wifi_password_label", &[&target]);
                let target_label = self.truncate_text(&target_label, content_w as f32, 26.0, true);
                self.draw_text(bmp, &target_label, MARGIN, 574, 26.0, true, 0);
                if let Some(message) = &self.wifi_message {
                    let message = self.truncate_text(message, content_w as f32, 22.0, false);
                    self.draw_text(bmp, &message, MARGIN, 612, 22.0, false, 0);
                }
                let input = Rect {
                    x: MARGIN,
                    y: 636,
                    w: content_w,
                    h: 104,
                };
                self.draw_frame(bmp, input, 2, 0);
                let clear_rect = Rect {
                    x: input.x + input.w - 156,
                    y: input.y + 18,
                    w: 140,
                    h: 68,
                };
                self.draw_key(
                    bmp,
                    clear_rect,
                    self.t("search.clear"),
                    Action::SearchClear,
                    targets,
                );
                let input_max = (clear_rect.x - 16 - (input.x + 24)) as f32;
                if self.wifi_password.is_empty() {
                    let placeholder = self.truncate_text(
                        self.t("settings.wifi_password_placeholder"),
                        input_max,
                        28.0,
                        false,
                    );
                    self.draw_text(
                        bmp,
                        &placeholder,
                        input.x + 24,
                        input.y + 62,
                        28.0,
                        false,
                        0,
                    );
                } else {
                    let masked = "•".repeat(self.wifi_password.chars().count());
                    let masked = self.truncate_text(&masked, input_max, 32.0, true);
                    self.draw_text(bmp, &masked, input.x + 24, input.y + 64, 32.0, true, 0);
                }
                let connect_label = self.t("settings.wifi_connect");
                self.draw_keyboard(bmp, targets, connect_label);
            }
            Some(SettingsSubpage::Ssh) => {
                self.draw_section_title(
                    bmp,
                    Icon::ServerTower,
                    self.t("settings.ssh_section"),
                    516,
                );
                let ssh_rect = Rect {
                    x: MARGIN,
                    y: 540,
                    w: content_w,
                    h: 112,
                };
                self.draw_icon_button(
                    bmp,
                    ssh_rect,
                    &self.tf(
                        "settings.ssh_server",
                        &[enabled_label(
                            self.settings.language,
                            self.settings.ssh_server,
                        )],
                    ),
                    Icon::ServerTower,
                    Action::ToggleSshServer,
                    targets,
                );
                self.draw_text(
                    bmp,
                    self.t("settings.ssh_help1"),
                    MARGIN,
                    724,
                    24.0,
                    false,
                    0,
                );
                self.draw_text(
                    bmp,
                    self.t("settings.ssh_help2"),
                    MARGIN,
                    770,
                    24.0,
                    false,
                    0,
                );
            }
            _ => {}
        }
    }

    /// Convert the current screen to PGM bytes without requiring a display.
    pub fn snapshot_bytes(&mut self) -> Vec<u8> {
        self.render().to_pgm()
    }
}

fn bool_flag(value: bool) -> u8 {
    if value {
        1
    } else {
        0
    }
}

fn enabled_label(lang: Language, enabled: bool) -> &'static str {
    i18n::tr(
        lang,
        if enabled {
            "common.enabled"
        } else {
            "common.disabled"
        },
    )
}

fn format_uptime(lang: Language, minutes: u64) -> String {
    if minutes >= 1440 {
        i18n::fmt(
            lang,
            "time.days_hours",
            &[
                &(minutes / 1440).to_string(),
                &((minutes % 1440) / 60).to_string(),
            ],
        )
    } else if minutes >= 60 {
        i18n::fmt(
            lang,
            "time.hours_minutes",
            &[&(minutes / 60).to_string(), &(minutes % 60).to_string()],
        )
    } else {
        i18n::fmt(lang, "time.minutes", &[&minutes.to_string()])
    }
}

fn load_settings(data_dir: &Path) -> AppSettings {
    let mut settings = AppSettings::default();
    if let Ok(text) = fs::read_to_string(data_dir.join("settings.tsv")) {
        for line in text.lines() {
            let Some((key, value)) = line.split_once('\t') else {
                continue;
            };
            match key {
                "autostart" => settings.autostart = value.trim() == "1",
                "night_mode" => settings.night_mode = value.trim() == "1",
                "ssh_server" => settings.ssh_server = value.trim() == "1",
                "sleep_timeout" => {
                    if let Ok(minutes) = value.trim().parse::<u32>() {
                        settings.sleep_timeout_minutes = minutes;
                    }
                }
                "touch_zones" => settings.invert_touch_zones = value.trim() == "inverted",
                "language" => {
                    if let Some(language) = Language::from_code(value) {
                        settings.language = language;
                    }
                }
                "font_size" => {
                    if let Ok(size) = value.trim().parse::<f32>() {
                        settings.font_size = size.clamp(24.0, 64.0);
                    }
                }
                "margin" => {
                    if let Ok(margin) = value.trim().parse::<f32>() {
                        settings.margin = margin.clamp(24.0, 180.0);
                    }
                }
                "line_height" => {
                    if let Ok(line_height) = value.trim().parse::<f32>() {
                        settings.line_height = line_height.clamp(1.0, 2.4);
                    }
                }
                "keyboard_layout" => {
                    settings.keyboard_layout = KeyboardLayout::from_code(value);
                }
                "refresh_mode" => {
                    settings.refresh_mode = RefreshMode::from_code(value);
                }
                "reading_profile" => {
                    settings.reading_profile = ReadingProfile::from_code(value);
                }
                "font_family" => {
                    settings.font_family = font_family_from_code(value);
                }
                "justify_text" => settings.justify_text = value.trim() == "1",
                "paragraph_indent" => {
                    if let Ok(indent) = value.trim().parse::<f32>() {
                        settings.paragraph_indent = indent.clamp(0.0, 4.0);
                    }
                }
                "paragraph_gap" => {
                    if let Ok(gap) = value.trim().parse::<f32>() {
                        settings.paragraph_gap = gap.clamp(0.0, 3.0);
                    }
                }
                "library_sort" => {
                    settings.library_sort = LibrarySort::from_code(value);
                }
                "library_view" => {
                    settings.library_view = LibraryView::from_code(value);
                }
                _ => {}
            }
        }
    }
    settings
}

fn refresh_mode_label(lang: Language, mode: RefreshMode) -> String {
    let key = match mode {
        RefreshMode::Auto => "settings.refresh_auto",
        RefreshMode::Full => "settings.refresh_full",
        RefreshMode::Partial => "settings.refresh_partial",
    };
    i18n::tr(lang, key).to_string()
}

fn sleep_timeout_label(lang: Language, minutes: u32) -> String {
    if minutes == 0 {
        i18n::tr(lang, "common.off").to_string()
    } else {
        i18n::fmt(lang, "common.minutes", &[&minutes.to_string()])
    }
}

fn wifi_summary(lang: Language, status: &WifiStatus) -> String {
    if !status.enabled {
        i18n::tr(lang, "common.off").to_string()
    } else if status.connected {
        match &status.ssid {
            Some(ssid) if !ssid.is_empty() => i18n::fmt(lang, "settings.wifi_connected", &[ssid]),
            _ => i18n::tr(lang, "common.connected").to_string(),
        }
    } else {
        i18n::tr(lang, "common.no_connection").to_string()
    }
}

fn wifi_state_label(lang: Language, status: &WifiStatus) -> String {
    if !status.enabled {
        i18n::tr(lang, "common.off").to_string()
    } else if status.connected {
        i18n::tr(lang, "common.connected").to_string()
    } else {
        i18n::tr(lang, "common.disconnected").to_string()
    }
}

fn battery_icon(diag: &DiagStatus) -> Icon {
    if diag.charging {
        return Icon::BatteryCharging;
    }
    match diag.battery {
        Some(level) if level >= 75 => Icon::BatteryFull,
        Some(level) if level >= 35 => Icon::BatteryMedium,
        Some(_) => Icon::BatteryLow,
        None => Icon::Battery,
    }
}

fn percent(page: usize, total: usize) -> usize {
    page.saturating_mul(100)
        .saturating_add(total / 2)
        .checked_div(total)
        .unwrap_or(0)
}

fn file_modified(path: &Path) -> u64 {
    fs::metadata(path)
        .ok()
        .and_then(|meta| meta.modified().ok())
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

fn file_title(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .or_else(|| path.file_stem().and_then(|stem| stem.to_str()))
        .filter(|title| !title.is_empty())
        .unwrap_or("Libro")
        .to_string()
}

fn is_supported_book(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| ext.to_ascii_lowercase())
            .as_deref(),
        Some("txt" | "text" | "html" | "htm" | "xhtml" | "epub")
    )
}

fn scan_dir(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if depth > 4 {
        return;
    }
    let Ok(read_dir) = fs::read_dir(dir) else {
        return;
    };
    for entry in read_dir.flatten() {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if name.starts_with('.') {
            continue;
        }
        if path.is_dir() {
            scan_dir(&path, depth + 1, out);
        } else if path.is_file() && is_supported_book(&path) {
            out.push(path);
        }
    }
}

pub fn scan_library(dir: &Path) -> Vec<LibraryEntry> {
    let mut paths = Vec::new();
    scan_dir(dir, 0, &mut paths);
    let mut entries: Vec<LibraryEntry> = paths
        .into_iter()
        .map(|path| {
            let modified = file_modified(&path);
            if let Ok(metadata) = read_book_metadata(&path) {
                LibraryEntry {
                    title: metadata.title,
                    author: metadata.author.filter(|author| !author.trim().is_empty()),
                    format: metadata.format.to_string(),
                    path,
                    modified,
                }
            } else {
                let format = path
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .map(|ext| ext.to_ascii_uppercase())
                    .unwrap_or_else(|| "TXT".to_string());
                LibraryEntry {
                    title: file_title(&path),
                    author: None,
                    format,
                    path,
                    modified,
                }
            }
        })
        .collect();
    entries.sort_by(|a, b| {
        a.title
            .to_lowercase()
            .cmp(&b.title.to_lowercase())
            .then_with(|| a.path.cmp(&b.path))
    });
    entries
}

fn load_bookmarks(data_dir: &Path) -> HashMap<String, Vec<BookmarkPosition>> {
    let mut bookmarks: HashMap<String, Vec<BookmarkPosition>> = HashMap::new();
    if let Ok(text) = fs::read_to_string(data_dir.join("bookmarks.tsv")) {
        for line in text.lines() {
            let mut parts = line.split('\t');
            let (Some(path), Some(block), Some(char_index)) =
                (parts.next(), parts.next(), parts.next())
            else {
                continue;
            };
            if let (Ok(block_index), Ok(char_index)) =
                (block.parse::<usize>(), char_index.parse::<usize>())
            {
                let list = bookmarks.entry(path.to_string()).or_default();
                let position = BookmarkPosition {
                    block_index,
                    char_index,
                };
                if !list.contains(&position) {
                    list.push(position);
                }
            }
        }
    }
    for list in bookmarks.values_mut() {
        list.sort();
        list.dedup();
    }
    bookmarks
}

fn load_highlights(data_dir: &Path) -> HashMap<String, Vec<TextHighlight>> {
    let mut highlights: HashMap<String, Vec<TextHighlight>> = HashMap::new();
    if let Ok(text) = fs::read_to_string(data_dir.join("highlights.tsv")) {
        for line in text.lines() {
            let parts: Vec<&str> = line.splitn(5, '\t').collect();
            if parts.len() < 2 {
                continue;
            }
            let path = parts[0].to_string();
            let Ok(block_index) = parts[1].parse::<usize>() else {
                continue;
            };
            let (char_start, char_end, note) = if parts.len() >= 4 {
                (
                    parts[2].parse::<usize>().unwrap_or(0),
                    parts[3].parse::<usize>().unwrap_or(usize::MAX),
                    parts.get(4).copied().unwrap_or("").to_string(),
                )
            } else {
                // Legacy 0.5–0.7 format: path<TAB>block (whole paragraph).
                (0, usize::MAX, String::new())
            };
            if char_end <= char_start {
                continue;
            }
            let list = highlights.entry(path).or_default();
            let highlight = TextHighlight {
                block_index,
                char_start,
                char_end,
                note: note.trim_end_matches(['\r', '\n']).to_string(),
            };
            if !list.contains(&highlight) {
                list.push(highlight);
            }
        }
    }
    for list in highlights.values_mut() {
        list.sort_by_key(|h| (h.block_index, h.char_start, h.char_end));
        list.dedup();
    }
    highlights
}

fn load_state(data_dir: &Path) -> (HashMap<String, ProgressRecord>, Option<PathBuf>) {
    let mut progress = HashMap::new();
    if let Ok(text) = fs::read_to_string(data_dir.join("progress.tsv")) {
        for line in text.lines() {
            let mut parts = line.split('\t');
            let (Some(path), Some(page), Some(total)) = (parts.next(), parts.next(), parts.next())
            else {
                continue;
            };
            if let (Ok(page), Ok(total_pages)) = (page.parse(), total.parse()) {
                progress.insert(path.to_string(), ProgressRecord { page, total_pages });
            }
        }
    }
    let last = fs::read_to_string(data_dir.join("last_read.txt"))
        .ok()
        .map(|text| PathBuf::from(text.trim()))
        .filter(|path| !path.as_os_str().is_empty());
    (progress, last)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(name: &str) -> PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "neoreader-app-test-{name}-{}-{stamp}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn copy_sample(dir: &Path, name: &str) {
        let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../engine/examples")
            .join(name);
        fs::copy(source, dir.join(name)).unwrap();
    }

    fn light_slider_x(level: u8, max: u8) -> i32 {
        let max = max.max(1) as i32;
        let level = (level as i32).min(max);
        MARGIN + (2 * level + 1) * (PAGE_W - 2 * MARGIN) / (2 * (max + 1))
    }

    #[test]
    fn home_scan_open_turn_page_and_persist() {
        let root = temp_dir("flow");
        let library = root.join("library");
        let data = root.join("data");
        fs::create_dir_all(&library).unwrap();
        copy_sample(&library, "sample.epub");
        copy_sample(&library, "sample.txt");

        let mut app = App::new(AppConfig::new(&library, &data)).unwrap();
        assert_eq!(app.screen(), Screen::Home);
        assert_eq!(app.entries().len(), 2);
        assert_eq!(app.entries()[0].format, "EPUB");
        assert_eq!(app.entries()[0].author.as_deref(), Some("NeoReader"));
        assert_eq!(app.entries()[0].title, "El motor propio de NeoReader");

        let home = app.render();
        assert_eq!((home.width, home.height), (1236, 1648));
        assert!(home.ink_ratio() > 0.001);
        // Tap the Biblioteca button (buttons are centered in their rectangles).
        assert!(app.tap(618, 802));
        assert_eq!(app.screen(), Screen::Library);

        let library_img = app.render();
        assert!(library_img.ink_ratio() > 0.001);
        // First entry row starts at y=286 and has height 208.
        assert!(app.tap(618, 390));
        assert_eq!(app.screen(), Screen::Reader);
        let reader = app.reader_state().unwrap();
        assert_eq!(reader.document.page_count(), 2);
        assert_eq!(reader.page, 1);
        let page1 = app.render();
        assert!(page1.ink_ratio() > 0.001);

        // Tap the right page-turn zone.
        assert!(app.tap(1100, 900));
        assert_eq!(app.reader_state().unwrap().page, 2);
        let page2 = app.render();
        assert!(page2.ink_ratio() > 0.001);
        // Left zone goes back.
        assert!(app.tap(100, 900));
        assert_eq!(app.reader_state().unwrap().page, 1);

        // Back to library, then home.
        assert!(app.tap(150, 40));
        assert_eq!(app.screen(), Screen::Library);
        app.render();
        assert!(app.tap(1000, 74));
        assert_eq!(app.screen(), Screen::Home);

        // Persisted progress and last_read are own TSV/TXT files.
        assert!(data.join("progress.tsv").is_file());
        assert!(data.join("last_read.txt").is_file());
        let progress = fs::read_to_string(data.join("progress.tsv")).unwrap();
        assert!(progress.contains("sample.epub\t1\t2"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn home_carousel_pages_covers_and_opens_books() {
        let root = temp_dir("carousel");
        let library = root.join("library");
        let data = root.join("data");
        fs::create_dir_all(&library).unwrap();
        let source =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../engine/examples/sample.txt");
        for name in ["a.txt", "b.txt", "c.txt", "d.txt"] {
            fs::copy(&source, library.join(name)).unwrap();
        }
        let mut app = App::new(AppConfig::new(&library, &data)).unwrap();
        let home = app.render();
        assert!(home.ink_ratio() > 0.001);
        assert_eq!(app.home_carousel_page, 0);
        assert_eq!(app.entries().len(), 4);
        // Right arrow on first carousel page -> second page (4th book only).
        assert!(app.tap(1132, 1259));
        assert_eq!(app.home_carousel_page, 1);
        let _ = app.render();
        assert!(app.tap(104, 1259)); // left arrow back to first page
        assert_eq!(app.home_carousel_page, 0);
        let _ = app.render();
        assert!(app.tap(1132, 1259));
        let _ = app.render();
        // The single card on the last page is centered and opens the 4th book.
        let expected_title = app.entries()[3].title.clone();
        assert_eq!(expected_title, "d");
        assert!(app.tap(617, 1259));
        assert_eq!(app.screen(), Screen::Reader);
        assert_eq!(
            app.reader_state().unwrap().book.metadata.title,
            expected_title
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn library_sort_view_filter_covers_and_persistence() {
        let root = temp_dir("library-tools");
        let library = root.join("library");
        let data = root.join("data");
        fs::create_dir_all(&library).unwrap();
        copy_sample(&library, "sample.epub");
        let source =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../engine/examples/sample.txt");
        fs::copy(&source, library.join("Alfa.txt")).unwrap();
        fs::copy(&source, library.join("Zeta.txt")).unwrap();
        let sample_path = library.join("sample.epub");
        let set_mtime = |path: &Path, secs: u64| {
            let file = fs::File::options().write(true).open(path).unwrap();
            file.set_modified(UNIX_EPOCH + std::time::Duration::from_secs(secs))
                .unwrap();
        };
        set_mtime(&library.join("Alfa.txt"), 100);
        set_mtime(&library.join("Zeta.txt"), 200);
        set_mtime(&sample_path, 300);

        let mut app = App::new(AppConfig::new(&library, &data)).unwrap();
        app.progress.insert(
            sample_path.to_string_lossy().to_string(),
            ProgressRecord {
                page: 2,
                total_pages: 2,
            },
        );
        let titles = |app: &App| -> Vec<String> {
            app.library_visible_indices()
                .into_iter()
                .map(|index| app.entries()[index].title.clone())
                .collect()
        };
        assert_eq!(
            titles(&app),
            vec!["Alfa", "El motor propio de NeoReader", "Zeta"]
        );

        let _ = app.render();
        assert!(app.tap(618, 802)); // Home -> Biblioteca
        assert_eq!(app.screen(), Screen::Library);
        let _ = app.render();
        assert_eq!(app.cover_cache.len(), 3);
        assert!(app.cover_cache.values().all(Option::is_none));

        // Real cover uses the cached image and changes the visible pixels.
        let before_cover = app.render();
        app.cover_cache.insert(
            library.join("Alfa.txt"),
            Some(Rc::new(ImageData {
                width: 2,
                height: 2,
                gray: vec![0, 0, 0, 0],
            })),
        );
        let with_cover = app.render();
        assert_ne!(before_cover.pixels, with_cover.pixels);

        // Sort cycles: Title -> Author -> Progress -> Date -> Title.
        assert!(app.tap(272, 231));
        assert_eq!(app.settings().library_sort, LibrarySort::Author);
        let _ = app.render();
        assert_eq!(titles(&app)[2], "El motor propio de NeoReader");
        assert!(app.tap(272, 231));
        assert_eq!(app.settings().library_sort, LibrarySort::Progress);
        let _ = app.render();
        assert_eq!(titles(&app)[0], "El motor propio de NeoReader");
        assert!(app.tap(272, 231));
        assert_eq!(app.settings().library_sort, LibrarySort::Date);
        let _ = app.render();
        assert_eq!(
            titles(&app),
            vec!["El motor propio de NeoReader", "Zeta", "Alfa"]
        );
        assert!(app.tap(272, 231));
        assert_eq!(app.settings().library_sort, LibrarySort::Title);
        let _ = app.render();

        // List <-> Grid view toggle.
        assert!(app.tap(632, 231));
        assert_eq!(app.settings().library_view, LibraryView::Grid);
        let grid = app.render();
        assert!(grid.ink_ratio() > 0.001);
        assert!(app.tap(632, 231));
        assert_eq!(app.settings().library_view, LibraryView::List);
        let _ = app.render();

        // Filter screen reuses the on-screen keyboard, filters live and persists
        // the query when returning to the library.
        assert!(app.tap(978, 231));
        assert!(app.library_filter_open);
        let filter_screen = app.render();
        assert!(filter_screen.ink_ratio() > 0.001);
        assert!(app.tap(123, 1064)); // a
        assert!(app.tap(1003, 1064)); // l
        assert!(app.tap(453, 1064)); // f
        assert_eq!(app.library_filter, "alf");
        let _ = app.render();
        assert_eq!(titles(&app), vec!["Alfa"]);
        assert!(app.tap(172, 44)); // back to library, filter stays
        assert!(!app.library_filter_open);
        let _ = app.render();
        assert_eq!(titles(&app), vec!["Alfa"]);
        assert!(app.tap(978, 231));
        let _ = app.render();
        assert!(app.tap(1078, 218)); // clear filter
        assert!(app.library_filter.is_empty());
        let _ = app.render();
        assert_eq!(titles(&app).len(), 3);
        assert!(app.tap(172, 44));
        let _ = app.render();

        // Filter result opens the matching book.
        assert!(app.tap(978, 231));
        let _ = app.render();
        assert!(app.tap(123, 1064));
        assert!(app.tap(1003, 1064));
        assert!(app.tap(453, 1064));
        let _ = app.render();
        assert!(app.tap(618, 345));
        assert_eq!(app.screen(), Screen::Reader);
        assert_eq!(app.reader_state().unwrap().book.metadata.title, "Alfa");
        assert!(!app.library_filter_open);
        drop(app);

        // Library sort/view persist in settings.tsv.
        let data2 = root.join("data2");
        let mut app2 = App::new(AppConfig::new(&library, &data2)).unwrap();
        let _ = app2.render();
        app2.tap(618, 802);
        let _ = app2.render();
        app2.tap(632, 231);
        app2.tap(272, 231);
        app2.tap(272, 231);
        app2.tap(272, 231);
        assert_eq!(app2.settings().library_view, LibraryView::Grid);
        assert_eq!(app2.settings().library_sort, LibrarySort::Date);
        drop(app2);
        let app3 = App::new(AppConfig::new(&library, &data2)).unwrap();
        assert_eq!(app3.settings().library_view, LibraryView::Grid);
        assert_eq!(app3.settings().library_sort, LibrarySort::Date);
        let saved = fs::read_to_string(data2.join("settings.tsv")).unwrap();
        assert!(saved.contains("library_sort\tdate"));
        assert!(saved.contains("library_view\tgrid"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn settings_screen_toggles_and_persists() {
        let root = temp_dir("settings");
        let library = root.join("library");
        let data = root.join("data");
        fs::create_dir_all(&library).unwrap();
        copy_sample(&library, "sample.epub");

        let mut app = App::new(AppConfig::new(&library, &data)).unwrap();
        let home = app.render();
        assert!(home.ink_ratio() > 0.001);
        // Home has a Settings button below Biblioteca.
        assert!(app.tap(618, 930));
        assert_eq!(app.screen(), Screen::Settings);
        assert_eq!(app.settings_section(), SettingsSection::General);
        let settings_img = app.render();
        assert!(settings_img.ink_ratio() > 0.001);

        // General: Autoarranque, sleep timeout and suspend now.
        assert!(app.tap(618, 648));
        assert!(!app.settings().autostart);
        assert_eq!(app.settings().sleep_timeout_minutes, 5);
        assert!(app.tap(618, 970));
        assert_eq!(app.settings().sleep_timeout_minutes, 15);
        assert!(app.tap(618, 1094));
        assert!(app.is_sleeping());
        let sleep_img = app.render();
        assert!(sleep_img.ink_ratio() > 0.0001);
        assert!(sleep_img.ink_ratio() < 0.2);
        app.wake();
        assert!(!app.is_sleeping());
        let _ = app.render();

        // Biblioteca is a subpage of General.
        assert!(app.tap(618, 512));
        assert_eq!(app.subpage(), Some(SettingsSubpage::Library));
        let library_section = app.render();
        assert!(library_section.ink_ratio() > 0.001);
        assert!(app.tap(618, 988));
        assert_eq!(app.entries().len(), 1);
        let _ = app.render();
        assert!(app.tap(212, 416));
        assert_eq!(app.subpage(), None);
        let _ = app.render();

        // Sistema: diagnostics refresh, language switch and Información subpage.
        assert!(app.tap(894, 312));
        assert_eq!(app.settings_section(), SettingsSection::System);
        let system_section = app.render();
        assert!(system_section.ink_ratio() > 0.001);
        assert!(app.tap(618, 868));
        assert!(app.diag_status().mem_total_mb > 0 || app.diag_status().uptime_minutes > 0);
        assert_eq!(app.settings().language, Language::Es);
        assert!(app.tap(618, 1012));
        assert_eq!(app.subpage(), Some(SettingsSubpage::Info));
        let info_section = app.render();
        assert!(info_section.ink_ratio() > 0.001);
        assert!(app.tap(212, 416));
        assert_eq!(app.subpage(), None);
        let _ = app.render();
        assert!(app.tap(618, 1148));
        assert_eq!(app.settings().language, Language::En);
        let _ = app.render();

        // Lectura: Texto subpage with profiles, font family, sizes and styles.
        assert!(app.tap(894, 214));
        assert_eq!(app.settings_section(), SettingsSection::Reading);
        let reading = app.render();
        assert!(reading.ink_ratio() > 0.001);
        assert!(app.tap(618, 514));
        assert_eq!(app.subpage(), Some(SettingsSubpage::Text));
        let text_page = app.render();
        assert!(text_page.ink_ratio() > 0.001);
        assert!(app.tap(250, 556)); // Compact profile
        assert_eq!(app.settings().reading_profile, ReadingProfile::Compact);
        assert_eq!(app.settings().font_size, 32.0);
        assert_eq!(app.settings().margin, 48.0);
        assert!((app.settings().line_height - 1.30).abs() < 0.001);
        assert!((app.settings().paragraph_gap - 0.35).abs() < 0.001);
        let _ = app.render();
        assert!(app.tap(618, 556)); // Normal profile
        assert_eq!(app.settings().reading_profile, ReadingProfile::Normal);
        assert_eq!(app.settings().font_size, 38.0);
        assert_eq!(app.settings().margin, 72.0);
        let _ = app.render();
        assert!(app.tap(618, 656)); // Serif family
        assert_eq!(app.settings().font_family, FontFamily::Serif);
        let _ = app.render();
        assert!(app.tap(341, 1102)); // justify on
        assert!(app.settings().justify_text);
        assert!(app.tap(341, 1102)); // justify off
        assert!(!app.settings().justify_text);
        let _ = app.render();
        assert!(app.tap(341, 1102)); // justify on again
        assert!(app.settings().justify_text);
        let _ = app.render();
        assert!(app.tap(895, 1102)); // indent 0 -> 1 em
        assert!((app.settings().paragraph_indent - 1.0).abs() < 0.001);
        assert_eq!(app.settings().reading_profile, ReadingProfile::Custom);
        let _ = app.render();
        assert!(app.tap(618, 1182)); // paragraph gap 0.5 -> 1.0 em
        assert!((app.settings().paragraph_gap - 1.0).abs() < 0.001);
        let _ = app.render();
        assert!(app.tap(1094, 768)); // font size +2
        assert_eq!(app.settings().font_size, 40.0);
        let _ = app.render();
        assert!(app.tap(142, 888)); // margin -12
        assert_eq!(app.settings().margin, 60.0);
        let _ = app.render();
        assert!(app.tap(1094, 1008)); // line height +0.1
        assert!((app.settings().line_height - 1.55).abs() < 0.001);
        let _ = app.render();
        assert!(app.tap(212, 416));
        assert_eq!(app.subpage(), None);
        let _ = app.render();

        let light_before = app.light_status().level;
        let light_max = app.light_status().max;
        let light_expected = light_before.saturating_add(2).min(light_max);
        if light_expected != light_before {
            assert!(app.tap(light_slider_x(light_expected, light_max), 942));
            assert_eq!(app.light_status().level, light_expected);
            assert_eq!(app.take_light_change(), Some(light_expected));
        }
        assert!(app.tap(618, 710));
        assert!(app.settings().night_mode);
        let dark = app.render();
        assert_eq!(dark.pixels[0], 0);
        assert!(dark.ink_ratio() > 0.5);
        assert!(app.tap(618, 1098));
        assert!(app.settings().invert_touch_zones);
        let _ = app.render();
        assert!(app.tap(618, 1338));
        assert_eq!(app.settings().refresh_mode, RefreshMode::Full);

        // Red: SSH subpage and Wi-Fi subpage.
        assert!(app.tap(341, 312));
        assert_eq!(app.settings_section(), SettingsSection::Network);
        assert_eq!(app.subpage(), None);
        let _ = app.render();
        assert!(app.tap(618, 662));
        assert_eq!(app.subpage(), Some(SettingsSubpage::Ssh));
        let _ = app.render();
        assert!(app.tap(618, 596));
        assert!(!app.settings().ssh_server);
        let _ = app.render();
        assert!(app.tap(212, 416));
        assert_eq!(app.subpage(), None);
        let _ = app.render();
        assert!(app.tap(618, 514));
        assert_eq!(app.subpage(), Some(SettingsSubpage::Wifi));
        let wifi_before = app.wifi_status().enabled;
        let _ = app.render();
        assert!(app.tap(618, 596));
        assert_ne!(app.wifi_status().enabled, wifi_before);
        assert_eq!(app.take_wifi_change(), Some(!wifi_before));
        drop(app);

        let mut app2 = App::new(AppConfig::new(&library, &data)).unwrap();
        assert_eq!(app2.settings().language, Language::En);
        assert!(app2.settings().night_mode);
        assert!(!app2.settings().autostart);
        assert!(!app2.settings().ssh_server);
        assert_eq!(app2.settings().refresh_mode, RefreshMode::Full);
        assert_eq!(app2.settings().reading_profile, ReadingProfile::Custom);
        assert_eq!(app2.settings().font_family, FontFamily::Serif);
        assert!(app2.settings().justify_text);
        assert!((app2.settings().paragraph_indent - 1.0).abs() < 0.001);
        assert!((app2.settings().paragraph_gap - 1.0).abs() < 0.001);
        assert_eq!(app2.config().layout.font_family, FontFamily::Serif);
        assert!(app2.config().layout.justify_text);
        assert!((app2.config().layout.paragraph_indent - 1.0).abs() < 0.001);
        assert!((app2.config().layout.paragraph_gap - 1.0).abs() < 0.001);
        assert!(data.join("settings.tsv").is_file());
        let saved = fs::read_to_string(data.join("settings.tsv")).unwrap();
        assert!(saved.contains("autostart\t0"));
        assert!(saved.contains("night_mode\t1"));
        assert!(saved.contains("ssh_server\t0"));
        assert!(saved.contains("sleep_timeout\t15"));
        assert!(saved.contains("touch_zones\tinverted"));
        assert!(saved.contains("language\ten"));
        assert!(saved.contains("font_size\t40.0"));
        assert!(saved.contains("margin\t60.0"));
        assert!(saved.contains("line_height\t1.55"));
        assert!(saved.contains("refresh_mode\tfull"));
        assert!(saved.contains("reading_profile\tcustom"));
        assert!(saved.contains("font_family\tserif"));
        assert!(saved.contains("justify_text\t1"));
        assert!(saved.contains("paragraph_indent\t1.0"));
        assert!(saved.contains("paragraph_gap\t1.00"));

        // Reopen Settings on General and return Home.
        let _ = app2.render();
        assert!(app2.tap(618, 930));
        assert_eq!(app2.screen(), Screen::Settings);
        assert_eq!(app2.settings_section(), SettingsSection::General);
        let _ = app2.render();
        assert!(app2.tap(618, 776));
        assert!(app2.take_exit_request());
        let _ = app2.render();
        assert!(app2.tap(618, 1528));
        assert_eq!(app2.screen(), Screen::Home);
        app2.open_path(&library.join("sample.epub")).unwrap();
        app2.goto_page(2).unwrap();
        let _ = app2.render();
        assert!(app2.tap(1100, 900));
        assert_eq!(app2.reader_state().unwrap().page, 1);
        let _ = app2.render();
        assert!(app2.tap(100, 900));
        assert_eq!(app2.reader_state().unwrap().page, 2);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn reader_toc_navigation_jumps_to_chapter() {
        let root = temp_dir("toc");
        let library = root.join("library");
        let data = root.join("data");
        fs::create_dir_all(&library).unwrap();
        copy_sample(&library, "sample.epub");
        let mut app = App::new(AppConfig::new(&library, &data)).unwrap();
        app.open_path(&library.join("sample.epub")).unwrap();
        let reader_img = app.render();
        assert!(reader_img.ink_ratio() > 0.001);
        assert!(app.tap(436, 44));
        assert!(app.toc_open());
        let toc_img = app.render();
        assert!(toc_img.ink_ratio() > 0.001);
        // Third TOC entry (Capítulo 3) starts on page 2.
        assert!(app.tap(618, 570));
        assert!(!app.toc_open());
        assert_eq!(app.reader_state().unwrap().page, 2);
        let page2 = app.render();
        assert!(page2.ink_ratio() > 0.001);
        assert!(app.tap(436, 44));
        assert!(app.toc_open());
        let _ = app.render();
        assert!(app.tap(172, 52));
        assert!(!app.toc_open());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn reader_search_typing_jumps_and_edits() {
        let root = temp_dir("search");
        let library = root.join("library");
        let data = root.join("data");
        fs::create_dir_all(&library).unwrap();
        copy_sample(&library, "sample.epub");
        let mut app = App::new(AppConfig::new(&library, &data)).unwrap();
        app.open_path(&library.join("sample.epub")).unwrap();
        app.goto_page(2).unwrap();
        let _ = app.render();
        assert!(app.tap(616, 44));
        assert!(app.search_open());
        assert_eq!(app.settings().keyboard_layout, KeyboardLayout::Es);
        let _ = app.render();
        // English layout + symbols layer + clear button.
        assert!(app.tap(1067, 832));
        assert_eq!(app.settings().keyboard_layout, KeyboardLayout::En);
        let _ = app.render();
        assert!(app.tap(162, 1288)); // ?123
        let _ = app.render();
        assert!(app.tap(123, 952)); // "1"
        assert_eq!(app.search_query(), "1");
        let _ = app.render();
        assert!(app.tap(1078, 138)); // clear
        assert_eq!(app.search_query(), "");
        let _ = app.render();
        assert!(app.tap(157, 1288)); // ABC
        let _ = app.render();
        assert!(app.tap(859, 832)); // ES layout
        assert_eq!(app.settings().keyboard_layout, KeyboardLayout::Es);
        let _ = app.render();
        // Shift produces uppercase.
        assert!(app.tap(147, 1176));
        let _ = app.render();
        assert!(app.tap(453, 952)); // R
        assert_eq!(app.search_query(), "R");
        let _ = app.render();
        assert!(app.tap(1078, 138));
        assert_eq!(app.search_query(), "");
        let _ = app.render();
        assert!(app.tap(147, 1176));
        let _ = app.render();
        // Search "rust" and submit with the search key.
        assert!(app.tap(453, 952)); // r
        assert!(app.tap(783, 952)); // u
        assert!(app.tap(233, 1064)); // s
        assert!(app.tap(563, 952)); // t
        assert_eq!(app.search_query(), "rust");
        let search_img = app.render();
        assert!(search_img.ink_ratio() > 0.001);
        assert!(app.tap(1074, 1288)); // search
        assert!(!app.search_open());
        assert_eq!(app.reader_state().unwrap().page, 1);
        assert!(app.search_highlight.is_some());
        let highlighted = app.render();
        assert!(highlighted.ink_ratio() > 0.001);

        // Result row jump.
        let _ = app.render();
        assert!(app.tap(616, 44));
        let _ = app.render();
        assert!(app.tap(453, 952));
        assert!(app.tap(783, 952));
        assert!(app.tap(233, 1064));
        assert!(app.tap(563, 952));
        let _ = app.render();
        assert!(app.tap(618, 312));
        assert!(!app.search_open());
        assert!(app.search_highlight.is_some());

        // Delete and clear keys.
        let _ = app.render();
        assert!(app.tap(616, 44));
        let _ = app.render();
        assert!(app.tap(453, 952));
        assert_eq!(app.search_query(), "r");
        let _ = app.render();
        assert!(app.tap(1089, 1176)); // delete
        assert_eq!(app.search_query(), "");
        let _ = app.render();
        assert!(app.tap(453, 952));
        let _ = app.render();
        assert!(app.tap(1078, 138)); // clear
        assert_eq!(app.search_query(), "");
        assert!(app.tap(1067, 832));
        drop(app);
        let app2 = App::new(AppConfig::new(&library, &data)).unwrap();
        assert_eq!(app2.settings().keyboard_layout, KeyboardLayout::En);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn reader_bookmarks_progress_highlights_and_persistence() {
        let root = temp_dir("bookmarks");
        let library = root.join("library");
        let data = root.join("data");
        fs::create_dir_all(&library).unwrap();
        copy_sample(&library, "sample.epub");
        let path = library.join("sample.epub");
        let mut app = App::new(AppConfig::new(&library, &data)).unwrap();
        app.open_path(&path).unwrap();
        let _ = app.render();
        assert!(app.tap(869, 44)); // bookmark page 1
        assert!(app.current_page_is_bookmarked());
        assert_eq!(app.bookmarks_for(&path).len(), 1);
        assert!(app.tap(462, 1608)); // progress bar -> 100% -> page 2
        assert_eq!(app.reader_state().unwrap().page, 2);
        let _ = app.render();
        assert!(!app.current_page_is_bookmarked());
        assert!(app.tap(869, 44)); // bookmark page 2
        assert_eq!(app.bookmarks_for(&path).len(), 2);
        let _ = app.render();
        assert!(app.tap(598, 1600)); // open bookmark list
        assert!(app.bookmarks_open());
        let list = app.render();
        assert!(list.ink_ratio() > 0.001);
        assert!(app.tap(618, 306)); // jump to first bookmark (page 1)
        assert!(!app.bookmarks_open());
        assert_eq!(app.reader_state().unwrap().page, 1);
        let _ = app.render();
        assert!(app.tap(598, 1600));
        let _ = app.render();
        assert!(app.tap(1063, 306)); // remove first bookmark
        assert_eq!(app.bookmarks_for(&path).len(), 1);
        let _ = app.render();
        assert!(app.tap(172, 52)); // close bookmark list
        assert!(!app.bookmarks_open());
        let _ = app.render();
        let before_highlight = app.render();
        assert!(app.tap(817, 1600)); // highlight mode on
        assert!(app.highlight_mode());
        let _ = app.render();
        let reader = app.reader_state().unwrap();
        let config = &reader.document.config;
        let line = &reader.document.pages[0].lines[2];
        let tap_x = (config.margin_left + line.glyphs[0].x + 8.0) as i32;
        let tap_y = (config.margin_top + line.baseline - 8.0) as i32;
        assert!(app.tap(tap_x, tap_y)); // select word under tap
        assert_eq!(app.highlights_for(&path).len(), 1);
        let highlight = app.highlights_for(&path)[0].clone();
        assert!(highlight.char_end > highlight.char_start);
        let block_chars = app.reader_state().unwrap().book.blocks[highlight.block_index]
            .text
            .chars()
            .count();
        assert!(highlight.char_end - highlight.char_start < block_chars);
        let _ = app.render();
        assert!(app.tap(817, 1600)); // highlight mode off
        assert!(!app.highlight_mode());
        let after_highlight = app.render();
        assert_ne!(before_highlight.pixels, after_highlight.pixels);
        assert!(data.join("bookmarks.tsv").is_file());
        assert!(data.join("highlights.tsv").is_file());
        let saved_bookmarks = fs::read_to_string(data.join("bookmarks.tsv")).unwrap();
        assert!(saved_bookmarks.contains("sample.epub"));
        let saved_highlights = fs::read_to_string(data.join("highlights.tsv")).unwrap();
        assert!(saved_highlights.contains("sample.epub"));
        drop(app);

        let app2 = App::new(AppConfig::new(&library, &data)).unwrap();
        assert_eq!(app2.bookmarks_for(&path).len(), 1);
        assert_eq!(app2.highlights_for(&path).len(), 1);
        assert!(app2.reader_state().is_none());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn reader_page_cache_refresh_policy_and_modes() {
        let root = temp_dir("cache-refresh");
        let library = root.join("library");
        let data = root.join("data");
        fs::create_dir_all(&library).unwrap();
        copy_sample(&library, "sample.epub");
        let path = library.join("sample.epub");
        let mut app = App::new(AppConfig::new(&library, &data)).unwrap();
        app.open_path(&path).unwrap();
        let first = app.render();
        assert!(app.last_refresh_full());
        assert_eq!(app.page_cache_len(), 1);
        assert_eq!(app.page_cache_misses(), 1);
        assert_eq!(app.page_cache_hits(), 0);

        assert!(app.tap(1100, 900)); // page 1 -> 2
        let page2 = app.render();
        assert_eq!(app.reader_state().unwrap().page, 2);
        assert!(!app.last_refresh_full());
        assert_eq!(app.page_cache_len(), 2);
        assert_eq!(app.page_cache_misses(), 2);
        assert!(page2.ink_ratio() > 0.001);

        assert!(app.tap(100, 900)); // page 2 -> 1 (cache hit)
        let page1_again = app.render();
        assert_eq!(app.reader_state().unwrap().page, 1);
        assert!(!app.last_refresh_full());
        assert_eq!(app.page_cache_hits(), 1);
        assert_eq!(app.page_cache_misses(), 2);
        assert_eq!(page1_again.pixels, first.pixels);

        // Search marks are applied incrementally over the cached base page.
        let hit = app.reader.as_ref().unwrap().book.search("rust")[0].clone();
        app.search_highlight = Some(SearchHighlight {
            block_index: hit.block_index,
            char_start: hit.char_start,
            char_end: hit.char_end,
        });
        let marked = app.render();
        assert_eq!(app.page_cache_hits(), 2);
        assert_ne!(marked.pixels, first.pixels);
        app.search_highlight = None;
        let _ = app.render();

        // Auto policy: seven partial page turns, then a full GC16 clear.
        for turn in 0..7 {
            let page = app.reader_state().unwrap().page;
            if page == 1 {
                assert!(app.tap(1100, 900));
            } else {
                assert!(app.tap(100, 900));
            }
            let _ = app.render();
            assert!(
                !app.last_refresh_full(),
                "turn {} should be partial",
                turn + 1
            );
        }
        let page = app.reader_state().unwrap().page;
        if page == 1 {
            assert!(app.tap(1100, 900));
        } else {
            assert!(app.tap(100, 900));
        }
        let _ = app.render();
        assert!(app.last_refresh_full(), "8th turn forces a full refresh");
        drop(app);

        for (code, expected_full) in [("full", true), ("partial", false)] {
            let mode_data = root.join(format!("data-{code}"));
            fs::create_dir_all(&mode_data).unwrap();
            fs::write(
                mode_data.join("settings.tsv"),
                format!("refresh_mode\t{code}\n"),
            )
            .unwrap();
            let mut mode_app = App::new(AppConfig::new(&library, &mode_data)).unwrap();
            mode_app.open_path(&path).unwrap();
            let _ = mode_app.render();
            assert!(mode_app.last_refresh_full(), "{code}: first frame full");
            assert!(mode_app.tap(1100, 900));
            let _ = mode_app.render();
            assert_eq!(
                mode_app.last_refresh_full(),
                expected_full,
                "mode {code} on page turn"
            );
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn quick_settings_panel_controls_and_persistence() {
        let root = temp_dir("quick");
        let library = root.join("library");
        let data = root.join("data");
        fs::create_dir_all(&library).unwrap();
        copy_sample(&library, "sample.epub");
        let mut app = App::new(AppConfig::new(&library, &data)).unwrap();
        app.open_path(&library.join("sample.epub")).unwrap();
        let _ = app.render();
        assert!(app.tap(1020, 44));
        assert!(app.quick_settings_open());
        let panel = app.render();
        assert!(panel.ink_ratio() > 0.001);

        let before_level = app.light_status().level;
        let max = app.light_status().max;
        let expected = before_level.saturating_add(4).min(max);
        if expected != before_level {
            assert!(app.drag(light_slider_x(expected, max), 308));
            assert_eq!(app.light_status().level, expected);
            assert_eq!(app.take_light_change(), Some(expected));
            let _ = app.render();
            assert!(!app.last_refresh_full(), "slider drag uses partial refresh");
            let previous = expected;
            let next = if previous > 0 { previous - 1 } else { 1 };
            assert!(app.tap(light_slider_x(next, max), 308));
            assert_eq!(app.light_status().level, next);
            assert_eq!(app.take_light_change(), Some(next));
            let _ = app.render();
        }

        assert!(app.tap(341, 502));
        assert!(app.settings().night_mode);
        let dark = app.render();
        assert_eq!(dark.pixels[0], 0);
        assert!(app.tap(341, 502));
        assert!(!app.settings().night_mode);
        let _ = app.render();

        assert!(app.tap(895, 502));
        assert_eq!(app.settings().refresh_mode, RefreshMode::Full);
        let _ = app.render();

        assert!(app.tap(312, 702));
        assert_eq!(app.settings().reading_profile, ReadingProfile::Large);
        assert_eq!(app.settings().font_size, 46.0);
        assert_eq!(app.settings().margin, 84.0);
        assert!((app.settings().line_height - 1.60).abs() < 0.001);
        let _ = app.render();
        assert!(app.tap(638, 702));
        assert_eq!(app.settings().font_size, 44.0);
        assert_eq!(app.settings().reading_profile, ReadingProfile::Custom);
        let _ = app.render();
        assert!(app.tap(1094, 702));
        assert_eq!(app.settings().font_size, 46.0);
        let _ = app.render();

        let wifi_before = app.wifi_status().enabled;
        assert!(app.tap(341, 902));
        assert_ne!(app.wifi_status().enabled, wifi_before);
        assert_eq!(app.take_wifi_change(), Some(!wifi_before));
        let _ = app.render();
        assert!(app.tap(895, 902));
        assert!(!app.settings().ssh_server);
        let _ = app.render();

        assert!(app.tap(618, 1102));
        assert!(app.is_sleeping());
        let sleep_screen = app.render();
        assert!(sleep_screen.ink_ratio() > 0.0001);
        app.wake();
        app.refresh_diag();
        let _ = app.render();
        assert!(app.quick_settings_open());
        assert!(app.tap(618, 1528));
        assert!(!app.quick_settings_open());
        assert_eq!(app.screen(), Screen::Reader);
        assert_eq!(app.reader_state().unwrap().page, 1);
        let _ = app.render();
        drop(app);

        let app2 = App::new(AppConfig::new(&library, &data)).unwrap();
        assert!(!app2.settings().ssh_server);
        assert_eq!(app2.settings().refresh_mode, RefreshMode::Full);
        assert_eq!(app2.settings().reading_profile, ReadingProfile::Custom);
        assert_eq!(app2.settings().font_size, 46.0);
        let saved = fs::read_to_string(data.join("settings.tsv")).unwrap();
        assert!(saved.contains("ssh_server\t0"));
        assert!(saved.contains("refresh_mode\tfull"));
        assert!(saved.contains("font_size\t46.0"));
        assert!(saved.contains("reading_profile\tcustom"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn reader_free_selection_notes_and_list() {
        let root = temp_dir("notes");
        let library = root.join("library");
        let data = root.join("data");
        fs::create_dir_all(&library).unwrap();
        copy_sample(&library, "sample.epub");
        let path = library.join("sample.epub");
        let mut app = App::new(AppConfig::new(&library, &data)).unwrap();
        app.open_path(&path).unwrap();
        let _ = app.render();
        assert!(app.tap(817, 1600)); // highlight mode
        let _ = app.render();
        let (x1, x2, y) = {
            let reader = app.reader_state().unwrap();
            let config = &reader.document.config;
            let line = reader
                .document
                .pages
                .iter()
                .flat_map(|page| page.lines.iter())
                .find(|line| {
                    line.glyphs.len() >= 16
                        && reader.book.blocks[line.block_index].text.contains(' ')
                })
                .unwrap();
            let x1 = (config.margin_left + line.glyphs[2].x + 4.0) as i32;
            let x2 = (config.margin_left + line.glyphs[13].x + 4.0) as i32;
            let y = (config.margin_top + line.baseline - 8.0) as i32;
            (x1, x2, y)
        };
        assert!(app.drag(x1, y));
        assert!(app.selection_preview.is_some());
        assert!(app.drag(x2, y));
        let preview = app.selection_preview.unwrap();
        assert!(preview.char_end > preview.char_start);
        let _ = app.render();
        assert!(app.tap(x2, y)); // release selection
        assert_eq!(app.highlights_for(&path).len(), 1);
        let range = app.highlights_for(&path)[0].clone();
        assert!(range.char_end - range.char_start > 3);
        assert!(app.tap(817, 1600)); // leave highlight mode
        let _ = app.render();

        assert!(app.tap(1045, 1600)); // notes list
        assert!(app.notes_open);
        let notes_img = app.render();
        assert!(notes_img.ink_ratio() > 0.001);
        // Edit note button in first row.
        assert!(app.tap(1076, 304));
        assert!(app.note_edit_index.is_some());
        let editor = app.render();
        assert!(editor.ink_ratio() > 0.001);
        // Type "ok" using the on-screen keyboard.
        assert!(app.tap(1003, 952)); // o
        assert!(app.tap(893, 1064)); // k
        assert_eq!(app.note_buffer, "ok");
        let _ = app.render();
        assert!(app.tap(1074, 1288)); // save note
        assert!(app.note_edit_index.is_none());
        assert!(app.notes_open);
        assert_eq!(app.highlights_for(&path)[0].note, "ok");
        let saved_with_note = fs::read_to_string(data.join("highlights.tsv")).unwrap();
        assert!(saved_with_note.trim_end().ends_with("\tok"));
        let _ = app.render();

        // Jump to highlight from the notes list.
        assert!(app.tap(618, 342));
        assert!(!app.notes_open);
        assert_eq!(app.screen(), Screen::Reader);
        assert!(app.search_highlight.is_some());
        let _ = app.render();

        assert!(app.tap(1045, 1600)); // reopen notes
        let _ = app.render();
        assert!(app.tap(1076, 382)); // remove highlight
        assert!(app.highlights_for(&path).is_empty());
        let _ = app.render();
        assert!(app.tap(172, 52)); // close notes
        assert!(!app.notes_open);
        drop(app);

        // Persisted note format is reloaded and legacy block highlights load too.
        let app2 = App::new(AppConfig::new(&library, &data)).unwrap();
        assert!(app2.highlights_for(&path).is_empty());
        let saved = fs::read_to_string(data.join("highlights.tsv")).unwrap();
        assert!(!saved.contains("sample.epub"));

        // Legacy block highlights still load as whole-block ranges.
        let legacy_data = root.join("legacy");
        fs::create_dir_all(&legacy_data).unwrap();
        fs::write(
            legacy_data.join("highlights.tsv"),
            format!("{}\t0\n", path.display()),
        )
        .unwrap();
        let legacy = App::new(AppConfig::new(&library, &legacy_data)).unwrap();
        let loaded = legacy.highlights_for(&path);
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].block_index, 0);
        assert_eq!(loaded[0].char_end, usize::MAX);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn wifi_networks_selection_password_and_results() {
        let root = temp_dir("wifi");
        let library = root.join("library");
        let data = root.join("data");
        fs::create_dir_all(&library).unwrap();
        let mut app = App::new(AppConfig::new(&library, &data)).unwrap();
        app.screen = Screen::Settings;
        app.settings_section = SettingsSection::Network;
        app.subpage = Some(SettingsSubpage::WifiNetworks);
        app.wifi_status.enabled = true;
        app.wifi_status.connected = true;
        app.wifi_status.ssid = Some("MiRed".into());
        app.wifi_networks = vec![
            WifiNetwork {
                ssid: "MiRed".into(),
                signal: 5,
                max_signal: 5,
                secured: true,
                known: true,
                key_mgmt: "WPA2 PSK".into(),
            },
            WifiNetwork {
                ssid: "Casa".into(),
                signal: 4,
                max_signal: 5,
                secured: true,
                known: false,
                key_mgmt: "WPA2 PSK".into(),
            },
            WifiNetwork {
                ssid: "Bar".into(),
                signal: 3,
                max_signal: 5,
                secured: false,
                known: false,
                key_mgmt: String::new(),
            },
        ];
        let screen = app.render();
        assert!(screen.ink_ratio() > 0.001);

        // Known network: connect directly with cmConnect.
        assert!(app.tap(618, 620));
        let request = app.take_wifi_connect_request().unwrap();
        assert_eq!(request.ssid, "MiRed");
        assert!(request.known);
        assert!(request.password.is_none());
        app.handle_wifi_connect_result("MiRed", Ok(()));
        assert_eq!(app.subpage(), Some(SettingsSubpage::Wifi));
        app.wifi_status.enabled = true; // host snapshot has no real wifid
        let _ = app.render();

        // Secured unknown network: password screen, short password rejected.
        app.subpage = Some(SettingsSubpage::WifiNetworks);
        let _ = app.render();
        assert!(app.tap(618, 766));
        assert_eq!(app.subpage(), Some(SettingsSubpage::WifiPassword));
        let password_screen = app.render();
        assert!(password_screen.ink_ratio() > 0.001);
        app.wifi_password = "abc".into();
        let _ = app.render();
        assert!(app.tap(1074, 1288)); // connect with too-short password
        assert!(app.take_wifi_connect_request().is_none());
        assert!(app.wifi_message().is_some());

        app.wifi_password = "secreto123".into();
        let _ = app.render();
        assert!(app.tap(1074, 1288));
        let request = app.take_wifi_connect_request().unwrap();
        assert_eq!(request.ssid, "Casa");
        assert_eq!(request.password.as_deref(), Some("secreto123"));
        assert!(!request.open && !request.known);
        app.handle_wifi_connect_result("Casa", Err("timeout".into()));
        assert_eq!(app.subpage(), Some(SettingsSubpage::WifiPassword));
        assert!(app.wifi_message().is_some());
        let _ = app.render();

        // Back to network list and connect an open network.
        assert!(app.tap(222, 416));
        assert_eq!(app.subpage(), Some(SettingsSubpage::WifiNetworks));
        app.wifi_status.enabled = true;
        let _ = app.render();
        assert!(app.tap(618, 912));
        let request = app.take_wifi_connect_request().unwrap();
        assert_eq!(request.ssid, "Bar");
        assert!(request.password.is_none());
        assert!(request.open);
        assert!(!request.known);
        app.handle_wifi_connect_result("Bar", Ok(()));
        assert_eq!(app.subpage(), Some(SettingsSubpage::Wifi));

        // Wi-Fi disabled shows the off hint and enable button.
        app.subpage = Some(SettingsSubpage::WifiNetworks);
        app.wifi_status.enabled = false;
        app.wifi_networks.clear();
        let disabled = app.render();
        assert!(disabled.ink_ratio() > 0.001);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn reopens_book_at_saved_page() {
        let root = temp_dir("resume");
        let library = root.join("library");
        let data = root.join("data");
        fs::create_dir_all(&library).unwrap();
        copy_sample(&library, "sample.epub");
        {
            let mut app = App::new(AppConfig::new(&library, &data)).unwrap();
            let path = library.join("sample.epub");
            app.open_path(&path).unwrap();
            app.render();
            assert!(app.tap(1100, 900));
            assert_eq!(app.reader_state().unwrap().page, 2);
        }
        let mut app2 = App::new(AppConfig::new(&library, &data)).unwrap();
        let home = app2.render();
        assert!(home.ink_ratio() > 0.001);
        // Continue-reading button is at y=270+188..+264 -> ~500.
        assert!(app2.tap(618, 500));
        assert_eq!(app2.screen(), Screen::Reader);
        assert_eq!(app2.reader_state().unwrap().page, 2);
        let _ = fs::remove_dir_all(&root);
    }
}
