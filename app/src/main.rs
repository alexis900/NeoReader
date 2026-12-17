use std::path::PathBuf;
use std::process;
use std::time::{Duration, Instant};

use neoreader_app::platform::autostart;
use neoreader_app::platform::framebuffer::Framebuffer;
use neoreader_app::platform::input::{EvdevInput, TouchEvent};
use neoreader_app::platform::light;
use neoreader_app::platform::ssh::{self, SshMode};
use neoreader_app::platform::wifi;
use neoreader_app::{scan_library, App, AppConfig, APP_VERSION};
use neoreader_engine::ENGINE_VERSION;

struct Options {
    library: PathBuf,
    data_dir: PathBuf,
    snapshot: Option<PathBuf>,
    open: Option<PathBuf>,
    page: Option<usize>,
    taps: Vec<(i32, i32)>,
    list: bool,
    once: bool,
    fb_dev: PathBuf,
    input_dev: Option<PathBuf>,
    width: Option<u32>,
    height: Option<u32>,
    font_size: Option<f32>,
    ssh_mode: Option<SshMode>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            library: PathBuf::from("/mnt/us/documents"),
            data_dir: PathBuf::from("/mnt/us/neoreader/data"),
            snapshot: None,
            open: None,
            page: None,
            taps: Vec::new(),
            list: false,
            once: false,
            fb_dev: PathBuf::from("/dev/fb0"),
            input_dev: None,
            width: None,
            height: None,
            font_size: None,
            ssh_mode: None,
        }
    }
}

fn usage() -> String {
    format!(
        "neoreader {APP_VERSION} — standalone NeoReader for Kindle (engine {ENGINE_VERSION})

USAGE:
    neoreader [OPTIONS]

OPTIONS:
    --library DIR       Book directory (default: /mnt/us/documents)
    --data-dir DIR      NeoReader private state directory (default: /mnt/us/neoreader/data)
    --snapshot FILE     Render current screen to a PGM file and exit (no framebuffer needed)
    --open FILE         Open a book at startup
    --page N            1-based page to show after --open
    --tap X,Y           Simulate a tap before --snapshot (repeatable)
    --list              List detected library books and exit
    --once              Draw one frame to the framebuffer and exit
    --fb-dev PATH       Framebuffer device (default: /dev/fb0)
    --input-dev PATH    Manual touchscreen evdev override (default: auto-detect)
    --width N           Override layout width
    --height N          Override layout height
    --font-size N       Override body font size
    --ssh-mode MODE     Apply SSH mode (disabled|public-key|no-password) and exit
    --version           Show version
    --help              Show this help
"
    )
}

fn parse_options() -> Result<Options, String> {
    let mut options = Options::default();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        let mut value = || -> Result<String, String> {
            i += 1;
            args.get(i)
                .cloned()
                .ok_or_else(|| format!("missing value for {arg}"))
        };
        match arg.as_str() {
            "--help" | "-h" => {
                print!("{}", usage());
                process::exit(0);
            }
            "--version" | "-V" => {
                println!("neoreader {APP_VERSION}");
                process::exit(0);
            }
            "--library" => options.library = PathBuf::from(value()?),
            "--data-dir" => options.data_dir = PathBuf::from(value()?),
            "--snapshot" => options.snapshot = Some(PathBuf::from(value()?)),
            "--open" => options.open = Some(PathBuf::from(value()?)),
            "--page" => {
                options.page = Some(
                    value()?
                        .parse()
                        .map_err(|_| "invalid --page value".to_string())?,
                )
            }
            "--tap" => {
                let raw = value()?;
                let (x, y) = raw
                    .split_once(',')
                    .ok_or_else(|| "invalid --tap (expected X,Y)".to_string())?;
                let x = x
                    .trim()
                    .parse()
                    .map_err(|_| "invalid --tap X".to_string())?;
                let y = y
                    .trim()
                    .parse()
                    .map_err(|_| "invalid --tap Y".to_string())?;
                options.taps.push((x, y));
            }
            "--list" => options.list = true,
            "--once" => options.once = true,
            "--fb-dev" => options.fb_dev = PathBuf::from(value()?),
            "--input-dev" => options.input_dev = Some(PathBuf::from(value()?)),
            "--width" => {
                options.width = Some(
                    value()?
                        .parse()
                        .map_err(|_| "invalid --width".to_string())?,
                )
            }
            "--height" => {
                options.height = Some(
                    value()?
                        .parse()
                        .map_err(|_| "invalid --height".to_string())?,
                )
            }
            "--font-size" => {
                options.font_size = Some(
                    value()?
                        .parse()
                        .map_err(|_| "invalid --font-size".to_string())?,
                )
            }
            "--ssh-mode" => {
                let raw = value()?;
                options.ssh_mode = Some(SshMode::from_code(&raw).ok_or_else(|| {
                    format!(
                        "invalid --ssh-mode '{raw}' (expected disabled, public-key or no-password)"
                    )
                })?);
            }
            other => return Err(format!("unknown option: {other}")),
        }
        i += 1;
    }
    Ok(options)
}

