use fontdue::Font;

use crate::book::{BlockKind, Book};
use crate::error::{EngineError, Result};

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
            paragraph_gap: 0.55,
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
        self.pages
            .get(page_number.saturating_sub(1))?
            .lines
            .first()
            .map(|line| line.block_index)
    }

    /// First glyph position (block index, source char index) on a 1-based page.
    pub fn first_position_on_page(&self, page_number: usize) -> Option<(usize, usize)> {
        self.pages
            .get(page_number.saturating_sub(1))?
            .lines
            .iter()
            .find_map(|line| {
                line.glyphs
                    .first()
                    .map(|glyph| (line.block_index, glyph.source_index))
            })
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

#[derive(Clone, Copy)]
struct BlockStyle {
    size: f32,
    bold: bool,
    gap_before: f32,
    gap_after: f32,
}

fn style_for(kind: BlockKind, config: &LayoutConfig) -> BlockStyle {
    match kind {
        BlockKind::Paragraph => BlockStyle {
            size: config.body_size,
            bold: false,
            gap_before: 0.0,
            gap_after: config.body_size * config.paragraph_gap,
        },
        BlockKind::Heading(level) => {
            let scale = match level {
                1 => 1.42,
                2 => 1.32,
                3 => 1.23,
                4 => 1.15,
                5 => 1.09,
                _ => 1.04,
            };
            let size = config.body_size * scale;
            BlockStyle {
                size,
                bold: true,
                gap_before: size * 0.55,
                gap_after: size * 0.32,
            }
        }
    }
}

struct TextMetrics {
    ascent: f32,
    descent: f32,
}

fn text_metrics(font: &Font, size: f32) -> TextMetrics {
    if let Some(metrics) = font.horizontal_line_metrics(size) {
        TextMetrics {
            ascent: metrics.ascent,
            descent: metrics.descent,
        }
    } else {
        TextMetrics {
            ascent: size * 0.8,
            descent: -size * 0.2,
        }
    }
}

fn char_advance(font: &Font, ch: char, size: f32) -> f32 {
    font.metrics(ch, size).advance_width
}

fn space_width(font: &Font, size: f32) -> f32 {
    let width = char_advance(font, ' ', size);
    if width > 0.0 {
        width
    } else {
        size * 0.33
    }
}

fn measure_word(font: &Font, word: &[(usize, char)], size: f32) -> f32 {
    let mut width = 0.0;
    let mut previous: Option<char> = None;
    for &(_, ch) in word {
        if let Some(prev) = previous {
            if let Some(kern) = font.horizontal_kern(prev, ch, size) {
                width += kern;
            }
        }
        width += char_advance(font, ch, size);
        previous = Some(ch);
    }
    width
}

fn append_word_glyphs(
    glyphs: &mut Vec<PlacedGlyph>,
    x: &mut f32,
    font: &Font,
    word: &[(usize, char)],
    size: f32,
) {
    let mut previous: Option<char> = None;
    for &(source_index, ch) in word {
        if let Some(prev) = previous {
            if let Some(kern) = font.horizontal_kern(prev, ch, size) {
                *x += kern;
            }
        }
        glyphs.push(PlacedGlyph {
            ch,
            x: *x,
            source_index,
        });
        *x += char_advance(font, ch, size);
        previous = Some(ch);
    }
}

struct Layouter<'a> {
    config: &'a LayoutConfig,
    regular: &'a Font,
    bold: &'a Font,
    content_width: f32,
    content_height: f32,
    pages: Vec<Page>,
    current_lines: Vec<Line>,
    y: f32,
}

impl<'a> Layouter<'a> {
    fn new(config: &'a LayoutConfig, regular: &'a Font, bold: &'a Font) -> Self {
        Self {
            config,
            regular,
            bold,
            content_width: config.content_width(),
            content_height: config.content_height(),
            pages: Vec::new(),
            current_lines: Vec::new(),
            y: 0.0,
        }
    }

    fn page_break(&mut self) {
        if !self.current_lines.is_empty() {
            self.pages.push(Page {
                number: 0,
                lines: std::mem::take(&mut self.current_lines),
            });
        }
        self.y = 0.0;
    }

