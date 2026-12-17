use super::html::*;
use super::text::*;
use super::*;

pub(crate) fn parse_epub(data: &[u8], limits: &EngineLimits) -> Result<Book> {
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
        let content = match read_zip_entry(&mut archive, &entry_name, limits, &mut budget) {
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
            read_zip_entry(&mut archive, &path, limits, &mut budget)
                .ok()
                .and_then(|bytes| decode_image_with_limits(&bytes, limits))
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
        if let Ok(ncx) = read_zip_entry(&mut archive, &ncx_path, limits, &mut budget) {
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

pub(crate) fn resolve_ncx_target(
    ncx_path: &str,
    src: &str,
    block_starts: &HashMap<String, usize>,
) -> usize {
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

pub(crate) fn parse_ncx_toc(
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

pub(crate) fn is_block_tag(name: &str) -> bool {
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
