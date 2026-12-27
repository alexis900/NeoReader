use super::epub::*;
use super::html::*;
use super::loader::*;
use super::text::*;
use super::*;

#[test]
fn reads_fast_epub_and_text_metadata() {
    let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/sample.epub");
    let fast = read_book_metadata(&sample).unwrap();
    let full = open_book(&sample).unwrap().metadata;
    assert_eq!(fast, full);
    let text = read_book_metadata("cuento.txt").unwrap();
    assert_eq!(text.title, "cuento");
    assert_eq!(text.format, BookFormat::Text);
    assert_eq!(
        read_book_metadata("pagina.html").unwrap().format,
        BookFormat::Html
    );
}

#[test]
fn extracts_basic_styles_and_images_from_html() {
    let png = {
        let img = image::GrayImage::from_raw(2, 2, vec![0, 85, 170, 255]).unwrap();
        let mut out = Vec::new();
        image::DynamicImage::ImageLuma8(img)
            .write_to(&mut Cursor::new(&mut out), image::ImageFormat::Png)
            .unwrap();
        out
    };
    let html = r#"<html><body>
        <p>Hola <em>mundo</em> <strong>fuerte</strong></p>
        <p style="text-align:center; font-weight:bold">Centro</p>
        <blockquote>Cita</blockquote>
        <img src="pixel.png" alt="pixel"/>
    </body></html>"#;
    let blocks = extract_html_blocks_with_images(html, &mut |src| {
        (src == "pixel.png").then(|| decode_image(&png)).flatten()
    });
    assert_eq!(blocks.len(), 4);
    assert_eq!(blocks[0].text, "Hola mundo fuerte");
    assert_eq!(blocks[0].emphasis.len(), 2);
    assert!(blocks[0].emphasis[0].italic);
    assert!(blocks[0].emphasis[1].bold);
    assert_eq!(blocks[1].style.align, TextAlign::Center);
    assert!(blocks[1].style.bold);
    assert!(blocks[2].style.quote);
    assert_eq!(blocks[3].kind, BlockKind::Image);
    let img = blocks[3].image.as_ref().unwrap();
    assert_eq!((img.width, img.height), (2, 2));
    assert_eq!(img.gray, vec![0, 85, 170, 255]);
}

#[test]
fn reads_images_from_epub_spine() {
    use std::io::Write;
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;
    let png = {
        let img = image::GrayImage::from_raw(2, 2, vec![10, 20, 30, 40]).unwrap();
        let mut out = Vec::new();
        image::DynamicImage::ImageLuma8(img)
            .write_to(&mut Cursor::new(&mut out), image::ImageFormat::Png)
            .unwrap();
        out
    };
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default();
    writer
        .start_file("META-INF/container.xml", options)
        .unwrap();
    writer
        .write_all(
            br#"<?xml version="1.0"?><container><rootfiles><rootfile full-path="OEBPS/content.opf"/></rootfiles></container>"#,
        )
        .unwrap();
    writer.start_file("OEBPS/content.opf", options).unwrap();
    writer
        .write_all(
            br#"<package><metadata><title>Con imagen</title></metadata><manifest>
            <item id="ch1" href="text/ch1.xhtml" media-type="application/xhtml+xml"/>
            <item id="cover-image" href="images/pixel.png" media-type="image/png" properties="cover-image"/>
            </manifest><spine><itemref idref="ch1"/></spine></package>"#,
        )
        .unwrap();
    writer.start_file("OEBPS/text/ch1.xhtml", options).unwrap();
    writer
        .write_all(
            br#"<html><body><h1>Cap</h1><p>Texto <em>clave</em>.</p><img src="../images/pixel.png"/></body></html>"#,
        )
        .unwrap();
    writer
        .start_file("OEBPS/images/pixel.png", options)
        .unwrap();
    writer.write_all(&png).unwrap();
    let archive = writer.finish().unwrap().into_inner();
    let cover = read_epub_cover_bytes(&archive, &EngineLimits::default()).unwrap();
    assert_eq!((cover.width, cover.height), (2, 2));
    assert_eq!(cover.gray, vec![10, 20, 30, 40]);
    let book = open_book_bytes("imagen.epub", &archive).unwrap();
    assert_eq!(book.blocks.len(), 3);
    assert_eq!(book.blocks[0].kind, BlockKind::Heading(1));
    assert_eq!(book.blocks[1].text, "Texto clave.");
    assert!(book.blocks[1].emphasis[0].italic);
    assert_eq!(book.blocks[2].kind, BlockKind::Image);
    let image = book.blocks[2].image.as_ref().unwrap();
    assert_eq!((image.width, image.height), (2, 2));
    assert_eq!(image.gray, vec![10, 20, 30, 40]);
}

