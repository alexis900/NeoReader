//! NeoReader reading engine v0.1.0.
//!
//! Own implementation of TXT/HTML/EPUB text extraction, line breaking,
//! pagination and 8-bit grayscale E-Ink page rendering. The only non-engine
//! work delegated to crates is ZIP/DEFLATE container access (`zip`) and
//! TrueType glyph rasterization (`fontdue`).

pub mod book;
pub mod error;
pub mod layout;
pub mod markup;
pub mod render;

pub use book::{open_book, open_book_bytes, Block, BlockKind, Book, BookFormat, BookMetadata};
pub use error::{EngineError, Result};
pub use layout::{LayoutConfig, Line, Page, PagedBook, PlacedGlyph};
pub use render::{Bitmap, Engine};

pub const ENGINE_VERSION: &str = env!("CARGO_PKG_VERSION");
