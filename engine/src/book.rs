use std::collections::HashMap;
use std::fs;
use std::io::{Cursor, Read};
use std::path::Path;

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockKind {
    Paragraph,
    Heading(u8),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub kind: BlockKind,
    pub text: String,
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
            blocks.push(Block {
                kind: BlockKind::Paragraph,
                text: trimmed.to_string(),
            });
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
        blocks.extend(extract_html_blocks(&html));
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

fn normalize_html_text(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut prev_space = false;
    for ch in raw.chars() {
        if ch == '\u{000B}' {
            while out.ends_with(' ') {
                out.pop();
            }
            out.push('\n');
            prev_space = true;
        } else if ch.is_whitespace() {
            if !out.is_empty() && !prev_space {
                out.push(' ');
            }
            prev_space = true;
        } else {
            out.push(ch);
            prev_space = false;
        }
    }
    out.trim().to_string()
}

fn flush_html_block(blocks: &mut Vec<Block>, buffer: &mut String, kind: BlockKind) {
    let normalized = normalize_html_text(buffer);
    buffer.clear();
    if !normalized.is_empty() {
        blocks.push(Block {
            kind,
            text: normalized,
        });
    }
}

/// Extract ordered reading blocks from XHTML/HTML, ignoring scripts/styles
/// and keeping headings and line breaks.
pub fn extract_html_blocks(markup: &str) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut buffer = String::new();
    let mut kind = BlockKind::Paragraph;
    let mut skip_until_end: Option<String> = None;

    for event in tokenize(markup) {
        match event {
            MarkupEvent::Start {
                name, self_closing, ..
            } => {
                if let Some(skip_name) = &skip_until_end {
                    if name == *skip_name && self_closing {
                        skip_until_end = None;
                    }
                    continue;
                }
                if matches!(name.as_str(), "script" | "style" | "head") {
                    if !self_closing {
                        skip_until_end = Some(name);
                    }
                    continue;
                }
                match name.as_str() {
                    "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                        flush_html_block(&mut blocks, &mut buffer, kind);
                        let level = name[1..].parse::<u8>().unwrap_or(1).clamp(1, 6);
                        kind = BlockKind::Heading(level);
                    }
                    "li" => {
                        flush_html_block(&mut blocks, &mut buffer, kind);
                        kind = BlockKind::Paragraph;
                        buffer.push_str("• ");
                    }
                    "br" => {
                        buffer.push('\u{000B}');
                    }
                    other if is_block_tag(other) => {
                        flush_html_block(&mut blocks, &mut buffer, kind);
                        kind = BlockKind::Paragraph;
                    }
                    _ => {}
                }
            }
            MarkupEvent::End { name } => {
                if let Some(skip_name) = &skip_until_end {
                    if *skip_name == name {
                        skip_until_end = None;
                    }
                    continue;
                }
                if is_block_tag(&name) {
                    flush_html_block(&mut blocks, &mut buffer, kind);
                    kind = BlockKind::Paragraph;
                }
            }
            MarkupEvent::Text(text) => {
                if skip_until_end.is_none() {
                    buffer.push_str(&text);
                }
            }
        }
    }
    flush_html_block(&mut blocks, &mut buffer, kind);
    blocks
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
