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
    let cover = read_epub_cover_bytes(&archive).unwrap();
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
