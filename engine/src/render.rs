use std::fs;
use std::path::Path;

use fontdue::{Font, FontSettings};

use crate::book::Book;
use crate::error::{EngineError, Result};
use crate::layout::{paginate, FontFamily, HighlightRange, LayoutConfig, Line, PagedBook};

const SANS_REGULAR: &[u8] = include_bytes!("../assets/DroidSans.ttf");
const SANS_BOLD: &[u8] = include_bytes!("../assets/DroidSans-Bold.ttf");
const SERIF_REGULAR: &[u8] = include_bytes!("../assets/LiberationSerif-Regular.ttf");
const SERIF_BOLD: &[u8] = include_bytes!("../assets/LiberationSerif-Bold.ttf");
const MONO_REGULAR: &[u8] = include_bytes!("../assets/LiberationMono-Regular.ttf");
const MONO_BOLD: &[u8] = include_bytes!("../assets/LiberationMono-Bold.ttf");

/// 8-bit grayscale page bitmap. 0 = black, 255 = white.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bitmap {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

impl Bitmap {
    pub fn new(width: u32, height: u32, fill: u8) -> Self {
        Self {
            width,
            height,
            pixels: vec![fill; width as usize * height as usize],
        }
    }

    pub fn ink_ratio(&self) -> f64 {
        if self.pixels.is_empty() {
            return 0.0;
        }
        let inked = self.pixels.iter().filter(|&&p| p < 128).count();
        inked as f64 / self.pixels.len() as f64
    }

    pub fn fill_rect(&mut self, x: i32, y: i32, width: u32, height: u32, value: u8) {
        let x0 = x.max(0);
        let y0 = y.max(0);
        let x1 = (x + width as i32).min(self.width as i32);
        let y1 = (y + height as i32).min(self.height as i32);
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        for py in y0..y1 {
            let row = py as usize * self.width as usize;
            for px in x0..x1 {
                self.pixels[row + px as usize] = value;
            }
        }
    }

    pub fn to_pgm(&self) -> Vec<u8> {
        let header = format!("P5\n{} {}\n255\n", self.width, self.height);
        let mut out = Vec::with_capacity(header.len() + self.pixels.len());
        out.extend_from_slice(header.as_bytes());
        out.extend_from_slice(&self.pixels);
        out
    }

    pub fn write_pgm(&self, path: impl AsRef<Path>) -> Result<()> {
        fs::write(path, self.to_pgm())?;
        Ok(())
    }
}

#[derive(Clone)]
struct FontSet {
    regular: Font,
    bold: Font,
}

impl FontSet {
    fn load(regular: &[u8], bold: &[u8]) -> Result<Self> {
        let regular = Font::from_bytes(regular, FontSettings::default())
            .map_err(|err| EngineError::InvalidFont(err.to_string()))?;
        let bold = Font::from_bytes(bold, FontSettings::default())
            .map_err(|err| EngineError::InvalidFont(err.to_string()))?;
        Ok(Self { regular, bold })
    }
}

/// The reading engine: owns embedded font families and performs layout,
/// rendering and reusable UI text drawing.
#[derive(Clone)]
pub struct Engine {
    sans: FontSet,
    serif: FontSet,
    mono: FontSet,
}

fn font_metrics_width(font: &Font, text: &str, size: f32) -> f32 {
    let mut width = 0.0;
    let mut previous: Option<char> = None;
    for ch in text.chars() {
        if let Some(prev) = previous {
            if let Some(kern) = font.horizontal_kern(prev, ch, size) {
                width += kern;
            }
        }
        width += font.metrics(ch, size).advance_width;
        previous = Some(ch);
    }
    width
}

#[allow(clippy::too_many_arguments)]
fn blend_glyph(
    bitmap: &mut Bitmap,
    font: &Font,
    ch: char,
    size: f32,
    x: f32,
    baseline: f32,
    foreground: u8,
    italic: bool,
) {
    let (metrics, coverage) = font.rasterize(ch, size);
    if metrics.width == 0 || metrics.height == 0 {
        return;
    }
    let gx = (x + metrics.xmin as f32).round() as i32;
    let gy = (baseline - (metrics.ymin + metrics.height as i32) as f32).round() as i32;
    let w = bitmap.width as i32;
    let h = bitmap.height as i32;
    for row in 0..metrics.height {
        let py = gy + row as i32;
        if py < 0 || py >= h {
            continue;
        }
        let slant = if italic {
            (0.22 * (baseline - py as f32)).round() as i32
        } else {
            0
        };
        for col in 0..metrics.width {
            let px = gx + col as i32 + slant;
            if px < 0 || px >= w {
                continue;
            }
            let cov = coverage[row * metrics.width + col] as u16;
            if cov == 0 {
                continue;
            }
            let index = py as usize * bitmap.width as usize + px as usize;
            let old = bitmap.pixels[index] as u16;
            let new = (old * (255 - cov) + foreground as u16 * cov) / 255;
            bitmap.pixels[index] = new as u8;
        }
    }
}

