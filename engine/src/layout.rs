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

#[derive(Clone, Copy)]
struct BlockMetrics {
    size: f32,
    bold: bool,
    gap_before: f32,
    gap_after: f32,
}

fn style_for(kind: BlockKind, config: &LayoutConfig) -> BlockMetrics {
    match kind {
        BlockKind::Paragraph | BlockKind::Image => BlockMetrics {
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
            BlockMetrics {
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

fn glyph_style(
    block: &Block,
    base_bold: bool,
    base_italic: bool,
    source_index: usize,
) -> (bool, bool) {
    let mut bold = base_bold;
    let mut italic = base_italic;
    for range in &block.emphasis {
        if source_index >= range.start && source_index < range.end {
            bold |= range.bold;
            italic |= range.italic;
        }
    }
    (bold, italic)
}

#[allow(clippy::too_many_arguments)]
fn measure_word(
    regular: &Font,
    bold_font: &Font,
    block: &Block,
    base_bold: bool,
    base_italic: bool,
    word: &[(usize, char)],
    size: f32,
) -> f32 {
    let mut width = 0.0;
    let mut previous: Option<(char, bool)> = None;
    for &(source_index, ch) in word {
        let (bold, _) = glyph_style(block, base_bold, base_italic, source_index);
        let font = if bold { bold_font } else { regular };
        if let Some((prev_ch, prev_bold)) = previous {
            if prev_bold == bold {
                if let Some(kern) = font.horizontal_kern(prev_ch, ch, size) {
                    width += kern;
                }
            }
        }
        width += char_advance(font, ch, size);
        previous = Some((ch, bold));
    }
    width
}

#[allow(clippy::too_many_arguments)]
fn append_word_glyphs(
    glyphs: &mut Vec<PlacedGlyph>,
    x: &mut f32,
    regular: &Font,
    bold_font: &Font,
    block: &Block,
    base_bold: bool,
    base_italic: bool,
    word: &[(usize, char)],
    size: f32,
    word_index: usize,
) {
    let mut previous: Option<(char, bool)> = None;
    for &(source_index, ch) in word {
        let (bold, italic) = glyph_style(block, base_bold, base_italic, source_index);
        let font = if bold { bold_font } else { regular };
        if let Some((prev_ch, prev_bold)) = previous {
            if prev_bold == bold {
                if let Some(kern) = font.horizontal_kern(prev_ch, ch, size) {
                    *x += kern;
                }
            }
        }
        glyphs.push(PlacedGlyph {
            ch,
            x: *x,
            source_index,
            bold,
            italic,
            word_index,
        });
        *x += char_advance(font, ch, size);
        previous = Some((ch, bold));
    }
}

fn scale_gray(image: &ImageData, width: u32, height: u32) -> Vec<u8> {
    if width == image.width && height == image.height {
        return image.gray.clone();
    }
    let mut out = vec![255u8; width as usize * height as usize];
    if image.width == 0
        || image.height == 0
        || image.gray.len() < image.width as usize * image.height as usize
    {
        return out;
    }
    for y in 0..height {
        let sy = ((y as u64 * image.height as u64) / height as u64) as usize;
        for x in 0..width {
            let sx = ((x as u64 * image.width as u64) / width as u64) as usize;
            out[y as usize * width as usize + x as usize] =
                image.gray[sy * image.width as usize + sx];
        }
    }
    out
}

struct Layouter<'a> {
    config: &'a LayoutConfig,
    regular: &'a Font,
    bold: &'a Font,
    content_width: f32,
    content_height: f32,
    pages: Vec<Page>,
    current_lines: Vec<Line>,
    current_images: Vec<PlacedImage>,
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
            current_images: Vec::new(),
            y: 0.0,
        }
    }

    fn page_break(&mut self) {
        if !self.current_lines.is_empty() || !self.current_images.is_empty() {
            self.pages.push(Page {
                number: 0,
                lines: std::mem::take(&mut self.current_lines),
                images: std::mem::take(&mut self.current_images),
            });
        }
        self.y = 0.0;
    }

    #[allow(clippy::too_many_arguments)]
    fn flush_line(
        &mut self,
        mut glyphs: Vec<PlacedGlyph>,
        size: f32,
        base_bold: bool,
        block_index: usize,
        align: TextAlign,
        justify: bool,
        line_left: f32,
        line_available: f32,
        natural_width: f32,
        word_count: usize,
    ) {
        if glyphs.is_empty() {
            return;
        }
        let available = line_available.max(1.0);
        if justify {
            let gaps = word_count.saturating_sub(1);
            if gaps > 0 {
                let extra = (available - natural_width).max(0.0);
                let per_gap = extra / gaps as f32;
                for glyph in &mut glyphs {
                    glyph.x += glyph.word_index as f32 * per_gap;
                }
            }
        } else {
            let offset = match align {
                TextAlign::Left => 0.0,
                TextAlign::Center => (available - natural_width).max(0.0) / 2.0,
                TextAlign::Right => (available - natural_width).max(0.0),
            };
            for glyph in &mut glyphs {
                glyph.x += offset;
            }
        }
        for glyph in &mut glyphs {
            glyph.x += line_left;
        }
        let font = if base_bold { self.bold } else { self.regular };
        let metrics = text_metrics(font, size);
        let natural_height = metrics.ascent - metrics.descent;
        let line_height = size * self.config.line_height;
        if (!self.current_lines.is_empty() || !self.current_images.is_empty())
            && self.y + line_height > self.content_height + 0.01
        {
            self.page_break();
        }
        let leading = (line_height - natural_height).max(0.0);
        let baseline = self.y + leading / 2.0 + metrics.ascent;
        self.current_lines.push(Line {
            baseline,
            font_size: size,
            bold: base_bold,
            glyphs,
            block_index,
        });
        self.y += line_height;
    }

    fn layout_block(&mut self, block: &Block, block_index: usize) {
        let metrics = style_for(block.kind, self.config);
        let base_bold = metrics.bold || block.style.bold;
        let base_italic = block.style.italic;
        let font = if base_bold { self.bold } else { self.regular };
        let space = space_width(font, metrics.size);

        if self.y > 0.0 {
            self.y += metrics.gap_before;
        }
        if block.style.quote && self.y == 0.0 {
            self.y += metrics.size * 0.3;
        }

        let quote_side = if block.style.quote {
            self.config.body_size
        } else {
            0.0
        };
        let first_line_indent = if block.kind == BlockKind::Paragraph && !block.style.quote {
            self.config.body_size * self.config.paragraph_indent
        } else {
            0.0
        };
        let base_left = quote_side;
        let base_available = (self.content_width - 2.0 * quote_side).max(1.0);
        let mut first_line = true;

        let mut segment_base = 0usize;
        for segment in block.text.split('\n') {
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

            let indent = if first_line { first_line_indent } else { 0.0 };
            let mut line_left = base_left + indent;
            let mut line_available = (base_available - indent).max(1.0);
            let mut line_glyphs: Vec<PlacedGlyph> = Vec::new();
            let mut line_x = 0.0f32;
            let mut line_words = 0usize;

            for word in &words {
                let word_width = measure_word(
                    self.regular,
                    self.bold,
                    block,
                    base_bold,
                    base_italic,
                    word,
                    metrics.size,
                );
                if !line_glyphs.is_empty() && line_x + space + word_width > line_available + 0.01 {
                    let justify = self.config.justify_text
                        && block.kind == BlockKind::Paragraph
                        && block.style.align == TextAlign::Left;
                    self.flush_line(
                        std::mem::take(&mut line_glyphs),
                        metrics.size,
                        base_bold,
                        block_index,
                        block.style.align,
                        justify,
                        line_left,
                        line_available,
                        line_x,
                        line_words,
                    );
                    first_line = false;
                    line_left = base_left;
                    line_available = base_available;
                    line_x = 0.0;
                    line_words = 0;
                }
                if !line_glyphs.is_empty() {
                    line_x += space;
                }

                if word_width > line_available + 0.01 && line_glyphs.is_empty() {
                    // Break a word longer than the available line by characters.
                    let word_index = line_words;
                    for &(source_index, ch) in word {
                        let (bold, italic) =
                            glyph_style(block, base_bold, base_italic, source_index);
                        let char_font = if bold { self.bold } else { self.regular };
                        let advance = char_advance(char_font, ch, metrics.size);
                        if !line_glyphs.is_empty() && line_x + advance > line_available + 0.01 {
                            self.flush_line(
                                std::mem::take(&mut line_glyphs),
                                metrics.size,
                                base_bold,
                                block_index,
                                block.style.align,
                                false,
                                line_left,
                                line_available,
                                line_x,
                                line_words,
                            );
                            first_line = false;
                            line_left = base_left;
                            line_available = base_available;
                            line_x = 0.0;
                            line_words = 0;
                        }
                        line_glyphs.push(PlacedGlyph {
                            ch,
                            x: line_x,
                            source_index,
                            bold,
                            italic,
                            word_index,
                        });
                        line_x += advance;
                    }
                    line_words += 1;
                } else {
                    append_word_glyphs(
                        &mut line_glyphs,
                        &mut line_x,
                        self.regular,
                        self.bold,
                        block,
                        base_bold,
                        base_italic,
                        word,
                        metrics.size,
                        line_words,
                    );
                    line_words += 1;
                }
            }
            if !line_glyphs.is_empty() {
                self.flush_line(
                    std::mem::take(&mut line_glyphs),
                    metrics.size,
                    base_bold,
                    block_index,
                    block.style.align,
                    false,
                    line_left,
                    line_available,
                    line_x,
                    line_words,
                );
                first_line = false;
            }
            segment_base += segment.chars().count() + 1;
        }
        self.y += metrics.gap_after;
    }

    fn layout_image(&mut self, image: &ImageData, block_index: usize) {
        if image.width == 0 || image.height == 0 {
            return;
        }
        let max_width = self.content_width;
        let max_height = self.content_height * 0.65;
        let scale = (max_width / image.width as f32)
            .min(max_height / image.height as f32)
            .min(3.0);
        let width = ((image.width as f32 * scale).round() as u32).max(1);
        let height = ((image.height as f32 * scale).round() as u32).max(1);
        let height_f = height as f32;
        if (!self.current_lines.is_empty() || !self.current_images.is_empty())
            && self.y + height_f > self.content_height + 0.01
        {
            self.page_break();
        }
        if self.y > 0.0 {
            self.y += self.config.body_size * 0.3;
        }
        let x = (self.content_width - width as f32) / 2.0;
        let gray = scale_gray(image, width, height);
        self.current_images.push(PlacedImage {
            block_index,
            x,
            y: self.y,
            width,
            height,
            gray,
        });
        self.y += height_f + self.config.body_size * 0.5;
    }

    fn finish(mut self) -> PagedBook {
        if !self.current_lines.is_empty() || !self.current_images.is_empty() {
            self.page_break();
        }
        if self.pages.is_empty() {
            self.pages.push(Page {
                number: 0,
                lines: Vec::new(),
                images: Vec::new(),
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
        if block.kind == BlockKind::Image {
            if let Some(image) = &block.image {
                layouter.layout_image(image, block_index);
            }
            continue;
        }
        if block.text.is_empty() {
            continue;
        }
        layouter.layout_block(block, block_index);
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
                style: crate::book::BlockStyle::default(),
                emphasis: Vec::new(),
                image: None,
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
    fn applies_indent_justification_alignment_and_images() {
        let (regular, bold) = test_fonts();
        let cfg = LayoutConfig {
            justify_text: true,
            paragraph_indent: 1.0,
            paragraph_gap: 1.0,
            ..LayoutConfig::default()
        };
        let long =
            "NeoReader aplica sangria y justifica las lineas del parrafo con medidas propias. "
                .repeat(8);
        let image = ImageData {
            width: 4,
            height: 2,
            gray: vec![0, 64, 128, 255, 255, 128, 64, 0],
        };
        let book = Book {
            metadata: BookMetadata {
                title: "Tipografia".into(),
                author: None,
                format: BookFormat::Html,
            },
            blocks: vec![
                Block {
                    kind: BlockKind::Paragraph,
                    text: long,
                    style: crate::book::BlockStyle::default(),
                    emphasis: Vec::new(),
                    image: None,
                },
                Block {
                    kind: BlockKind::Image,
                    text: String::new(),
                    style: crate::book::BlockStyle::default(),
                    emphasis: Vec::new(),
                    image: Some(image),
                },
                Block {
                    kind: BlockKind::Paragraph,
                    text: "Centrado".into(),
                    style: crate::book::BlockStyle {
                        align: TextAlign::Center,
                        ..crate::book::BlockStyle::default()
                    },
                    emphasis: Vec::new(),
                    image: None,
                },
            ],
            toc: Vec::new(),
        };
        let paged = paginate(&book, &cfg, &regular, &bold).unwrap();
        let first_page = &paged.pages[0];
        let first_line = &first_page.lines[0];
        let second_line = &first_page.lines[1];
        assert!(first_line.glyphs[0].x > cfg.body_size * 0.8);
        assert!(second_line.glyphs[0].x < first_line.glyphs[0].x);
        let last = first_line.glyphs.last().unwrap();
        let right = last.x + regular.metrics(last.ch, first_line.font_size).advance_width;
        assert!(
            right > cfg.content_width() - 2.0,
            "justified line reaches right edge: {right}"
        );
        let image_page = paged.page_for_block(1);
        let placed = paged.pages[image_page - 1].images.first().unwrap();
        assert_eq!(placed.block_index, 1);
        assert!(placed.width <= cfg.content_width() as u32);
        assert!(placed.height > 0);
        let centered_page = paged.page_for_block(2);
        let centered_line = paged.pages[centered_page - 1]
            .lines
            .iter()
            .find(|line| line.block_index == 2)
            .unwrap();
        assert!(centered_line.glyphs[0].x > 0.0);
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
