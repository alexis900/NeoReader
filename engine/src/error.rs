use std::fmt;
use std::io;

/// Errors returned by the NeoReader reading engine.
#[derive(Debug)]
pub enum EngineError {
    Io(io::Error),
    Zip(zip::result::ZipError),
    InvalidBook(String),
    UnsupportedFormat(String),
    MissingEntry(String),
    ResourceLimit(String),
    InvalidConfig(String),
    InvalidFont(String),
    PageOutOfRange { page: usize, pages: usize },
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EngineError::Io(err) => write!(f, "I/O error: {err}"),
            EngineError::Zip(err) => write!(f, "ZIP/EPUB error: {err}"),
            EngineError::InvalidBook(msg) => write!(f, "invalid book: {msg}"),
            EngineError::UnsupportedFormat(ext) => {
                write!(
                    f,
                    "unsupported format '{ext}' (supported: .txt, .epub, .html, .xhtml)"
                )
            }
            EngineError::MissingEntry(name) => write!(f, "missing entry in EPUB: {name}"),
            EngineError::ResourceLimit(msg) => write!(f, "resource limit exceeded: {msg}"),
            EngineError::InvalidConfig(msg) => write!(f, "invalid layout config: {msg}"),
            EngineError::InvalidFont(msg) => write!(f, "invalid embedded font: {msg}"),
            EngineError::PageOutOfRange { page, pages } => {
                write!(f, "page {page} out of range (document has {pages} pages)")
            }
        }
    }
}

impl std::error::Error for EngineError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            EngineError::Io(err) => Some(err),
            EngineError::Zip(err) => Some(err),
            _ => None,
        }
    }
}

impl From<io::Error> for EngineError {
    fn from(err: io::Error) -> Self {
        EngineError::Io(err)
    }
}

impl From<zip::result::ZipError> for EngineError {
    fn from(err: zip::result::ZipError) -> Self {
        EngineError::Zip(err)
    }
}

pub type Result<T> = std::result::Result<T, EngineError>;