fn glyph_spans<F>(line: &Line, fonts: &FontSet, matches: F) -> Vec<(f32, f32)>
where
    F: Fn(usize) -> bool,
{
    let mut spans = Vec::new();
    let mut current: Option<(f32, f32)> = None;
    for glyph in &line.glyphs {
        if matches(glyph.source_index) {
            let font = if glyph.bold {
                &fonts.bold
            } else {
                &fonts.regular
            };
            let left = glyph.x;
            let right = glyph.x + font.metrics(glyph.ch, line.font_size).advance_width;
            match &mut current {
                Some((_, end)) => *end = right,
                None => current = Some((left, right)),
            }
        } else if let Some(span) = current.take() {
            spans.push(span);
        }
    }
    if let Some(span) = current {
        spans.push(span);
    }
    spans
}

fn shade_rect(bitmap: &mut Bitmap, x: i32, y: i32, width: u32, height: u32, gray: u8) {
    if gray == 255 {
        return;
    }
    let x0 = x.max(0);
    let y0 = y.max(0);
    let x1 = (x + width as i32).min(bitmap.width as i32);
    let y1 = (y + height as i32).min(bitmap.height as i32);
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    for py in y0..y1 {
        let row = py as usize * bitmap.width as usize;
        for px in x0..x1 {
            let index = row + px as usize;
            let old = bitmap.pixels[index] as u16;
            bitmap.pixels[index] = ((old * gray as u16) / 255) as u8;
        }
    }
}

impl Engine {
    pub fn new() -> Result<Self> {
        Ok(Self {
            sans: FontSet::load(SANS_REGULAR, SANS_BOLD)?,
            serif: FontSet::load(SERIF_REGULAR, SERIF_BOLD)?,
            mono: FontSet::load(MONO_REGULAR, MONO_BOLD)?,
        })
    }

    fn fonts(&self, family: FontFamily) -> &FontSet {
        match family {
            FontFamily::Sans => &self.sans,
            FontFamily::Serif => &self.serif,
            FontFamily::Mono => &self.mono,
        }
    }

    pub fn paginate(&self, book: &Book, config: &LayoutConfig) -> Result<PagedBook> {
        let fonts = self.fonts(config.font_family);
        paginate(book, config, &fonts.regular, &fonts.bold)
    }

    /// Width in pixels of a single line of text using the embedded UI font.
    pub fn measure_text(&self, text: &str, size: f32, bold: bool) -> f32 {
        let font = if bold {
            &self.sans.bold
        } else {
            &self.sans.regular
        };
        font_metrics_width(font, text, size)
    }

