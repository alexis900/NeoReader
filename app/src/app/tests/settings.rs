use super::*;

#[test]
fn settings_screen_toggles_and_persists() {
    let root = temp_dir("settings");
    let library = root.join("library");
    let data = root.join("data");
    fs::create_dir_all(&library).unwrap();
    copy_sample(&library, "sample.epub");

    let mut app = App::new(AppConfig::new(&library, &data)).unwrap();
    let home = app.render();
    assert!(home.ink_ratio() > 0.001);
    // Home has a Settings button below Biblioteca.
    assert!(app.tap(618, 930));
    assert_eq!(app.screen(), Screen::Settings);
    assert_eq!(app.settings_section(), SettingsSection::General);
    let settings_img = app.render();
    assert!(settings_img.ink_ratio() > 0.001);

    // General: Autoarranque, sleep timeout and suspend now.
    assert!(app.tap(618, 648));
    assert!(!app.settings().autostart);
    assert_eq!(app.settings().sleep_timeout_minutes, 5);
    assert!(app.tap(618, 970));
    assert_eq!(app.settings().sleep_timeout_minutes, 15);
    assert!(app.tap(618, 1094));
    assert!(app.is_sleeping());
    let sleep_img = app.render();
    assert!(sleep_img.ink_ratio() > 0.0001);
    assert!(sleep_img.ink_ratio() < 0.2);
    app.wake();
    assert!(!app.is_sleeping());
    let _ = app.render();

    // Biblioteca is a subpage of General.
    assert!(app.tap(618, 512));
    assert_eq!(app.subpage(), Some(SettingsSubpage::Library));
    let library_section = app.render();
    assert!(library_section.ink_ratio() > 0.001);
    assert!(app.tap(618, 988));
    assert_eq!(app.entries().len(), 1);
    let _ = app.render();
    assert!(app.tap(212, 416));
    assert_eq!(app.subpage(), None);
    let _ = app.render();

    // Sistema: diagnostics refresh, language switch and Información subpage.
    assert!(app.tap(894, 312));
    assert_eq!(app.settings_section(), SettingsSection::System);
    let system_section = app.render();
    assert!(system_section.ink_ratio() > 0.001);
    assert!(app.tap(618, 868));
    assert!(app.diag_status().mem_total_mb > 0 || app.diag_status().uptime_minutes > 0);
    assert_eq!(app.settings().language, Language::Es);
    assert!(app.tap(618, 1012));
    assert_eq!(app.subpage(), Some(SettingsSubpage::Info));
    let info_section = app.render();
    assert!(info_section.ink_ratio() > 0.001);
    assert!(app.tap(212, 416));
    assert_eq!(app.subpage(), None);
    let _ = app.render();
    assert!(app.tap(618, 1316));
    assert_eq!(app.settings().language, Language::En);
    let _ = app.render();

    // Lectura: Texto subpage with profiles, font family, sizes and styles.
    assert!(app.tap(894, 214));
    assert_eq!(app.settings_section(), SettingsSection::Reading);
    let reading = app.render();
    assert!(reading.ink_ratio() > 0.001);
    assert!(app.tap(618, 514));
    assert_eq!(app.subpage(), Some(SettingsSubpage::Text));
    let text_page = app.render();
    assert!(text_page.ink_ratio() > 0.001);
    assert!(app.tap(250, 556)); // Compact profile
    assert_eq!(app.settings().reading_profile, ReadingProfile::Compact);
    assert_eq!(app.settings().font_size, 32.0);
    assert_eq!(app.settings().margin, 48.0);
    assert!((app.settings().line_height - 1.30).abs() < 0.001);
    assert!((app.settings().paragraph_gap - 0.35).abs() < 0.001);
    let _ = app.render();
    assert!(app.tap(618, 556)); // Normal profile
    assert_eq!(app.settings().reading_profile, ReadingProfile::Normal);
    assert_eq!(app.settings().font_size, 38.0);
    assert_eq!(app.settings().margin, 72.0);
    let _ = app.render();
    assert!(app.tap(618, 656)); // Serif family
    assert_eq!(app.settings().font_family, FontFamily::Serif);
    let _ = app.render();
    assert!(app.tap(341, 1434)); // justify on
    assert!(app.settings().justify_text);
    assert!(app.tap(341, 1434)); // justify off
    assert!(!app.settings().justify_text);
    let _ = app.render();
    assert!(app.tap(341, 1434)); // justify on again
    assert!(app.settings().justify_text);
    let _ = app.render();
    assert!(app.tap(895, 1434)); // indent 0 -> 1 em
    assert!((app.settings().paragraph_indent - 1.0).abs() < 0.001);
    assert_eq!(app.settings().reading_profile, ReadingProfile::Custom);
    let _ = app.render();
    // Scroll only the inner content; header/tabs/footer stay fixed.
    assert!(!app.drag(618, 1200));
    assert!(!app.drag(618, 1000));
    assert_eq!(app.scroll_y, 0);
    assert!(app.tap(618, 1000)); // release applies the scroll once
    assert_eq!(app.scroll_y, 176);
    let _ = app.render();
    assert!(app.tap(618, 1356)); // paragraph gap screen y = 1532 - 176
    assert!((app.settings().paragraph_gap - 1.0).abs() < 0.001);
    let _ = app.render();
    // Scroll back to top of the div.
    assert!(!app.drag(618, 900));
    assert!(!app.drag(618, 1200));
    assert!(app.tap(618, 1200));
    assert_eq!(app.scroll_y, 0);
    let _ = app.render();
    assert!(app.tap(1094, 760)); // font size +2
    assert_eq!(app.settings().font_size, 40.0);
    let _ = app.render();
    assert!(app.tap(142, 896)); // side margin -12
    assert_eq!(app.settings().margin, 60.0);
    let _ = app.render();
    assert!(app.tap(1094, 1032)); // top margin +12
    assert_eq!(app.settings().margin_top, 100.0);
    let _ = app.render();
    assert!(app.tap(142, 1168)); // bottom margin -12
    assert_eq!(app.settings().margin_bottom, 84.0);
    let _ = app.render();
    assert!(app.tap(1094, 1304)); // line height +0.1
    assert!((app.settings().line_height - 1.55).abs() < 0.001);
    let _ = app.render();
    assert!(app.tap(212, 416));
    assert_eq!(app.subpage(), None);
    let _ = app.render();

    let light_before = app.light_status().level;
    let light_max = app.light_status().max;
    let light_expected = light_before.saturating_add(2).min(light_max);
    if light_expected != light_before {
        assert!(app.tap(light_slider_x(light_expected, light_max), 942));
        assert_eq!(app.light_status().level, light_expected);
        assert_eq!(app.take_light_change(), Some(light_expected));
    }
    assert!(app.tap(618, 710));
    assert!(app.settings().night_mode);
    let dark = app.render();
    assert_eq!(dark.pixels[0], 0);
    assert!(dark.ink_ratio() > 0.5);
    assert!(app.tap(618, 1098));
    assert!(app.settings().invert_touch_zones);
    let _ = app.render();
    assert!(app.tap(618, 1338));
    assert_eq!(app.subpage(), Some(SettingsSubpage::Display));
    let display_page = app.render();
    assert!(display_page.ink_ratio() > 0.001);
    assert!(app.tap(618, 582));
    assert_eq!(app.settings().refresh_mode, RefreshMode::Full);
    let _ = app.render();
    assert!(app.tap(618, 682));
    assert_eq!(app.settings().full_refresh_every, 16);
    let _ = app.render();
    assert!(app.tap(341, 808)); // reader header off
    assert!(!app.settings().show_reader_header);
    let _ = app.render();
    assert!(app.tap(895, 920)); // status indicators off
    assert!(!app.settings().show_status_indicators);
    let _ = app.render();
    assert!(app.tap(212, 416));
    assert_eq!(app.subpage(), None);
    let _ = app.render();

    // Red: SSH subpage and Wi-Fi subpage.
    assert!(app.tap(341, 312));
    assert_eq!(app.settings_section(), SettingsSection::Network);
    assert_eq!(app.subpage(), None);
    let _ = app.render();
    assert!(app.tap(618, 662));
    assert_eq!(app.subpage(), Some(SettingsSubpage::Ssh));
    let _ = app.render();
    assert!(app.tap(618, 704));
    assert_eq!(app.settings().ssh_mode, SshMode::PublicKey);
    assert_eq!(app.take_ssh_change(), Some(SshMode::PublicKey));
    let _ = app.render();
    assert!(app.tap(618, 818));
    assert_eq!(app.settings().ssh_mode, SshMode::AllowNoPassword);
    assert_eq!(app.take_ssh_change(), Some(SshMode::AllowNoPassword));
    let _ = app.render();
    assert!(app.tap(618, 704));
    assert_eq!(app.settings().ssh_mode, SshMode::PublicKey);
    assert_eq!(app.take_ssh_change(), Some(SshMode::PublicKey));
    let _ = app.render();
    assert!(app.tap(212, 416));
    assert_eq!(app.subpage(), None);
    let _ = app.render();
    assert!(app.tap(618, 514));
    assert_eq!(app.subpage(), Some(SettingsSubpage::Wifi));
    let wifi_before = app.wifi_status().enabled;
    let _ = app.render();
    assert!(app.tap(618, 596));
    assert_ne!(app.wifi_status().enabled, wifi_before);
    assert_eq!(app.take_wifi_change(), Some(!wifi_before));
    drop(app);

    let mut app2 = App::new(AppConfig::new(&library, &data)).unwrap();
    assert_eq!(app2.settings().language, Language::En);
    assert!(app2.settings().night_mode);
    assert!(!app2.settings().autostart);
    assert_eq!(app2.settings().ssh_mode, SshMode::PublicKey);
    assert_eq!(app2.settings().refresh_mode, RefreshMode::Full);
    assert_eq!(app2.settings().full_refresh_every, 16);
    assert!(!app2.settings().show_reader_header);
    assert!(!app2.settings().show_status_indicators);
    assert_eq!(app2.settings().reading_profile, ReadingProfile::Custom);
    assert_eq!(app2.settings().font_family, FontFamily::Serif);
    assert!(app2.settings().justify_text);
    assert!((app2.settings().paragraph_indent - 1.0).abs() < 0.001);
    assert!((app2.settings().paragraph_gap - 1.0).abs() < 0.001);
    assert_eq!(app2.config().layout.font_family, FontFamily::Serif);
    assert!(app2.config().layout.justify_text);
    assert!((app2.config().layout.paragraph_indent - 1.0).abs() < 0.001);
    assert!((app2.config().layout.paragraph_gap - 1.0).abs() < 0.001);
    assert!(data.join("settings.tsv").is_file());
    let saved = fs::read_to_string(data.join("settings.tsv")).unwrap();
    assert!(saved.contains("autostart\t0"));
    assert!(saved.contains("night_mode\t1"));
    assert!(saved.contains("ssh_mode\tpublic_key"));
    assert!(saved.contains("ssh_server\t0"));
    assert!(saved.contains("sleep_timeout\t15"));
    assert!(saved.contains("touch_zones\tinverted"));
    assert!(saved.contains("language\ten"));
    assert!(saved.contains("font_size\t40.0"));
    assert!(saved.contains("margin\t60.0"));
    assert!(saved.contains("margin_top\t100.0"));
    assert!(saved.contains("margin_bottom\t84.0"));
    assert!(saved.contains("line_height\t1.55"));
    assert!(saved.contains("refresh_mode\tfull"));
    assert!(saved.contains("full_refresh_every\t16"));
    assert!(saved.contains("show_reader_header\t0"));
    assert!(saved.contains("show_reader_footer\t1"));
    assert!(saved.contains("show_reader_progress\t1"));
    assert!(saved.contains("show_status_indicators\t0"));
    assert!(saved.contains("sleep_screen\tcurrent"));
    assert!(saved.contains("reading_profile\tcustom"));
    assert!(saved.contains("font_family\tserif"));
    assert!(saved.contains("justify_text\t1"));
    assert!(saved.contains("paragraph_indent\t1.0"));
    assert!(saved.contains("paragraph_gap\t1.00"));

    // Reopen Settings on General and return Home.
    let _ = app2.render();
    assert!(app2.tap(618, 930));
    assert_eq!(app2.screen(), Screen::Settings);
    assert_eq!(app2.settings_section(), SettingsSection::General);
    let _ = app2.render();
    assert!(app2.tap(618, 776));
    assert!(app2.take_exit_request());
    let _ = app2.render();
    assert!(app2.tap(618, 1528));
    assert_eq!(app2.screen(), Screen::Home);
    app2.open_path(&library.join("sample.epub")).unwrap();
    app2.goto_page(2).unwrap();
    let _ = app2.render();
    assert!(app2.tap(1100, 900));
    assert_eq!(app2.reader_state().unwrap().page, 1);
    let _ = app2.render();
    assert!(app2.tap(100, 900));
    assert_eq!(app2.reader_state().unwrap().page, 2);
    let _ = fs::remove_dir_all(&root);
}
