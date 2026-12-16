use std::env;
use std::process;
use std::time::Instant;

use neoreader_engine::{
    open_book, read_book_metadata, BlockKind, Engine, EngineError, HighlightRange, LayoutConfig,
    ENGINE_VERSION,
};

fn usage() -> String {
    format!(
        "neoreader-engine {ENGINE_VERSION} — NeoReader from-scratch reading engine

USAGE:
    neoreader-engine info <book>
    neoreader-engine pages <book> [--width N] [--height N] [--font-size N]
    neoreader-engine render <book> [--page N] [--out PATH] [--width N] [--height N] [--font-size N]
    neoreader-engine toc <book>
    neoreader-engine search <book> <query>
    neoreader-engine text <book>
    neoreader-engine bench <book> [book...]

SUPPORTED FORMATS:
    .txt, .epub, .html, .xhtml
"
    )
}

fn parse_u32(args: &[String], index: &mut usize, flag: &str) -> Result<u32, String> {
    *index += 1;
    let value = args
        .get(*index)
        .ok_or_else(|| format!("missing value for {flag}"))?;
    value
        .parse::<u32>()
        .map_err(|_| format!("invalid value for {flag}: {value}"))
}

fn config_from_args(args: &[String]) -> Result<LayoutConfig, String> {
    let mut config = LayoutConfig::default();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--width" => config.page_width = parse_u32(args, &mut i, "--width")?,
            "--height" => config.page_height = parse_u32(args, &mut i, "--height")?,
            "--font-size" => {
                i += 1;
                let value = args
                    .get(i)
                    .ok_or_else(|| "missing value for --font-size".to_string())?;
                config.body_size = value
                    .parse::<f32>()
                    .map_err(|_| format!("invalid value for --font-size: {value}"))?;
            }
            other => return Err(format!("unknown option: {other}")),
        }
        i += 1;
    }
    config
        .validate()
        .map_err(|err| format!("invalid config: {err}"))?;
    Ok(config)
}

fn command_info(book_path: &str) -> Result<(), EngineError> {
    let book = open_book(book_path)?;
    let engine = Engine::new()?;
    let config = LayoutConfig::default();
    let document = engine.paginate(&book, &config)?;
    println!("NeoReader Engine {ENGINE_VERSION}");
    println!("Format: {}", book.metadata.format);
    println!("Title: {}", book.metadata.title);
    println!("Author: {}", book.metadata.author.as_deref().unwrap_or("—"));
    println!("Blocks: {}", book.blocks.len());
    println!("Words: {}", book.word_count());
    println!("TOC entries: {}", book.toc.len());
    println!(
        "Layout: {}x{} px, {} pages ({} lines on page 1)",
        config.page_width,
        config.page_height,
        document.page_count(),
        document.pages.first().map(|p| p.lines.len()).unwrap_or(0)
    );
    Ok(())
}

fn command_pages(book_path: &str, options: &[String]) -> Result<(), EngineError> {
    let config =
        config_from_args(options).map_err(|_| EngineError::InvalidConfig("bad options".into()))?;
    let book = open_book(book_path)?;
    let engine = Engine::new()?;
    let document = engine.paginate(&book, &config)?;
    println!(
        "{} — {} blocks, {} pages at {}x{}",
        book.metadata.title,
        book.blocks.len(),
        document.page_count(),
        config.page_width,
        config.page_height
    );
    for page in &document.pages {
        let glyphs: usize = page.lines.iter().map(|l| l.glyphs.len()).sum();
        println!(
            "page {:>3}: {:>2} lines, {:>4} glyphs",
            page.number,
            page.lines.len(),
            glyphs
        );
    }
    Ok(())
}

fn command_text(book_path: &str) -> Result<(), EngineError> {
    let book = open_book(book_path)?;
    println!("# {}", book.metadata.title);
    if let Some(author) = &book.metadata.author {
        println!("# {author}");
    }
    for block in &book.blocks {
        match block.kind {
            BlockKind::Heading(level) => {
                println!("{} {}", "#".repeat(level as usize), block.text);
            }
            BlockKind::Paragraph => println!("{}", block.text),
            BlockKind::Image => match &block.image {
                Some(image) => println!("[imagen {}x{}]", image.width, image.height),
                None => println!("[imagen]"),
            },
        }
        println!();
    }
    Ok(())
}

fn command_toc(book_path: &str) -> Result<(), EngineError> {
    let book = open_book(book_path)?;
    println!("TOC: {} entradas", book.toc.len());
    for entry in &book.toc {
        println!("bloque {:>3}: {}", entry.block + 1, entry.title);
    }
    Ok(())
}

fn command_search(book_path: &str, query: &str) -> Result<(), EngineError> {
    let book = open_book(book_path)?;
    let hits = book.search(query);
    println!("Búsqueda {:?}: {} resultados", query, hits.len());
    for hit in hits {
        println!(
            "bloque {:>3} [{}-{}]: {}",
            hit.block_index + 1,
            hit.char_start,
            hit.char_end,
            hit.preview
        );
    }
    Ok(())
}

