use super::*;

#[derive(Clone, Copy)]
pub(crate) struct BlockMetrics {
    pub(crate) size: f32,
    pub(crate) bold: bool,
    pub(crate) gap_before: f32,
    pub(crate) gap_after: f32,
}

pub(crate) fn style_for(kind: BlockKind, config: &LayoutConfig) -> BlockMetrics {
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

pub(crate) struct TextMetrics {
    pub(crate) ascent: f32,
    pub(crate) descent: f32,
}

pub(crate) fn text_metrics(font: &Font, size: f32) -> TextMetrics {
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

pub(crate) fn char_advance(font: &Font, ch: char, size: f32) -> f32 {
    font.metrics(ch, size).advance_width
}

pub(crate) fn space_width(font: &Font, size: f32) -> f32 {
    let width = char_advance(font, ' ', size);
    if width > 0.0 {
        width
    } else {
        size * 0.33
    }
}

pub(crate) fn glyph_style(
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
pub(crate) fn measure_word(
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
pub(crate) fn append_word_glyphs(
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

pub(crate) fn scale_gray(image: &ImageData, width: u32, height: u32) -> Vec<u8> {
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
