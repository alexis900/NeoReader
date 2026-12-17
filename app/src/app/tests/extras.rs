use super::*;

#[test]
fn display_settings_apply_to_reader_and_sleep() {
    let root = temp_dir("display");
    let library = root.join("library");
    let data = root.join("data");
    fs::create_dir_all(&library).unwrap();
    copy_sample(&library, "sample.epub");
    let path = library.join("sample.epub");
    let mut app = App::new(AppConfig::new(&library, &data)).unwrap();
    app.open_path(&path).unwrap();
    let _ = app.render();

    assert!(app.dispatch_action(Action::OpenSettings));
    assert!(app.dispatch_action(Action::SelectSettingsSection(SettingsSection::Reading)));
    assert!(app.dispatch_action(Action::OpenSubpage(SettingsSubpage::Display)));
    let display = app.render();
    assert!(display.ink_ratio() > 0.001);

    assert!(app.tap(618, 582)); // refresh mode Auto -> Full
    assert_eq!(app.settings().refresh_mode, RefreshMode::Full);
    let _ = app.render();
    assert!(app.tap(618, 682)); // full refresh every 8 -> 16
    assert_eq!(app.settings().full_refresh_every, 16);
    let _ = app.render();
    assert!(app.tap(341, 808)); // header off
    assert!(!app.settings().show_reader_header);
    let _ = app.render();
    assert!(app.tap(895, 808)); // footer off
    assert!(!app.settings().show_reader_footer);
    let _ = app.render();
    assert!(app.tap(341, 920)); // progress off
    assert!(!app.settings().show_reader_progress);
    let _ = app.render();
    assert!(app.tap(895, 920)); // status indicators off
    assert!(!app.settings().show_status_indicators);
    let _ = app.render();
    assert!(app.tap(341, 1040)); // clock off
    assert!(!app.settings().show_clock);
    let _ = app.render();
    assert!(app.tap(895, 1040)); // 24h format off
    assert!(!app.settings().clock_24h);
    let _ = app.render();
    assert!(app.tap(618, 1152)); // sleep screen Current -> Cover
    assert_eq!(app.settings().sleep_screen, SleepScreen::Cover);
    let _ = app.render();

    // Back to reader: hidden chrome means no top/bottom controls, and the
    // center tap opens quick settings with a library exit.
    assert!(app.dispatch_action(Action::BackLibrary));
    app.open_entry(0).unwrap();
    let hidden_reader = app.render();
    assert!(hidden_reader.ink_ratio() > 0.001);
    assert!(!app.hit_targets.iter().any(|t| matches!(
        t.action,
        Action::OpenBookmarks | Action::OpenNotes | Action::BackLibrary
    )));
    assert!(app.tap(618, 900));
    assert!(app.quick_settings_open());
    let quick = app.render();
    assert!(quick.ink_ratio() > 0.001);
    assert!(app.tap(618, 1330));
    assert_eq!(app.screen(), Screen::Library);
    assert!(!app.quick_settings_open());

    // Sleep variants render and differ.
    app.last_read = Some(path.clone());
    app.enter_sleep();
    let cover_sleep = app.render();
    assert!(cover_sleep.ink_ratio() > 0.0001);
    app.settings.sleep_screen = SleepScreen::Minimal;
    let minimal = app.render();
    assert!(minimal.ink_ratio() > 0.0001);
    assert_ne!(cover_sleep.pixels, minimal.pixels);
    app.settings.sleep_screen = SleepScreen::Current;
    let current = app.render();
    assert!(current.ink_ratio() > 0.001);
    app.wake();
    let mut bmp = Bitmap::new(PAGE_W as u32, PAGE_H as u32, 255);
    let image = ImageData {
        width: 2,
        height: 2,
        gray: vec![0, 255, 255, 0],
    };
    app.draw_sleep_cover(&mut bmp, &image, "Portada de prueba");
    assert!(bmp.ink_ratio() > 0.0001);
    drop(app);

    let app2 = App::new(AppConfig::new(&library, &data)).unwrap();
    assert_eq!(app2.settings().refresh_mode, RefreshMode::Full);
    assert_eq!(app2.settings().full_refresh_every, 16);
    assert!(!app2.settings().show_reader_header);
    assert!(!app2.settings().show_reader_footer);
    assert!(!app2.settings().show_reader_progress);
    assert!(!app2.settings().show_status_indicators);
    assert!(!app2.settings().show_clock);
    assert!(!app2.settings().clock_24h);
    assert_eq!(app2.settings().sleep_screen, SleepScreen::Cover);
    let saved = fs::read_to_string(data.join("settings.tsv")).unwrap();
    assert!(saved.contains("show_reader_header\t0"));
    assert!(saved.contains("show_reader_footer\t0"));
    assert!(saved.contains("show_reader_progress\t0"));
    assert!(saved.contains("show_status_indicators\t0"));
    assert!(saved.contains("show_clock\t0"));
    assert!(saved.contains("clock_24h\t0"));
    assert!(saved.contains("sleep_screen\tcover"));
    assert!(!saved.contains("clock_offset_minutes"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn data_reset_and_clear_actions_require_confirmation() {
    let root = temp_dir("data-reset");
    let library = root.join("library");
    let data = root.join("data");
    fs::create_dir_all(&library).unwrap();
    copy_sample(&library, "sample.epub");
    let path = library.join("sample.epub");
    let key = path.to_string_lossy().to_string();
    let mut app = App::new(AppConfig::new(&library, &data)).unwrap();
    app.open_path(&path).unwrap();
    app.progress.insert(
        key.clone(),
        ProgressRecord {
            page: 2,
            total_pages: 2,
        },
    );
    app.bookmarks.insert(
        key.clone(),
        vec![BookmarkPosition {
            block_index: 0,
            char_index: 0,
        }],
    );
    app.highlights.insert(
        key.clone(),
        vec![TextHighlight {
            block_index: 0,
            char_start: 0,
            char_end: 1,
            note: "nota".into(),
        }],
    );
    let _ = app.save_state();
    let _ = app.save_bookmarks();
    let _ = app.save_highlights();
    assert!(data.join("last_read.txt").is_file());

    app.settings.font_size = 50.0;
    app.settings.margin_top = 120.0;
    app.settings.full_refresh_every = 0;
    app.settings.show_reader_header = false;
    app.settings.sleep_screen = SleepScreen::Minimal;
    app.settings.ssh_mode = SshMode::PublicKey;
    app.settings.autostart = false;
    app.settings.language = Language::En;
    let _ = app.save_settings();

    assert!(app.dispatch_action(Action::OpenSettings));
    assert!(app.dispatch_action(Action::SelectSettingsSection(SettingsSection::System)));
    assert!(app.dispatch_action(Action::OpenSubpage(SettingsSubpage::Data)));
    let page = app.render();
    assert!(page.ink_ratio() > 0.001);

    // Reset asks for confirmation and cancel keeps custom settings.
    assert!(app.tap(618, 590));
    assert_eq!(app.settings_confirm, Some(SettingsConfirm::ResetSettings));
    let confirm = app.render();
    assert!(confirm.ink_ratio() > 0.001);
    assert!(app.tap(881, 1140));
    assert_eq!(app.settings_confirm, None);
    assert_eq!(app.settings().font_size, 50.0);
    let _ = app.render();

    assert!(app.tap(618, 590));
    let _ = app.render();
    assert!(app.tap(355, 1140));
    assert!(app.settings_confirm.is_none());
    assert_eq!(app.settings().font_size, 38.0);
    assert_eq!(app.settings().margin_top, 88.0);
    assert_eq!(app.settings().margin_bottom, 96.0);
    assert_eq!(app.settings().full_refresh_every, 8);
    assert!(app.settings().show_reader_header);
    assert_eq!(app.settings().sleep_screen, SleepScreen::Current);
    assert!(!app.settings().night_mode);
    assert_eq!(app.settings().ssh_mode, SshMode::PublicKey);
    assert!(!app.settings().autostart);
    assert_eq!(app.settings().language, Language::En);
    assert!(app.settings_message.is_some());
    let saved = fs::read_to_string(data.join("settings.tsv")).unwrap();
    assert!(saved.contains("font_size\t38.0"));
    assert!(saved.contains("margin_top\t88.0"));
    assert!(saved.contains("full_refresh_every\t8"));
    assert!(saved.contains("ssh_mode\tpublic_key"));
    assert!(saved.contains("language\ten"));

    // Clear reading data also asks for confirmation and removes files/maps.
    app.progress.insert(
        key.clone(),
        ProgressRecord {
            page: 2,
            total_pages: 2,
        },
    );
    app.bookmarks.insert(
        key.clone(),
        vec![BookmarkPosition {
            block_index: 0,
            char_index: 0,
        }],
    );
    app.highlights.insert(
        key.clone(),
        vec![TextHighlight {
            block_index: 0,
            char_start: 0,
            char_end: 1,
            note: String::new(),
        }],
    );
    app.last_read = Some(path.clone());
    let _ = app.save_state();
    let _ = app.save_bookmarks();
    let _ = app.save_highlights();
    let _ = app.render();
    assert!(app.tap(618, 706));
    assert_eq!(
        app.settings_confirm,
        Some(SettingsConfirm::ClearReadingData)
    );
    let _ = app.render();
    assert!(!app.progress.is_empty());
    assert!(app.tap(355, 1140));
    assert!(app.progress.is_empty());
    assert!(app.bookmarks.is_empty());
    assert!(app.highlights.is_empty());
    assert!(app.last_read.is_none());
    assert!(app.reader_state().is_none());
    assert_eq!(fs::read_to_string(data.join("progress.tsv")).unwrap(), "");
    assert_eq!(fs::read_to_string(data.join("bookmarks.tsv")).unwrap(), "");
    assert_eq!(fs::read_to_string(data.join("highlights.tsv")).unwrap(), "");
    assert!(!data.join("last_read.txt").exists());
    assert!(app.settings_message.is_some());

    // Cover cache clear is immediate.
    let _ = app.render();
    app.cover_cache.insert(path.clone(), None);
    assert_eq!(app.cover_cache.len(), 1);
    assert!(app.tap(618, 822));
    assert!(app.cover_cache.is_empty());
    assert!(app.settings_message.is_some());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn clock_settings_live_in_system_and_persist() {
    let root = temp_dir("clock-system");
    let library = root.join("library");
    let data = root.join("data");
    fs::create_dir_all(&library).unwrap();
    let mut app = App::new(AppConfig::new(&library, &data)).unwrap();
    app.screen = Screen::Settings;
    app.settings_section = SettingsSection::System;
    app.subpage = None;
    let system = app.render();
    assert!(system.ink_ratio() > 0.001);
    assert!(app.tap(618, 1168)); // Reloj subpage from System
    assert_eq!(app.subpage(), Some(SettingsSubpage::Clock));
    let clock_page = app.render();
    assert!(clock_page.ink_ratio() > 0.001);
    assert!(!app.settings().clock_manual_enabled);

    assert!(app.tap(618, 590)); // Manual clock on, initialized from system
    assert!(app.settings().clock_manual_enabled);
    let initial_hour = app.settings().clock_manual_hour;
    let initial_minute = app.settings().clock_manual_minute;
    assert!(app.settings().clock_manual_epoch > 0);
    let _ = app.render();
    assert!(app.tap(1094, 738)); // hour +1
    assert_eq!(app.settings().clock_manual_hour, (initial_hour + 1) % 24);
    let _ = app.render();
    assert!(app.tap(142, 738)); // hour -1
    assert_eq!(app.settings().clock_manual_hour, initial_hour);
    let _ = app.render();
    assert!(app.tap(1094, 850)); // minute +1
    assert_eq!(
        app.settings().clock_manual_minute,
        (initial_minute + 1) % 60
    );
    let _ = app.render();
    assert!(app.tap(212, 416)); // Back to System
    assert_eq!(app.subpage(), None);
    let _ = app.render();
    drop(app);

    let app2 = App::new(AppConfig::new(&library, &data)).unwrap();
    assert!(app2.settings().clock_manual_enabled);
    assert_eq!(app2.settings().clock_manual_hour, initial_hour);
    assert_eq!(
        app2.settings().clock_manual_minute,
        (initial_minute + 1) % 60
    );
    assert!(app2.settings().clock_manual_epoch > 0);
    let saved = fs::read_to_string(data.join("settings.tsv")).unwrap();
    assert!(saved.contains("clock_manual_enabled\t1"));
    assert!(saved.contains(&format!("clock_manual_hour\t{initial_hour}")));
    assert!(saved.contains(&format!(
        "clock_manual_minute\t{}",
        (initial_minute + 1) % 60
    )));
    assert!(saved.contains("clock_manual_epoch\t"));
    assert!(!saved.contains("clock_offset_minutes"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn settings_and_library_scroll_by_drag() {
    let root = temp_dir("scroll");
    let library = root.join("library");
    let data = root.join("data");
    fs::create_dir_all(&library).unwrap();
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../engine/examples/sample.txt");
    for index in 0..15 {
        fs::copy(&source, library.join(format!("libro-{index:02}.txt"))).unwrap();
    }
    let mut app = App::new(AppConfig::new(&library, &data)).unwrap();
    assert_eq!(app.screen(), Screen::Home);
    app.screen = Screen::Library;
    let first = app.render();
    assert!(first.ink_ratio() > 0.001);
    assert!(app.scroll_max > 0);
    assert!(!app.drag(618, 1200));
    assert!(!app.drag(618, 500));
    assert_eq!(app.scroll_y, 0);
    assert!(app.suppress_tap);
    assert!(app.tap(618, 500)); // release applies scroll, no book opened
    assert!(app.scroll_y > 0);
    assert_eq!(app.screen(), Screen::Library);
    let _ = app.render();

    app.screen = Screen::Settings;
    app.settings_section = SettingsSection::System;
    app.subpage = None;
    app.reset_scroll();
    let _ = app.render();
    let max = app.scroll_max;
    assert!(max > 0);
    assert!(!app.drag(618, 1200));
    assert!(!app.drag(618, 900));
    assert!(app.tap(618, 900)); // release applies scroll
    assert_eq!(app.scroll_y, max);
    let _ = app.render();
    assert!(app.tap(618, 1528)); // fixed bottom "Volver"
    assert_eq!(app.screen(), Screen::Home);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn corrupt_settings_values_fall_back_and_keep_new_options() {
    let root = temp_dir("settings-corrupt");
    let library = root.join("library");
    let data = root.join("data");
    fs::create_dir_all(&library).unwrap();
    fs::create_dir_all(&data).unwrap();
    fs::write(
        data.join("settings.tsv"),
        "font_size\tNaN\nmargin\tinf\nmargin_top\t-inf\nmargin_bottom\tNaN\nline_height\tNaN\nfull_refresh_every\t99\nsleep_screen\tminimal\nshow_reader_header\t0\n",
    )
    .unwrap();
    let app = App::new(AppConfig::new(&library, &data)).unwrap();
    assert_eq!(app.settings().font_size, 38.0);
    assert_eq!(app.settings().margin, 72.0);
    assert_eq!(app.settings().margin_top, 88.0);
    assert_eq!(app.settings().margin_bottom, 96.0);
    assert_eq!(app.settings().line_height, 1.45);
    assert_eq!(app.settings().full_refresh_every, 8);
    assert_eq!(app.settings().sleep_screen, SleepScreen::Minimal);
    assert!(!app.settings().show_reader_header);
    let _ = fs::remove_dir_all(&root);
}