    fn flush_line(&mut self, glyphs: Vec<PlacedGlyph>, size: f32, bold: bool, block_index: usize) {
        if glyphs.is_empty() {
            return;
        }
        let font = if bold { self.bold } else { self.regular };
        let metrics = text_metrics(font, size);
        let natural_height = metrics.ascent - metrics.descent;
        let line_height = size * self.config.line_height;
        if !self.current_lines.is_empty() && self.y + line_height > self.content_height + 0.01 {
            self.page_break();
        }
        let leading = (line_height - natural_height).max(0.0);
        let baseline = self.y + leading / 2.0 + metrics.ascent;
        self.current_lines.push(Line {
            baseline,
            font_size: size,
            bold,
            glyphs,
            block_index,
        });
        self.y += line_height;
    }

    fn layout_block(&mut self, text: &str, kind: BlockKind, block_index: usize) {
        let style = style_for(kind, self.config);
        let font = if style.bold { self.bold } else { self.regular };
        let space = space_width(font, style.size);

        if self.y > 0.0 {
            self.y += style.gap_before;
        }

        let mut line_glyphs: Vec<PlacedGlyph> = Vec::new();
        let mut line_x = 0.0f32;

        let mut segment_base = 0usize;
        for segment in text.split('\n') {
            let mut words: Vec<Vec<(usize, char)>> = Vec::new();
            let mut current: Vec<(usize, char)> = Vec::new();
            for (offset, ch) in segment.chars().enumerate() {
                if ch.is_whitespace() {
                    if !current.is_empty() {
                        words.push(std::mem::take(&mut current));
                    }
                } else {
                    current.push((segment_base + offset, ch));
                }
            }
            if !current.is_empty() {
                words.push(current);
            }
            for word in &words {
                let word_width = measure_word(font, word, style.size);
                if !line_glyphs.is_empty() {
                    if line_x + space + word_width <= self.content_width + 0.01 {
                        line_x += space;
                    } else {
                        self.flush_line(
                            std::mem::take(&mut line_glyphs),
                            style.size,
                            style.bold,
                            block_index,
                        );
                        line_x = 0.0;
                    }
                }

                if word_width > self.content_width + 0.01 && line_glyphs.is_empty() {
                    // Break a word longer than the available line by characters.
                    for &(source_index, ch) in word {
                        let advance = char_advance(font, ch, style.size);
                        if !line_glyphs.is_empty() && line_x + advance > self.content_width + 0.01 {
                            self.flush_line(
                                std::mem::take(&mut line_glyphs),
                                style.size,
                                style.bold,
                                block_index,
                            );
                            line_x = 0.0;
                        }
                        line_glyphs.push(PlacedGlyph {
                            ch,
                            x: line_x,
                            source_index,
                        });
                        line_x += advance;
                    }
                } else {
                    append_word_glyphs(&mut line_glyphs, &mut line_x, font, word, style.size);
                }
            }
            if !line_glyphs.is_empty() {
                self.flush_line(
                    std::mem::take(&mut line_glyphs),
                    style.size,
                    style.bold,
                    block_index,
                );
                line_x = 0.0;
            }
            segment_base += segment.chars().count() + 1;
        }

        if !line_glyphs.is_empty() {
            self.flush_line(line_glyphs, style.size, style.bold, block_index);
        }
        self.y += style.gap_after;
    }

    fn finish(mut self) -> PagedBook {
        if !self.current_lines.is_empty() {
            self.page_break();
        }
        if self.pages.is_empty() {
            self.pages.push(Page {
                number: 0,
                lines: Vec::new(),
            });
        }
        for (index, page) in self.pages.iter_mut().enumerate() {
            page.number = index + 1;
        }
        PagedBook {
            config: self.config.clone(),
            pages: self.pages,
        }
    }
}