#[test]
fn reads_utf8_text_with_bom_and_paragraphs() {
    let mut data = vec![0xEF, 0xBB, 0xBF];
    data.extend_from_slice("Primer párrafo.\r\n\r\nSegundo.\n".as_bytes());
    let book = open_book_bytes("sample.txt", &data).unwrap();
    assert_eq!(book.metadata.title, "sample");
    assert_eq!(book.metadata.format, BookFormat::Text);
    assert_eq!(book.blocks.len(), 2);
    assert_eq!(book.blocks[0].text, "Primer párrafo.");
    assert_eq!(book.blocks[1].text, "Segundo.");
}

#[test]
fn falls_back_to_windows_1252() {
    let data = b"Canci\xF3n \x93hola\x94";
    assert_eq!(decode_text(data), "Canción “hola”");
}

#[test]
fn extracts_headings_and_entities_from_html() {
    let html = r#"<html><head><title>x</title><style>p{}</style></head><body>
        <h1>Cap&iacute;tulo</h1><p>Hola&nbsp;mundo &amp; adiós.</p>
        <p>Línea 1<br/>Línea 2</p><script>bad()</script>
    </body></html>"#;
    let data = html.as_bytes().to_vec();
    let book = open_book_bytes("doc.html", &data).unwrap();
    assert_eq!(book.metadata.format, BookFormat::Html);
    assert_eq!(book.blocks.len(), 3);
    assert_eq!(book.blocks[0].kind, BlockKind::Heading(1));
    assert_eq!(book.blocks[0].text, "Capítulo");
    assert_eq!(book.blocks[1].text, "Hola mundo & adiós.");
    assert_eq!(book.blocks[2].text, "Línea 1\nLínea 2");
}

#[test]
fn resolves_epub_relative_paths() {
    assert_eq!(
        resolve_href("OEBPS/content.opf", "Text/Chapter%201.xhtml#p1"),
        "OEBPS/Text/Chapter 1.xhtml"
    );
    assert_eq!(
        resolve_href("OEBPS/content.opf", "../cover.xhtml"),
        "cover.xhtml"
    );
}

#[test]
fn searches_case_insensitively_across_blocks() {
    let data = b"Primer parrafo con Rust.\n\nSegundo parrafo: rust y RUST.";
    let book = open_book_bytes("sample.txt", data).unwrap();
    let hits = book.search("rust");
    assert_eq!(hits.len(), 3);
    assert_eq!(hits[0].block_index, 0);
    assert!(hits[0].preview.contains("Rust"));
    assert_eq!(hits[1].block_index, 1);
    assert!(book.search("").is_empty());
    assert!(book.search("inexistente").is_empty());
}

#[test]
fn reads_nested_ncx_toc_in_document_order_and_ignores_fragments() {
    let ncx = r#"<ncx><navMap>
        <navPoint id="outer"><navLabel><text>Capítulo 1</text></navLabel>
          <content src="Text/chapter1.xhtml#inicio"/>
          <navPoint id="inner"><navLabel><text>Sección 1.1</text></navLabel>
            <content src="Text/chapter1.xhtml#seccion"/>
          </navPoint>
        </navPoint>
        <navPoint id="second"><navLabel><text>Capítulo 2</text></navLabel>
          <content src="Text/chapter2.xhtml"/>
        </navPoint>
    </navMap></ncx>"#;
    let starts = HashMap::from([
        ("OEBPS/Text/chapter1.xhtml".to_string(), 2usize),
        ("OEBPS/Text/chapter2.xhtml".to_string(), 9usize),
    ]);
    let toc = parse_ncx_toc(ncx, "OEBPS/toc.ncx", &starts);
    assert_eq!(toc.len(), 3);
    assert_eq!(toc[0].title, "Capítulo 1");
    assert_eq!(toc[0].block, 2);
    assert_eq!(toc[1].title, "Sección 1.1");
    assert_eq!(toc[1].block, 2);
    assert_eq!(toc[2].title, "Capítulo 2");
    assert_eq!(toc[2].block, 9);
}

