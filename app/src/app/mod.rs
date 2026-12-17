mod input;
mod lifecycle;
mod maintenance;
mod render;
mod selection;
mod state;
mod storage;
mod types;

#[cfg(test)]
mod tests;

pub use state::{App, APP_VERSION};
pub use storage::scan_library;
pub use types::{
    AppConfig, AppSettings, BookmarkPosition, KeyboardLayout, LibraryEntry, LibrarySort,
    LibraryView, ProgressRecord, ReaderState, ReadingProfile, RefreshMode, Screen, SettingsSection,
    SettingsSubpage, TextHighlight, WifiConnectRequest,
};

pub(crate) mod prelude {
    pub(crate) use super::state::*;
    pub(crate) use super::storage::*;
    pub(crate) use super::types::*;
    pub(crate) use crate::i18n;
    pub(crate) use crate::icons::{self, Icon};
    pub(crate) use crate::platform;
    pub(crate) use crate::platform::diag::DiagStatus;
    pub(crate) use crate::platform::light::LightStatus;
    pub(crate) use crate::platform::ssh::{SshMode, SshStatus};
    pub(crate) use crate::platform::wifi::{WifiNetwork, WifiStatus};
    pub(crate) use neoreader_engine::{
        open_book, read_book_cover, Bitmap, Engine, FontFamily, HighlightRange, ImageData,
        LayoutConfig, ENGINE_VERSION,
    };
    pub(crate) use std::collections::HashMap;
    pub(crate) use std::fs;
    pub(crate) use std::path::Path;
    pub(crate) use std::rc::Rc;
}