fn command_render(book_path: &str, options: &[String]) -> Result<(), EngineError> {
    let mut page_number = 1usize;
    let mut out_path: Option<String> = None;
    let mut layout_args: Vec<String> = Vec::new();
    let mut i = 0;
    while i < options.len() {
        match options[i].as_str() {
            "--page" => {
                i += 1;
                let value = options
                    .get(i)
                    .ok_or_else(|| EngineError::InvalidConfig("missing value for --page".into()))?;
                page_number = value
                    .parse()
                    .map_err(|_| EngineError::InvalidConfig(format!("invalid --page: {value}")))?;
            }
            "--out" => {
                i += 1;
                out_path = options.get(i).cloned();
                if out_path.is_none() {
                    return Err(EngineError::InvalidConfig("missing value for --out".into()));
                }
            }
            other => {
                layout_args.push(other.to_string());
                if other.starts_with("--") {
                    i += 1;
                    if let Some(value) = options.get(i) {
                        layout_args.push(value.clone());
                    }
                }
            }
        }
        i += 1;
    }
    let config = config_from_args(&layout_args).map_err(EngineError::InvalidConfig)?;
    let book = open_book(book_path)?;
    let engine = Engine::new()?;
    let document = engine.paginate(&book, &config)?;
    let bitmap = engine.render_page(&document, page_number)?;
    let out = out_path.unwrap_or_else(|| format!("page-{page_number:03}.pgm"));
    bitmap.write_pgm(&out)?;
    println!(
        "Rendered {} page {}/{} to {} ({}x{}, {} lines, ink {:.2}%)",
        book.metadata.title,
        page_number,
        document.page_count(),
        out,
        bitmap.width,
        bitmap.height,
        document.pages[page_number - 1].lines.len(),
        bitmap.ink_ratio() * 100.0
    );
    Ok(())
}

fn command_bench(paths: &[String]) -> Result<(), EngineError> {
    let engine = Engine::new()?;
    let config = LayoutConfig::default();
    let mut total_meta = 0u128;
    let mut total_open = 0u128;
    let mut total_paginate = 0u128;
    let mut total_render = 0u128;
    let mut total_marks = 0u128;
    let mut total_pages = 0usize;
    let mut total_blocks = 0usize;
    for path in paths {
        let started = Instant::now();
        let metadata = read_book_metadata(path)?;
        let meta_us = started.elapsed().as_micros();
        let started = Instant::now();
        let book = open_book(path)?;
        let open_us = started.elapsed().as_micros();
        let started = Instant::now();
        let document = engine.paginate(&book, &config)?;
        let paginate_us = started.elapsed().as_micros();
        let started = Instant::now();
        let base = engine.render_page(&document, 1)?;
        let render_us = started.elapsed().as_micros();
        let started = Instant::now();
        let mut marked = base.clone();
        let search = HighlightRange {
            block_index: 0,
            char_start: 0,
            char_end: 5,
        };
        engine.apply_page_marks(&mut marked, &document, 1, Some(&search), &[])?;
        let marks_us = started.elapsed().as_micros();
        println!(
            "{} | {:.1} KB | {} blocks | {} pages | meta {} us | open {} us | paginate {} us | render {} us | marks {} us",
            metadata.title,
            std::fs::metadata(path).map(|m| m.len()).unwrap_or(0) as f64 / 1024.0,
            book.blocks.len(),
            document.page_count(),
            meta_us,
            open_us,
            paginate_us,
            render_us,
            marks_us
        );
        total_meta += meta_us;
        total_open += open_us;
        total_paginate += paginate_us;
        total_render += render_us;
        total_marks += marks_us;
        total_pages += document.page_count();
        total_blocks += book.blocks.len();
    }
    println!(
        "TOTAL {} books | {} blocks | {} pages | meta {} us | open {} us | paginate {} us | render {} us | marks {} us",
        paths.len(),
        total_blocks,
        total_pages,
        total_meta,
        total_open,
        total_paginate,
        total_render,
        total_marks
    );
    Ok(())
}

fn run() -> Result<(), EngineError> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || args[0] == "--help" || args[0] == "-h" {
        print!("{}", usage());
        return Ok(());
    }
    if args[0] == "--version" || args[0] == "-V" {
        println!("neoreader-engine {ENGINE_VERSION}");
        return Ok(());
    }
    match args[0].as_str() {
        "info" if args.len() == 2 => command_info(&args[1]),
        "pages" if args.len() >= 2 => command_pages(&args[1], &args[2..]),
        "toc" if args.len() == 2 => command_toc(&args[1]),
        "search" if args.len() == 3 => command_search(&args[1], &args[2]),
        "text" if args.len() == 2 => command_text(&args[1]),
        "render" if args.len() >= 2 => command_render(&args[1], &args[2..]),
        "bench" if args.len() >= 2 => command_bench(&args[1..]),
        other => Err(EngineError::InvalidConfig(format!(
            "unknown command or bad arguments: {other}\n\n{}",
            usage()
        ))),
    }
}

fn main() {
    if let Err(err) = run() {
        eprintln!("error: {err}");
        process::exit(1);
    }
}
