use super::*;

#[test]
fn quick_settings_panel_controls_and_persistence() {
    let root = temp_dir("quick");
    let library = root.join("library");
    let data = root.join("data");
    fs::create_dir_all(&library).unwrap();
    copy_sample(&library, "sample.epub");
    let mut app = App::new(AppConfig::new(&library, &data)).unwrap();
    app.open_path(&library.join("sample.epub")).unwrap();
    let _ = app.render();
    assert!(app.tap(1020, 44));
    assert!(app.quick_settings_open());
    let panel = app.render();
    assert!(panel.ink_ratio() > 0.001);

    let before_level = app.light_status().level;
    let max = app.light_status().max;
    let expected = before_level.saturating_add(4).min(max);
    if expected != before_level {
        assert!(app.drag(light_slider_x(expected, max), 308));
        assert_eq!(app.light_status().level, expected);
        assert_eq!(app.take_light_change(), Some(expected));
        let _ = app.render();
        assert!(!app.last_refresh_full(), "slider drag uses partial refresh");
        let previous = expected;
        let next = if previous > 0 { previous - 1 } else { 1 };
        assert!(app.tap(light_slider_x(next, max), 308));
        assert_eq!(app.light_status().level, next);
        assert_eq!(app.take_light_change(), Some(next));
        let _ = app.render();
    }

    assert!(app.tap(341, 502));
    assert!(app.settings().night_mode);
    let dark = app.render();
    assert_eq!(dark.pixels[0], 0);
    assert!(app.tap(341, 502));
    assert!(!app.settings().night_mode);
    let _ = app.render();

    assert!(app.tap(895, 502));
    assert_eq!(app.settings().refresh_mode, RefreshMode::Full);
    let _ = app.render();

    assert!(app.tap(312, 702));
    assert_eq!(app.settings().reading_profile, ReadingProfile::Large);
    assert_eq!(app.settings().font_size, 46.0);
    assert_eq!(app.settings().margin, 84.0);
    assert!((app.settings().line_height - 1.60).abs() < 0.001);
    let _ = app.render();
    assert!(app.tap(638, 702));
    assert_eq!(app.settings().font_size, 44.0);
    assert_eq!(app.settings().reading_profile, ReadingProfile::Custom);
    let _ = app.render();
    assert!(app.tap(1094, 702));
    assert_eq!(app.settings().font_size, 46.0);
    let _ = app.render();

    let wifi_before = app.wifi_status().enabled;
    assert!(app.tap(341, 902));
    assert_ne!(app.wifi_status().enabled, wifi_before);
    assert_eq!(app.take_wifi_change(), Some(!wifi_before));
    let _ = app.render();
    let wifi_after = app.wifi_status().enabled;
    assert!(app.tap(617, 902)); // Modo avión toggle
    assert_ne!(app.wifi_status().enabled, wifi_after);
    assert_eq!(app.take_wifi_change(), Some(!wifi_after));
    let _ = app.render();
    assert!(app.tap(895, 902));
    assert_eq!(app.settings().ssh_mode, SshMode::PublicKey);
    assert_eq!(app.take_ssh_change(), Some(SshMode::PublicKey));
    let _ = app.render();

    assert!(app.tap(618, 1102));
    assert!(app.is_sleeping());
    let sleep_screen = app.render();
    assert!(sleep_screen.ink_ratio() > 0.0001);
    app.wake();
    app.refresh_diag();
    let _ = app.render();
    assert!(app.quick_settings_open());
    assert!(app.tap(618, 1528));
    assert!(!app.quick_settings_open());
    assert_eq!(app.screen(), Screen::Reader);
    assert_eq!(app.reader_state().unwrap().page, 1);
    let _ = app.render();
    drop(app);

    let app2 = App::new(AppConfig::new(&library, &data)).unwrap();
    assert_eq!(app2.settings().ssh_mode, SshMode::PublicKey);
    assert_eq!(app2.settings().refresh_mode, RefreshMode::Full);
    assert_eq!(app2.settings().reading_profile, ReadingProfile::Custom);
    assert_eq!(app2.settings().font_size, 46.0);
    let saved = fs::read_to_string(data.join("settings.tsv")).unwrap();
    assert!(saved.contains("ssh_mode\tpublic_key"));
    assert!(saved.contains("ssh_server\t0"));
    assert!(saved.contains("refresh_mode\tfull"));
    assert!(saved.contains("font_size\t46.0"));
    assert!(saved.contains("reading_profile\tcustom"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn reader_free_selection_notes_and_list() {
    let root = temp_dir("notes");
    let library = root.join("library");
    let data = root.join("data");
    fs::create_dir_all(&library).unwrap();
    copy_sample(&library, "sample.epub");
    let path = library.join("sample.epub");
    let mut app = App::new(AppConfig::new(&library, &data)).unwrap();
    app.open_path(&path).unwrap();
    let _ = app.render();
    assert!(app.tap(817, 1600)); // highlight mode
    let _ = app.render();
    let (x1, x2, y) = {
        let reader = app.reader_state().unwrap();
        let config = &reader.document.config;
        let line = reader
            .document
            .pages
            .iter()
            .flat_map(|page| page.lines.iter())
            .find(|line| {
                line.glyphs.len() >= 16 && reader.book.blocks[line.block_index].text.contains(' ')
            })
            .unwrap();
        let x1 = (config.margin_left + line.glyphs[2].x + 4.0) as i32;
        let x2 = (config.margin_left + line.glyphs[13].x + 4.0) as i32;
        let y = (config.margin_top + line.baseline - 8.0) as i32;
        (x1, x2, y)
    };
    assert!(app.drag(x1, y));
    assert!(app.selection_preview.is_some());
    assert!(app.drag(x2, y));
    let preview = app.selection_preview.unwrap();
    assert!(preview.char_end > preview.char_start);
    let _ = app.render();
    assert!(app.tap(x2, y)); // release selection
    assert_eq!(app.highlights_for(&path).len(), 1);
    let range = app.highlights_for(&path)[0].clone();
    assert!(range.char_end - range.char_start > 3);
    assert!(app.tap(817, 1600)); // leave highlight mode
    let _ = app.render();

    assert!(app.tap(1045, 1600)); // notes list
    assert!(app.notes_open);
    let notes_img = app.render();
    assert!(notes_img.ink_ratio() > 0.001);
    // Edit note button in first row.
    assert!(app.tap(1076, 304));
    assert!(app.note_edit_index.is_some());
    let editor = app.render();
    assert!(editor.ink_ratio() > 0.001);
    // Type "ok" using the on-screen keyboard.
    assert!(app.tap(1003, 952)); // o
    assert!(app.tap(893, 1064)); // k
    assert_eq!(app.note_buffer, "ok");
    let _ = app.render();
    assert!(app.tap(1074, 1288)); // save note
    assert!(app.note_edit_index.is_none());
    assert!(app.notes_open);
    assert_eq!(app.highlights_for(&path)[0].note, "ok");
    let saved_with_note = fs::read_to_string(data.join("highlights.tsv")).unwrap();
    assert!(saved_with_note.trim_end().ends_with("\tok"));
    let _ = app.render();

    // Jump to highlight from the notes list.
    assert!(app.tap(618, 342));
    assert!(!app.notes_open);
    assert_eq!(app.screen(), Screen::Reader);
    assert!(app.search_highlight.is_some());
    let _ = app.render();

    assert!(app.tap(1045, 1600)); // reopen notes
    let _ = app.render();
    assert!(app.tap(1076, 382)); // remove highlight
    assert!(app.highlights_for(&path).is_empty());
    let _ = app.render();
    assert!(app.tap(172, 52)); // close notes
    assert!(!app.notes_open);
    drop(app);

    // Persisted note format is reloaded and legacy block highlights load too.
    let app2 = App::new(AppConfig::new(&library, &data)).unwrap();
    assert!(app2.highlights_for(&path).is_empty());
    let saved = fs::read_to_string(data.join("highlights.tsv")).unwrap();
    assert!(!saved.contains("sample.epub"));

    // Legacy block highlights still load as whole-block ranges.
    let legacy_data = root.join("legacy");
    fs::create_dir_all(&legacy_data).unwrap();
    fs::write(
        legacy_data.join("highlights.tsv"),
        format!("{}\t0\n", path.display()),
    )
    .unwrap();
    let legacy = App::new(AppConfig::new(&library, &legacy_data)).unwrap();
    let loaded = legacy.highlights_for(&path);
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].block_index, 0);
    assert_eq!(loaded[0].char_end, usize::MAX);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn wifi_networks_selection_password_and_results() {
    let root = temp_dir("wifi");
    let library = root.join("library");
    let data = root.join("data");
    fs::create_dir_all(&library).unwrap();
    let mut app = App::new(AppConfig::new(&library, &data)).unwrap();
    app.screen = Screen::Settings;
    app.settings_section = SettingsSection::Network;
    app.subpage = Some(SettingsSubpage::WifiNetworks);
    app.wifi_status.enabled = true;
    app.wifi_status.connected = true;
    app.wifi_status.ssid = Some("MiRed".into());
    app.wifi_networks = vec![
        WifiNetwork {
            ssid: "MiRed".into(),
            signal: 5,
            max_signal: 5,
            secured: true,
            known: true,
            netid: Some(4),
            key_mgmt: "WPA2 PSK".into(),
            in_range: true,
        },
        WifiNetwork {
            ssid: "Casa".into(),
            signal: 4,
            max_signal: 5,
            secured: true,
            known: false,
            netid: None,
            key_mgmt: "WPA2 PSK".into(),
            in_range: true,
        },
        WifiNetwork {
            ssid: "Bar".into(),
            signal: 3,
            max_signal: 5,
            secured: false,
            known: false,
            netid: None,
            key_mgmt: String::new(),
            in_range: true,
        },
    ];
    let screen = app.render();
    assert!(screen.ink_ratio() > 0.001);

    // Known network: connect directly with cmConnect.
    assert!(app.tap(618, 620));
    let request = app.take_wifi_connect_request().unwrap();
    assert_eq!(request.ssid, "MiRed");
    assert!(request.known);
    assert!(request.password.is_none());
    app.handle_wifi_connect_result("MiRed", Ok(()));
    assert_eq!(app.subpage(), Some(SettingsSubpage::Wifi));
    app.wifi_status.enabled = true; // host snapshot has no real wifid
    let _ = app.render();

    // Secured unknown network: password screen, short password rejected.
    app.subpage = Some(SettingsSubpage::WifiNetworks);
    let _ = app.render();
    assert!(app.tap(618, 766));
    assert_eq!(app.subpage(), Some(SettingsSubpage::WifiPassword));
    let password_screen = app.render();
    assert!(password_screen.ink_ratio() > 0.001);
    app.wifi_password = "abc".into();
    let _ = app.render();
    assert!(app.tap(1074, 1288)); // connect with too-short password
    assert!(app.take_wifi_connect_request().is_none());
    assert!(app.wifi_message().is_some());

    app.wifi_password = "secreto123".into();
    let _ = app.render();
    assert!(app.tap(1074, 1288));
    let request = app.take_wifi_connect_request().unwrap();
    assert_eq!(request.ssid, "Casa");
    assert_eq!(request.password.as_deref(), Some("secreto123"));
    assert!(!request.open && !request.known);
    app.handle_wifi_connect_result("Casa", Err("timeout simulado".into()));
    assert_eq!(app.subpage(), Some(SettingsSubpage::WifiPassword));
    assert!(app
        .wifi_message()
        .is_some_and(|message| message.contains("timeout simulado")));
    let _ = app.render();

    // Back to network list and connect an open network.
    assert!(app.tap(222, 416));
    assert_eq!(app.subpage(), Some(SettingsSubpage::WifiNetworks));
    app.wifi_status.enabled = true;
    let _ = app.render();
    assert!(app.tap(618, 912));
    let request = app.take_wifi_connect_request().unwrap();
    assert_eq!(request.ssid, "Bar");
    assert!(request.password.is_none());
    assert!(request.open);
    assert!(!request.known);
    app.handle_wifi_connect_result("Bar", Ok(()));
    assert_eq!(app.subpage(), Some(SettingsSubpage::Wifi));

    // Known network: tap its Olvidar button without selecting/connecting it.
    app.subpage = Some(SettingsSubpage::WifiNetworks);
    app.wifi_status.enabled = true;
    app.wifi_networks = vec![WifiNetwork {
        ssid: "MiRed".into(),
        signal: 5,
        max_signal: 5,
        secured: true,
        known: true,
        netid: Some(4),
        key_mgmt: "WPA2 PSK".into(),
        in_range: true,
    }];
    let _ = app.render();
    assert!(app.tap(1034, 620));
    let forget = app.take_wifi_forget_request().unwrap();
    assert_eq!(forget.netid, 4);
    assert_eq!(forget.ssid, "MiRed");
    app.handle_wifi_forget_result("MiRed", Err("fail".into()));
    assert!(app.wifi_message().is_some());
    assert!(app.tap(1034, 620));
    let forget = app.take_wifi_forget_request().unwrap();
    assert_eq!(forget.netid, 4);
    app.handle_wifi_forget_result("MiRed", Ok(()));
    assert!(app.wifi_message().unwrap().contains("MiRed"));

    // Wi-Fi disabled shows the off hint and enable button.
    app.subpage = Some(SettingsSubpage::WifiNetworks);
    app.wifi_status.enabled = false;
    app.wifi_networks.clear();
    let disabled = app.render();
    assert!(disabled.ink_ratio() > 0.001);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn wifi_networks_shows_saved_out_of_range() {
    let root = temp_dir("wifi-saved");
    let library = root.join("library");
    let data = root.join("data");
    fs::create_dir_all(&library).unwrap();
    let mut app = App::new(AppConfig::new(&library, &data)).unwrap();
    app.screen = Screen::Settings;
    app.settings_section = SettingsSection::Network;
    app.subpage = Some(SettingsSubpage::WifiNetworks);
    app.wifi_status.enabled = true;
    app.wifi_networks = vec![WifiNetwork {
        ssid: "Guardada".into(),
        signal: 0,
        max_signal: 5,
        secured: true,
        known: true,
        netid: Some(7),
        key_mgmt: String::new(),
        in_range: false,
    }];
    let screen = app.render();
    assert!(screen.ink_ratio() > 0.001);
    assert!(app.tap(1034, 620));
    let forget = app.take_wifi_forget_request().unwrap();
    assert_eq!(forget.netid, 7);
    assert_eq!(forget.ssid, "Guardada");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn ssh_modes_warning_and_legacy_migration() {
    let root = temp_dir("ssh-modes");
    let library = root.join("library");
    let data = root.join("data");
    fs::create_dir_all(&library).unwrap();
    let mut app = App::new(AppConfig::new(&library, &data)).unwrap();
    assert_eq!(app.settings().ssh_mode, SshMode::Disabled);
    assert!(!app.ssh_status().active());
    app.screen = Screen::Settings;
    app.settings_section = SettingsSection::Network;
    app.subpage = Some(SettingsSubpage::Ssh);
    let screen = app.render();
    assert!(screen.ink_ratio() > 0.001);
    assert!(app.tap(618, 818)); // explicit no-password option
    assert_eq!(app.settings().ssh_mode, SshMode::AllowNoPassword);
    assert_eq!(app.take_ssh_change(), Some(SshMode::AllowNoPassword));
    let warning = app.render();
    assert!(warning.ink_ratio() > 0.001);
    app.handle_ssh_result(SshMode::AllowNoPassword, Err("simulated failure".into()));
    assert!(app.ssh_message().is_some());
    let failed = app.render();
    assert!(failed.ink_ratio() > 0.001);
    app.ssh_status = SshStatus {
        listening: false,
        pid: Some(99),
        running_mode: Some(SshMode::AllowNoPassword),
    };
    assert!(!app.ssh_status().active());
    drop(app);

    // Legacy 0.12.0 `ssh_server=1` must not auto-enable no-password SSH.
    fs::write(data.join("settings.tsv"), "ssh_server\t1\nlanguage\ten\n").unwrap();
    let app3 = App::new(AppConfig::new(&library, &data)).unwrap();
    assert_eq!(app3.settings().ssh_mode, SshMode::Disabled);
    assert!(!app3.settings().ssh_mode.enabled());
    let _ = fs::remove_dir_all(&root);
}
