use std::collections::HashMap;
use std::fs;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};

use zip::ZipArchive;

use crate::error::{EngineError, Result};
use crate::markup::{attr, tokenize, MarkupEvent};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookFormat {
    Text,
    Epub,
    Html,
}

impl std::fmt::Display for BookFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BookFormat::Text => write!(f, "TXT"),
            BookFormat::Epub => write!(f, "EPUB"),
            BookFormat::Html => write!(f, "HTML"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookMetadata {
    pub title: String,
    pub author: Option<String>,
    pub format: BookFormat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BlockKind {
    #[default]
    Paragraph,
    Heading(u8),
    Image,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextAlign {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BlockStyle {
    pub bold: bool,
    pub italic: bool,
    pub align: TextAlign,
    /// Block quotation: indented on both sides.
    pub quote: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StyleRange {
    pub start: usize,
    pub end: usize,
    pub bold: bool,
    pub italic: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageData {
    pub width: u32,
    pub height: u32,
    /// 8-bit grayscale pixels, row-major, 0 = black and 255 = white.
    pub gray: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub kind: BlockKind,
    pub text: String,
    pub style: BlockStyle,
    pub emphasis: Vec<StyleRange>,
    pub image: Option<ImageData>,
}

impl Block {
    fn text_block(kind: BlockKind, text: String) -> Self {
        Self {
            kind,
            text,
            style: BlockStyle::default(),
            emphasis: Vec::new(),
            image: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TocEntry {
    pub title: String,
    pub block: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchHit {
    pub block_index: usize,
    pub char_start: usize,
    pub char_end: usize,
    pub preview: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Book {
    pub metadata: BookMetadata,
    pub blocks: Vec<Block>,
    pub toc: Vec<TocEntry>,
}

impl Book {
    pub fn word_count(&self) -> usize {
        self.blocks
            .iter()
            .map(|b| b.text.split_whitespace().count())
            .sum()
    }

    pub fn search(&self, query: &str) -> Vec<SearchHit> {
        search_book(self, query)
    }
}

fn preview_around(chars: &[char], start: usize, end: usize) -> String {
    let before = 28usize;
    let after = 28usize;
    let from = start.saturating_sub(before);
    let to = (end + after).min(chars.len());
    let mut out = String::new();
    if from > 0 {
        out.push('…');
    }
    for ch in chars.iter().take(to).skip(from) {
        if *ch == '\n' {
            out.push(' ');
        } else {
            out.push(*ch);
        }
    }
    if to < chars.len() {
        out.push('…');
    }
    out
}

/// Case-insensitive text search over all reading blocks.
pub fn search_book(book: &Book, query: &str) -> Vec<SearchHit> {
    if query.is_empty() {
        return Vec::new();
    }
    let needle = query.to_lowercase();
    let needle_chars = needle.chars().count();
    let mut hits = Vec::new();
    for (block_index, block) in book.blocks.iter().enumerate() {
        let haystack = block.text.to_lowercase();
        let chars: Vec<char> = block.text.chars().collect();
        let mut offset = 0;
        let mut counted_byte = 0usize;
        let mut counted_chars = 0usize;
        while offset <= haystack.len() {
            let Some(relative) = haystack[offset..].find(&needle) else {
                break;
            };
            let byte_start = offset + relative;
            let byte_end = byte_start + needle.len();
            if byte_start >= counted_byte {
                counted_chars += haystack[counted_byte..byte_start].chars().count();
                counted_byte = byte_start;
            } else {
                counted_chars = haystack[..byte_start].chars().count();
                counted_byte = byte_start;
            }
            let char_start = counted_chars;
            let char_end = char_start + needle_chars;
            hits.push(SearchHit {
                block_index,
                char_start,
                char_end,
                preview: preview_around(&chars, char_start, char_end),
            });
            offset = byte_end.max(byte_start + 1);
        }
    }
    hits
}

fn toc_from_headings(blocks: &[Block]) -> Vec<TocEntry> {
    let mut toc = Vec::new();
    for (index, block) in blocks.iter().enumerate() {
        if matches!(block.kind, BlockKind::Heading(_)) && !block.text.trim().is_empty() {
            toc.push(TocEntry {
                title: block.text.clone(),
                block: index,
            });
        }
    }
    toc
}

mod epub;
mod html;
mod limits;
mod loader;
#[cfg(test)]
mod tests;
mod text;

pub use html::extract_html_blocks;
pub use limits::EngineLimits;
pub use loader::{
    open_book, open_book_bytes, open_book_bytes_with_limits, open_book_with_limits,
    read_book_cover, read_book_cover_with_limits, read_book_metadata,
    read_book_metadata_with_limits,
};
