use neoreader_engine::{
    open_book, open_book_bytes, BlockKind, BookFormat, Engine, LayoutConfig, ENGINE_VERSION,
};

#[test]
fn reports_version() {
    assert_eq!(ENGINE_VERSION, "0.1.0");
}

#[test]
fn reads_and_paginates_txt_fixture() {
    let book = open_book("examples/sample.txt").unwrap();
    assert_eq!(book.metadata.format, BookFormat::Text);
    assert_eq!(book.metadata.title, "sample");
    assert_eq!(book.blocks.len(), 5);
    assert!(book.blocks.iter().all(|b| b.kind == BlockKind::Paragraph));

    let engine = Engine::new().unwrap();
    let config = LayoutConfig::default();
    let document = engine.paginate(&book, &config).unwrap();
    assert!(document.page_count() >= 1);
    for page in &document.pages {
        assert!(!page.lines.is_empty());
        assert!(page.number > 0);
    }
    let bitmap = engine.render_page(&document, 1).unwrap();
    assert_eq!((bitmap.width, bitmap.height), (1236, 1648));
    assert!(bitmap.ink_ratio() > 0.001);
}

#[test]
fn reads_epub_spine_metadata_and_headings() {
    let data = include_bytes!("../examples/sample.epub");
    let book = open_book_bytes("sample.epub", data).unwrap();
    assert_eq!(book.metadata.format, BookFormat::Epub);
    assert_eq!(book.metadata.title, "El motor propio de NeoReader");
    assert_eq!(book.metadata.author.as_deref(), Some("NeoReader"));
    assert!(book.blocks.iter().any(|b| b.kind == BlockKind::Heading(1)));
    assert!(book.blocks.iter().any(|b| b.kind == BlockKind::Heading(2)));
    assert!(book
        .blocks
        .iter()
        .any(|b| b.text.contains("Rust") && b.text.contains("crengine")));

    let engine = Engine::new().unwrap();
    let config = LayoutConfig::default();
    let document = engine.paginate(&book, &config).unwrap();
    let bitmap = engine.render_page(&document, 1).unwrap();
    // Heading + body text should produce meaningful ink, without filling the page.
    assert!(bitmap.ink_ratio() > 0.002);
    assert!(bitmap.ink_ratio() < 0.15);
    // Margin corners stay untouched.
    assert_eq!(bitmap.pixels[0], 255);
    assert_eq!(bitmap.pixels[bitmap.pixels.len() - 1], 255);
}

#[test]
fn supports_paged_rendering_after_custom_viewport() {
    let data = include_bytes!("../examples/sample.txt");
    let book = open_book_bytes("sample.txt", data).unwrap();
    let engine = Engine::new().unwrap();
    let config = LayoutConfig {
        page_width: 300,
        page_height: 300,
        margin_left: 16.0,
        margin_right: 16.0,
        margin_top: 16.0,
        margin_bottom: 16.0,
        body_size: 22.0,
        ..LayoutConfig::default()
    };
    let document = engine.paginate(&book, &config).unwrap();
    assert!(document.page_count() > 1);
    let bitmap = engine
        .render_page(&document, document.page_count())
        .unwrap();
    assert_eq!((bitmap.width, bitmap.height), (300, 300));
}
