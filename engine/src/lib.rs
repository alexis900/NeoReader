//! NeoReader reading engine v0.14.0.
//!
//! Own implementation of TXT/HTML/EPUB text extraction, TOC, search, line
//! breaking, pagination, 8-bit grayscale E-Ink page rendering and UI text
//! primitives. The only non-engine work delegated to crates is ZIP/DEFLATE
//! container access (`zip`) and TrueType glyph rasterization (`fontdue`).

pub mod book;
pub mod error;
pub mod layout;
pub mod markup;
pub mod render;

pub use book::{
    open_book, open_book_bytes, open_book_bytes_with_limits, open_book_with_limits,
    read_book_cover, read_book_cover_with_limits, read_book_metadata,
    read_book_metadata_with_limits, search_book, Block, BlockKind, BlockStyle, Book, BookFormat,
    BookMetadata, EngineLimits, ImageData, SearchHit, StyleRange, TextAlign, TocEntry,
};
pub use error::{EngineError, Result};
pub use layout::{
    FontFamily, HighlightRange, LayoutConfig, Line, Page, PagedBook, PlacedGlyph, PlacedImage,
};
pub use render::{Bitmap, Engine};

pub const ENGINE_VERSION: &str = env!("CARGO_PKG_VERSION");
