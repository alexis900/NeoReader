use crate::i18n;
use crate::i18n::Language;
use crate::platform::ssh::SshMode;
use neoreader_engine::{Book, FontFamily, LayoutConfig, PagedBook};
use std::path::PathBuf;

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
    Display,
    Clock,
    Data,
    Wifi,
    WifiNetworks,
    WifiPassword,
    Ssh,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SettingsConfirm {
    ResetSettings,
    ClearReadingData,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SleepScreen {
    #[default]
    Current,
    Cover,
    Minimal,
}

impl SleepScreen {
    pub(crate) fn code(self) -> &'static str {
        match self {
            SleepScreen::Current => "current",
            SleepScreen::Cover => "cover",
            SleepScreen::Minimal => "minimal",
        }
    }

    pub(crate) fn from_code(code: &str) -> Self {
        match code.trim().to_ascii_lowercase().as_str() {
            "cover" => SleepScreen::Cover,
            "minimal" => SleepScreen::Minimal,
            _ => SleepScreen::Current,
        }
    }

    pub(crate) fn next(self) -> Self {
        match self {
            SleepScreen::Current => SleepScreen::Cover,
            SleepScreen::Cover => SleepScreen::Minimal,
            SleepScreen::Minimal => SleepScreen::Current,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum KeyboardLayout {
    #[default]
    Es,
    En,
}

impl KeyboardLayout {
    pub(crate) fn code(self) -> &'static str {
        match self {
            KeyboardLayout::Es => "es",
            KeyboardLayout::En => "en",
        }
    }

    pub(crate) fn from_code(code: &str) -> Self {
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
    pub(crate) fn code(self) -> &'static str {
        match self {
            RefreshMode::Auto => "auto",
            RefreshMode::Full => "full",
            RefreshMode::Partial => "partial",
        }
    }

    pub(crate) fn from_code(code: &str) -> Self {
        match code.trim().to_ascii_lowercase().as_str() {
            "full" => RefreshMode::Full,
            "partial" => RefreshMode::Partial,
            _ => RefreshMode::Auto,
        }
    }

    pub(crate) fn next(self) -> Self {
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
    pub(crate) fn code(self) -> &'static str {
        match self {
            ReadingProfile::Compact => "compact",
            ReadingProfile::Normal => "normal",
            ReadingProfile::Large => "large",
            ReadingProfile::Custom => "custom",
        }
    }

    pub(crate) fn from_code(code: &str) -> Self {
        match code.trim().to_ascii_lowercase().as_str() {
            "compact" => ReadingProfile::Compact,
            "large" => ReadingProfile::Large,
            "custom" => ReadingProfile::Custom,
            _ => ReadingProfile::Normal,
        }
    }

    pub(crate) fn preset(self) -> Option<(f32, f32, f32, f32, f32, f32)> {
        match self {
            ReadingProfile::Compact => Some((32.0, 48.0, 1.30, 0.35, 64.0, 64.0)),
            ReadingProfile::Normal => Some((38.0, 72.0, 1.45, 0.50, 88.0, 96.0)),
            ReadingProfile::Large => Some((46.0, 84.0, 1.60, 0.65, 104.0, 112.0)),
            ReadingProfile::Custom => None,
        }
    }
}

pub(crate) fn font_family_code(family: FontFamily) -> &'static str {
    match family {
        FontFamily::Sans => "sans",
        FontFamily::Serif => "serif",
        FontFamily::Mono => "mono",
    }
}

pub(crate) fn font_family_from_code(code: &str) -> FontFamily {
    match code.trim().to_ascii_lowercase().as_str() {
        "serif" => FontFamily::Serif,
        "mono" => FontFamily::Mono,
        _ => FontFamily::Sans,
    }
}

pub(crate) fn font_family_label(lang: Language, family: FontFamily) -> String {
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
    pub(crate) fn code(self) -> &'static str {
        match self {
            LibrarySort::Title => "title",
            LibrarySort::Author => "author",
            LibrarySort::Progress => "progress",
            LibrarySort::Date => "date",
        }
    }

    pub(crate) fn from_code(code: &str) -> Self {
        match code.trim().to_ascii_lowercase().as_str() {
            "author" => LibrarySort::Author,
            "progress" => LibrarySort::Progress,
            "date" => LibrarySort::Date,
            _ => LibrarySort::Title,
        }
    }

    pub(crate) fn next(self) -> Self {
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
    pub(crate) fn code(self) -> &'static str {
        match self {
            LibraryView::List => "list",
            LibraryView::Grid => "grid",
        }
    }

    pub(crate) fn from_code(code: &str) -> Self {
        if code.trim().eq_ignore_ascii_case("grid") {
            LibraryView::Grid
        } else {
            LibraryView::List
        }
    }

    pub(crate) fn next(self) -> Self {
        match self {
            LibraryView::List => LibraryView::Grid,
            LibraryView::Grid => LibraryView::List,
        }
    }
}

pub(crate) fn library_sort_label(lang: Language, sort: LibrarySort) -> String {
    let key = match sort {
        LibrarySort::Title => "library.sort_title",
        LibrarySort::Author => "library.sort_author",
        LibrarySort::Progress => "library.sort_progress",
        LibrarySort::Date => "library.sort_date",
    };
    i18n::tr(lang, key).to_string()
}

