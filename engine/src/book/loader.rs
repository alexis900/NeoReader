use super::epub::parse_epub;
use super::html::*;
use super::text::*;
use super::*;

fn check_file_size(path: &Path, max_bytes: u64, kind: &str) -> Result<()> {
    let metadata = fs::metadata(path)?;
    let len = metadata.len();
    if len > max_bytes {
        return Err(EngineError::ResourceLimit(format!(
            "{kind} '{}' is {len} bytes (limit {max_bytes} bytes)",
            path.display()
        )));
    }
    Ok(())
}

pub fn open_book(path: impl AsRef<Path>) -> Result<Book> {
    open_book_with_limits(path, &EngineLimits::default())
}

pub fn open_book_with_limits(path: impl AsRef<Path>, limits: &EngineLimits) -> Result<Book> {
    let path = path.as_ref();
    let name = path.to_string_lossy().to_string();
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if matches!(ext.as_str(), "html" | "htm" | "xhtml") {
        check_file_size(path, limits.max_document_bytes, "HTML document")?;
        let data = fs::read(path)?;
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
            let metadata = fs::metadata(&candidate).ok()?;
            if metadata.len() > limits.max_image_bytes {
                return None;
            }
            let bytes = fs::read(candidate).ok()?;
            decode_image_with_limits(&bytes, limits)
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
    let max_bytes = if ext == "epub" {
        limits.max_epub_bytes
    } else {
        limits.max_document_bytes
    };
    check_file_size(path, max_bytes, "book file")?;
    let data = fs::read(path)?;
    open_book_bytes_with_limits(&name, &data, limits)
}

/// Read only the metadata needed by the library (fast EPUB probe reads just
/// container.xml + OPF instead of unpacking every spine document).
pub fn read_book_metadata(path: impl AsRef<Path>) -> Result<BookMetadata> {
    read_book_metadata_with_limits(path, &EngineLimits::default())
}

pub fn read_book_metadata_with_limits(
    path: impl AsRef<Path>,
    limits: &EngineLimits,
) -> Result<BookMetadata> {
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
            check_file_size(path, limits.max_epub_bytes, "EPUB file")?;
            let data = fs::read(path)?;
            let mut metadata = parse_epub_metadata(&data, limits)?;
            metadata.format = BookFormat::Epub;
            Ok(metadata)
        }
        other => Err(EngineError::UnsupportedFormat(other.to_string())),
    }
}

pub(super) fn parse_epub_metadata(data: &[u8], limits: &EngineLimits) -> Result<BookMetadata> {
    if data.len() as u64 > limits.max_epub_bytes {
        return Err(EngineError::ResourceLimit(format!(
            "EPUB is {} bytes (limit {})",
            data.len(),
            limits.max_epub_bytes
        )));
    }
    let mut archive = zip_archive(data, limits)?;
    let mut budget = limits.max_zip_total_bytes;
    let container = read_zip_entry(&mut archive, "META-INF/container.xml", limits, &mut budget)?;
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
    let opf = read_zip_entry(&mut archive, &opf_path, limits, &mut budget)?;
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
    open_book_bytes_with_limits(name, data, &EngineLimits::default())
}

pub fn open_book_bytes_with_limits(name: &str, data: &[u8], limits: &EngineLimits) -> Result<Book> {
    let ext = Path::new(name)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "txt" | "text" => {
            check_data_size(data, limits.max_document_bytes, "text document")?;
            let title = title_from_name(name);
            let text = decode_text(data);
            parse_text_book(&title, &text)
        }
        "html" | "htm" | "xhtml" => {
            check_data_size(data, limits.max_document_bytes, "HTML document")?;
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
        "epub" => parse_epub(data, limits),
        other => Err(EngineError::UnsupportedFormat(other.to_string())),
    }
}

fn check_data_size(data: &[u8], max_bytes: u64, kind: &str) -> Result<()> {
    if data.len() as u64 > max_bytes {
        return Err(EngineError::ResourceLimit(format!(
            "{kind} is {} bytes (limit {max_bytes} bytes)",
            data.len()
        )));
    }
    Ok(())
}

/// Extract the EPUB cover image (EPUB3 `cover-image`, EPUB2 `<meta name="cover">`
/// or a manifest fallback with `cover` in its id/href) without parsing the
/// spine. Returns `None` for non-EPUB files or EPUBs without an image cover.
pub fn read_book_cover(path: impl AsRef<Path>) -> Option<ImageData> {
    read_book_cover_with_limits(path, &EngineLimits::default())
}

pub fn read_book_cover_with_limits(
    path: impl AsRef<Path>,
    limits: &EngineLimits,
) -> Option<ImageData> {
    let path = path.as_ref();
    if !path
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("epub"))
    {
        return None;
    }
    let metadata = fs::metadata(path).ok()?;
    if metadata.len() > limits.max_epub_bytes {
        return None;
    }
    let data = fs::read(path).ok()?;
    read_epub_cover_bytes(&data, limits)
}

pub(super) fn read_epub_cover_bytes(data: &[u8], limits: &EngineLimits) -> Option<ImageData> {
    if data.len() as u64 > limits.max_epub_bytes {
        return None;
    }
    let mut archive = zip_archive(data, limits).ok()?;
    let mut budget = limits.max_zip_total_bytes;
    let container =
        read_zip_entry(&mut archive, "META-INF/container.xml", limits, &mut budget).ok()?;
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
    let opf = read_zip_entry(&mut archive, &opf_path, limits, &mut budget).ok()?;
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
    let bytes = read_zip_entry(&mut archive, &image_path, limits, &mut budget).ok()?;
    decode_image_with_limits(&bytes, limits)
}

pub(super) fn title_from_name(name: &str) -> String {
    Path::new(name)
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("Untitled")
        .to_string()
}
