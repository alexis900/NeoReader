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

pub fn open_book(path: impl AsRef<Path>) -> Result<Book> {
    let path = path.as_ref();
    let data = fs::read(path)?;
    let name = path.to_string_lossy().to_string();
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if matches!(ext.as_str(), "html" | "htm" | "xhtml") {
        let title = title_from_name(&name);
        let text = decode_text(&data);
        let base = path.parent().map(Path::to_path_buf);
        let mut blocks = extract_html_blocks_with_images(&text, &mut |src| {
            let href = src.split('#').next().unwrap_or(src);
            if href.starts_with("data:") {
                return None;
            }
            let decoded = percent_decode(href);
            let candidate = if let Some(base) = &base {
                if decoded.starts_with('/') {
                    PathBuf::from(decoded.trim_start_matches('/'))
                } else {
                    base.join(decoded)
                }
            } else {
                PathBuf::from(decoded)
            };
            fs::read(candidate)
                .ok()
                .and_then(|bytes| decode_image(&bytes))
        });
        if blocks.is_empty() {
            return Err(EngineError::InvalidBook(
                "HTML document has no readable text".into(),
            ));
        }
        let toc = toc_from_headings(&blocks);
        return Ok(Book {
            metadata: BookMetadata {
                title,
                author: None,
                format: BookFormat::Html,
            },
            blocks: std::mem::take(&mut blocks),
            toc,
        });
    }
    open_book_bytes(&name, &data)
}

/// Read only the metadata needed by the library (fast EPUB probe reads just
/// container.xml + OPF instead of unpacking every spine document).
pub fn read_book_metadata(path: impl AsRef<Path>) -> Result<BookMetadata> {
    let path = path.as_ref();
    let name = path.to_string_lossy().to_string();
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "txt" | "text" => Ok(BookMetadata {
            title: title_from_name(&name),
            author: None,
            format: BookFormat::Text,
        }),
        "html" | "htm" | "xhtml" => Ok(BookMetadata {
            title: title_from_name(&name),
            author: None,
            format: BookFormat::Html,
        }),
        "epub" => {
            let data = fs::read(path)?;
            let mut metadata = parse_epub_metadata(&data)?;
            metadata.format = BookFormat::Epub;
            Ok(metadata)
        }
        other => Err(EngineError::UnsupportedFormat(other.to_string())),
    }
}

fn parse_epub_metadata(data: &[u8]) -> Result<BookMetadata> {
    let mut archive = ZipArchive::new(Cursor::new(data))?;
    let container = read_zip_entry(&mut archive, "META-INF/container.xml")?;
    let container_text = String::from_utf8_lossy(&container);
    let mut opf_path = None;
    for event in tokenize(&container_text) {
        if let MarkupEvent::Start { name, attrs, .. } = event {
            if name == "rootfile" {
                if let Some(path) = attr(&attrs, "full-path") {
                    opf_path = Some(path.to_string());
                    break;
                }
            }
        }
    }
    let opf_path =
        opf_path.ok_or_else(|| EngineError::InvalidBook("container.xml has no rootfile".into()))?;
    let opf = read_zip_entry(&mut archive, &opf_path)?;
    let opf_text = String::from_utf8_lossy(&opf);
    let mut title = String::new();
    let mut author = String::new();
    let mut capture: Option<&'static str> = None;
    for event in tokenize(&opf_text) {
        match event {
            MarkupEvent::Start {
                name, self_closing, ..
            } => match name.as_str() {
                "title" if !self_closing => capture = Some("title"),
                "creator" if !self_closing => capture = Some("author"),
                _ => {}
            },
            MarkupEvent::Text(text) => match capture {
                Some("title") => title.push_str(&text),
                Some("author") => author.push_str(&text),
                _ => {}
            },
            MarkupEvent::End { name } => {
                if (capture == Some("title") && name == "title")
                    || (capture == Some("author") && name == "creator")
                {
                    capture = None;
                }
            }
        }
    }
    let title = title.trim();
    Ok(BookMetadata {
        title: if title.is_empty() {
            "Untitled".to_string()
        } else {
            title.to_string()
        },
        author: Some(author.trim().to_string()).filter(|a| !a.is_empty()),
        format: BookFormat::Epub,
    })
}

