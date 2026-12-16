use super::*;

#[test]
fn reader_toc_navigation_jumps_to_chapter() {
    let root = temp_dir("toc");
    let library = root.join("library");
    let data = root.join("data");
    fs::create_dir_all(&library).unwrap();
    copy_sample(&library, "sample.epub");
    let mut app = App::new(AppConfig::new(&library, &data)).unwrap();
    app.open_path(&library.join("sample.epub")).unwrap();
    let reader_img = app.render();
    assert!(reader_img.ink_ratio() > 0.001);
    assert!(app.tap(436, 44));
    assert!(app.toc_open());
    let toc_img = app.render();
    assert!(toc_img.ink_ratio() > 0.001);
    // Third TOC entry (Capítulo 3) starts on page 2.
    assert!(app.tap(618, 570));
    assert!(!app.toc_open());
    assert_eq!(app.reader_state().unwrap().page, 2);
    let page2 = app.render();
    assert!(page2.ink_ratio() > 0.001);
    assert!(app.tap(436, 44));
    assert!(app.toc_open());
    let _ = app.render();
    assert!(app.tap(172, 52));
    assert!(!app.toc_open());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn reader_search_typing_jumps_and_edits() {
    let root = temp_dir("search");
    let library = root.join("library");
    let data = root.join("data");
    fs::create_dir_all(&library).unwrap();
    copy_sample(&library, "sample.epub");
    let mut app = App::new(AppConfig::new(&library, &data)).unwrap();
    app.open_path(&library.join("sample.epub")).unwrap();
    app.goto_page(2).unwrap();
    let _ = app.render();
    assert!(app.tap(616, 44));
    assert!(app.search_open());
    assert_eq!(app.settings().keyboard_layout, KeyboardLayout::Es);
    let _ = app.render();
    // English layout + symbols layer + clear button.
    assert!(app.tap(1067, 832));
    assert_eq!(app.settings().keyboard_layout, KeyboardLayout::En);
    let _ = app.render();
    assert!(app.tap(162, 1288)); // ?123
    let _ = app.render();
    assert!(app.tap(123, 952)); // "1"
    assert_eq!(app.search_query(), "1");
    let _ = app.render();
    assert!(app.tap(1078, 138)); // clear
    assert_eq!(app.search_query(), "");
    let _ = app.render();
    assert!(app.tap(157, 1288)); // ABC
    let _ = app.render();
    assert!(app.tap(859, 832)); // ES layout
    assert_eq!(app.settings().keyboard_layout, KeyboardLayout::Es);
    let _ = app.render();
    // Shift produces uppercase.
    assert!(app.tap(147, 1176));
    let _ = app.render();
    assert!(app.tap(453, 952)); // R
    assert_eq!(app.search_query(), "R");
    let _ = app.render();
    assert!(app.tap(1078, 138));
    assert_eq!(app.search_query(), "");
    let _ = app.render();
    assert!(app.tap(147, 1176));
    let _ = app.render();
    // Search "rust" and submit with the search key.
    assert!(app.tap(453, 952)); // r
    assert!(app.tap(783, 952)); // u
    assert!(app.tap(233, 1064)); // s
    assert!(app.tap(563, 952)); // t
    assert_eq!(app.search_query(), "rust");
    let search_img = app.render();
    assert!(search_img.ink_ratio() > 0.001);
    assert!(app.tap(1074, 1288)); // search
    assert!(!app.search_open());
    assert_eq!(app.reader_state().unwrap().page, 1);
    assert!(app.search_highlight.is_some());
    let highlighted = app.render();
    assert!(highlighted.ink_ratio() > 0.001);

    // Result row jump.
    let _ = app.render();
    assert!(app.tap(616, 44));
    let _ = app.render();
    assert!(app.tap(453, 952));
    assert!(app.tap(783, 952));
    assert!(app.tap(233, 1064));
    assert!(app.tap(563, 952));
    let _ = app.render();
    assert!(app.tap(618, 312));
    assert!(!app.search_open());
    assert!(app.search_highlight.is_some());

    // Delete and clear keys.
    let _ = app.render();
    assert!(app.tap(616, 44));
    let _ = app.render();
    assert!(app.tap(453, 952));
    assert_eq!(app.search_query(), "r");
    let _ = app.render();
    assert!(app.tap(1089, 1176)); // delete
    assert_eq!(app.search_query(), "");
    let _ = app.render();
    assert!(app.tap(453, 952));
    let _ = app.render();
    assert!(app.tap(1078, 138)); // clear
    assert_eq!(app.search_query(), "");
    assert!(app.tap(1067, 832));
    drop(app);
    let app2 = App::new(AppConfig::new(&library, &data)).unwrap();
    assert_eq!(app2.settings().keyboard_layout, KeyboardLayout::En);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn reader_bookmarks_progress_highlights_and_persistence() {
    let root = temp_dir("bookmarks");
    let library = root.join("library");
    let data = root.join("data");
    fs::create_dir_all(&library).unwrap();
    copy_sample(&library, "sample.epub");
    let path = library.join("sample.epub");
    let mut app = App::new(AppConfig::new(&library, &data)).unwrap();
    app.open_path(&path).unwrap();
    let _ = app.render();
    assert!(app.tap(869, 44)); // bookmark page 1
    assert!(app.current_page_is_bookmarked());
    assert_eq!(app.bookmarks_for(&path).len(), 1);
    assert!(app.tap(462, 1608)); // progress bar -> 100% -> page 2
    assert_eq!(app.reader_state().unwrap().page, 2);
    let _ = app.render();
    assert!(!app.current_page_is_bookmarked());
    assert!(app.tap(869, 44)); // bookmark page 2
    assert_eq!(app.bookmarks_for(&path).len(), 2);
    let _ = app.render();
    assert!(app.tap(598, 1600)); // open bookmark list
    assert!(app.bookmarks_open());
    let list = app.render();
    assert!(list.ink_ratio() > 0.001);
    assert!(app.tap(618, 306)); // jump to first bookmark (page 1)
    assert!(!app.bookmarks_open());
    assert_eq!(app.reader_state().unwrap().page, 1);
    let _ = app.render();
    assert!(app.tap(598, 1600));
    let _ = app.render();
    assert!(app.tap(1063, 306)); // remove first bookmark
    assert_eq!(app.bookmarks_for(&path).len(), 1);
    let _ = app.render();
    assert!(app.tap(172, 52)); // close bookmark list
    assert!(!app.bookmarks_open());
    let _ = app.render();
    let before_highlight = app.render();
    assert!(app.tap(817, 1600)); // highlight mode on
    assert!(app.highlight_mode());
    let _ = app.render();
    let reader = app.reader_state().unwrap();
    let config = &reader.document.config;
    let line = &reader.document.pages[0].lines[2];
    let tap_x = (config.margin_left + line.glyphs[0].x + 8.0) as i32;
    let tap_y = (config.margin_top + line.baseline - 8.0) as i32;
    assert!(app.tap(tap_x, tap_y)); // select word under tap
    assert_eq!(app.highlights_for(&path).len(), 1);
    let highlight = app.highlights_for(&path)[0].clone();
    assert!(highlight.char_end > highlight.char_start);
    let block_chars = app.reader_state().unwrap().book.blocks[highlight.block_index]
        .text
        .chars()
        .count();
    assert!(highlight.char_end - highlight.char_start < block_chars);
    let _ = app.render();
    assert!(app.tap(817, 1600)); // highlight mode off
    assert!(!app.highlight_mode());
    let after_highlight = app.render();
    assert_ne!(before_highlight.pixels, after_highlight.pixels);
    assert!(data.join("bookmarks.tsv").is_file());
    assert!(data.join("highlights.tsv").is_file());
    let saved_bookmarks = fs::read_to_string(data.join("bookmarks.tsv")).unwrap();
    assert!(saved_bookmarks.contains("sample.epub"));
    let saved_highlights = fs::read_to_string(data.join("highlights.tsv")).unwrap();
    assert!(saved_highlights.contains("sample.epub"));
    drop(app);

    let app2 = App::new(AppConfig::new(&library, &data)).unwrap();
    assert_eq!(app2.bookmarks_for(&path).len(), 1);
    assert_eq!(app2.highlights_for(&path).len(), 1);
    assert!(app2.reader_state().is_none());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn reader_page_cache_refresh_policy_and_modes() {
    let root = temp_dir("cache-refresh");
    let library = root.join("library");
    let data = root.join("data");
    fs::create_dir_all(&library).unwrap();
    copy_sample(&library, "sample.epub");
    let path = library.join("sample.epub");
    let mut app = App::new(AppConfig::new(&library, &data)).unwrap();
    app.open_path(&path).unwrap();
    let first = app.render();
    assert!(app.last_refresh_full());
    assert_eq!(app.page_cache_len(), 1);
    assert_eq!(app.page_cache_misses(), 1);
    assert_eq!(app.page_cache_hits(), 0);

    assert!(app.tap(1100, 900)); // page 1 -> 2
    let page2 = app.render();
    assert_eq!(app.reader_state().unwrap().page, 2);
    assert!(!app.last_refresh_full());
    assert_eq!(app.page_cache_len(), 2);
    assert_eq!(app.page_cache_misses(), 2);
    assert!(page2.ink_ratio() > 0.001);

    assert!(app.tap(100, 900)); // page 2 -> 1 (cache hit)
    let page1_again = app.render();
    assert_eq!(app.reader_state().unwrap().page, 1);
    assert!(!app.last_refresh_full());
    assert_eq!(app.page_cache_hits(), 1);
    assert_eq!(app.page_cache_misses(), 2);
    assert_eq!(page1_again.pixels, first.pixels);

    // Search marks are applied incrementally over the cached base page.
    let hit = app.reader.as_ref().unwrap().book.search("rust")[0].clone();
    app.search_highlight = Some(SearchHighlight {
        block_index: hit.block_index,
        char_start: hit.char_start,
        char_end: hit.char_end,
    });
    let marked = app.render();
    assert_eq!(app.page_cache_hits(), 2);
    assert_ne!(marked.pixels, first.pixels);
    app.search_highlight = None;
    let _ = app.render();

    // Auto policy: seven partial page turns, then a full GC16 clear.
    for turn in 0..7 {
        let page = app.reader_state().unwrap().page;
        if page == 1 {
            assert!(app.tap(1100, 900));
        } else {
            assert!(app.tap(100, 900));
        }
        let _ = app.render();
        assert!(
            !app.last_refresh_full(),
            "turn {} should be partial",
            turn + 1
        );
    }
    let page = app.reader_state().unwrap().page;
    if page == 1 {
        assert!(app.tap(1100, 900));
    } else {
        assert!(app.tap(100, 900));
    }
    let _ = app.render();
    assert!(app.last_refresh_full(), "8th turn forces a full refresh");
    drop(app);

    for (code, expected_full) in [("full", true), ("partial", false)] {
        let mode_data = root.join(format!("data-{code}"));
        fs::create_dir_all(&mode_data).unwrap();
        fs::write(
            mode_data.join("settings.tsv"),
            format!("refresh_mode\t{code}\n"),
        )
        .unwrap();
        let mut mode_app = App::new(AppConfig::new(&library, &mode_data)).unwrap();
        mode_app.open_path(&path).unwrap();
        let _ = mode_app.render();
        assert!(mode_app.last_refresh_full(), "{code}: first frame full");
        assert!(mode_app.tap(1100, 900));
        let _ = mode_app.render();
        assert_eq!(
            mode_app.last_refresh_full(),
            expected_full,
            "mode {code} on page turn"
        );
    }
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn reopens_book_at_saved_page() {
    let root = temp_dir("resume");
    let library = root.join("library");
    let data = root.join("data");
    fs::create_dir_all(&library).unwrap();
    copy_sample(&library, "sample.epub");
    {
        let mut app = App::new(AppConfig::new(&library, &data)).unwrap();
        let path = library.join("sample.epub");
        app.open_path(&path).unwrap();
        app.render();
        assert!(app.tap(1100, 900));
        assert_eq!(app.reader_state().unwrap().page, 2);
    }
    let mut app2 = App::new(AppConfig::new(&library, &data)).unwrap();
    let home = app2.render();
    assert!(home.ink_ratio() > 0.001);
    // Continue-reading button is at y=270+188..+264 -> ~500.
    assert!(app2.tap(618, 500));
    assert_eq!(app2.screen(), Screen::Reader);
    assert_eq!(app2.reader_state().unwrap().page, 2);
    let _ = fs::remove_dir_all(&root);
}