pub(crate) fn library_view_label(lang: Language, view: LibraryView) -> String {
    let key = match view {
        LibraryView::List => "library.view_list",
        LibraryView::Grid => "library.view_grid",
    };
    i18n::tr(lang, key).to_string()
}

pub(crate) fn reading_profile_label(lang: Language, profile: ReadingProfile) -> String {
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
    pub ssh_mode: SshMode,
    pub sleep_timeout_minutes: u32,
    pub invert_touch_zones: bool,
    pub language: Language,
    pub font_size: f32,
    pub margin: f32,
    pub margin_top: f32,
    pub margin_bottom: f32,
    pub line_height: f32,
    pub keyboard_layout: KeyboardLayout,
    pub refresh_mode: RefreshMode,
    pub full_refresh_every: u32,
    pub reading_profile: ReadingProfile,
    pub font_family: FontFamily,
    pub justify_text: bool,
    pub paragraph_indent: f32,
    pub paragraph_gap: f32,
    pub library_sort: LibrarySort,
    pub library_view: LibraryView,
    pub show_reader_header: bool,
    pub show_reader_footer: bool,
    pub show_reader_progress: bool,
    pub show_status_indicators: bool,
    pub show_clock: bool,
    pub clock_24h: bool,
    pub clock_manual_enabled: bool,
    pub clock_manual_hour: u8,
    pub clock_manual_minute: u8,
    pub clock_manual_epoch: i64,
    pub sleep_screen: SleepScreen,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            autostart: true,
            night_mode: false,
            ssh_mode: SshMode::Disabled,
            sleep_timeout_minutes: 5,
            invert_touch_zones: false,
            language: Language::Es,
            font_size: 38.0,
            margin: 72.0,
            margin_top: 88.0,
            margin_bottom: 96.0,
            line_height: 1.45,
            keyboard_layout: KeyboardLayout::Es,
            refresh_mode: RefreshMode::Auto,
            full_refresh_every: 8,
            reading_profile: ReadingProfile::Normal,
            font_family: FontFamily::Sans,
            justify_text: false,
            paragraph_indent: 0.0,
            paragraph_gap: 0.5,
            library_sort: LibrarySort::Title,
            library_view: LibraryView::List,
            show_reader_header: true,
            show_reader_footer: true,
            show_reader_progress: true,
            show_status_indicators: true,
            show_clock: true,
            clock_24h: true,
            clock_manual_enabled: false,
            clock_manual_hour: 0,
            clock_manual_minute: 0,
            clock_manual_epoch: 0,
            sleep_screen: SleepScreen::Current,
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
pub(crate) struct Rect {
    pub(crate) x: i32,
    pub(crate) y: i32,
    pub(crate) w: i32,
    pub(crate) h: i32,
}

impl Rect {
    pub(crate) fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
}

#[derive(Debug, Clone)]
pub(crate) enum Action {
    OpenPath(PathBuf),
    OpenLibrary,
    OpenEntry(usize),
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
    SetSshMode(SshMode),
    CycleSshMode,
    SelectSettingsSection(SettingsSection),
    OpenSubpage(SettingsSubpage),
    BackToRoot,
    ToggleWifi,
    ToggleAirplaneMode,
    RefreshWifi,
    OpenWifiNetworks,
    ScanWifi,
    SelectWifiNetwork(usize),
    ForgetWifiNetwork(usize),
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
    MarginTopDown,
    MarginTopUp,
    MarginBottomDown,
    MarginBottomUp,
    LineHeightDown,
    LineHeightUp,
    SelectReadingProfile(ReadingProfile),
    SelectFontFamily(FontFamily),
    ToggleJustifyText,
    CycleParagraphIndent,
    CycleParagraphGap,
    CycleFullRefreshEvery,
    ToggleReaderHeader,
    ToggleReaderFooter,
    ToggleReaderProgress,
    ToggleStatusIndicators,
    ToggleClock,
    ToggleClock24h,
    ToggleClockManual,
    ClockHourDown,
    ClockHourUp,
    ClockMinuteDown,
    ClockMinuteUp,
    CycleSleepScreen,
    ResetSettings,
    ClearReadingData,
    ClearCoverCache,
    ConfirmPending,
    CancelPending,
    ExitToKindle,
    PrevPage,
    NextPage,
}

#[derive(Debug, Clone)]
pub(crate) struct HitTarget {
    pub(crate) rect: Rect,
    pub(crate) action: Action,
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
    pub key_mgmt: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WifiForgetRequest {
    pub netid: u32,
    pub ssid: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextHighlight {
    pub block_index: usize,
    pub char_start: usize,
    pub char_end: usize,
    pub note: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ScrollDrag {
    pub(crate) start_y: i32,
    pub(crate) start_offset: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SelectionDrag {
    pub(crate) block_index: usize,
    pub(crate) anchor: usize,
    pub(crate) focus: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SearchHighlight {
    pub(crate) block_index: usize,
    pub(crate) char_start: usize,
    pub(crate) char_end: usize,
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
