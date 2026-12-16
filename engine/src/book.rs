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
pub struct Book {
    pub metadata: BookMetadata,
    pub blocks: Vec<Block>,
}

impl Book {
    pub fn word_count(&self) -> usize {
        self.blocks
            .iter()
            .map(|b| b.text.split_whitespace().count())
            .sum()
    }
}

pub fn open_book(path: impl AsRef<Path>) -> Result<Book> {
    let path = path.as_ref();
    let data = fs::read(path)?;
    let name = path.to_string_lossy().to_string();
    open_book_bytes(&name, &data)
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
            Ok(Book {
                metadata: BookMetadata {
                    title,
                    author: None,
                    format: BookFormat::Html,
                },
                blocks,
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
                        if href_lower.ends_with(".xhtml")
                            || href_lower.ends_with(".html")
                            || href_lower.ends_with(".htm")
                        {
                            manifest_html.push(href.to_string());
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
    for href in spine_hrefs {
        let entry_name = resolve_href(&opf_path, &href);
        let content = match read_zip_entry(&mut archive, &entry_name) {
            Ok(content) => content,
            Err(EngineError::MissingEntry(_)) => continue,
            Err(err) => return Err(err),
        };
        let html = decode_text(&content);
        blocks.extend(extract_html_blocks(&html));
    }

    if blocks.is_empty() {
        return Err(EngineError::InvalidBook(
            "EPUB has no readable spine documents".into(),
        ));
    }
    Ok(Book { metadata, blocks })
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
}
