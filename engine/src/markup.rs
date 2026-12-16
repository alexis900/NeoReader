//! Minimal, dependency-free XML/HTML tokenizer and entity decoder used by the
//! EPUB and XHTML readers. It is intentionally small and permissive: it does
//! not validate XML, but it preserves the structure needed for reading order.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MarkupEvent {
    Start {
        name: String,
        attrs: Vec<(String, String)>,
        self_closing: bool,
    },
    End {
        name: String,
    },
    Text(String),
}

fn local_name(raw: &str) -> String {
    raw.rsplit(':').next().unwrap_or(raw).to_ascii_lowercase()
}

/// Decode XML/HTML character references (`&amp;`, `&#233;`, `&#xE9;`, ...).
pub fn decode_entities(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(pos) = rest.find('&') {
        out.push_str(&rest[..pos]);
        let after = &rest[pos..];
        if let Some(semi) = after.find(';').filter(|s| *s <= 12) {
            let entity = &after[1..semi];
            let decoded = match entity {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                "nbsp" => Some(' '),
                "mdash" => Some('—'),
                "ndash" => Some('–'),
                "hellip" => Some('…'),
                "laquo" => Some('«'),
                "raquo" => Some('»'),
                "ldquo" => Some('“'),
                "rdquo" => Some('”'),
                "lsquo" => Some('‘'),
                "rsquo" => Some('’'),
                "copy" => Some('©'),
                "reg" => Some('®'),
                "deg" => Some('°'),
                "aacute" => Some('á'),
                "eacute" => Some('é'),
                "iacute" => Some('í'),
                "oacute" => Some('ó'),
                "uacute" => Some('ú'),
                "ntilde" => Some('ñ'),
                "Aacute" => Some('Á'),
                "Eacute" => Some('É'),
                "Iacute" => Some('Í'),
                "Oacute" => Some('Ó'),
                "Uacute" => Some('Ú'),
                "Ntilde" => Some('Ñ'),
                "uuml" => Some('ü'),
                "Uuml" => Some('Ü'),
                "iexcl" => Some('¡'),
                "iquest" => Some('¿'),
                _ => decode_numeric_entity(entity),
            };
            if let Some(ch) = decoded {
                out.push(ch);
                rest = &after[semi + 1..];
                continue;
            }
        }
        out.push('&');
        rest = &after[1..];
    }
    out.push_str(rest);
    out
}

fn decode_numeric_entity(entity: &str) -> Option<char> {
    let digits = entity.strip_prefix('#')?;
    let value = if let Some(hex) = digits
        .strip_prefix('x')
        .or_else(|| digits.strip_prefix('X'))
    {
        u32::from_str_radix(hex, 16).ok()?
    } else {
        digits.parse::<u32>().ok()?
    };
    char::from_u32(value)
}

fn parse_attrs(inner: &str, name_end: usize) -> Vec<(String, String)> {
    let bytes = inner.as_bytes();
    let mut attrs = Vec::new();
    let mut i = name_end;
    while i < bytes.len() {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] == b'/' {
            break;
        }
        let attr_start = i;
        while i < bytes.len()
            && !bytes[i].is_ascii_whitespace()
            && bytes[i] != b'='
            && bytes[i] != b'/'
        {
            i += 1;
        }
        let attr_name = inner[attr_start..i].to_ascii_lowercase();
        if attr_name.is_empty() {
            i += 1;
            continue;
        }
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        let mut value = String::new();
        if i < bytes.len() && bytes[i] == b'=' {
            i += 1;
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            if i < bytes.len() && (bytes[i] == b'"' || bytes[i] == b'\'') {
                let quote = bytes[i];
                i += 1;
                let value_start = i;
                while i < bytes.len() && bytes[i] != quote {
                    i += 1;
                }
                value = decode_entities(&inner[value_start..i]);
                if i < bytes.len() {
                    i += 1;
                }
            } else {
                let value_start = i;
                while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'>' {
                    i += 1;
                }
                value = decode_entities(&inner[value_start..i]);
            }
        }
        attrs.push((attr_name, value));
    }
    attrs
}