fn run() -> Result<(), String> {
    let options = parse_options()?;
    if options.list {
        let entries = scan_library(&options.library);
        println!(
            "NeoReader {APP_VERSION} — {} libros en {}",
            entries.len(),
            options.library.display()
        );
        for entry in entries {
            println!("{}\t{}", entry.title, entry.path.display());
        }
        return Ok(());
    }

    let mut config = AppConfig::new(options.library, options.data_dir);
    if let Some(width) = options.width {
        config.layout.page_width = width;
    }
    if let Some(height) = options.height {
        config.layout.page_height = height;
    }
    if let Some(size) = options.font_size {
        config.layout.body_size = size;
    }

    let mut app = App::new(config)?;
    if let Some(mode) = options.ssh_mode {
        app.set_ssh_mode(mode);
        let result = ssh::apply(mode);
        app.handle_ssh_result(mode, result.clone());
        if let Err(err) = result {
            return Err(format!("SSH {}: {err}", mode.code()));
        }
        let status = app.ssh_status();
        println!(
            "ssh mode={} active={} listening={} pid={}",
            mode.code(),
            status.active(),
            status.listening,
            status.pid.unwrap_or(0)
        );
        return Ok(());
    }
    let _ = app.render();
    if let Some(open) = &options.open {
        app.open_path(open)?;
        let _ = app.render();
    }
    if let Some(page) = options.page {
        if app.reader_state().is_none() {
            return Err("--page requires --open or a previously opened book".into());
        }
        app.goto_page(page)?;
        let _ = app.render();
    }
    for (x, y) in options.taps {
        app.tap(x, y);
        let _ = app.render();
    }

    if let Some(snapshot) = options.snapshot {
        let bitmap = app.render();
        bitmap
            .write_pgm(&snapshot)
            .map_err(|err| format!("write {}: {err}", snapshot.display()))?;
        println!(
            "snapshot {:?} {}x{} ink {:.2}%",
            app.screen(),
            bitmap.width,
            bitmap.height,
            bitmap.ink_ratio() * 100.0
        );
        return Ok(());
    }

    let mut framebuffer = Framebuffer::open(&options.fb_dev)?;
    let (width, height) = framebuffer.dimensions();
    let mut input = match &options.input_dev {
        Some(path) => EvdevInput::open(path, width as i32, height as i32)?,
        None => EvdevInput::open_auto(width as i32, height as i32)?,
    };
    eprintln!(
        "NeoReader {APP_VERSION} standalone: framebuffer {width}x{height}, input {}, library {}",
        input.device_path().display(),
        app.config().library_dir.display()
    );
    if !options.once {
        if let Err(err) = autostart::apply(app.settings().autostart) {
            eprintln!("warning: autostart: {err}");
        }
        let ssh_mode = app.settings().ssh_mode;
        let ssh_result = ssh::apply(ssh_mode);
        if let Err(err) = &ssh_result {
            eprintln!("warning: SSH server: {err}");
        }
        app.handle_ssh_result(ssh_mode, ssh_result);
    }
    let mut last_activity = Instant::now();
    let mut sleep_light_off = false;
    let mut needs_render = true;
    loop {
        if app.is_sleeping() {
            let bitmap = app.render();
            framebuffer.present(&bitmap, app.last_refresh_full())?;
            if options.once {
                return Ok(());
            }
            if !sleep_light_off {
                if let Err(err) = light::set_level(0) {
                    eprintln!("warning: frontlight sleep: {err}");
                }
                sleep_light_off = true;
            }
            let _ = input.wait_tap()?;
            app.wake();
            app.refresh_diag();
            app.refresh_wifi();
            app.refresh_ssh_status();
            if sleep_light_off {
                let level = app.light_status().level;
                if let Err(err) = light::set_level(level) {
                    eprintln!("warning: frontlight wake: {err}");
                }
                sleep_light_off = false;
            }
            last_activity = Instant::now();
            needs_render = true;
            continue;
        }
        if needs_render {
            let bitmap = app.render();
            framebuffer.present(&bitmap, app.last_refresh_full())?;
            if options.once {
                return Ok(());
            }
            needs_render = false;
        }
        let timeout_minutes = app.settings().sleep_timeout_minutes;
        let event: Option<TouchEvent> = if timeout_minutes == 0 {
            input.wait_touch_timeout(-1)?
        } else {
            let total = Duration::from_secs(timeout_minutes as u64 * 60);
            let remaining = total.saturating_sub(last_activity.elapsed());
            let ms = remaining.as_millis().min(i32::MAX as u128) as i32;
            if ms == 0 {
                None
            } else {
                input.wait_touch_timeout(ms.max(1))?
            }
        };
        let Some(event) = event else {
            app.enter_sleep();
            needs_render = true;
            continue;
        };
        last_activity = Instant::now();
        match event {
            TouchEvent::Move(x, y) => {
                if app.drag(x, y) {
                    if let Some(level) = app.take_light_change() {
                        if let Err(err) = light::set_level(level) {
                            eprintln!("warning: frontlight: {err}");
                        }
                        app.refresh_light();
                    }
                    needs_render = true;
                }
            }
            TouchEvent::Tap(x, y) => {
                let autostart_before = app.settings().autostart;
                app.tap(x, y);
                app.refresh_diag();
                app.refresh_wifi();
                app.refresh_ssh_status();
                if app.settings().autostart != autostart_before {
                    if let Err(err) = autostart::apply(app.settings().autostart) {
                        eprintln!("warning: autostart: {err}");
                    }
                }
                if let Some(mode) = app.take_ssh_change() {
                    let result = ssh::apply(mode);
                    if let Err(err) = &result {
                        eprintln!("warning: SSH server: {err}");
                    }
                    app.handle_ssh_result(mode, result);
                }
                if let Some(level) = app.take_light_change() {
                    if let Err(err) = light::set_level(level) {
                        eprintln!("warning: frontlight: {err}");
                    }
                    app.refresh_light();
                }
                if let Some(enabled) = app.take_wifi_change() {
                    if let Err(err) = wifi::set_enabled(enabled) {
                        eprintln!("warning: Wi-Fi: {err}");
                    }
                    app.refresh_wifi();
                }
                if let Some(request) = app.take_wifi_connect_request() {
                    let result = wifi::connect(
                        &request.ssid,
                        request.password.as_deref(),
                        request.open,
                        request.known,
                        &request.key_mgmt,
                    );
                    app.handle_wifi_connect_result(&request.ssid, result);
                }
                if let Some(request) = app.take_wifi_forget_request() {
                    let result = wifi::forget_network(request.netid);
                    app.handle_wifi_forget_result(&request.ssid, result);
                }
                if app.take_exit_request() {
                    return Ok(());
                }
                needs_render = true;
            }
        }
    }
}

fn main() {
    if let Err(err) = run() {
        eprintln!("error: {err}");
        process::exit(1);
    }
}
