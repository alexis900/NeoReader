//! Standalone NeoReader application UI (v0.12.0).
//!
//! Independent from KOReader: own screen state, own library scan, own
//! persistence, own UI painted with `neoreader-engine` primitives.

mod app;
pub mod i18n;
pub mod icons;
pub mod platform;

pub use app::*;
