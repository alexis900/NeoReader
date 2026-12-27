use super::*;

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

pub(crate) fn normalize_newlines(text: &str) -> String {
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

pub(crate) fn parse_text_book(title: &str, text: &str) -> Result<Book> {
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

pub(crate) fn zip_archive<'a>(
    data: &'a [u8],
    limits: &EngineLimits,
) -> Result<ZipArchive<Cursor<&'a [u8]>>> {
    let archive = ZipArchive::new(Cursor::new(data))?;
    if archive.len() > limits.max_zip_entries {
        return Err(EngineError::ResourceLimit(format!(
            "EPUB has {} ZIP entries (limit {})",
            archive.len(),
            limits.max_zip_entries
        )));
    }
    Ok(archive)
}

pub(crate) fn read_zip_entry(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    name: &str,
    limits: &EngineLimits,
    total_remaining: &mut u64,
) -> Result<Vec<u8>> {
    if archive.len() > limits.max_zip_entries {
        return Err(EngineError::ResourceLimit(format!(
            "EPUB has {} ZIP entries (limit {})",
            archive.len(),
            limits.max_zip_entries
        )));
    }
    let mut entry = archive
        .by_name(name)
        .map_err(|_| EngineError::MissingEntry(name.to_string()))?;
    let declared = entry.size();
    if declared > limits.max_zip_entry_bytes {
        return Err(EngineError::ResourceLimit(format!(
            "ZIP entry '{name}' declares {declared} bytes (per-entry limit {})",
            limits.max_zip_entry_bytes
        )));
    }
    if declared > *total_remaining {
        return Err(EngineError::ResourceLimit(format!(
            "ZIP entry '{name}' declares {declared} bytes, exceeding remaining budget {}",
            *total_remaining
        )));
    }
    let entry_limit = limits.max_zip_entry_bytes.min(*total_remaining);
    let capacity = declared.min(entry_limit).min(64 * 1024) as usize;
    let mut bytes = Vec::with_capacity(capacity);
    (&mut entry)
        .take(entry_limit.saturating_add(1))
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > entry_limit {
        return Err(EngineError::ResourceLimit(format!(
            "ZIP entry '{name}' exceeds uncompressed limit of {entry_limit} bytes"
        )));
    }
    *total_remaining = total_remaining.saturating_sub(bytes.len() as u64);
    Ok(bytes)
}

pub(crate) fn resolve_href(base_file: &str, href: &str) -> String {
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

pub(crate) fn percent_decode(input: &str) -> String {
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

pub(crate) fn normalize_zip_path(path: &str) -> String {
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