fn find_tag_end(input: &str, start: usize) -> Option<usize> {
    let bytes = input.as_bytes();
    let mut quote: Option<u8> = None;
    let mut i = start;
    while i < bytes.len() {
        let b = bytes[i];
        if let Some(q) = quote {
            if b == q {
                quote = None;
            }
        } else if b == b'"' || b == b'\'' {
            quote = Some(b);
        } else if b == b'>' {
            return Some(i);
        }
        i += 1;
    }
    None
}

/// Tokenize markup into start tags, end tags and decoded text events.
pub fn tokenize(input: &str) -> Vec<MarkupEvent> {
    let mut events = Vec::new();
    let bytes = input.as_bytes();
    let mut i = 0;
    let mut text_start = 0;

    let flush_text = |events: &mut Vec<MarkupEvent>, slice: &str| {
        if !slice.is_empty() {
            let decoded = decode_entities(slice);
            if !decoded.is_empty() {
                events.push(MarkupEvent::Text(decoded));
            }
        }
    };

    while i < bytes.len() {
        if bytes[i] != b'<' {
            i += 1;
            continue;
        }
        if i > text_start {
            flush_text(&mut events, &input[text_start..i]);
        }

        let rest = &input[i..];
        if rest.starts_with("<!--") {
            if let Some(end) = rest.find("-->") {
                i += end + 3;
            } else {
                i = bytes.len();
            }
            text_start = i;
            continue;
        }
        if rest.starts_with("<?") {
            if let Some(end) = rest.find("?>") {
                i += end + 2;
            } else {
                i = bytes.len();
            }
            text_start = i;
            continue;
        }
        if rest.starts_with("<![CDATA[") {
            if let Some(end) = rest.find("]]>") {
                events.push(MarkupEvent::Text(rest[9..end].to_string()));
                i += end + 3;
            } else {
                i = bytes.len();
            }
            text_start = i;
            continue;
        }
        if rest.starts_with("<!") {
            if let Some(end) = find_tag_end(input, i) {
                i = end + 1;
            } else {
                i = bytes.len();
            }
            text_start = i;
            continue;
        }

        let Some(end) = find_tag_end(input, i) else {
            break;
        };
        let raw = input[i + 1..end].trim();
        if raw.is_empty() {
            i = end + 1;
            text_start = i;
            continue;
        }

        if let Some(closing) = raw.strip_prefix('/') {
            let name = local_name(closing.trim());
            if !name.is_empty() {
                events.push(MarkupEvent::End { name });
            }
        } else {
            let self_closing = raw.ends_with('/');
            let raw_no_slash = raw.trim_end_matches('/').trim_end();
            let name_len = raw_no_slash
                .bytes()
                .take_while(|b| !b.is_ascii_whitespace() && *b != b'/')
                .count();
            if name_len > 0 {
                let name = local_name(&raw_no_slash[..name_len]);
                let attrs = parse_attrs(raw_no_slash, name_len);
                events.push(MarkupEvent::Start {
                    name,
                    attrs,
                    self_closing,
                });
            }
        }

        i = end + 1;
        text_start = i;
    }

    if text_start < bytes.len() {
        flush_text(&mut events, &input[text_start..]);
    }
    events
}

pub fn attr<'a>(attrs: &'a [(String, String)], name: &str) -> Option<&'a str> {
    attrs
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(name))
        .map(|(_, value)| value.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_common_entities() {
        assert_eq!(decode_entities("A &amp; B &#233; &#xE9;"), "A & B é é");
        assert_eq!(decode_entities("&nbsp;&mdash;&raquo;"), " —»");
    }

    #[test]
    fn tokenizes_attributes_and_text() {
        let events = tokenize("<p class=\"x\">Hola &amp; adiós</p>");
        assert_eq!(events.len(), 3);
        match &events[0] {
            MarkupEvent::Start { name, attrs, .. } => {
                assert_eq!(name, "p");
                assert_eq!(attr(attrs, "class"), Some("x"));
            }
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(events[1], MarkupEvent::Text("Hola & adiós".into()));
    }
}
