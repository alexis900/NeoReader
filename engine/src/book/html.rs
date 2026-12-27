use super::epub::is_block_tag;
use super::*;

pub(crate) fn image_dimensions_within_limits(
    width: u32,
    height: u32,
    limits: &EngineLimits,
) -> bool {
    width > 0 && height > 0 && u64::from(width) * u64::from(height) <= limits.max_image_pixels
}

#[cfg(test)]
pub(crate) fn decode_image(bytes: &[u8]) -> Option<ImageData> {
    decode_image_with_limits(bytes, &EngineLimits::default())
}

pub(crate) fn decode_image_with_limits(bytes: &[u8], limits: &EngineLimits) -> Option<ImageData> {
    if bytes.len() as u64 > limits.max_image_bytes {
        return None;
    }
    let reader = image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let (width, height) = reader.into_dimensions().ok()?;
    if !image_dimensions_within_limits(width, height, limits) {
        return None;
    }
    let image = image::load_from_memory(bytes).ok()?;
    let (decoded_width, decoded_height) = (image.width(), image.height());
    if decoded_width != width
        || decoded_height != height
        || !image_dimensions_within_limits(decoded_width, decoded_height, limits)
    {
        return None;
    }
    let luma = image.to_luma8();
    let max_side = width.max(height);
    if max_side > limits.max_image_side {
        let scale = limits.max_image_side as f32 / max_side as f32;
        let new_width = ((width as f32 * scale).round() as u32).max(1);
        let new_height = ((height as f32 * scale).round() as u32).max(1);
        let resized = image::imageops::resize(
            &luma,
            new_width,
            new_height,
            image::imageops::FilterType::Triangle,
        );
        return Some(ImageData {
            width: resized.width(),
            height: resized.height(),
            gray: resized.into_raw(),
        });
    }
    Some(ImageData {
        width,
        height,
        gray: luma.into_raw(),
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct StyledChar {
    ch: char,
    bold: bool,
    italic: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct HtmlState {
    bold: bool,
    italic: bool,
    block_style: BlockStyle,
    quote_depth: usize,
}

fn normalize_styled(raw: &[StyledChar]) -> Vec<StyledChar> {
    let mut out = Vec::with_capacity(raw.len());
    let mut prev_space = true;
    for &sc in raw {
        if sc.ch == '\u{000B}' {
            while out.last().is_some_and(|c: &StyledChar| c.ch == ' ') {
                out.pop();
            }
            out.push(StyledChar {
                ch: '\n',
                bold: false,
                italic: false,
            });
            prev_space = true;
        } else if sc.ch.is_whitespace() {
            if !out.is_empty() && !prev_space && !matches!(out.last().map(|c| c.ch), Some('\n')) {
                out.push(StyledChar {
                    ch: ' ',
                    bold: false,
                    italic: false,
                });
                prev_space = true;
            }
        } else {
            out.push(sc);
            prev_space = false;
        }
    }
    while out.last().is_some_and(|c| c.ch.is_whitespace()) {
        out.pop();
    }
    out
}

fn styled_to_block(normalized: &[StyledChar], kind: BlockKind, style: BlockStyle) -> Option<Block> {
    if normalized.is_empty() {
        return None;
    }
    let mut text = String::with_capacity(normalized.len());
    let mut emphasis = Vec::new();
    let mut run: Option<(usize, bool, bool)> = None;
    let mut char_index = 0usize;
    for sc in normalized {
        let bold = sc.bold;
        let italic = sc.italic;
        if bold || italic {
            match run {
                Some((start, run_bold, run_italic)) if run_bold == bold && run_italic == italic => {
                    let _ = start;
                }
                Some((start, run_bold, run_italic)) => {
                    emphasis.push(StyleRange {
                        start,
                        end: char_index,
                        bold: run_bold,
                        italic: run_italic,
                    });
                    run = Some((char_index, bold, italic));
                }
                None => run = Some((char_index, bold, italic)),
            }
        } else if let Some((start, run_bold, run_italic)) = run.take() {
            emphasis.push(StyleRange {
                start,
                end: char_index,
                bold: run_bold,
                italic: run_italic,
            });
        }
        text.push(sc.ch);
        char_index += 1;
    }
    if let Some((start, bold, italic)) = run {
        emphasis.push(StyleRange {
            start,
            end: char_index,
            bold,
            italic,
        });
    }
    Some(Block {
        kind,
        text,
        style,
        emphasis,
        image: None,
    })
}

pub(crate) fn parse_style_attr(raw: &str) -> (Option<bool>, Option<bool>, Option<TextAlign>) {
    let mut bold = None;
    let mut italic = None;
    let mut align = None;
    for declaration in raw.split(';') {
        let Some((property, value)) = declaration.split_once(':') else {
            continue;
        };
        let property = property.trim().to_ascii_lowercase();
        let value = value.trim().to_ascii_lowercase();
        match property.as_str() {
            "font-weight" => {
                if value == "bold"
                    || value == "bolder"
                    || value.parse::<u16>().is_ok_and(|v| v >= 600)
                {
                    bold = Some(true);
                } else if value == "normal" || value == "lighter" {
                    bold = Some(false);
                }
            }
            "font-style" => {
                if value.starts_with("italic") || value.starts_with("oblique") {
                    italic = Some(true);
                } else if value == "normal" {
                    italic = Some(false);
                }
            }
            "text-align" => {
                align = match value.as_str() {
                    "center" => Some(TextAlign::Center),
                    "right" => Some(TextAlign::Right),
                    "left" | "justify" | "start" | "end" => Some(TextAlign::Left),
                    _ => None,
                };
            }
            _ => {}
        }
    }
    (bold, italic, align)
}

pub(crate) fn apply_block_attr(style: &mut BlockStyle, attrs: &[(String, String)]) {
    if let Some(raw) = attr(attrs, "style") {
        let (bold, italic, align) = parse_style_attr(raw);
        if let Some(bold) = bold {
            style.bold = bold;
        }
        if let Some(italic) = italic {
            style.italic = italic;
        }
        if let Some(align) = align {
            style.align = align;
        }
    }
    if let Some(align) = attr(attrs, "align") {
        style.align = match align.to_ascii_lowercase().as_str() {
            "center" => TextAlign::Center,
            "right" => TextAlign::Right,
            _ => TextAlign::Left,
        };
    }
}

struct HtmlExtractor<'a> {
    blocks: Vec<Block>,
    buffer: Vec<StyledChar>,
    kind: BlockKind,
    state: HtmlState,
    stack: Vec<(String, HtmlState)>,
    skip_until_end: Option<String>,
    resolve_image: &'a mut dyn FnMut(&str) -> Option<ImageData>,
}

impl<'a> HtmlExtractor<'a> {
    fn flush(&mut self) {
        let normalized = normalize_styled(&self.buffer);
        self.buffer.clear();
        if let Some(block) = styled_to_block(&normalized, self.kind, self.state.block_style) {
            self.blocks.push(block);
        }
        self.kind = BlockKind::Paragraph;
        self.state.block_style = BlockStyle {
            quote: self.state.quote_depth > 0,
            ..BlockStyle::default()
        };
    }

    fn handle_start(&mut self, name: &str, attrs: &[(String, String)], self_closing: bool) {
        if let Some(skip_name) = &self.skip_until_end {
            if name == skip_name && self_closing {
                self.skip_until_end = None;
            }
            return;
        }
        if matches!(name, "script" | "style" | "head") {
            if !self_closing {
                self.skip_until_end = Some(name.to_string());
            }
            return;
        }
        if name == "img" {
            self.handle_image(attrs);
            return;
        }
        if name == "br" {
            self.buffer.push(StyledChar {
                ch: '\u{000B}',
                bold: false,
                italic: false,
            });
            return;
        }
        if matches!(
            name,
            "meta"
                | "link"
                | "base"
                | "input"
                | "area"
                | "embed"
                | "param"
                | "source"
                | "track"
                | "wbr"
        ) {
            return;
        }
        if self_closing {
            match name {
                "br" => self.buffer.push(StyledChar {
                    ch: '\u{000B}',
                    bold: false,
                    italic: false,
                }),
                "img" => self.handle_image(attrs),
                _ => {}
            }
            return;
        }
        self.stack.push((name.to_string(), self.state));
        match name {
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                self.flush();
                let level = name[1..].parse::<u8>().unwrap_or(1).clamp(1, 6);
                self.kind = BlockKind::Heading(level);
                self.state.block_style = BlockStyle {
                    quote: self.state.quote_depth > 0,
                    ..BlockStyle::default()
                };
                apply_block_attr(&mut self.state.block_style, attrs);
            }
            "blockquote" => {
                self.flush();
                self.state.quote_depth += 1;
                self.state.block_style = BlockStyle {
                    quote: true,
                    ..BlockStyle::default()
                };
                apply_block_attr(&mut self.state.block_style, attrs);
            }
            "li" => {
                self.flush();
                self.kind = BlockKind::Paragraph;
                self.state.block_style = BlockStyle {
                    quote: self.state.quote_depth > 0,
                    ..BlockStyle::default()
                };
                let style = StyledChar {
                    ch: '•',
                    bold: self.state.bold,
                    italic: self.state.italic,
                };
                self.buffer.push(style);
                self.buffer.push(StyledChar {
                    ch: ' ',
                    bold: false,
                    italic: false,
                });
            }
            "br" => self.buffer.push(StyledChar {
                ch: '\u{000B}',
                bold: false,
                italic: false,
            }),
            "img" => self.handle_image(attrs),
            "em" | "i" => self.state.italic = true,
            "strong" | "b" => self.state.bold = true,
            "span" | "p" | "div" | "section" | "article" | "header" | "footer" | "main"
            | "aside" | "table" | "tr" | "ul" | "ol" | "pre" => {
                if is_block_tag(name) {
                    self.flush();
                    self.kind = BlockKind::Paragraph;
                    self.state.block_style = BlockStyle {
                        quote: self.state.quote_depth > 0,
                        ..BlockStyle::default()
                    };
                    apply_block_attr(&mut self.state.block_style, attrs);
                } else if let Some(raw) = attr(attrs, "style") {
                    let (bold, italic, _) = parse_style_attr(raw);
                    if let Some(bold) = bold {
                        self.state.bold = bold;
                    }
                    if let Some(italic) = italic {
                        self.state.italic = italic;
                    }
                }
            }
            other if is_block_tag(other) => {
                self.flush();
                self.kind = BlockKind::Paragraph;
                self.state.block_style = BlockStyle {
                    quote: self.state.quote_depth > 0,
                    ..BlockStyle::default()
                };
                apply_block_attr(&mut self.state.block_style, attrs);
            }
            _ => {
                if let Some(raw) = attr(attrs, "style") {
                    let (bold, italic, _) = parse_style_attr(raw);
                    if let Some(bold) = bold {
                        self.state.bold = bold;
                    }
                    if let Some(italic) = italic {
                        self.state.italic = italic;
                    }
                }
            }
        }
    }

    fn handle_image(&mut self, attrs: &[(String, String)]) {
        self.flush();
        let src = attr(attrs, "src").unwrap_or("");
        let alt = attr(attrs, "alt").unwrap_or("").trim();
        let image = if src.is_empty() {
            None
        } else {
            (self.resolve_image)(src)
        };
        if let Some(image) = image {
            self.blocks.push(Block {
                kind: BlockKind::Image,
                text: String::new(),
                style: BlockStyle::default(),
                emphasis: Vec::new(),
                image: Some(image),
            });
        } else if !alt.is_empty() {
            self.blocks
                .push(Block::text_block(BlockKind::Paragraph, alt.to_string()));
        }
    }

    fn handle_end(&mut self, name: &str) {
        if let Some(skip_name) = &self.skip_until_end {
            if *skip_name == name {
                self.skip_until_end = None;
            }
            return;
        }
        if name == "img" {
            return;
        }
        if name == "blockquote" || name == "li" || is_block_tag(name) {
            self.flush();
        }
        if let Some(position) = self.stack.iter().rposition(|(open, _)| open == name) {
            let (_, snapshot) = self.stack.remove(position);
            self.stack.truncate(position);
            self.state = snapshot;
        }
    }
}

/// Extract ordered reading blocks from XHTML/HTML with a resolver for
/// `img[src]`. Keeps headings, lists, line breaks, basic inline emphasis,
/// alignment, blockquotes and decoded images in document order.
pub fn extract_html_blocks_with_images(
    markup: &str,
    resolve_image: &mut dyn FnMut(&str) -> Option<ImageData>,
) -> Vec<Block> {
    let mut extractor = HtmlExtractor {
        blocks: Vec::new(),
        buffer: Vec::new(),
        kind: BlockKind::Paragraph,
        state: HtmlState::default(),
        stack: Vec::new(),
        skip_until_end: None,
        resolve_image,
    };
    for event in tokenize(markup) {
        match event {
            MarkupEvent::Start {
                name,
                attrs,
                self_closing,
            } => extractor.handle_start(&name, &attrs, self_closing),
            MarkupEvent::End { name } => extractor.handle_end(&name),
            MarkupEvent::Text(text) => {
                if extractor.skip_until_end.is_none() {
                    for ch in text.chars() {
                        extractor.buffer.push(StyledChar {
                            ch,
                            bold: extractor.state.bold,
                            italic: extractor.state.italic,
                        });
                    }
                }
            }
        }
    }
    extractor.flush();
    extractor.blocks
}

/// Extract ordered reading blocks from XHTML/HTML, ignoring scripts/styles
/// and keeping headings, lists, basic emphasis and line breaks. Images are
/// omitted unless a resolver is supplied via `extract_html_blocks_with_images`.
pub fn extract_html_blocks(markup: &str) -> Vec<Block> {
    extract_html_blocks_with_images(markup, &mut |_| None)
}
