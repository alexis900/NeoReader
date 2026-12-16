use std::fs;
use std::path::Path;

use fontdue::{Font, FontSettings};

use crate::book::Book;
use crate::error::{EngineError, Result};
use crate::layout::{paginate, LayoutConfig, PagedBook};

const REGULAR_FONT: &[u8] = include_bytes!("../assets/DroidSans.ttf");
const BOLD_FONT: &[u8] = include_bytes!("../assets/DroidSans-Bold.ttf");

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

/// The reading engine: owns embedded fonts and performs layout and rendering.
#[derive(Clone)]
pub struct Engine {
    regular: Font,
    bold: Font,
}

impl Engine {
    pub fn new() -> Result<Self> {
        let regular = Font::from_bytes(REGULAR_FONT, FontSettings::default())
            .map_err(|err| EngineError::InvalidFont(err.to_string()))?;
        let bold = Font::from_bytes(BOLD_FONT, FontSettings::default())
            .map_err(|err| EngineError::InvalidFont(err.to_string()))?;
        Ok(Self { regular, bold })
    }

    pub fn paginate(&self, book: &Book, config: &LayoutConfig) -> Result<PagedBook> {
        paginate(book, config, &self.regular, &self.bold)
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
        let width = config.page_width;
        let height = config.page_height;
        let mut bitmap = Bitmap::new(width, height, 255);
        let w = width as i32;
        let h = height as i32;

        for line in &page.lines {
            let font = if line.bold { &self.bold } else { &self.regular };
            for placed in &line.glyphs {
                let (metrics, coverage) = font.rasterize(placed.ch, line.font_size);
                if metrics.width == 0 || metrics.height == 0 {
                    continue;
                }
                let gx = (config.margin_left + placed.x + metrics.xmin as f32).round() as i32;
                let gy = (config.margin_top + line.baseline
                    - (metrics.ymin + metrics.height as i32) as f32)
                    .round() as i32;

                for row in 0..metrics.height {
                    let py = gy + row as i32;
                    if py < 0 || py >= h {
                        continue;
                    }
                    for col in 0..metrics.width {
                        let px = gx + col as i32;
                        if px < 0 || px >= w {
                            continue;
                        }
                        let coverage = coverage[row * metrics.width + col];
                        if coverage == 0 {
                            continue;
                        }
                        let index = py as usize * width as usize + px as usize;
                        let old = bitmap.pixels[index] as u16;
                        let new = old * (255 - coverage as u16) / 255;
                        bitmap.pixels[index] = new as u8;
                    }
                }
            }
        }
        Ok(bitmap)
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
    fn rejects_out_of_range_pages() {
        let engine = Engine::new().unwrap();
        let cfg = LayoutConfig::default();
        let book = open_book_bytes("a.txt", b"hola").unwrap();
        let doc = engine.paginate(&book, &cfg).unwrap();
        assert!(engine.render_page(&doc, 0).is_err());
        assert!(engine.render_page(&doc, 99).is_err());
    }
}