    /// Draw a single line of text at a baseline position. `foreground` is a
    /// grayscale value (0 black, 255 white) blended over the existing bitmap.
    /// Returns the advance width in pixels.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_text(
        &self,
        bitmap: &mut Bitmap,
        text: &str,
        x: f32,
        baseline: f32,
        size: f32,
        bold: bool,
        foreground: u8,
    ) -> f32 {
        let font = if bold {
            &self.sans.bold
        } else {
            &self.sans.regular
        };
        let mut pen_x = x;
        let mut previous: Option<char> = None;
        for ch in text.chars() {
            if let Some(prev) = previous {
                if let Some(kern) = font.horizontal_kern(prev, ch, size) {
                    pen_x += kern;
                }
            }
            blend_glyph(bitmap, font, ch, size, pen_x, baseline, foreground, false);
            pen_x += font.metrics(ch, size).advance_width;
            previous = Some(ch);
        }
        pen_x - x
    }

    /// Render a 1-based page number into an 8-bit grayscale bitmap.
    pub fn render_page(&self, document: &PagedBook, page_number: usize) -> Result<Bitmap> {
        let pages = document.pages.len();
        if page_number == 0 || page_number > pages {
            return Err(EngineError::PageOutOfRange {
                page: page_number,
                pages,
            });
        }
        let page = &document.pages[page_number - 1];
        let config = &document.config;
        let fonts = self.fonts(config.font_family);
        let mut bitmap = Bitmap::new(config.page_width, config.page_height, 255);
        for image in &page.images {
            if image.gray.len() < image.width as usize * image.height as usize {
                continue;
            }
            let base_x = config.margin_left.round() as i32 + image.x.round() as i32;
            let base_y = config.margin_top.round() as i32 + image.y.round() as i32;
            for y in 0..image.height {
                let py = base_y + y as i32;
                if py < 0 || py >= bitmap.height as i32 {
                    continue;
                }
                for x in 0..image.width {
                    let px = base_x + x as i32;
                    if px < 0 || px >= bitmap.width as i32 {
                        continue;
                    }
                    let value = image.gray[y as usize * image.width as usize + x as usize];
                    bitmap.pixels[py as usize * bitmap.width as usize + px as usize] = value;
                }
            }
        }
        for line in &page.lines {
            for placed in &line.glyphs {
                let font = if placed.bold {
                    &fonts.bold
                } else {
                    &fonts.regular
                };
                blend_glyph(
                    &mut bitmap,
                    font,
                    placed.ch,
                    line.font_size,
                    config.margin_left + placed.x,
                    config.margin_top + line.baseline,
                    0,
                    placed.italic,
                );
            }
        }
        Ok(bitmap)
    }

    /// Render a page with an optional gray search-match highlight and
    /// persistent underline ranges.
    pub fn render_page_marked(
        &self,
        document: &PagedBook,
        page_number: usize,
        search_highlight: Option<&HighlightRange>,
        highlights: &[HighlightRange],
    ) -> Result<Bitmap> {
        let mut bitmap = self.render_page(document, page_number)?;
        self.apply_page_marks(
            &mut bitmap,
            document,
            page_number,
            search_highlight,
            highlights,
        )?;
        Ok(bitmap)
    }

    /// Incrementally apply search/underline marks over an already rendered
    /// page bitmap. This lets the app reuse cached base pages without
    /// rasterizing glyphs again.
    pub fn apply_page_marks(
        &self,
        bitmap: &mut Bitmap,
        document: &PagedBook,
        page_number: usize,
        search_highlight: Option<&HighlightRange>,
        highlights: &[HighlightRange],
    ) -> Result<()> {
        let pages = document.pages.len();
        if page_number == 0 || page_number > pages {
            return Err(EngineError::PageOutOfRange {
                page: page_number,
                pages,
            });
        }
        let page = &document.pages[page_number - 1];
        let config = &document.config;
        let fonts = self.fonts(config.font_family);
        for line in &page.lines {
            if let Some(search) = search_highlight {
                if search.block_index == line.block_index {
                    for (left, right) in glyph_spans(line, fonts, |index| {
                        index >= search.char_start && index < search.char_end
                    }) {
                        let rect_left = (config.margin_left + left - 2.0).floor() as i32;
                        let rect_right = (config.margin_left + right + 3.0).ceil() as i32;
                        let rect_top = (config.margin_top + line.baseline - line.font_size * 0.84)
                            .floor() as i32;
                        let rect_height = (line.font_size * 1.08).ceil() as u32;
                        shade_rect(
                            bitmap,
                            rect_left,
                            rect_top,
                            (rect_right - rect_left).max(1) as u32,
                            rect_height,
                            208,
                        );
                    }
                }
            }
            for highlight in highlights {
                if highlight.block_index != line.block_index {
                    continue;
                }
                for (left, right) in glyph_spans(line, fonts, |index| {
                    index >= highlight.char_start && index < highlight.char_end
                }) {
                    let rect_left = (config.margin_left + left - 2.0).floor() as i32;
                    let rect_right = (config.margin_left + right + 2.0).ceil() as i32;
                    let rect_top =
                        (config.margin_top + line.baseline + line.font_size * 0.16).round() as i32;
                    bitmap.fill_rect(
                        rect_left,
                        rect_top,
                        (rect_right - rect_left).max(1) as u32,
                        3,
                        0,
                    );
                }
            }
        }
        Ok(())
    }

    /// Convenience helper: paginate and render a 1-based page in one call.
    pub fn render_book_page(
        &self,
        book: &Book,
        config: &LayoutConfig,
        page_number: usize,
    ) -> Result<(PagedBook, Bitmap)> {
        let document = self.paginate(book, config)?;
        let bitmap = self.render_page(&document, page_number)?;
        Ok((document, bitmap))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::book::{open_book_bytes, BookFormat};

    #[test]
    fn renders_non_empty_page_with_white_margins() {
        let engine = Engine::new().unwrap();
        let cfg = LayoutConfig::default();
        let book = open_book_bytes(
            "sample.txt",
            b"NeoReader engine 0.1.0\n\nUn parrafo con acentos: accion, leccion, corazon.",
        )
        .unwrap();
        assert_eq!(book.metadata.format, BookFormat::Text);
        let doc = engine.paginate(&book, &cfg).unwrap();
        let bmp = engine.render_page(&doc, 1).unwrap();
        assert_eq!(bmp.width, 1236);
        assert_eq!(bmp.height, 1648);
        assert_eq!(bmp.pixels.len(), 1236 * 1648);
        assert_eq!(bmp.pixels[0], 255, "top-left margin must stay white");
        assert!(
            bmp.ink_ratio() > 0.0005,
            "page should contain rendered text"
        );
        assert!(bmp.ink_ratio() < 0.25, "page should not be mostly ink");
        let pgm = bmp.to_pgm();
        let header = b"P5\n1236 1648\n255\n";
        assert!(pgm.starts_with(header));
        assert_eq!(pgm.len(), header.len() + 1236 * 1648);
    }

    #[test]
    fn highlights_search_and_underlines_change_pixels() {
        let engine = Engine::new().unwrap();
        let cfg = LayoutConfig::default();
        let book = open_book_bytes("sample.txt", b"NeoReader busca rust y subraya texto.").unwrap();
        let doc = engine.paginate(&book, &cfg).unwrap();
        let plain = engine.render_page(&doc, 1).unwrap();
        let search = HighlightRange {
            block_index: 0,
            char_start: 15,
            char_end: 19,
        };
        let marked = engine
            .render_page_marked(&doc, 1, Some(&search), &[])
            .unwrap();
        assert_ne!(plain.pixels, marked.pixels);
        let underline = HighlightRange {
            block_index: 0,
            char_start: 0,
            char_end: 140,
        };
        let underlined = engine
            .render_page_marked(&doc, 1, Some(&search), &[underline])
            .unwrap();
        assert_ne!(marked.pixels, underlined.pixels);
        let mut incremental = engine.render_page(&doc, 1).unwrap();
        engine
            .apply_page_marks(&mut incremental, &doc, 1, Some(&search), &[underline])
            .unwrap();
        assert_eq!(incremental.pixels, underlined.pixels);
    }

    #[test]
    fn renders_images_emphasis_and_font_families() {
        use crate::book::{Block, BlockKind, BlockStyle, ImageData};
        use crate::layout::FontFamily;
        let engine = Engine::new().unwrap();
        let mut book = open_book_bytes("rich.html", b"<p>NeoReader <em>italica</em></p>").unwrap();
        book.blocks.push(Block {
            kind: BlockKind::Image,
            text: String::new(),
            style: BlockStyle::default(),
            emphasis: Vec::new(),
            image: Some(ImageData {
                width: 4,
                height: 4,
                gray: vec![0, 0, 0, 0, 0, 255, 255, 0, 0, 255, 255, 0, 0, 0, 0, 0],
            }),
        });
        let sans = LayoutConfig::default();
        let serif = LayoutConfig {
            font_family: FontFamily::Serif,
            ..LayoutConfig::default()
        };
        let mono = LayoutConfig {
            font_family: FontFamily::Mono,
            ..LayoutConfig::default()
        };
        let page_sans = engine
            .render_page(&engine.paginate(&book, &sans).unwrap(), 1)
            .unwrap();
        let page_serif = engine
            .render_page(&engine.paginate(&book, &serif).unwrap(), 1)
            .unwrap();
        let page_mono = engine
            .render_page(&engine.paginate(&book, &mono).unwrap(), 1)
            .unwrap();
        assert_ne!(page_sans.pixels, page_serif.pixels);
        assert_ne!(page_sans.pixels, page_mono.pixels);
        assert!(page_sans.ink_ratio() > 0.001);
    }

    #[test]
    fn rejects_out_of_range_pages() {
        let engine = Engine::new().unwrap();
        let cfg = LayoutConfig::default();
        let book = open_book_bytes("a.txt", b"hola").unwrap();
        let doc = engine.paginate(&book, &cfg).unwrap();
        assert!(engine.render_page(&doc, 0).is_err());
        assert!(engine.render_page(&doc, 99).is_err());
    }
}