pub fn open_book_bytes(name: &str, data: &[u8]) -> Result<Book> {
    let ext = Path::new(name)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "txt" | "text" => {
            let title = title_from_name(name);
            let text = decode_text(data);
            parse_text_book(&title, &text)
        }
        "html" | "htm" | "xhtml" => {
            let title = title_from_name(name);
            let text = decode_text(data);
            let blocks = extract_html_blocks(&text);
            if blocks.is_empty() {
                return Err(EngineError::InvalidBook(
                    "HTML document has no readable text".into(),
                ));
            }
            let toc = toc_from_headings(&blocks);
            Ok(Book {
                metadata: BookMetadata {
                    title,
                    author: None,
                    format: BookFormat::Html,
                },
                blocks,
                toc,
            })
        }
        "epub" => parse_epub(data),
        other => Err(EngineError::UnsupportedFormat(other.to_string())),
    }
}

/// Extract the EPUB cover image (EPUB3 `cover-image`, EPUB2 `<meta name="cover">`
/// or a manifest fallback with `cover` in its id/href) without parsing the
/// spine. Returns `None` for non-EPUB files or EPUBs without an image cover.
pub fn read_book_cover(path: impl AsRef<Path>) -> Option<ImageData> {
    let path = path.as_ref();
    if !path
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("epub"))
    {
        return None;
    }
    let data = fs::read(path).ok()?;
    read_epub_cover_bytes(&data)
}

fn read_epub_cover_bytes(data: &[u8]) -> Option<ImageData> {
    let mut archive = ZipArchive::new(Cursor::new(data)).ok()?;
    let container = read_zip_entry(&mut archive, "META-INF/container.xml").ok()?;
    let container_text = String::from_utf8_lossy(&container);
    let mut opf_path = None;
    for event in tokenize(&container_text) {
        if let MarkupEvent::Start { name, attrs, .. } = event {
            if name == "rootfile" {
                if let Some(path) = attr(&attrs, "full-path") {
                    opf_path = Some(path.to_string());
                    break;
                }
            }
        }
    }
    let opf_path = opf_path?;
    let opf = read_zip_entry(&mut archive, &opf_path).ok()?;
    let opf_text = String::from_utf8_lossy(&opf);
    let mut items: HashMap<String, String> = HashMap::new();
    let mut cover_id: Option<String> = None;
    let mut cover_property: Option<String> = None;
    let mut fallback: Option<String> = None;
    for event in tokenize(&opf_text) {
        if let MarkupEvent::Start { name, attrs, .. } = event {
            match name.as_str() {
                "meta" if attr(&attrs, "name").is_some_and(|v| v.eq_ignore_ascii_case("cover")) => {
                    if let Some(content) = attr(&attrs, "content") {
                        cover_id = Some(content.to_string());
                    }
                }
                "item" => {
                    let (Some(id), Some(href)) = (attr(&attrs, "id"), attr(&attrs, "href")) else {
                        continue;
                    };
                    items.insert(id.to_string(), href.to_string());
                    let properties = attr(&attrs, "properties")
                        .unwrap_or("")
                        .to_ascii_lowercase();
                    if properties
                        .split_whitespace()
                        .any(|property| property == "cover-image")
                    {
                        cover_property = Some(href.to_string());
                    }
                    let media_type = attr(&attrs, "media-type")
                        .unwrap_or("")
                        .to_ascii_lowercase();
                    let href_lower = href.to_ascii_lowercase();
                    let is_image = media_type.starts_with("image/")
                        || href_lower.ends_with(".png")
                        || href_lower.ends_with(".jpg")
                        || href_lower.ends_with(".jpeg");
                    if is_image
                        && fallback.is_none()
                        && (id.to_ascii_lowercase().contains("cover")
                            || href_lower.contains("cover"))
                    {
                        fallback = Some(href.to_string());
                    }
                }
                _ => {}
            }
        }
    }
    let href = cover_property
        .or_else(|| cover_id.and_then(|id| items.get(&id).cloned()))
        .or(fallback)?;
    let image_path = resolve_href(&opf_path, &href);
    let bytes = read_zip_entry(&mut archive, &image_path).ok()?;
    decode_image(&bytes)
}

fn title_from_name(name: &str) -> String {
    Path::new(name)
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("Untitled")
        .to_string()
}

