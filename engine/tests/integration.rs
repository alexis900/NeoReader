use neoreader_engine::{
    open_book, open_book_bytes, BlockKind, BookFormat, Engine, LayoutConfig, ENGINE_VERSION,
};

#[test]
fn reports_version() {
    assert_eq!(ENGINE_VERSION, "0.11.1");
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
    assert_eq!(book.search("RUST").len(), 1);
}

#[test]
fn exposes_epub_toc_and_searches_text() {
    let data = include_bytes!("../examples/sample.epub");
    let book = open_book_bytes("sample.epub", data).unwrap();
    assert_eq!(book.toc.len(), 3);
    assert_eq!(book.toc[0].title, "Capítulo 1: Desde cero");
    assert_eq!(book.toc[1].title, "Capítulo 2: Pruébalo en el Kindle");
    assert_eq!(book.toc[2].title, "Capítulo 3: Paginación");
    assert!(book.toc[0].block < book.toc[1].block);
    assert!(book.toc[1].block < book.toc[2].block);

    let hits = book.search("neoreader");
    assert!(!hits.is_empty());
    assert!(hits
        .iter()
        .any(|h| h.preview.to_lowercase().contains("neoreader")));
    assert!(book.search("zzzz-no-existe").is_empty());
}

#[test]
fn engine_can_draw_ui_text_and_fill_rectangles() {
    use neoreader_engine::Bitmap;
    let engine = Engine::new().unwrap();
    let mut bitmap = Bitmap::new(400, 120, 255);
    bitmap.fill_rect(0, 0, 400, 50, 0);
    assert_eq!(bitmap.pixels[0], 0);
    let width = engine.measure_text("NeoReader", 28.0, true);
    assert!(width > 50.0 && width < 300.0);
    let mut ink = Bitmap::new(400, 120, 255);
    let drawn = engine.draw_text(&mut ink, "NeoReader", 20.0, 80.0, 28.0, true, 0);
    assert!((drawn - width).abs() < 0.01);
    assert!(ink.ink_ratio() > 0.001);
    let mut white_on_black = Bitmap::new(400, 120, 0);
    engine.draw_text(&mut white_on_black, "Neo", 20.0, 80.0, 28.0, false, 255);
    assert!(white_on_black.pixels.iter().any(|&p| p > 200));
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
