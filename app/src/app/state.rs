use super::types::*;
use crate::platform::diag::DiagStatus;
use crate::platform::light::LightStatus;
use crate::platform::ssh::{SshMode, SshStatus};
use crate::platform::wifi::{WifiNetwork, WifiStatus};
use neoreader_engine::{Bitmap, Engine, HighlightRange, ImageData};
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RefreshSignature {
    pub(crate) screen: Screen,
    pub(crate) sleeping: bool,
    pub(crate) overlay: u8,
    pub(crate) reader: Option<(PathBuf, usize)>,
}

pub struct App {
    pub(crate) config: AppConfig,
    pub(crate) engine: Engine,
    pub(crate) screen: Screen,
    pub(crate) entries: Vec<LibraryEntry>,
    pub(crate) progress: HashMap<String, ProgressRecord>,
    pub(crate) bookmarks: HashMap<String, Vec<BookmarkPosition>>,
    pub(crate) highlights: HashMap<String, Vec<TextHighlight>>,
    pub(crate) last_read: Option<PathBuf>,
    pub(crate) reader: Option<ReaderState>,
    pub(crate) library_page: usize,
    pub(crate) library_filter: String,
    pub(crate) library_filter_open: bool,
    pub(crate) cover_cache: HashMap<PathBuf, Option<Rc<ImageData>>>,
    pub(crate) home_carousel_page: usize,
    pub(crate) hit_targets: Vec<HitTarget>,
    pub(crate) settings: AppSettings,
    pub(crate) settings_section: SettingsSection,
    pub(crate) subpage: Option<SettingsSubpage>,
    pub(crate) settings_confirm: Option<SettingsConfirm>,
    pub(crate) settings_message: Option<String>,
    pub(crate) wifi_status: WifiStatus,
    pub(crate) wifi_change: Option<bool>,
    pub(crate) wifi_networks: Vec<WifiNetwork>,
    pub(crate) wifi_scan_page: usize,
    pub(crate) wifi_target_ssid: Option<String>,
    pub(crate) wifi_target_key_mgmt: String,
    pub(crate) wifi_password: String,
    pub(crate) wifi_message: Option<String>,
    pub(crate) wifi_connect_request: Option<WifiConnectRequest>,
    pub(crate) wifi_forget_request: Option<WifiForgetRequest>,
    pub(crate) ssh_change: Option<SshMode>,
    pub(crate) ssh_status: SshStatus,
    pub(crate) ssh_message: Option<String>,
    pub(crate) light_status: LightStatus,
    pub(crate) light_change: Option<u8>,
    pub(crate) diag: DiagStatus,
    pub(crate) sleeping: bool,
    pub(crate) toc_open: bool,
    pub(crate) toc_page: usize,
    pub(crate) search_open: bool,
    pub(crate) search_query: String,
    pub(crate) search_highlight: Option<SearchHighlight>,
    pub(crate) bookmarks_open: bool,
    pub(crate) bookmarks_page: usize,
    pub(crate) highlight_mode: bool,
    pub(crate) selection_drag: Option<SelectionDrag>,
    pub(crate) selection_preview: Option<HighlightRange>,
    pub(crate) notes_open: bool,
    pub(crate) notes_page: usize,
    pub(crate) note_edit_index: Option<usize>,
    pub(crate) note_buffer: String,
    pub(crate) quick_open: bool,
    pub(crate) scroll_y: i32,
    pub(crate) scroll_max: i32,
    pub(crate) scroll_drag: Option<ScrollDrag>,
    pub(crate) suppress_tap: bool,
    pub(crate) keyboard_shift: bool,
    pub(crate) keyboard_symbols: bool,
    pub(crate) exit_requested: bool,
    pub(crate) page_cache: HashMap<usize, Bitmap>,
    pub(crate) page_cache_order: Vec<usize>,
    pub(crate) page_cache_hits: u64,
    pub(crate) page_cache_misses: u64,
    pub(crate) last_refresh_signature: Option<RefreshSignature>,
    pub(crate) last_refresh_full: bool,
    pub(crate) partial_refresh_streak: u32,
    pub(crate) partial_next: bool,
    pub(crate) force_full_next: bool,
    pub message: Option<String>,
}

pub(crate) const MARGIN: i32 = 72;
pub(crate) const PAGE_W: i32 = 1236;
pub(crate) const PAGE_H: i32 = 1648;
pub(crate) const HOME_CAROUSEL_PER_PAGE: usize = 3;
pub(crate) const PAGE_CACHE_CAPACITY: usize = 8;
pub(crate) const TOC_PER_PAGE: usize = 7;
pub(crate) const BOOKMARKS_PER_PAGE: usize = 7;
pub(crate) const NOTES_PER_PAGE: usize = 5;
pub(crate) const WIFI_NETWORKS_PER_PAGE: usize = 5;
