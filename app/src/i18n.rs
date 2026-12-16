//! Application translations loaded from `app/locale/*.json`.

use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Language {
    #[default]
    Es,
    En,
}

impl Language {
    pub fn code(self) -> &'static str {
        match self {
            Language::Es => "es",
            Language::En => "en",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code.trim().to_ascii_lowercase().as_str() {
            "es" | "es-es" => Some(Language::Es),
            "en" | "en-us" | "en-gb" => Some(Language::En),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Language::Es => "Español",
            Language::En => "English",
        }
    }

    pub fn toggled(self) -> Self {
        match self {
            Language::Es => Language::En,
            Language::En => Language::Es,
        }
    }
}

static ES_CATALOG: OnceLock<HashMap<String, String>> = OnceLock::new();
static EN_CATALOG: OnceLock<HashMap<String, String>> = OnceLock::new();

fn catalog(lang: Language) -> &'static HashMap<String, String> {
    match lang {
        Language::Es => ES_CATALOG.get_or_init(|| {
            parse_flat_json(include_str!("../locale/es.json"))
                .expect("app/locale/es.json must be a flat JSON string map")
        }),
        Language::En => EN_CATALOG.get_or_init(|| {
            parse_flat_json(include_str!("../locale/en.json"))
                .expect("app/locale/en.json must be a flat JSON string map")
        }),
    }
}

pub fn tr(lang: Language, key: &'static str) -> &'static str {
    catalog(lang).get(key).map(String::as_str).unwrap_or(key)
}

pub fn fmt(lang: Language, key: &'static str, args: &[&str]) -> String {
    let template = tr(lang, key);
    let mut parts = template.split("{}");
    let mut out = String::new();
    if let Some(first) = parts.next() {
        out.push_str(first);
    }
    for (index, part) in parts.enumerate() {
        if let Some(arg) = args.get(index) {
            out.push_str(arg);
        }
        out.push_str(part);
    }
    out
}

fn skip_ws(bytes: &[u8], pos: &mut usize) {
    while *pos < bytes.len() && bytes[*pos].is_ascii_whitespace() {
        *pos += 1;
    }
}

fn parse_string(bytes: &[u8], pos: &mut usize) -> Result<String, String> {
    skip_ws(bytes, pos);
    if *pos >= bytes.len() || bytes[*pos] != b'"' {
        return Err("expected JSON string".into());
    }
    *pos += 1;
    let mut out = Vec::new();
    while *pos < bytes.len() {
        let byte = bytes[*pos];
        *pos += 1;
        match byte {
            b'"' => {
                return String::from_utf8(out)
                    .map_err(|err| format!("invalid UTF-8 in JSON string: {err}"));
            }
            b'\\' => {
                if *pos >= bytes.len() {
                    return Err("unterminated JSON escape".into());
                }
                let escaped = bytes[*pos];
                *pos += 1;
                match escaped {
                    b'"' => out.push(b'"'),
                    b'\\' => out.push(b'\\'),
                    b'/' => out.push(b'/'),
                    b'b' => out.push(0x08),
                    b'f' => out.push(0x0c),
                    b'n' => out.push(b'\n'),
                    b'r' => out.push(b'\r'),
                    b't' => out.push(b'\t'),
                    b'u' => {
                        if *pos + 4 > bytes.len() {
                            return Err("short unicode escape".into());
                        }
                        let hex = std::str::from_utf8(&bytes[*pos..*pos + 4])
                            .map_err(|_| "invalid unicode escape".to_string())?;
                        let value = u32::from_str_radix(hex, 16)
                            .map_err(|_| "invalid unicode escape".to_string())?;
                        let ch = char::from_u32(value)
                            .ok_or_else(|| "invalid unicode scalar".to_string())?;
                        let mut encoded = [0u8; 4];
                        out.extend_from_slice(ch.encode_utf8(&mut encoded).as_bytes());
                        *pos += 4;
                    }
                    other => return Err(format!("unsupported JSON escape \\{}", other as char)),
                }
            }
            other => out.push(other),
        }
    }
    Err("unterminated JSON string".into())
}

fn parse_flat_json(input: &str) -> Result<HashMap<String, String>, String> {
    let bytes = input.as_bytes();
    let mut pos = 0usize;
    skip_ws(bytes, &mut pos);
    if pos >= bytes.len() || bytes[pos] != b'{' {
        return Err("expected opening brace".into());
    }
    pos += 1;
    let mut map = HashMap::new();
    loop {
        skip_ws(bytes, &mut pos);
        if pos < bytes.len() && bytes[pos] == b'}' {
            break;
        }
        let key = parse_string(bytes, &mut pos)?;
        skip_ws(bytes, &mut pos);
        if pos >= bytes.len() || bytes[pos] != b':' {
            return Err(format!("expected ':' after key {key:?}"));
        }
        pos += 1;
        let value = parse_string(bytes, &mut pos)?;
        map.insert(key, value);
        skip_ws(bytes, &mut pos);
        if pos >= bytes.len() {
            return Err("unterminated JSON object".into());
        }
        match bytes[pos] {
            b',' => pos += 1,
            b'}' => break,
            other => return Err(format!("unexpected byte {} in JSON object", other as char)),
        }
    }
    Ok(map)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_json_catalogs_and_formats() {
        assert_eq!(tr(Language::Es, "settings.title"), "Ajustes");
        assert_eq!(tr(Language::En, "settings.title"), "Settings");
        assert_eq!(
            fmt(Language::Es, "home.page_of", &["1", "2", "50"]),
            "Página 1 de 2 · 50%"
        );
        assert_eq!(
            fmt(Language::En, "home.page_of", &["1", "2", "50"]),
            "Page 1 of 2 · 50%"
        );
        assert_eq!(Language::from_code("en-US"), Some(Language::En));
        assert_eq!(Language::Es.toggled(), Language::En);
    }

    #[test]
    fn catalogs_have_the_same_keys() {
        let es = catalog(Language::Es);
        let en = catalog(Language::En);
        assert_eq!(es.len(), en.len());
        for key in es.keys() {
            assert!(en.contains_key(key), "missing English key {key}");
        }
    }
}