/// Decode UTF-8 or fall back to Windows-1252 so old TXT files remain readable.
pub fn decode_text(data: &[u8]) -> String {
    let data = data.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(data);
    if let Ok(text) = std::str::from_utf8(data) {
        return normalize_newlines(text);
    }
    let mut out = String::with_capacity(data.len());
    for &b in data {
        out.push(match b {
            0x80 => '€',
            0x82 => '‚',
            0x83 => 'ƒ',
            0x84 => '„',
            0x85 => '…',
            0x86 => '†',
            0x87 => '‡',
            0x88 => 'ˆ',
            0x89 => '‰',
            0x8A => 'Š',
            0x8B => '‹',
            0x8C => 'Œ',
            0x8E => 'Ž',
            0x91 => '‘',
            0x92 => '’',
            0x93 => '“',
            0x94 => '”',
            0x95 => '•',
            0x96 => '–',
            0x97 => '—',
            0x98 => '˜',
            0x99 => '™',
            0x9A => 'š',
            0x9B => '›',
            0x9C => 'œ',
            0x9E => 'ž',
            0x9F => 'Ÿ',
            _ => b as char,
        });
    }
    normalize_newlines(&out)
}

fn normalize_newlines(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\r' {
            if chars.peek() == Some(&'\n') {
                chars.next();
            }
            out.push('\n');
        } else {
            out.push(ch);
        }
    }
    out
}

fn parse_text_book(title: &str, text: &str) -> Result<Book> {
    let mut blocks = Vec::new();
    let mut current = String::new();
    let flush = |current: &mut String, blocks: &mut Vec<Block>| {
        let trimmed = current.trim();
        if !trimmed.is_empty() {
            blocks.push(Block::text_block(BlockKind::Paragraph, trimmed.to_string()));
        }
        current.clear();
    };

    for line in text.lines() {
        if line.trim().is_empty() {
            flush(&mut current, &mut blocks);
        } else {
            if !current.is_empty() {
                current.push('\n');
            }
            current.push_str(line.trim_end());
        }
    }
    flush(&mut current, &mut blocks);

    if blocks.is_empty() {
        return Err(EngineError::InvalidBook(
            "text document has no readable text".into(),
        ));
    }
    Ok(Book {
        metadata: BookMetadata {
            title: title.to_string(),
            author: None,
            format: BookFormat::Text,
        },
        blocks,
        toc: Vec::new(),
    })
}