#[test]
fn builds_toc_from_html_headings() {
    let html = b"<h1>Uno</h1><p>Texto</p><h2>Dos</h2><p>Mas</p>";
    let book = open_book_bytes("doc.html", html).unwrap();
    assert_eq!(book.toc.len(), 2);
    assert_eq!(book.toc[0].title, "Uno");
    assert_eq!(book.toc[0].block, 0);
    assert_eq!(book.toc[1].title, "Dos");
    assert_eq!(book.toc[1].block, 2);
}

fn build_epub(extra_entries: &[(&str, Vec<u8>)], chapter: &[u8]) -> Vec<u8> {
    use std::io::Write;
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default();
    writer
        .start_file("META-INF/container.xml", options)
        .unwrap();
    writer
        .write_all(
            br#"<container><rootfiles><rootfile full-path="content.opf"/></rootfiles></container>"#,
        )
        .unwrap();
    writer.start_file("content.opf", options).unwrap();
    writer
        .write_all(
            br#"<package><metadata><title>T</title></metadata><manifest><item id="c" href="c.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c"/></spine></package>"#,
        )
        .unwrap();
    writer.start_file("c.xhtml", options).unwrap();
    writer.write_all(chapter).unwrap();
    for (name, bytes) in extra_entries {
        writer.start_file(*name, options).unwrap();
        writer.write_all(bytes).unwrap();
    }
    writer.finish().unwrap().into_inner()
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

fn png_header(width: u32, height: u32) -> Vec<u8> {
    let mut png = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    let mut chunk = b"IHDR".to_vec();
    chunk.extend_from_slice(&width.to_be_bytes());
    chunk.extend_from_slice(&height.to_be_bytes());
    chunk.extend_from_slice(&[8, 0, 0, 0, 0]);
    png.extend_from_slice(&13u32.to_be_bytes());
    png.extend_from_slice(&chunk);
    png.extend_from_slice(&crc32(&chunk).to_be_bytes());
    for kind in [b"IDAT", b"IEND"] {
        png.extend_from_slice(&0u32.to_be_bytes());
        png.extend_from_slice(kind);
        png.extend_from_slice(&crc32(kind).to_be_bytes());
    }
    png
}

fn encode_gray_png(width: u32, height: u32, data: Vec<u8>) -> Vec<u8> {
    let img = image::GrayImage::from_raw(width, height, data).unwrap();
    let mut out = Vec::new();
    image::DynamicImage::ImageLuma8(img)
        .write_to(&mut Cursor::new(&mut out), image::ImageFormat::Png)
        .unwrap();
    out
}

#[test]
fn rejects_malformed_epub() {
    let err = open_book_bytes("roto.epub", b"not a zip archive").unwrap_err();
    assert!(
        matches!(err, EngineError::Zip(_) | EngineError::InvalidBook(_)),
        "unexpected error: {err:?}"
    );
}

#[test]
fn enforces_zip_entry_count_limit() {
    let data = build_epub(
        &[("extra1.txt", b"x".to_vec()), ("extra2.txt", b"y".to_vec())],
        b"<html><body><p>Hola</p></body></html>",
    );
    assert!(open_book_bytes("ok.epub", &data).is_ok());
    let limits = EngineLimits {
        max_zip_entries: 4,
        ..EngineLimits::default()
    };
    let err = open_book_bytes_with_limits("ok.epub", &data, &limits).unwrap_err();
    assert!(
        matches!(err, EngineError::ResourceLimit(_)),
        "unexpected error: {err:?}"
    );
}

#[test]
fn enforces_per_entry_zip_limit() {
    let mut chapter = b"<html><body><p>".to_vec();
    chapter.extend(std::iter::repeat_n(b'a', 4096));
    chapter.extend_from_slice(b"</p></body></html>");
    let data = build_epub(&[], &chapter);
    let limits = EngineLimits {
        max_zip_entry_bytes: 1024,
        ..EngineLimits::default()
    };
    let err = open_book_bytes_with_limits("big-entry.epub", &data, &limits).unwrap_err();
    match err {
        EngineError::ResourceLimit(msg) => assert!(msg.contains("c.xhtml"), "{msg}"),
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn enforces_cumulative_zip_budget() {
    let mut chapter = b"<html><body><p>".to_vec();
    chapter.extend(std::iter::repeat_n(b'b', 4096));
    chapter.extend_from_slice(b"</p></body></html>");
    let data = build_epub(&[], &chapter);
    let limits = EngineLimits {
        max_zip_total_bytes: 600,
        ..EngineLimits::default()
    };
    let err = open_book_bytes_with_limits("budget.epub", &data, &limits).unwrap_err();
    assert!(
        matches!(err, EngineError::ResourceLimit(_)),
        "unexpected error: {err:?}"
    );
}

#[test]
fn rejects_high_compression_zip_bomb() {
    let mut chapter = b"<html><body><p>".to_vec();
    chapter.extend(std::iter::repeat_n(b'z', 1_000_000));
    chapter.extend_from_slice(b"</p></body></html>");
    let data = build_epub(&[], &chapter);
    assert!(
        data.len() < 64 * 1024,
        "expected highly compressed archive, got {} bytes",
        data.len()
    );
    let limits = EngineLimits {
        max_zip_entry_bytes: 64 * 1024,
        ..EngineLimits::default()
    };
    let err = open_book_bytes_with_limits("bomb.epub", &data, &limits).unwrap_err();
    assert!(
        matches!(err, EngineError::ResourceLimit(_)),
        "unexpected error: {err:?}"
    );
}

#[test]
fn rejects_excessive_image_dimensions_before_decoding() {
    let limits = EngineLimits::default();
    assert!(!image_dimensions_within_limits(0, 10, &limits));
    assert!(!image_dimensions_within_limits(5000, 4000, &limits));
    assert!(image_dimensions_within_limits(4000, 4000, &limits));

    let header = png_header(50_000, 50_000);
    let (width, height) = image::ImageReader::new(Cursor::new(&header))
        .with_guessed_format()
        .unwrap()
        .into_dimensions()
        .unwrap();
    assert_eq!((width, height), (50_000, 50_000));
    assert!(decode_image_with_limits(&header, &limits).is_none());

    let png = encode_gray_png(2, 2, vec![0, 85, 170, 255]);
    let tiny_bytes = EngineLimits {
        max_image_bytes: 4,
        ..limits
    };
    assert!(decode_image_with_limits(&png, &tiny_bytes).is_none());
}

#[test]
fn keeps_image_side_resize_limit() {
    let png = encode_gray_png(1300, 2, vec![128; 2600]);
    let image = decode_image(&png).unwrap();
    assert_eq!(image.width, 1200);
    assert_eq!(image.height, 2);
}

#[test]
fn default_limits_open_sample_epub() {
    let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/sample.epub");
    let limits = EngineLimits::default();
    let full = open_book_with_limits(&sample, &limits).unwrap();
    let bytes = std::fs::read(&sample).unwrap();
    let from_bytes = open_book_bytes_with_limits("sample.epub", &bytes, &limits).unwrap();
    assert_eq!(full.metadata, from_bytes.metadata);
    let metadata = read_book_metadata_with_limits(&sample, &limits).unwrap();
    assert_eq!(metadata, full.metadata);
    let _ = read_book_cover_with_limits(&sample, &limits);

    let tiny_epub = EngineLimits {
        max_epub_bytes: 8,
        ..limits
    };
    assert!(matches!(
        open_book_with_limits(&sample, &tiny_epub).unwrap_err(),
        EngineError::ResourceLimit(_)
    ));
    assert!(read_book_metadata_with_limits(&sample, &tiny_epub).is_err());
    assert!(read_book_cover_with_limits(&sample, &tiny_epub).is_none());
    assert!(matches!(
        open_book_bytes_with_limits("sample.epub", &bytes, &tiny_epub).unwrap_err(),
        EngineError::ResourceLimit(_)
    ));
    let tiny_doc = EngineLimits {
        max_document_bytes: 3,
        ..limits
    };
    assert!(matches!(
        open_book_bytes_with_limits("a.txt", b"hola mundo", &tiny_doc).unwrap_err(),
        EngineError::ResourceLimit(_)
    ));
}
