use fontdue::Font;

use crate::book::{Block, BlockKind, Book, ImageData, TextAlign};
use crate::error::{EngineError, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FontFamily {
    #[default]
    Sans,
    Serif,
    Mono,
}

/// Layout parameters for the NeoReader engine.
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutConfig {
    pub page_width: u32,
    pub page_height: u32,
    pub margin_left: f32,
    pub margin_right: f32,
    pub margin_top: f32,
    pub margin_bottom: f32,
    pub body_size: f32,
    pub line_height: f32,
    pub paragraph_gap: f32,
    pub font_family: FontFamily,
    pub justify_text: bool,
    /// First-line paragraph indentation in em units (multiplied by body size).
    pub paragraph_indent: f32,
}

impl LayoutConfig {
    /// Defaults tuned for Kindle PaperWhite 5 (1236x1648 at 300 dpi).
    pub fn kindle_paperwhite5() -> Self {
        Self {
            page_width: 1236,
            page_height: 1648,
            margin_left: 72.0,
            margin_right: 72.0,
            margin_top: 88.0,
            margin_bottom: 96.0,
            body_size: 38.0,
            line_height: 1.45,
            paragraph_gap: 0.5,
            font_family: FontFamily::Sans,
            justify_text: false,
            paragraph_indent: 0.0,
        }
    }

    pub fn content_width(&self) -> f32 {
        self.page_width as f32 - self.margin_left - self.margin_right
    }

    pub fn content_height(&self) -> f32 {
        self.page_height as f32 - self.margin_top - self.margin_bottom
    }

    pub fn validate(&self) -> Result<()> {
        if self.page_width == 0 || self.page_height == 0 {
            return Err(EngineError::InvalidConfig(
                "page width and height must be greater than zero".into(),
            ));
        }
        for (name, value) in [
            ("margin_left", self.margin_left),
            ("margin_right", self.margin_right),
            ("margin_top", self.margin_top),
            ("margin_bottom", self.margin_bottom),
        ] {
            if !value.is_finite() || value < 0.0 {
                return Err(EngineError::InvalidConfig(format!(
                    "{name} must be a finite non-negative number"
                )));
            }
        }
        if !self.body_size.is_finite() || self.body_size <= 0.0 {
            return Err(EngineError::InvalidConfig(
                "body_size must be a finite positive number".into(),
            ));
        }
        if !self.line_height.is_finite() || self.line_height < 0.5 {
            return Err(EngineError::InvalidConfig(
                "line_height must be a finite number >= 0.5".into(),
            ));
        }
        if !self.paragraph_gap.is_finite() || self.paragraph_gap < 0.0 {
            return Err(EngineError::InvalidConfig(
                "paragraph_gap must be a finite non-negative number".into(),
            ));
        }
        if !self.paragraph_indent.is_finite() || self.paragraph_indent < 0.0 {
            return Err(EngineError::InvalidConfig(
                "paragraph_indent must be a finite non-negative number".into(),
            ));
        }
        if self.content_width() <= 1.0 || self.content_height() <= 1.0 {
            return Err(EngineError::InvalidConfig(
                "margins leave no usable content area".into(),
            ));
        }
        Ok(())
    }
}

impl Default for LayoutConfig {
    fn default() -> Self {
        Self::kindle_paperwhite5()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlacedGlyph {
    pub ch: char,
    pub x: f32,
    /// Character index of this glyph in the source `Book::blocks[i].text`.
    pub source_index: usize,
    pub bold: bool,
    pub italic: bool,
    /// Word index within the laid-out line, used for justification.
    pub word_index: usize,
}

/// A character range inside a source block, used for search highlights and
/// persistent underline marks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HighlightRange {
    pub block_index: usize,
    pub char_start: usize,
    pub char_end: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlacedImage {
    pub block_index: usize,
    /// Position relative to the top-left of the content area.
    pub x: f32,
    pub y: f32,
    pub width: u32,
    pub height: u32,
    /// Resized 8-bit grayscale pixels, 0 = black and 255 = white.
    pub gray: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    /// Baseline position relative to the top of the content area.
    pub baseline: f32,
    pub font_size: f32,
    pub bold: bool,
    pub glyphs: Vec<PlacedGlyph>,
    /// Index of the source block in `Book::blocks`.
    pub block_index: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Page {
    pub number: usize,
    pub lines: Vec<Line>,
    pub images: Vec<PlacedImage>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PagedBook {
    pub config: LayoutConfig,
    pub pages: Vec<Page>,
}

impl PagedBook {
    pub fn page_count(&self) -> usize {
        self.pages.len()
    }

    /// First block shown on a 1-based page, if any.
    pub fn first_block_on_page(&self, page_number: usize) -> Option<usize> {
        let page = self.pages.get(page_number.saturating_sub(1))?;
        page.lines
            .first()
            .map(|line| line.block_index)
            .or_else(|| page.images.first().map(|image| image.block_index))
    }

    /// First glyph position (block index, source char index) on a 1-based page.
    pub fn first_position_on_page(&self, page_number: usize) -> Option<(usize, usize)> {
        let page = self.pages.get(page_number.saturating_sub(1))?;
        page.lines
            .iter()
            .find_map(|line| {
                line.glyphs
                    .first()
                    .map(|glyph| (line.block_index, glyph.source_index))
            })
            .or_else(|| page.images.first().map(|image| (image.block_index, 0)))
    }

    /// Page containing the first glyph at or after a source position, falling
    /// back to the block's first page when the exact position is not a glyph.
    pub fn page_for_position(&self, block_index: usize, source_index: usize) -> usize {
        for page in &self.pages {
            for line in &page.lines {
                if line.block_index == block_index
                    && line
                        .glyphs
                        .iter()
                        .any(|glyph| glyph.source_index == source_index)
                {
                    return page.number;
                }
            }
        }
        for page in &self.pages {
            for line in &page.lines {
                if line.block_index == block_index
                    && line
                        .glyphs
                        .iter()
                        .any(|glyph| glyph.source_index >= source_index)
                {
                    return page.number;
                }
            }
            if page
                .images
                .iter()
                .any(|image| image.block_index == block_index)
            {
                return page.number;
            }
        }
        self.page_for_block(block_index)
    }

    /// Page containing the start of a block, falling back to the following block.
    pub fn page_for_block(&self, block_index: usize) -> usize {
        for page in &self.pages {
            if page
                .lines
                .iter()
                .any(|line| line.block_index == block_index)
                || page
                    .images
                    .iter()
                    .any(|image| image.block_index == block_index)
            {
                return page.number;
            }
        }
        for page in &self.pages {
            if page
                .lines
                .iter()
                .any(|line| line.block_index >= block_index)
            {
                return page.number;
            }
        }
        1
    }
}

mod metrics;
mod paginate;
#[cfg(test)]
mod tests;

pub use paginate::paginate;
