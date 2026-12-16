//! Standalone NeoReader application UI (v0.2.0).
//!
//! Independent from KOReader: own screen state, own library scan, own
//! persistence, own UI painted with `neoreader-engine` primitives.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use neoreader_engine::{open_book, Bitmap, Book, Engine, LayoutConfig, PagedBook};

pub mod platform;

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub library_dir: PathBuf,
    pub data_dir: PathBuf,
    pub layout: LayoutConfig,
}

impl AppConfig {
    pub fn new(library_dir: impl Into<PathBuf>, data_dir: impl Into<PathBuf>) -> Self {
        Self {
            library_dir: library_dir.into(),
            data_dir: data_dir.into(),
            layout: LayoutConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Home,
    Library,
    Reader,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibraryEntry {
    pub path: PathBuf,
    pub title: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Rect {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

impl Rect {
    fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
}

#[derive(Debug, Clone)]
enum Action {
    OpenPath(PathBuf),
    OpenLibrary,
    OpenEntry(usize),
    LibraryPage(usize),
    BackHome,
    BackLibrary,
    PrevPage,
    NextPage,
}

#[derive(Debug, Clone)]
struct HitTarget {
    rect: Rect,
    action: Action,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProgressRecord {
    pub page: usize,
    pub total_pages: usize,
}

#[derive(Debug, Clone)]
pub struct ReaderState {
    pub path: PathBuf,
    pub book: Book,
    pub document: PagedBook,
    pub page: usize,
}

pub struct App {
    config: AppConfig,
    engine: Engine,
    screen: Screen,
    entries: Vec<LibraryEntry>,
    progress: HashMap<String, ProgressRecord>,
    last_read: Option<PathBuf>,
    reader: Option<ReaderState>,
    library_page: usize,
    hit_targets: Vec<HitTarget>,
    pub message: Option<String>,
}

const MARGIN: i32 = 72;
const PAGE_W: i32 = 1236;
const PAGE_H: i32 = 1648;
const LIBRARY_PER_PAGE: usize = 6;

impl App {
    pub fn new(config: AppConfig) -> Result<Self, String> {
        config
            .layout
            .validate()
            .map_err(|err| format!("invalid layout: {err}"))?;
        let engine = Engine::new().map_err(|err| err.to_string())?;
        let entries = scan_library(&config.library_dir);
        let (progress, last_read) = load_state(&config.data_dir);
        Ok(Self {
            config,
            engine,
            screen: Screen::Home,
            entries,
            progress,
            last_read,
            reader: None,
            library_page: 0,
            hit_targets: Vec::new(),
            message: None,
        })
    }

    pub fn screen(&self) -> Screen {
        self.screen
    }

    pub fn entries(&self) -> &[LibraryEntry] {
        &self.entries
    }

    pub fn progress_for(&self, path: &Path) -> Option<ProgressRecord> {
        self.progress
            .get(&path.to_string_lossy().to_string())
            .copied()
    }

    pub fn reader_state(&self) -> Option<&ReaderState> {
        self.reader.as_ref()
    }

    pub fn last_read(&self) -> Option<&Path> {
        self.last_read.as_deref()
    }

    pub fn config(&self) -> &AppConfig {
        &self.config
    }

    pub fn open_path(&mut self, path: &Path) -> Result<(), String> {
        let index = self
            .entries
            .iter()
            .position(|entry| entry.path == path)
            .unwrap_or_else(|| {
                self.entries.push(LibraryEntry {
                    path: path.to_path_buf(),
                    title: file_title(path),
                });
                self.entries.len() - 1
            });
        self.open_entry(index)
    }

    pub fn open_entry(&mut self, index: usize) -> Result<(), String> {
        let entry = self
            .entries
            .get(index)
            .cloned()
            .ok_or_else(|| format!("entry {index} not found"))?;
        let book = match open_book(&entry.path) {
            Ok(book) => book,
            Err(err) => {
                let msg = format!("No se pudo abrir {}: {err}", entry.path.display());
                self.message = Some(msg.clone());
                return Err(msg);
            }
        };
        let document = self
            .engine
            .paginate(&book, &self.config.layout)
            .map_err(|err| err.to_string())?;
        let key = entry.path.to_string_lossy().to_string();
        let total = document.page_count();
        let page = self
            .progress
            .get(&key)
            .map(|record| record.page)
            .unwrap_or(1)
            .clamp(1, total);
        self.reader = Some(ReaderState {
            path: entry.path.clone(),
            book,
            document,
            page,
        });
        self.last_read = Some(entry.path.clone());
        self.progress.insert(
            key,
            ProgressRecord {
                page,
                total_pages: total,
            },
        );
        self.screen = Screen::Reader;
        self.message = None;
        let _ = self.save_state();
        Ok(())
    }

    pub fn goto_page(&mut self, page: usize) -> Result<(), String> {
        let Some(reader) = self.reader.as_mut() else {
            return Err("no book is open".into());
        };
        let total = reader.document.page_count();
        reader.page = page.clamp(1, total);
        let key = reader.path.to_string_lossy().to_string();
        self.progress.insert(
            key,
            ProgressRecord {
                page: reader.page,
                total_pages: total,
            },
        );
        let _ = self.save_state();
        Ok(())
    }

    fn set_page(&mut self, page: usize) {
        let Some(reader) = self.reader.as_mut() else {
            return;
        };
        let total = reader.document.page_count();
        let new_page = page.clamp(1, total);
        if new_page == reader.page {
            return;
        }
        reader.page = new_page;
        let key = reader.path.to_string_lossy().to_string();
        self.progress.insert(
            key,
            ProgressRecord {
                page: new_page,
                total_pages: total,
            },
        );
        let _ = self.save_state();
    }

    fn save_state(&self) -> std::io::Result<()> {
        fs::create_dir_all(&self.config.data_dir)?;
        let mut entries: Vec<_> = self.progress.iter().collect();
        entries.sort_by(|a, b| a.0.cmp(b.0));
        let mut out = String::new();
        for (path, record) in entries {
            out.push_str(&format!(
                "{}\t{}\t{}\n",
                path, record.page, record.total_pages
            ));
        }
        fs::write(self.config.data_dir.join("progress.tsv"), out)?;
        if let Some(last) = &self.last_read {
            fs::write(
                self.config.data_dir.join("last_read.txt"),
                last.to_string_lossy().as_bytes(),
            )?;
        }
        Ok(())
    }

    /// Handle a tap in screen coordinates. Returns true if the UI changed.
    pub fn tap(&mut self, x: i32, y: i32) -> bool {
        let Some(target) = self
            .hit_targets
            .iter()
            .rev()
            .find(|target| target.rect.contains(x, y))
            .cloned()
        else {
            return false;
        };
        match target.action {
            Action::OpenPath(path) => {
                let before = self.screen;
                let _ = self.open_path(&path);
                self.screen != before || self.reader.is_some()
            }
            Action::OpenLibrary => {
                self.screen = Screen::Library;
                self.library_page = 0;
                true
            }
            Action::OpenEntry(index) => {
                let before = self.screen;
                let _ = self.open_entry(index);
                self.screen != before || self.reader.is_some()
            }
            Action::LibraryPage(page) => {
                self.library_page = page;
                true
            }
            Action::BackHome => {
                self.screen = Screen::Home;
                true
            }
            Action::BackLibrary => {
                self.screen = Screen::Library;
                true
            }
            Action::PrevPage => {
                let Some(reader) = self.reader.as_ref() else {
                    return false;
                };
                if reader.page <= 1 {
                    return false;
                }
                let target = reader.page - 1;
                self.set_page(target);
                true
            }
            Action::NextPage => {
                let Some(reader) = self.reader.as_ref() else {
                    return false;
                };
                if reader.page >= reader.document.page_count() {
                    return false;
                }
                let target = reader.page + 1;
                self.set_page(target);
                true
            }
        }
    }

    pub fn render(&mut self) -> Bitmap {
        let mut targets = Vec::new();
        let bitmap = match self.screen {
            Screen::Home => self.render_home(&mut targets),
            Screen::Library => self.render_library(&mut targets),
            Screen::Reader => self.render_reader(&mut targets),
        };
        self.hit_targets = targets;
        bitmap
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_text(
        &self,
        bitmap: &mut Bitmap,
        text: &str,
        x: i32,
        baseline: i32,
        size: f32,
        bold: bool,
        fg: u8,
    ) -> f32 {
        self.engine
            .draw_text(bitmap, text, x as f32, baseline as f32, size, bold, fg)
    }

    fn draw_text_centered(
        &self,
        bitmap: &mut Bitmap,
        text: &str,
        rect: Rect,
        size: f32,
        bold: bool,
        fg: u8,
    ) {
        let width = self.engine.measure_text(text, size, bold);
        let x = rect.x as f32 + (rect.w as f32 - width) / 2.0;
        let baseline = rect.y as f32 + rect.h as f32 / 2.0 + size * 0.34;
        self.engine
            .draw_text(bitmap, text, x, baseline, size, bold, fg);
    }

    fn draw_frame(&self, bitmap: &mut Bitmap, rect: Rect, thickness: i32, value: u8) {
        bitmap.fill_rect(rect.x, rect.y, rect.w as u32, thickness as u32, value);
        bitmap.fill_rect(
            rect.x,
            rect.y + rect.h - thickness,
            rect.w as u32,
            thickness as u32,
            value,
        );
        bitmap.fill_rect(rect.x, rect.y, thickness as u32, rect.h as u32, value);
        bitmap.fill_rect(
            rect.x + rect.w - thickness,
            rect.y,
            thickness as u32,
            rect.h as u32,
            value,
        );
    }

    fn draw_button(
        &self,
        bitmap: &mut Bitmap,
        rect: Rect,
        label: &str,
        action: Action,
        targets: &mut Vec<HitTarget>,
    ) {
        self.draw_frame(bitmap, rect, 2, 0);
        self.draw_text_centered(bitmap, label, rect, 24.0, true, 0);
        targets.push(HitTarget { rect, action });
    }

    fn truncate_text(&self, text: &str, max_width: f32, size: f32, bold: bool) -> String {
        if self.engine.measure_text(text, size, bold) <= max_width {
            return text.to_string();
        }
        let mut out = String::new();
        for ch in text.chars() {
            let candidate = format!("{out}{ch}…");
            if self.engine.measure_text(&candidate, size, bold) > max_width {
                break;
            }
            out.push(ch);
        }
        if out.is_empty() {
            "…".to_string()
        } else {
            out.push('…');
            out
        }
    }

    fn render_home(&self, targets: &mut Vec<HitTarget>) -> Bitmap {
        let mut bmp = Bitmap::new(PAGE_W as u32, PAGE_H as u32, 255);
        let content_w = PAGE_W - 2 * MARGIN;
        self.draw_text(&mut bmp, "NeoReader", MARGIN, 112, 52.0, true, 0);
        self.draw_text(
            &mut bmp,
            &format!("Motor Rust {APP_VERSION} · sin KOReader"),
            MARGIN,
            158,
            24.0,
            false,
            0,
        );
        bmp.fill_rect(MARGIN, 186, content_w as u32, 2, 0);

        if let Some(last_path) = &self.last_read {
            if last_path.is_file() {
                let total = self
                    .progress_for(last_path)
                    .map(|record| record.total_pages)
                    .unwrap_or(1);
                let page = self
                    .progress_for(last_path)
                    .map(|record| record.page)
                    .unwrap_or(1)
                    .min(total.max(1));
                let percent = percent(page, total);
                self.draw_text(&mut bmp, "CONTINUAR LEYENDO", MARGIN, 244, 20.0, true, 0);
                let card = Rect {
                    x: MARGIN,
                    y: 270,
                    w: content_w,
                    h: 300,
                };
                self.draw_frame(&mut bmp, card, 2, 0);
                let title = file_title(last_path);
                let title = self.truncate_text(&title, (content_w - 70) as f32, 32.0, true);
                self.draw_text(&mut bmp, &title, card.x + 32, card.y + 78, 32.0, true, 0);
                self.draw_text(
                    &mut bmp,
                    &format!("Página {page} de {total} · {percent}%"),
                    card.x + 32,
                    card.y + 126,
                    22.0,
                    false,
                    0,
                );
                let open_rect = Rect {
                    x: card.x + 40,
                    y: card.y + 188,
                    w: card.w - 80,
                    h: 76,
                };
                self.draw_button(
                    &mut bmp,
                    open_rect,
                    "Abrir",
                    Action::OpenPath(last_path.clone()),
                    targets,
                );
            }
        }
        if self
            .last_read
            .as_ref()
            .map(|p| !p.is_file())
            .unwrap_or(true)
        {
            self.draw_text(
                &mut bmp,
                "Todavía no hay lecturas recientes.",
                MARGIN,
                280,
                26.0,
                false,
                0,
            );
        }

        if let Some(message) = &self.message {
            let text = self.truncate_text(message, content_w as f32, 20.0, false);
            self.draw_text(&mut bmp, &text, MARGIN, 620, 20.0, false, 0);
        }

        self.draw_text(&mut bmp, "BIBLIOTECA", MARGIN, 720, 20.0, true, 0);
        let library_rect = Rect {
            x: MARGIN,
            y: 750,
            w: content_w,
            h: 104,
        };
        self.draw_button(
            &mut bmp,
            library_rect,
            &format!("Biblioteca ({} libros)", self.entries.len()),
            Action::OpenLibrary,
            targets,
        );

        let footer = format!("NeoReader {APP_VERSION} · {PAGE_W}x{PAGE_H} · librería propia");
        self.draw_text(&mut bmp, &footer, MARGIN, PAGE_H - 56, 18.0, false, 0);
        bmp
    }

    fn render_library(&self, targets: &mut Vec<HitTarget>) -> Bitmap {
        let mut bmp = Bitmap::new(PAGE_W as u32, PAGE_H as u32, 255);
        let content_w = PAGE_W - 2 * MARGIN;
        self.draw_text(&mut bmp, "Biblioteca", MARGIN, 104, 46.0, true, 0);
        let subtitle = format!(
            "{} libros · {}",
            self.entries.len(),
            self.config.library_dir.display()
        );
        let subtitle = self.truncate_text(&subtitle, (content_w - 280) as f32, 20.0, false);
        self.draw_text(&mut bmp, &subtitle, MARGIN, 146, 20.0, false, 0);
        let home_rect = Rect {
            x: PAGE_W - MARGIN - 220,
            y: 44,
            w: 220,
            h: 60,
        };
        self.draw_button(&mut bmp, home_rect, "Inicio", Action::BackHome, targets);
        bmp.fill_rect(MARGIN, 176, content_w as u32, 2, 0);

        if self.entries.is_empty() {
            self.draw_text(
                &mut bmp,
                "No se encontraron libros TXT, HTML o EPUB.",
                MARGIN,
                260,
                26.0,
                false,
                0,
            );
            self.draw_text(
                &mut bmp,
                "Copia libros en la carpeta de la biblioteca.",
                MARGIN,
                304,
                22.0,
                false,
                0,
            );
            return bmp;
        }

        let total_pages = self.entries.len().div_ceil(LIBRARY_PER_PAGE);
        let page = self.library_page.min(total_pages.saturating_sub(1));
        let start = page * LIBRARY_PER_PAGE;
        for (row, index) in (start..self.entries.len().min(start + LIBRARY_PER_PAGE)).enumerate() {
            let entry = &self.entries[index];
            let rect = Rect {
                x: MARGIN,
                y: 210 + row as i32 * 150,
                w: content_w,
                h: 124,
            };
            self.draw_frame(&mut bmp, rect, 2, 0);
            let title = self.truncate_text(&entry.title, (content_w - 56) as f32, 28.0, true);
            self.draw_text(&mut bmp, &title, rect.x + 28, rect.y + 52, 28.0, true, 0);
            let meta = match self.progress_for(&entry.path) {
                Some(record) => format!(
                    "Página {} de {} · {}%",
                    record.page,
                    record.total_pages,
                    percent(record.page, record.total_pages)
                ),
                None => "Sin abrir".to_string(),
            };
            self.draw_text(&mut bmp, &meta, rect.x + 28, rect.y + 92, 20.0, false, 0);
            targets.push(HitTarget {
                rect,
                action: Action::OpenEntry(index),
            });
        }

        if total_pages > 1 {
            let y = PAGE_H - 190;
            let prev_rect = Rect {
                x: MARGIN,
                y,
                w: 250,
                h: 64,
            };
            let next_rect = Rect {
                x: PAGE_W - MARGIN - 250,
                y,
                w: 250,
                h: 64,
            };
            if page > 0 {
                self.draw_button(
                    &mut bmp,
                    prev_rect,
                    "Anterior",
                    Action::LibraryPage(page - 1),
                    targets,
                );
            }
            if page + 1 < total_pages {
                self.draw_button(
                    &mut bmp,
                    next_rect,
                    "Siguiente",
                    Action::LibraryPage(page + 1),
                    targets,
                );
            }
        }
        let pager = format!("Biblioteca {} / {}", page + 1, total_pages.max(1));
        self.draw_text(&mut bmp, &pager, MARGIN, PAGE_H - 58, 18.0, false, 0);
        bmp
    }

    fn render_reader(&self, targets: &mut Vec<HitTarget>) -> Bitmap {
        let Some(reader) = self.reader.as_ref() else {
            return self.render_home(targets);
        };
        let mut bmp = match self.engine.render_page(&reader.document, reader.page) {
            Ok(bitmap) => bitmap,
            Err(_) => Bitmap::new(PAGE_W as u32, PAGE_H as u32, 255),
        };
        let back_rect = Rect {
            x: MARGIN,
            y: 18,
            w: 220,
            h: 52,
        };
        self.draw_button(
            &mut bmp,
            back_rect,
            "Biblioteca",
            Action::BackLibrary,
            targets,
        );
        let total = reader.document.page_count();
        let page_label = format!("Página {} / {}", reader.page, total);
        let label_w = self.engine.measure_text(&page_label, 22.0, true);
        let label_x = (PAGE_W - MARGIN) as f32 - label_w;
        self.engine
            .draw_text(&mut bmp, &page_label, label_x, 54.0, 22.0, true, 0);

        let top_bar_h = 88;
        targets.push(HitTarget {
            rect: Rect {
                x: 0,
                y: top_bar_h,
                w: PAGE_W / 3,
                h: PAGE_H - top_bar_h,
            },
            action: Action::PrevPage,
        });
        targets.push(HitTarget {
            rect: Rect {
                x: PAGE_W * 2 / 3,
                y: top_bar_h,
                w: PAGE_W - PAGE_W * 2 / 3,
                h: PAGE_H - top_bar_h,
            },
            action: Action::NextPage,
        });
        bmp
    }

    /// Convert the current screen to PGM bytes without requiring a display.
    pub fn snapshot_bytes(&mut self) -> Vec<u8> {
        self.render().to_pgm()
    }
}

fn percent(page: usize, total: usize) -> usize {
    page.saturating_mul(100)
        .saturating_add(total / 2)
        .checked_div(total)
        .unwrap_or(0)
}

fn file_title(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .or_else(|| path.file_stem().and_then(|stem| stem.to_str()))
        .filter(|title| !title.is_empty())
        .unwrap_or("Libro")
        .to_string()
}

fn is_supported_book(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| ext.to_ascii_lowercase())
            .as_deref(),
        Some("txt" | "text" | "html" | "htm" | "xhtml" | "epub")
    )
}

fn scan_dir(dir: &Path, depth: usize, out: &mut Vec<LibraryEntry>) {
    if depth > 4 {
        return;
    }
    let Ok(read_dir) = fs::read_dir(dir) else {
        return;
    };
    for entry in read_dir.flatten() {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if name.starts_with('.') {
            continue;
        }
        if path.is_dir() {
            scan_dir(&path, depth + 1, out);
        } else if path.is_file() && is_supported_book(&path) {
            out.push(LibraryEntry {
                title: file_title(&path),
                path,
            });
        }
    }
}

pub fn scan_library(dir: &Path) -> Vec<LibraryEntry> {
    let mut entries = Vec::new();
    scan_dir(dir, 0, &mut entries);
    entries.sort_by(|a, b| {
        a.title
            .to_lowercase()
            .cmp(&b.title.to_lowercase())
            .then_with(|| a.path.cmp(&b.path))
    });
    entries
}

fn load_state(data_dir: &Path) -> (HashMap<String, ProgressRecord>, Option<PathBuf>) {
    let mut progress = HashMap::new();
    if let Ok(text) = fs::read_to_string(data_dir.join("progress.tsv")) {
        for line in text.lines() {
            let mut parts = line.split('\t');
            let (Some(path), Some(page), Some(total)) = (parts.next(), parts.next(), parts.next())
            else {
                continue;
            };
            if let (Ok(page), Ok(total_pages)) = (page.parse(), total.parse()) {
                progress.insert(path.to_string(), ProgressRecord { page, total_pages });
            }
        }
    }
    let last = fs::read_to_string(data_dir.join("last_read.txt"))
        .ok()
        .map(|text| PathBuf::from(text.trim()))
        .filter(|path| !path.as_os_str().is_empty());
    (progress, last)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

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

        let home = app.render();
        assert_eq!((home.width, home.height), (1236, 1648));
        assert!(home.ink_ratio() > 0.001);
        // Tap the Biblioteca button (buttons are centered in their rectangles).
        assert!(app.tap(618, 802));
        assert_eq!(app.screen(), Screen::Library);

        let library_img = app.render();
        assert!(library_img.ink_ratio() > 0.001);
        // First entry row starts at y=210 and has height 124.
        assert!(app.tap(618, 272));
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
}
