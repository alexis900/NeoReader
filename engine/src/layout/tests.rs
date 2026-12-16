use super::*;
use crate::book::{Block, BookFormat, BookMetadata};

fn test_fonts() -> (Font, Font) {
    let regular = Font::from_bytes(
        include_bytes!("../../assets/DroidSans.ttf").as_slice(),
        fontdue::FontSettings::default(),
    )
    .unwrap();
    let bold = Font::from_bytes(
        include_bytes!("../../assets/DroidSans-Bold.ttf").as_slice(),
        fontdue::FontSettings::default(),
    )
    .unwrap();
    (regular, bold)
}

fn sample_book(text: &str) -> Book {
    Book {
        metadata: BookMetadata {
            title: "Test".into(),
            author: None,
            format: BookFormat::Text,
        },
        blocks: vec![Block {
            kind: BlockKind::Paragraph,
            text: text.into(),
            style: crate::book::BlockStyle::default(),
            emphasis: Vec::new(),
            image: None,
        }],
        toc: Vec::new(),
    }
}

#[test]
fn rejects_bad_config() {
    let cfg = LayoutConfig {
        body_size: 0.0,
        ..LayoutConfig::default()
    };
    assert!(cfg.validate().is_err());
    let cfg = LayoutConfig {
        margin_left: 2000.0,
        ..LayoutConfig::default()
    };
    assert!(cfg.validate().is_err());
}

#[test]
fn paginates_long_text_and_keeps_glyphs_inside_width() {
    let (regular, bold) = test_fonts();
    let cfg = LayoutConfig::default();
    let text = "NeoReader es un motor de lectura propio escrito en Rust. ".repeat(120);
    let book = sample_book(&text);
    let paged = paginate(&book, &cfg, &regular, &bold).unwrap();
    assert!(paged.page_count() > 1);
    assert!(paged.pages.iter().all(|p| !p.lines.is_empty()));
    let max_width = cfg.content_width();
    for page in &paged.pages {
        for line in &page.lines {
            let font = if line.bold { &bold } else { &regular };
            let last = line.glyphs.last().unwrap();
            let right = last.x + font.metrics(last.ch, line.font_size).advance_width;
            assert!(
                right <= max_width + 0.02,
                "line overflow: {right} > {max_width}"
            );
        }
    }
}

#[test]
fn applies_indent_justification_alignment_and_images() {
    let (regular, bold) = test_fonts();
    let cfg = LayoutConfig {
        justify_text: true,
        paragraph_indent: 1.0,
        paragraph_gap: 1.0,
        ..LayoutConfig::default()
    };
    let long = "NeoReader aplica sangria y justifica las lineas del parrafo con medidas propias. "
        .repeat(8);
    let image = ImageData {
        width: 4,
        height: 2,
        gray: vec![0, 64, 128, 255, 255, 128, 64, 0],
    };
    let book = Book {
        metadata: BookMetadata {
            title: "Tipografia".into(),
            author: None,
            format: BookFormat::Html,
        },
        blocks: vec![
            Block {
                kind: BlockKind::Paragraph,
                text: long,
                style: crate::book::BlockStyle::default(),
                emphasis: Vec::new(),
                image: None,
            },
            Block {
                kind: BlockKind::Image,
                text: String::new(),
                style: crate::book::BlockStyle::default(),
                emphasis: Vec::new(),
                image: Some(image),
            },
            Block {
                kind: BlockKind::Paragraph,
                text: "Centrado".into(),
                style: crate::book::BlockStyle {
                    align: TextAlign::Center,
                    ..crate::book::BlockStyle::default()
                },
                emphasis: Vec::new(),
                image: None,
            },
        ],
        toc: Vec::new(),
    };
    let paged = paginate(&book, &cfg, &regular, &bold).unwrap();
    let first_page = &paged.pages[0];
    let first_line = &first_page.lines[0];
    let second_line = &first_page.lines[1];
    assert!(first_line.glyphs[0].x > cfg.body_size * 0.8);
    assert!(second_line.glyphs[0].x < first_line.glyphs[0].x);
    let last = first_line.glyphs.last().unwrap();
    let right = last.x + regular.metrics(last.ch, first_line.font_size).advance_width;
    assert!(
        right > cfg.content_width() - 2.0,
        "justified line reaches right edge: {right}"
    );
    let image_page = paged.page_for_block(1);
    let placed = paged.pages[image_page - 1].images.first().unwrap();
    assert_eq!(placed.block_index, 1);
    assert!(placed.width <= cfg.content_width() as u32);
    assert!(placed.height > 0);
    let centered_page = paged.page_for_block(2);
    let centered_line = paged.pages[centered_page - 1]
        .lines
        .iter()
        .find(|line| line.block_index == 2)
        .unwrap();
    assert!(centered_line.glyphs[0].x > 0.0);
}

#[test]
fn wraps_long_word_by_characters() {
    let (regular, bold) = test_fonts();
    let cfg = LayoutConfig::default();
    let long_word = "x".repeat(500);
    let book = sample_book(&long_word);
    let paged = paginate(&book, &cfg, &regular, &bold).unwrap();
    assert!(paged.page_count() >= 1);
    for page in &paged.pages {
        for line in &page.lines {
            assert!(line.glyphs.len() > 10);
            let last = line.glyphs.last().unwrap();
            let right = last.x + regular.metrics(last.ch, line.font_size).advance_width;
            assert!(right <= cfg.content_width() + 0.02);
        }
    }
}

#[test]
fn tracks_source_character_indices_and_positions() {
    let (regular, bold) = test_fonts();
    let cfg = LayoutConfig::default();
    let book = sample_book("uno dos tres");
    let paged = paginate(&book, &cfg, &regular, &bold).unwrap();
    let glyphs: Vec<&PlacedGlyph> = paged.pages[0]
        .lines
        .iter()
        .flat_map(|line| line.glyphs.iter())
        .collect();
    let text: String = glyphs.iter().map(|glyph| glyph.ch).collect();
    assert_eq!(text, "unodostres");
    let indices: Vec<usize> = glyphs.iter().map(|glyph| glyph.source_index).collect();
    assert_eq!(indices, vec![0, 1, 2, 4, 5, 6, 8, 9, 10, 11]);
    assert_eq!(paged.first_position_on_page(1), Some((0, 0)));
    assert_eq!(paged.page_for_position(0, 4), 1);
}

#[test]
fn honours_forced_line_breaks() {
    let (regular, bold) = test_fonts();
    let cfg = LayoutConfig::default();
    let book = sample_book("uno\ndos\ntres");
    let paged = paginate(&book, &cfg, &regular, &bold).unwrap();
    assert_eq!(paged.pages.len(), 1);
    assert_eq!(paged.pages[0].lines.len(), 3);
}
