use crate::app::prelude::*;
use crate::i18n::Language;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

mod extras;
mod overlays;
mod reader;
mod settings;

fn temp_dir(name: &str) -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "neoreader-app-test-{name}-{}-{stamp}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn copy_sample(dir: &Path, name: &str) {
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../engine/examples")
        .join(name);
    fs::copy(source, dir.join(name)).unwrap();
}

fn light_slider_x(level: u8, max: u8) -> i32 {
    let max = max.max(1) as i32;
    let level = (level as i32).min(max);
    MARGIN + (2 * level + 1) * (PAGE_W - 2 * MARGIN) / (2 * (max + 1))
}

#[test]
fn home_scan_open_turn_page_and_persist() {
    let root = temp_dir("flow");
    let library = root.join("library");
    let data = root.join("data");
    fs::create_dir_all(&library).unwrap();
    copy_sample(&library, "sample.epub");
    copy_sample(&library, "sample.txt");

    let mut app = App::new(AppConfig::new(&library, &data)).unwrap();
    assert_eq!(app.screen(), Screen::Home);
    assert_eq!(app.entries().len(), 2);
    assert_eq!(app.entries()[0].format, "EPUB");
    assert_eq!(app.entries()[0].author.as_deref(), Some("NeoReader"));
    assert_eq!(app.entries()[0].title, "El motor propio de NeoReader");

    let home = app.render();
    assert_eq!((home.width, home.height), (1236, 1648));
    assert!(home.ink_ratio() > 0.001);
    // Tap the Biblioteca button (buttons are centered in their rectangles).
    assert!(app.tap(618, 802));
    assert_eq!(app.screen(), Screen::Library);

    let library_img = app.render();
    assert!(library_img.ink_ratio() > 0.001);
    // First entry row starts at y=286 and has height 208.
    assert!(app.tap(618, 390));
    assert_eq!(app.screen(), Screen::Reader);
    let reader = app.reader_state().unwrap();
    assert_eq!(reader.document.page_count(), 2);
    assert_eq!(reader.page, 1);
    let page1 = app.render();
    assert!(page1.ink_ratio() > 0.001);

    // Tap the right page-turn zone.
    assert!(app.tap(1100, 900));
    assert_eq!(app.reader_state().unwrap().page, 2);
    let page2 = app.render();
    assert!(page2.ink_ratio() > 0.001);
    // Left zone goes back.
    assert!(app.tap(100, 900));
    assert_eq!(app.reader_state().unwrap().page, 1);

    // Back to library, then home.
    assert!(app.tap(150, 40));
    assert_eq!(app.screen(), Screen::Library);
    app.render();
    assert!(app.tap(1000, 74));
    assert_eq!(app.screen(), Screen::Home);

    // Persisted progress and last_read are own TSV/TXT files.
    assert!(data.join("progress.tsv").is_file());
    assert!(data.join("last_read.txt").is_file());
    let progress = fs::read_to_string(data.join("progress.tsv")).unwrap();
    assert!(progress.contains("sample.epub\t1\t2"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn home_shows_wifi_and_airplane_status() {
    let root = temp_dir("home-status");
    let library = root.join("library");
    let data = root.join("data");
    fs::create_dir_all(&library).unwrap();
    let mut app = App::new(AppConfig::new(&library, &data)).unwrap();
    app.wifi_status.enabled = false;
    app.wifi_status.connected = false;
    let airplane = app.render();
    app.wifi_status.enabled = true;
    app.wifi_status.connected = true;
    app.wifi_status.ssid = Some("MiRed".into());
    let connected = app.render();
    app.wifi_status.connected = false;
    let offline = app.render();
    assert_ne!(airplane.pixels, connected.pixels);
    assert_ne!(connected.pixels, offline.pixels);
    app.wifi_status.enabled = true;
    app.wifi_change = None;
    assert!(app.dispatch_action(Action::ToggleAirplaneMode));
    assert!(!app.wifi_status.enabled);
    assert_eq!(app.take_wifi_change(), Some(false));
    assert!(app.dispatch_action(Action::ToggleAirplaneMode));
    assert!(app.wifi_status.enabled);
    assert_eq!(app.take_wifi_change(), Some(true));
    app.screen = Screen::Library;
    let library = app.render();
    assert!(library.ink_ratio() > 0.001);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn home_carousel_pages_covers_and_opens_books() {
    let root = temp_dir("carousel");
    let library = root.join("library");
    let data = root.join("data");
    fs::create_dir_all(&library).unwrap();
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../engine/examples/sample.txt");
    for name in ["a.txt", "b.txt", "c.txt", "d.txt"] {
        fs::copy(&source, library.join(name)).unwrap();
    }
    let mut app = App::new(AppConfig::new(&library, &data)).unwrap();
    let home = app.render();
    assert!(home.ink_ratio() > 0.001);
    assert_eq!(app.home_carousel_page, 0);
    assert_eq!(app.entries().len(), 4);
    // Right arrow on first carousel page -> second page (4th book only).
    assert!(app.tap(1132, 1259));
    assert_eq!(app.home_carousel_page, 1);
    let _ = app.render();
    assert!(app.tap(104, 1259)); // left arrow back to first page
    assert_eq!(app.home_carousel_page, 0);
    let _ = app.render();
    assert!(app.tap(1132, 1259));
    let _ = app.render();
    // The single card on the last page is centered and opens the 4th book.
    let expected_title = app.entries()[3].title.clone();
    assert_eq!(expected_title, "d");
    assert!(app.tap(617, 1259));
    assert_eq!(app.screen(), Screen::Reader);
    assert_eq!(
        app.reader_state().unwrap().book.metadata.title,
        expected_title
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn library_sort_view_filter_covers_and_persistence() {
    let root = temp_dir("library-tools");
    let library = root.join("library");
    let data = root.join("data");
    fs::create_dir_all(&library).unwrap();
    copy_sample(&library, "sample.epub");
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../engine/examples/sample.txt");
    fs::copy(&source, library.join("Alfa.txt")).unwrap();
    fs::copy(&source, library.join("Zeta.txt")).unwrap();
    let sample_path = library.join("sample.epub");
    let set_mtime = |path: &Path, secs: u64| {
        let file = fs::File::options().write(true).open(path).unwrap();
        file.set_modified(UNIX_EPOCH + std::time::Duration::from_secs(secs))
            .unwrap();
    };
    set_mtime(&library.join("Alfa.txt"), 100);
    set_mtime(&library.join("Zeta.txt"), 200);
    set_mtime(&sample_path, 300);

    let mut app = App::new(AppConfig::new(&library, &data)).unwrap();
    app.progress.insert(
        sample_path.to_string_lossy().to_string(),
        ProgressRecord {
            page: 2,
            total_pages: 2,
        },
    );
    let titles = |app: &App| -> Vec<String> {
        app.library_visible_indices()
            .into_iter()
            .map(|index| app.entries()[index].title.clone())
            .collect()
    };
    assert_eq!(
        titles(&app),
        vec!["Alfa", "El motor propio de NeoReader", "Zeta"]
    );

    let _ = app.render();
    assert!(app.tap(618, 802)); // Home -> Biblioteca
    assert_eq!(app.screen(), Screen::Library);
    let _ = app.render();
    assert_eq!(app.cover_cache.len(), 3);
    assert!(app.cover_cache.values().all(Option::is_none));

    // Real cover uses the cached image and changes the visible pixels.
    let before_cover = app.render();
    app.cover_cache.insert(
        library.join("Alfa.txt"),
        Some(Rc::new(ImageData {
            width: 2,
            height: 2,
            gray: vec![0, 0, 0, 0],
        })),
    );
    let with_cover = app.render();
    assert_ne!(before_cover.pixels, with_cover.pixels);

    // Sort cycles: Title -> Author -> Progress -> Date -> Title.
    assert!(app.tap(272, 231));
    assert_eq!(app.settings().library_sort, LibrarySort::Author);
    let _ = app.render();
    assert_eq!(titles(&app)[2], "El motor propio de NeoReader");
    assert!(app.tap(272, 231));
    assert_eq!(app.settings().library_sort, LibrarySort::Progress);
    let _ = app.render();
    assert_eq!(titles(&app)[0], "El motor propio de NeoReader");
    assert!(app.tap(272, 231));
    assert_eq!(app.settings().library_sort, LibrarySort::Date);
    let _ = app.render();
    assert_eq!(
        titles(&app),
        vec!["El motor propio de NeoReader", "Zeta", "Alfa"]
    );
    assert!(app.tap(272, 231));
    assert_eq!(app.settings().library_sort, LibrarySort::Title);
    let _ = app.render();

    // List <-> Grid view toggle.
    assert!(app.tap(632, 231));
    assert_eq!(app.settings().library_view, LibraryView::Grid);
    let grid = app.render();
    assert!(grid.ink_ratio() > 0.001);
    assert!(app.tap(632, 231));
    assert_eq!(app.settings().library_view, LibraryView::List);
    let _ = app.render();

    // Filter screen reuses the on-screen keyboard, filters live and persists
    // the query when returning to the library.
    assert!(app.tap(978, 231));
    assert!(app.library_filter_open);
    let filter_screen = app.render();
    assert!(filter_screen.ink_ratio() > 0.001);
    assert!(app.tap(123, 1064)); // a
    assert!(app.tap(1003, 1064)); // l
    assert!(app.tap(453, 1064)); // f
    assert_eq!(app.library_filter, "alf");
    let _ = app.render();
    assert_eq!(titles(&app), vec!["Alfa"]);
    assert!(app.tap(172, 44)); // back to library, filter stays
    assert!(!app.library_filter_open);
    let _ = app.render();
    assert_eq!(titles(&app), vec!["Alfa"]);
    assert!(app.tap(978, 231));
    let _ = app.render();
    assert!(app.tap(1078, 218)); // clear filter
    assert!(app.library_filter.is_empty());
    let _ = app.render();
    assert_eq!(titles(&app).len(), 3);
    assert!(app.tap(172, 44));
    let _ = app.render();

    // Filter result opens the matching book.
    assert!(app.tap(978, 231));
    let _ = app.render();
    assert!(app.tap(123, 1064));
    assert!(app.tap(1003, 1064));
    assert!(app.tap(453, 1064));
    let _ = app.render();
    assert!(app.tap(618, 345));
    assert_eq!(app.screen(), Screen::Reader);
    assert_eq!(app.reader_state().unwrap().book.metadata.title, "Alfa");
    assert!(!app.library_filter_open);
    drop(app);

    // Library sort/view persist in settings.tsv.
    let data2 = root.join("data2");
    let mut app2 = App::new(AppConfig::new(&library, &data2)).unwrap();
    let _ = app2.render();
    app2.tap(618, 802);
    let _ = app2.render();
    app2.tap(632, 231);
    app2.tap(272, 231);
    app2.tap(272, 231);
    app2.tap(272, 231);
    assert_eq!(app2.settings().library_view, LibraryView::Grid);
    assert_eq!(app2.settings().library_sort, LibrarySort::Date);
    drop(app2);
    let app3 = App::new(AppConfig::new(&library, &data2)).unwrap();
    assert_eq!(app3.settings().library_view, LibraryView::Grid);
    assert_eq!(app3.settings().library_sort, LibrarySort::Date);
    let saved = fs::read_to_string(data2.join("settings.tsv")).unwrap();
    assert!(saved.contains("library_sort\tdate"));
    assert!(saved.contains("library_view\tgrid"));
    let _ = fs::remove_dir_all(&root);
}