fn read_zip_entry(archive: &mut ZipArchive<Cursor<&[u8]>>, name: &str) -> Result<Vec<u8>> {
    let mut entry = archive
        .by_name(name)
        .map_err(|_| EngineError::MissingEntry(name.to_string()))?;
    let mut bytes = Vec::with_capacity(entry.size() as usize);
    entry.read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn resolve_href(base_file: &str, href: &str) -> String {
    let href = href.split('#').next().unwrap_or(href);
    let decoded = percent_decode(href);
    if decoded.starts_with('/') {
        return normalize_zip_path(&decoded);
    }
    let base_dir = base_file.rsplit_once('/').map(|(d, _)| d).unwrap_or("");
    let joined = if base_dir.is_empty() {
        decoded
    } else {
        format!("{base_dir}/{decoded}")
    };
    normalize_zip_path(&joined)
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(value) = u8::from_str_radix(&input[i + 1..i + 3], 16) {
                out.push(value);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn normalize_zip_path(path: &str) -> String {
    let normalized = path.replace('\\', "/");
    let mut parts: Vec<&str> = Vec::new();
    for segment in normalized.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    parts.join("/")
}

fn parse_epub(data: &[u8]) -> Result<Book> {
    let mut archive = ZipArchive::new(Cursor::new(data))?;

    let container = read_zip_entry(&mut archive, "META-INF/container.xml")?;
    let container_text = String::from_utf8_lossy(&container);
    let mut opf_path = None;
    for event in tokenize(&container_text) {
        if let MarkupEvent::Start { name, attrs, .. } = event {
            if name == "rootfile" {
                if let Some(path) = attr(&attrs, "full-path") {
                    opf_path = Some(path.to_string());
                    break;
                }
            }
        }
    }
    let opf_path =
        opf_path.ok_or_else(|| EngineError::InvalidBook("container.xml has no rootfile".into()))?;

    let opf = read_zip_entry(&mut archive, &opf_path)?;
    let opf_text = String::from_utf8_lossy(&opf);

    let mut manifest: HashMap<String, String> = HashMap::new();
    let mut manifest_html: Vec<String> = Vec::new();
    let mut spine: Vec<String> = Vec::new();
    let mut ncx_href: Option<String> = None;
    let mut title = String::new();
    let mut author = String::new();
    let mut capture: Option<&'static str> = None;

    for event in tokenize(&opf_text) {
        match event {
            MarkupEvent::Start {
                name,
                attrs,
                self_closing,
            } => match name.as_str() {
                "title" if !self_closing => {
                    capture = Some("title");
                }
                "creator" if !self_closing => {
                    capture = Some("author");
                }
                "item" => {
                    if let (Some(id), Some(href)) = (attr(&attrs, "id"), attr(&attrs, "href")) {
                        manifest.insert(id.to_string(), href.to_string());
                        let href_lower = href.to_ascii_lowercase();
                        let media_type = attr(&attrs, "media-type")
                            .unwrap_or("")
                            .to_ascii_lowercase();
                        if href_lower.ends_with(".xhtml")
                            || href_lower.ends_with(".html")
                            || href_lower.ends_with(".htm")
                        {
                            manifest_html.push(href.to_string());
                        }
                        if ncx_href.is_none()
                            && (media_type == "application/x-dtbncx+xml"
                                || href_lower.ends_with(".ncx"))
                        {
                            ncx_href = Some(href.to_string());
                        }
                    }
                }
                "itemref" => {
                    if let Some(idref) = attr(&attrs, "idref") {
                        spine.push(idref.to_string());
                    }
                }
                _ => {}
            },
            MarkupEvent::Text(text) => match capture {
                Some("title") => title.push_str(&text),
                Some("author") => author.push_str(&text),
                _ => {}
            },
            MarkupEvent::End { name } => {
                if (capture == Some("title") && name == "title")
                    || (capture == Some("author") && name == "creator")
                {
                    capture = None;
                }
            }
        }
    }

    let title = title.trim();
    let metadata = BookMetadata {
        title: if title.is_empty() {
            "Untitled".to_string()
        } else {
            title.to_string()
        },
        author: Some(author.trim().to_string()).filter(|a| !a.is_empty()),
        format: BookFormat::Epub,
    };

    let mut spine_hrefs = Vec::new();
    for id in &spine {
        if let Some(href) = manifest.get(id) {
            spine_hrefs.push(href.clone());
        }
    }
    if spine_hrefs.is_empty() {
        spine_hrefs = manifest_html;
    }

    let mut blocks = Vec::new();
    let mut block_starts: HashMap<String, usize> = HashMap::new();
    for href in spine_hrefs {
        let entry_name = resolve_href(&opf_path, &href);
        let content = match read_zip_entry(&mut archive, &entry_name) {
            Ok(content) => content,
            Err(EngineError::MissingEntry(_)) => continue,
            Err(err) => return Err(err),
        };
        let html = decode_text(&content);
        let start = blocks.len();
        let mut resolved = extract_html_blocks_with_images(&html, &mut |src| {
            if src.starts_with("data:") {
                return None;
            }
            let path = resolve_href(&entry_name, src);
            read_zip_entry(&mut archive, &path)
                .ok()
                .and_then(|bytes| decode_image(&bytes))
        });
        blocks.append(&mut resolved);
        block_starts.entry(entry_name).or_insert(start);
    }

    if blocks.is_empty() {
        return Err(EngineError::InvalidBook(
            "EPUB has no readable spine documents".into(),
        ));
    }

    let mut toc = Vec::new();
    if let Some(ncx_href) = ncx_href {
        let ncx_path = resolve_href(&opf_path, &ncx_href);
        if let Ok(ncx) = read_zip_entry(&mut archive, &ncx_path) {
            toc = parse_ncx_toc(&decode_text(&ncx), &ncx_path, &block_starts);
        }
    }
    if toc.is_empty() {
        toc = toc_from_headings(&blocks);
    }
    Ok(Book {
        metadata,
        blocks,
        toc,
    })
}

fn resolve_ncx_target(ncx_path: &str, src: &str, block_starts: &HashMap<String, usize>) -> usize {
    let target = resolve_href(ncx_path, src);
    block_starts
        .get(&target)
        .copied()
        .or_else(|| {
            // Tolerate path/prefix differences between OPF and NCX.
            block_starts.iter().find_map(|(path, &index)| {
                if path.ends_with(&target) || target.ends_with(path.as_str()) {
                    Some(index)
                } else {
                    None
                }
            })
        })
        .unwrap_or(0)
}

fn parse_ncx_toc(
    ncx_markup: &str,
    ncx_path: &str,
    block_starts: &HashMap<String, usize>,
) -> Vec<TocEntry> {
    #[derive(Default)]
    struct PendingNav {
        order: usize,
        title: String,
        src: Option<String>,
    }

    let mut completed: Vec<PendingNav> = Vec::new();
    let mut stack: Vec<PendingNav> = Vec::new();
    let mut next_order = 0usize;
    let mut nav_label_depth = 0usize;
    let mut text_depth = 0usize;

    for event in tokenize(ncx_markup) {
        match event {
            MarkupEvent::Start { name, attrs, .. } => match name.as_str() {
                "navpoint" => {
                    stack.push(PendingNav {
                        order: next_order,
                        ..PendingNav::default()
                    });
                    next_order += 1;
                }
                "navlabel" => nav_label_depth += 1,
                "text" if nav_label_depth > 0 => text_depth += 1,
                "content" => {
                    if let (Some(nav), Some(src)) = (stack.last_mut(), attr(&attrs, "src")) {
                        nav.src = Some(src.to_string());
                    }
                }
                _ => {}
            },
            MarkupEvent::Text(text) => {
                if text_depth > 0 {
                    if let Some(nav) = stack.last_mut() {
                        nav.title.push_str(&text);
                    }
                }
            }
            MarkupEvent::End { name } => match name.as_str() {
                "text" => text_depth = text_depth.saturating_sub(1),
                "navlabel" => nav_label_depth = nav_label_depth.saturating_sub(1),
                "navpoint" => {
                    if let Some(nav) = stack.pop() {
                        if nav.src.is_some() && !nav.title.trim().is_empty() {
                            completed.push(nav);
                        }
                    }
                }
                _ => {}
            },
        }
    }

    // Nested navPoints are closed inner-first; restore document (pre-order).
    completed.sort_by_key(|nav| nav.order);
    completed
        .into_iter()
        .filter_map(|nav| {
            let src = nav.src?;
            let title = nav.title.trim();
            if title.is_empty() {
                return None;
            }
            Some(TocEntry {
                title: title.to_string(),
                block: resolve_ncx_target(ncx_path, &src, block_starts),
            })
        })
        .collect()
}

fn is_block_tag(name: &str) -> bool {
    matches!(
        name,
        "p" | "div"
            | "section"
            | "article"
            | "header"
            | "footer"
            | "blockquote"
            | "pre"
            | "li"
            | "ul"
            | "ol"
            | "tr"
            | "table"
            | "main"
            | "aside"
            | "h1"
            | "h2"
            | "h3"
            | "h4"
            | "h5"
            | "h6"
    )
}

fn decode_image(bytes: &[u8]) -> Option<ImageData> {
    let image = image::load_from_memory(bytes).ok()?;
    let luma = image.to_luma8();
    let (width, height) = luma.dimensions();
    if width == 0 || height == 0 || width as u64 * height as u64 > 16_000_000 {
        return None;
    }
    let max_side = width.max(height);
    if max_side > 1200 {
        let scale = 1200.0 / max_side as f32;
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

fn parse_style_attr(raw: &str) -> (Option<bool>, Option<bool>, Option<TextAlign>) {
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

fn apply_block_attr(style: &mut BlockStyle, attrs: &[(String, String)]) {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_fast_epub_and_text_metadata() {
        let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/sample.epub");
        let fast = read_book_metadata(&sample).unwrap();
        let full = open_book(&sample).unwrap().metadata;
        assert_eq!(fast, full);
        let text = read_book_metadata("cuento.txt").unwrap();
        assert_eq!(text.title, "cuento");
        assert_eq!(text.format, BookFormat::Text);
        assert_eq!(
            read_book_metadata("pagina.html").unwrap().format,
            BookFormat::Html
        );
    }

    #[test]
    fn extracts_basic_styles_and_images_from_html() {
        let png = {
            let img = image::GrayImage::from_raw(2, 2, vec![0, 85, 170, 255]).unwrap();
            let mut out = Vec::new();
            image::DynamicImage::ImageLuma8(img)
                .write_to(&mut Cursor::new(&mut out), image::ImageFormat::Png)
                .unwrap();
            out
        };
        let html = r#"<html><body>
            <p>Hola <em>mundo</em> <strong>fuerte</strong></p>
            <p style="text-align:center; font-weight:bold">Centro</p>
            <blockquote>Cita</blockquote>
            <img src="pixel.png" alt="pixel"/>
        </body></html>"#;
        let blocks = extract_html_blocks_with_images(html, &mut |src| {
            (src == "pixel.png").then(|| decode_image(&png)).flatten()
        });
        assert_eq!(blocks.len(), 4);
        assert_eq!(blocks[0].text, "Hola mundo fuerte");
        assert_eq!(blocks[0].emphasis.len(), 2);
        assert!(blocks[0].emphasis[0].italic);
        assert!(blocks[0].emphasis[1].bold);
        assert_eq!(blocks[1].style.align, TextAlign::Center);
        assert!(blocks[1].style.bold);
        assert!(blocks[2].style.quote);
        assert_eq!(blocks[3].kind, BlockKind::Image);
        let img = blocks[3].image.as_ref().unwrap();
        assert_eq!((img.width, img.height), (2, 2));
        assert_eq!(img.gray, vec![0, 85, 170, 255]);
    }

    #[test]
    fn reads_images_from_epub_spine() {
        use std::io::Write;
        use zip::write::SimpleFileOptions;
        use zip::ZipWriter;
        let png = {
            let img = image::GrayImage::from_raw(2, 2, vec![10, 20, 30, 40]).unwrap();
            let mut out = Vec::new();
            image::DynamicImage::ImageLuma8(img)
                .write_to(&mut Cursor::new(&mut out), image::ImageFormat::Png)
                .unwrap();
            out
        };
        let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
        let options = SimpleFileOptions::default();
        writer
            .start_file("META-INF/container.xml", options)
            .unwrap();
        writer
            .write_all(
                br#"<?xml version="1.0"?><container><rootfiles><rootfile full-path="OEBPS/content.opf"/></rootfiles></container>"#,
            )
            .unwrap();
        writer.start_file("OEBPS/content.opf", options).unwrap();
        writer
            .write_all(
                br#"<package><metadata><title>Con imagen</title></metadata><manifest>
                <item id="ch1" href="text/ch1.xhtml" media-type="application/xhtml+xml"/>
                <item id="cover-image" href="images/pixel.png" media-type="image/png" properties="cover-image"/>
                </manifest><spine><itemref idref="ch1"/></spine></package>"#,
            )
            .unwrap();
        writer.start_file("OEBPS/text/ch1.xhtml", options).unwrap();
        writer
            .write_all(
                br#"<html><body><h1>Cap</h1><p>Texto <em>clave</em>.</p><img src="../images/pixel.png"/></body></html>"#,
            )
            .unwrap();
        writer
            .start_file("OEBPS/images/pixel.png", options)
            .unwrap();
        writer.write_all(&png).unwrap();
        let archive = writer.finish().unwrap().into_inner();
        let cover = read_epub_cover_bytes(&archive).unwrap();
        assert_eq!((cover.width, cover.height), (2, 2));
        assert_eq!(cover.gray, vec![10, 20, 30, 40]);
        let book = open_book_bytes("imagen.epub", &archive).unwrap();
        assert_eq!(book.blocks.len(), 3);
        assert_eq!(book.blocks[0].kind, BlockKind::Heading(1));
        assert_eq!(book.blocks[1].text, "Texto clave.");
        assert!(book.blocks[1].emphasis[0].italic);
        assert_eq!(book.blocks[2].kind, BlockKind::Image);
        let image = book.blocks[2].image.as_ref().unwrap();
        assert_eq!((image.width, image.height), (2, 2));
        assert_eq!(image.gray, vec![10, 20, 30, 40]);
    }

    #[test]
    fn reads_utf8_text_with_bom_and_paragraphs() {
        let mut data = vec![0xEF, 0xBB, 0xBF];
        data.extend_from_slice("Primer párrafo.\r\n\r\nSegundo.\n".as_bytes());
        let book = open_book_bytes("sample.txt", &data).unwrap();
        assert_eq!(book.metadata.title, "sample");
        assert_eq!(book.metadata.format, BookFormat::Text);
        assert_eq!(book.blocks.len(), 2);
        assert_eq!(book.blocks[0].text, "Primer párrafo.");
        assert_eq!(book.blocks[1].text, "Segundo.");
    }

    #[test]
    fn falls_back_to_windows_1252() {
        let data = b"Canci\xF3n \x93hola\x94";
        assert_eq!(decode_text(data), "Canción “hola”");
    }

    #[test]
    fn extracts_headings_and_entities_from_html() {
        let html = r#"<html><head><title>x</title><style>p{}</style></head><body>
            <h1>Cap&iacute;tulo</h1><p>Hola&nbsp;mundo &amp; adiós.</p>
            <p>Línea 1<br/>Línea 2</p><script>bad()</script>
        </body></html>"#;
        let data = html.as_bytes().to_vec();
        let book = open_book_bytes("doc.html", &data).unwrap();
        assert_eq!(book.metadata.format, BookFormat::Html);
        assert_eq!(book.blocks.len(), 3);
        assert_eq!(book.blocks[0].kind, BlockKind::Heading(1));
        assert_eq!(book.blocks[0].text, "Capítulo");
        assert_eq!(book.blocks[1].text, "Hola mundo & adiós.");
        assert_eq!(book.blocks[2].text, "Línea 1\nLínea 2");
    }

    #[test]
    fn resolves_epub_relative_paths() {
        assert_eq!(
            resolve_href("OEBPS/content.opf", "Text/Chapter%201.xhtml#p1"),
            "OEBPS/Text/Chapter 1.xhtml"
        );
        assert_eq!(
            resolve_href("OEBPS/content.opf", "../cover.xhtml"),
            "cover.xhtml"
        );
    }

    #[test]
    fn searches_case_insensitively_across_blocks() {
        let data = b"Primer parrafo con Rust.\n\nSegundo parrafo: rust y RUST.";
        let book = open_book_bytes("sample.txt", data).unwrap();
        let hits = book.search("rust");
        assert_eq!(hits.len(), 3);
        assert_eq!(hits[0].block_index, 0);
        assert!(hits[0].preview.contains("Rust"));
        assert_eq!(hits[1].block_index, 1);
        assert!(book.search("").is_empty());
        assert!(book.search("inexistente").is_empty());
    }

    #[test]
    fn reads_nested_ncx_toc_in_document_order_and_ignores_fragments() {
        let ncx = r#"<ncx><navMap>
            <navPoint id="outer"><navLabel><text>Capítulo 1</text></navLabel>
              <content src="Text/chapter1.xhtml#inicio"/>
              <navPoint id="inner"><navLabel><text>Sección 1.1</text></navLabel>
                <content src="Text/chapter1.xhtml#seccion"/>
              </navPoint>
            </navPoint>
            <navPoint id="second"><navLabel><text>Capítulo 2</text></navLabel>
              <content src="Text/chapter2.xhtml"/>
            </navPoint>
        </navMap></ncx>"#;
        let starts = HashMap::from([
            ("OEBPS/Text/chapter1.xhtml".to_string(), 2usize),
            ("OEBPS/Text/chapter2.xhtml".to_string(), 9usize),
        ]);
        let toc = parse_ncx_toc(ncx, "OEBPS/toc.ncx", &starts);
        assert_eq!(toc.len(), 3);
        assert_eq!(toc[0].title, "Capítulo 1");
        assert_eq!(toc[0].block, 2);
        assert_eq!(toc[1].title, "Sección 1.1");
        assert_eq!(toc[1].block, 2);
        assert_eq!(toc[2].title, "Capítulo 2");
        assert_eq!(toc[2].block, 9);
    }

    #[test]
    fn builds_toc_from_html_headings() {
        let html = b"<h1>Uno</h1><p>Texto</p><h2>Dos</h2><p>Mas</p>";
        let book = open_book_bytes("doc.html", html).unwrap();
        assert_eq!(book.toc.len(), 2);
        assert_eq!(book.toc[0].title, "Uno");
        assert_eq!(book.toc[0].block, 0);
        assert_eq!(book.toc[1].title, "Dos");
        assert_eq!(book.toc[1].block, 2);
    }
}
