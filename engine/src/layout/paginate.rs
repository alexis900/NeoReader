use super::metrics::*;
use super::*;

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
