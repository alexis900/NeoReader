/// Resource limits applied while opening books, reading ZIP entries and
/// decoding images. Defaults are sized for a Kindle with ~485 MB RAM.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EngineLimits {
    /// Maximum size of an EPUB container file or in-memory buffer.
    pub max_epub_bytes: u64,
    /// Maximum size of a single TXT/HTML/XHTML document.
    pub max_document_bytes: u64,
    /// Maximum uncompressed size of one ZIP entry.
    pub max_zip_entry_bytes: u64,
    /// Maximum accumulated uncompressed bytes read from one ZIP archive.
    pub max_zip_total_bytes: u64,
    /// Maximum number of entries in a ZIP archive.
    pub max_zip_entries: usize,
    /// Maximum encoded size of an image before decoding.
    pub max_image_bytes: u64,
    /// Maximum decoded pixel count (width * height) before decoding.
    pub max_image_pixels: u64,
    /// Images larger than this side are downscaled after decoding.
    pub max_image_side: u32,
}

impl Default for EngineLimits {
    fn default() -> Self {
        const KIB: u64 = 1024;
        const MIB: u64 = 1024 * KIB;
        Self {
            max_epub_bytes: 128 * MIB,
            max_document_bytes: 32 * MIB,
            max_zip_entry_bytes: 32 * MIB,
            max_zip_total_bytes: 128 * MIB,
            max_zip_entries: 10_000,
            max_image_bytes: 16 * MIB,
            max_image_pixels: 16_000_000,
            max_image_side: 1200,
        }
    }
}