pub fn paginate(
    book: &Book,
    config: &LayoutConfig,
    regular: &Font,
    bold: &Font,
) -> Result<PagedBook> {
    config.validate()?;
    let mut layouter = Layouter::new(config, regular, bold);
    for (block_index, block) in book.blocks.iter().enumerate() {
        if block.text.is_empty() {
            continue;
        }
        layouter.layout_block(&block.text, block.kind, block_index);
    }
    Ok(layouter.finish())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::book::{Block, BookFormat, BookMetadata};

    fn test_fonts() -> (Font, Font) {
        let regular = Font::from_bytes(
            include_bytes!("../assets/DroidSans.ttf").as_slice(),
            fontdue::FontSettings::default(),
        )
        .unwrap();
        let bold = Font::from_bytes(
            include_bytes!("../assets/DroidSans-Bold.ttf").as_slice(),
            fontdue::FontSettings::default(),
        )
        .unwrap();
        (regular, bold)
    }

    fn sample_book(text: &str) -> Book {
        Book {
            metadata: BookMetadata {
                title: "Test".into(),
                author: None,
                format: BookFormat::Text,
            },
            blocks: vec![Block {
                kind: BlockKind::Paragraph,
                text: text.into(),
            }],
            toc: Vec::new(),
        }
    }

    #[test]
    fn rejects_bad_config() {
        let cfg = LayoutConfig {
            body_size: 0.0,
            ..LayoutConfig::default()
        };
        assert!(cfg.validate().is_err());
        let cfg = LayoutConfig {
            margin_left: 2000.0,
            ..LayoutConfig::default()
        };
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn paginates_long_text_and_keeps_glyphs_inside_width() {
        let (regular, bold) = test_fonts();
        let cfg = LayoutConfig::default();
        let text = "NeoReader es un motor de lectura propio escrito en Rust. ".repeat(120);
        let book = sample_book(&text);
        let paged = paginate(&book, &cfg, &regular, &bold).unwrap();
        assert!(paged.page_count() > 1);
        assert!(paged.pages.iter().all(|p| !p.lines.is_empty()));
        let max_width = cfg.content_width();
        for page in &paged.pages {
            for line in &page.lines {
                let font = if line.bold { &bold } else { &regular };
                let last = line.glyphs.last().unwrap();
                let right = last.x + font.metrics(last.ch, line.font_size).advance_width;
                assert!(
                    right <= max_width + 0.02,
                    "line overflow: {right} > {max_width}"
                );
            }
        }
    }

    #[test]
    fn wraps_long_word_by_characters() {
        let (regular, bold) = test_fonts();
        let cfg = LayoutConfig::default();
        let long_word = "x".repeat(500);
        let book = sample_book(&long_word);
        let paged = paginate(&book, &cfg, &regular, &bold).unwrap();
        assert!(paged.page_count() >= 1);
        for page in &paged.pages {
            for line in &page.lines {
                assert!(line.glyphs.len() > 10);
                let last = line.glyphs.last().unwrap();
                let right = last.x + regular.metrics(last.ch, line.font_size).advance_width;
                assert!(right <= cfg.content_width() + 0.02);
            }
        }
    }

    #[test]
    fn tracks_source_character_indices_and_positions() {
        let (regular, bold) = test_fonts();
        let cfg = LayoutConfig::default();
        let book = sample_book("uno dos tres");
        let paged = paginate(&book, &cfg, &regular, &bold).unwrap();
        let glyphs: Vec<&PlacedGlyph> = paged.pages[0]
            .lines
            .iter()
            .flat_map(|line| line.glyphs.iter())
            .collect();
        let text: String = glyphs.iter().map(|glyph| glyph.ch).collect();
        assert_eq!(text, "unodostres");
        let indices: Vec<usize> = glyphs.iter().map(|glyph| glyph.source_index).collect();
        assert_eq!(indices, vec![0, 1, 2, 4, 5, 6, 8, 9, 10, 11]);
        assert_eq!(paged.first_position_on_page(1), Some((0, 0)));
        assert_eq!(paged.page_for_position(0, 4), 1);
    }

    #[test]
    fn honours_forced_line_breaks() {
        let (regular, bold) = test_fonts();
        let cfg = LayoutConfig::default();
        let book = sample_book("uno\ndos\ntres");
        let paged = paginate(&book, &cfg, &regular, &bold).unwrap();
        assert_eq!(paged.pages.len(), 1);
        assert_eq!(paged.pages[0].lines.len(), 3);
    }
}
