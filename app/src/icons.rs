//! Monochrome renderer compatible with IconMCP generic 16x16 outline icons.
//!
//! Icon geometry comes from IconMCP (https://iconmcp.com), MIT License; see
//! `app/assets/ICONMCP_LICENSE.txt`. The renderer supports the primitive
//! subset used by the bundled settings/home icons: lines, circles, dots,
//! rectangles, polylines and SVG paths (M/L/H/V/C/A/Z).

use neoreader_engine::Bitmap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Settings,
    Info,
    Grid,
    Sliders,
    Eye,
    Folder,
    Refresh,
    Moon,
    Sun,
    Lock,
    Wifi,
    WifiOff,
    ServerTower,
    Router,
    Plus,
    Minus,
    LogOut,
    Bolt,
    Clock,
    Globe,
    Battery,
    BatteryLow,
    BatteryMedium,
    BatteryFull,
    BatteryCharging,
    List,
    Search,
    File,
    ArrowUp,
    Bookmark,
    ChevronLeft,
    ChevronRight,
}

#[derive(Debug, Clone, Copy)]
enum Element {
    Line(f32, f32, f32, f32),
    Circle {
        cx: f32,
        cy: f32,
        r: f32,
    },
    Dot {
        cx: f32,
        cy: f32,
    },
    Poly {
        pts: &'static [(f32, f32)],
        closed: bool,
    },
    Rect {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
    },
    Path(&'static str),
}

struct IconDef {
    rotate: f32,
    elements: &'static [Element],
}

const SETTINGS_PTS: &[(f32, f32)] = &[
    (6.6843, 3.6966),
    (6.5941, 1.9102),
    (9.4059, 1.9102),
    (9.3157, 3.6966),
    (11.069, 4.7089),
    (12.571, 3.7375),
    (13.9769, 6.1727),
    (12.3847, 6.9877),
    (12.3847, 9.0123),
    (13.9769, 9.8273),
    (12.571, 12.2625),
    (11.069, 11.2911),
    (9.3157, 12.3034),
    (9.4059, 14.0898),
    (6.5941, 14.0898),
    (6.6843, 12.3034),
    (4.931, 11.2911),
    (3.429, 12.2625),
    (2.0231, 9.8273),
    (3.6153, 9.0123),
    (3.6153, 6.9877),
    (2.0231, 6.1727),
    (3.429, 3.7375),
    (4.931, 4.7089),
];
const FOLDER_PTS: &[(f32, f32)] = &[
    (2.25, 3.25),
    (6.25, 3.25),
    (7.75, 5.0),
    (13.75, 5.0),
    (13.75, 12.75),
    (2.25, 12.75),
];
const CHEVRON_LEFT_PTS: &[(f32, f32)] = &[(5.875, 3.75), (10.125, 8.0), (5.875, 12.25)];
const REFRESH_ARROW_PTS: &[(f32, f32)] = &[(13.75, 2.25), (13.75, 5.5), (10.5, 5.5)];

const SETTINGS: &[Element] = &[
    Element::Poly {
        pts: SETTINGS_PTS,
        closed: true,
    },
    Element::Circle {
        cx: 8.0,
        cy: 8.0,
        r: 2.0,
    },
];
const INFO: &[Element] = &[
    Element::Circle {
        cx: 8.0,
        cy: 8.0,
        r: 6.0,
    },
    Element::Line(8.0, 7.25, 8.0, 11.0),
    Element::Dot { cx: 8.0, cy: 4.85 },
];
const GRID: &[Element] = &[
    Element::Rect {
        x: 2.25,
        y: 2.25,
        w: 4.25,
        h: 4.25,
    },
    Element::Rect {
        x: 9.5,
        y: 2.25,
        w: 4.25,
        h: 4.25,
    },
    Element::Rect {
        x: 2.25,
        y: 9.5,
        w: 4.25,
        h: 4.25,
    },
    Element::Rect {
        x: 9.5,
        y: 9.5,
        w: 4.25,
        h: 4.25,
    },
];
const SLIDERS: &[Element] = &[
    Element::Line(2.25, 4.75, 7.75, 4.75),
    Element::Circle {
        cx: 9.75,
        cy: 4.75,
        r: 2.0,
    },
    Element::Line(11.75, 4.75, 13.75, 4.75),
    Element::Line(2.25, 11.25, 4.25, 11.25),
    Element::Circle {
        cx: 6.25,
        cy: 11.25,
        r: 2.0,
    },
    Element::Line(8.25, 11.25, 13.75, 11.25),
];
const EYE: &[Element] = &[
    Element::Path("M2 8 C3.4 5.2 5.6 3.75 8 3.75 C10.4 3.75 12.6 5.2 14 8 C12.6 10.8 10.4 12.25 8 12.25 C5.6 12.25 3.4 10.8 2 8 Z"),
    Element::Circle {
        cx: 8.0,
        cy: 8.0,
        r: 2.25,
    },
];
const FOLDER: &[Element] = &[Element::Poly {
    pts: FOLDER_PTS,
    closed: true,
}];
const REFRESH: &[Element] = &[
    Element::Path("M13.75 8 A5.75 5.75 0 1 1 8 2.25 C9.6 2.25 11.1 2.9 12.25 4 L13.75 5.5"),
    Element::Poly {
        pts: REFRESH_ARROW_PTS,
        closed: false,
    },
];
const MOON: &[Element] = &[Element::Path(
    "M13.5 9.5 A5.75 5.75 0 1 1 6.5 2.5 A5 5 0 0 0 13.5 9.5 Z",
)];
const SUN: &[Element] = &[
    Element::Circle {
        cx: 8.0,
        cy: 8.0,
        r: 2.75,
    },
    Element::Line(8.0, 3.25, 8.0, 2.0),
    Element::Line(11.3588, 4.6412, 12.2426, 3.7574),
    Element::Line(12.75, 8.0, 14.0, 8.0),
    Element::Line(11.3588, 11.3588, 12.2426, 12.2426),
    Element::Line(8.0, 12.75, 8.0, 14.0),
    Element::Line(4.6412, 11.3588, 3.7574, 12.2426),
    Element::Line(3.25, 8.0, 2.0, 8.0),
    Element::Line(4.6412, 4.6412, 3.7574, 3.7574),
];
const LOCK: &[Element] = &[
    Element::Path("M5.25 7 V5 A2.75 2.75 0 0 1 10.75 5 V7"),
    Element::Rect {
        x: 3.0,
        y: 7.0,
        w: 10.0,
        h: 7.0,
    },
    Element::Line(8.0, 9.75, 8.0, 11.25),
];
const WIFI: &[Element] = &[
    Element::Path("M2.05 5.75 A9 9 0 0 1 13.95 5.75"),
    Element::Path("M3.53 8.5 A6 6 0 0 1 12.47 8.5"),
    Element::Path("M5.56 10.75 A3 3 0 0 1 10.44 10.75"),
    Element::Dot { cx: 8.0, cy: 12.5 },
];
const WIFI_OFF: &[Element] = &[
    Element::Path("M2.05 5.75 A9 9 0 0 1 13.95 5.75"),
    Element::Path("M3.53 8.5 A6 6 0 0 1 12.47 8.5"),
    Element::Path("M5.56 10.75 A3 3 0 0 1 10.44 10.75"),
    Element::Dot { cx: 8.0, cy: 12.5 },
    Element::Line(2.75, 2.75, 13.25, 13.25),
];
const SERVER_TOWER: &[Element] = &[
    Element::Rect {
        x: 3.5,
        y: 1.75,
        w: 9.0,
        h: 11.0,
    },
    Element::Line(5.75, 4.5, 8.5, 4.5),
    Element::Dot { cx: 10.25, cy: 4.5 },
    Element::Line(5.75, 7.25, 8.5, 7.25),
    Element::Dot {
        cx: 10.25,
        cy: 7.25,
    },
    Element::Line(5.75, 10.0, 8.5, 10.0),
    Element::Dot {
        cx: 10.25,
        cy: 10.0,
    },
    Element::Line(5.0, 12.75, 5.0, 14.25),
    Element::Line(11.0, 12.75, 11.0, 14.25),
];
const ROUTER: &[Element] = &[
    Element::Rect {
        x: 1.75,
        y: 8.0,
        w: 12.5,
        h: 5.5,
    },
    Element::Line(4.5, 8.0, 3.25, 2.75),
    Element::Line(11.5, 8.0, 12.75, 2.75),
    Element::Dot {
        cx: 4.75,
        cy: 10.75,
    },
    Element::Dot { cx: 7.5, cy: 10.75 },
];
const PLUS: &[Element] = &[
    Element::Line(8.0, 2.75, 8.0, 13.25),
    Element::Line(2.75, 8.0, 13.25, 8.0),
];
const MINUS: &[Element] = &[Element::Line(2.75, 8.0, 13.25, 8.0)];
const LOG_OUT_PTS_A: &[(f32, f32)] = &[(6.25, 2.25), (3.25, 2.25), (3.25, 13.75), (6.25, 13.75)];
const LOG_OUT_PTS_B: &[(f32, f32)] = &[(10.5, 5.0), (13.5, 8.0), (10.5, 11.0)];
const LOG_OUT: &[Element] = &[
    Element::Poly {
        pts: LOG_OUT_PTS_A,
        closed: false,
    },
    Element::Line(6.75, 8.0, 13.5, 8.0),
    Element::Poly {
        pts: LOG_OUT_PTS_B,
        closed: false,
    },
];
const BOLT_PTS: &[(f32, f32)] = &[
    (9.5, 1.5),
    (2.75, 9.25),
    (7.5, 9.25),
    (6.5, 14.5),
    (13.25, 6.75),
    (8.5, 6.75),
];
const BOLT: &[Element] = &[Element::Poly {
    pts: BOLT_PTS,
    closed: true,
}];
const CLOCK_HANDS: &[(f32, f32)] = &[(8.0, 4.75), (8.0, 8.0), (10.5, 9.5)];
const CLOCK: &[Element] = &[
    Element::Circle {
        cx: 8.0,
        cy: 8.0,
        r: 6.0,
    },
    Element::Poly {
        pts: CLOCK_HANDS,
        closed: false,
    },
];
const BATTERY_BODY: &[Element] = &[
    Element::Rect {
        x: 1.75,
        y: 4.5,
        w: 10.75,
        h: 7.0,
    },
    Element::Line(14.0, 6.75, 14.0, 9.25),
];
const BATTERY_LOW: &[Element] = &[
    Element::Rect {
        x: 1.75,
        y: 4.5,
        w: 10.75,
        h: 7.0,
    },
    Element::Line(14.0, 6.75, 14.0, 9.25),
    Element::Line(4.625, 6.75, 4.625, 9.25),
];
const BATTERY_MEDIUM: &[Element] = &[
    Element::Rect {
        x: 1.75,
        y: 4.5,
        w: 10.75,
        h: 7.0,
    },
    Element::Line(14.0, 6.75, 14.0, 9.25),
    Element::Line(4.625, 6.75, 4.625, 9.25),
    Element::Line(7.125, 6.75, 7.125, 9.25),
];
const BATTERY_FULL: &[Element] = &[
    Element::Rect {
        x: 1.75,
        y: 4.5,
        w: 10.75,
        h: 7.0,
    },
    Element::Line(14.0, 6.75, 14.0, 9.25),
    Element::Line(4.625, 6.75, 4.625, 9.25),
    Element::Line(7.125, 6.75, 7.125, 9.25),
    Element::Line(9.625, 6.75, 9.625, 9.25),
];
const BATTERY_CHARGE_PTS: &[(f32, f32)] = &[
    (7.875, 4.0),
    (4.125, 8.75),
    (6.875, 8.75),
    (6.375, 12.0),
    (10.125, 7.25),
    (7.375, 7.25),
];
const BATTERY_CHARGING: &[Element] = &[
    Element::Rect {
        x: 1.75,
        y: 4.5,
        w: 10.75,
        h: 7.0,
    },
    Element::Line(14.0, 6.75, 14.0, 9.25),
    Element::Poly {
        pts: BATTERY_CHARGE_PTS,
        closed: true,
    },
];
const GLOBE: &[Element] = &[
    Element::Circle {
        cx: 8.0,
        cy: 8.0,
        r: 6.0,
    },
    Element::Line(2.0, 8.0, 14.0, 8.0),
    Element::Path("M5.5 8 A2.5 6 0 1 0 10.5 8 A2.5 6 0 1 0 5.5 8"),
];
const LIST: &[Element] = &[
    Element::Dot { cx: 2.75, cy: 3.75 },
    Element::Dot { cx: 2.75, cy: 8.0 },
    Element::Dot {
        cx: 2.75,
        cy: 12.25,
    },
    Element::Line(6.0, 3.75, 13.25, 3.75),
    Element::Line(6.0, 8.0, 13.25, 8.0),
    Element::Line(6.0, 12.25, 13.25, 12.25),
];
const SEARCH: &[Element] = &[
    Element::Circle {
        cx: 7.0,
        cy: 7.0,
        r: 4.75,
    },
    Element::Line(10.375, 10.375, 13.75, 13.75),
];
const FILE_BODY: &[(f32, f32)] = &[
    (3.25, 2.0),
    (9.0, 2.0),
    (12.75, 5.75),
    (12.75, 14.0),
    (3.25, 14.0),
];
const FILE_FOLD: &[(f32, f32)] = &[(9.0, 2.0), (9.0, 5.75), (12.75, 5.75)];
const FILE: &[Element] = &[
    Element::Poly {
        pts: FILE_BODY,
        closed: true,
    },
    Element::Poly {
        pts: FILE_FOLD,
        closed: false,
    },
];
const ARROW_RIGHT_PTS: &[(f32, f32)] = &[(8.5, 3.25), (13.25, 8.0), (8.5, 12.75)];
const ARROW_UP: &[Element] = &[
    Element::Line(2.75, 8.0, 13.25, 8.0),
    Element::Poly {
        pts: ARROW_RIGHT_PTS,
        closed: false,
    },
];
const BOOKMARK_PTS: &[(f32, f32)] = &[
    (3.75, 2.25),
    (12.25, 2.25),
    (12.25, 13.75),
    (8.0, 10.5),
    (3.75, 13.75),
];
const BOOKMARK: &[Element] = &[Element::Poly {
    pts: BOOKMARK_PTS,
    closed: true,
}];
const CHEVRON_LEFT: &[Element] = &[Element::Poly {
    pts: CHEVRON_LEFT_PTS,
    closed: false,
}];
fn def(icon: Icon) -> IconDef {
    match icon {
        Icon::Settings => IconDef {
            rotate: 0.0,
            elements: SETTINGS,
        },
        Icon::Info => IconDef {
            rotate: 0.0,
            elements: INFO,
        },
        Icon::Grid => IconDef {
            rotate: 0.0,
            elements: GRID,
        },
        Icon::Sliders => IconDef {
            rotate: 0.0,
            elements: SLIDERS,
        },
        Icon::Eye => IconDef {
            rotate: 0.0,
            elements: EYE,
        },
        Icon::Folder => IconDef {
            rotate: 0.0,
            elements: FOLDER,
        },
        Icon::Refresh => IconDef {
            rotate: 0.0,
            elements: REFRESH,
        },
        Icon::Moon => IconDef {
            rotate: 0.0,
            elements: MOON,
        },
        Icon::Sun => IconDef {
            rotate: 0.0,
            elements: SUN,
        },
        Icon::Lock => IconDef {
            rotate: 0.0,
            elements: LOCK,
        },
        Icon::Wifi => IconDef {
            rotate: 0.0,
            elements: WIFI,
        },
        Icon::WifiOff => IconDef {
            rotate: 0.0,
            elements: WIFI_OFF,
        },
        Icon::ServerTower => IconDef {
            rotate: 0.0,
            elements: SERVER_TOWER,
        },
        Icon::Router => IconDef {
            rotate: 0.0,
            elements: ROUTER,
        },
        Icon::Plus => IconDef {
            rotate: 0.0,
            elements: PLUS,
        },
        Icon::Minus => IconDef {
            rotate: 0.0,
            elements: MINUS,
        },
        Icon::LogOut => IconDef {
            rotate: 0.0,
            elements: LOG_OUT,
        },
        Icon::Bolt => IconDef {
            rotate: 0.0,
            elements: BOLT,
        },
        Icon::Clock => IconDef {
            rotate: 0.0,
            elements: CLOCK,
        },
        Icon::Globe => IconDef {
            rotate: 0.0,
            elements: GLOBE,
        },
        Icon::Battery => IconDef {
            rotate: 0.0,
            elements: BATTERY_BODY,
        },
        Icon::BatteryLow => IconDef {
            rotate: 0.0,
            elements: BATTERY_LOW,
        },
        Icon::BatteryMedium => IconDef {
            rotate: 0.0,
            elements: BATTERY_MEDIUM,
        },
        Icon::BatteryFull => IconDef {
            rotate: 0.0,
            elements: BATTERY_FULL,
        },
        Icon::BatteryCharging => IconDef {
            rotate: 0.0,
            elements: BATTERY_CHARGING,
        },
        Icon::List => IconDef {
            rotate: 0.0,
            elements: LIST,
        },
        Icon::Search => IconDef {
            rotate: 0.0,
            elements: SEARCH,
        },
        Icon::File => IconDef {
            rotate: 0.0,
            elements: FILE,
        },
        Icon::ArrowUp => IconDef {
            rotate: -90.0,
            elements: ARROW_UP,
        },
        Icon::Bookmark => IconDef {
            rotate: 0.0,
            elements: BOOKMARK,
        },
        Icon::ChevronLeft => IconDef {
            rotate: 180.0,
            elements: CHEVRON_LEFT,
        },
        Icon::ChevronRight => IconDef {
            rotate: 0.0,
            elements: CHEVRON_LEFT,
        },
    }
}

pub fn draw(bitmap: &mut Bitmap, icon: Icon, x: i32, y: i32, size: i32, fg: u8) {
    if size <= 0 || bitmap.width == 0 || bitmap.height == 0 {
        return;
    }
    let icon_def = def(icon);
    let scale = size as f32 / 16.0;
    let stroke = (1.4 * scale).max(1.4);
    let rad = icon_def.rotate.to_radians();
    let (sin, cos) = rad.sin_cos();
    let transform = |vx: f32, vy: f32| -> (f32, f32) {
        let dx = vx - 8.0;
        let dy = vy - 8.0;
        let rx = dx * cos - dy * sin;
        let ry = dx * sin + dy * cos;
        (x as f32 + (rx + 8.0) * scale, y as f32 + (ry + 8.0) * scale)
    };

    for element in icon_def.elements {
        match element {
            Element::Line(x1, y1, x2, y2) => {
                let p1 = transform(*x1, *y1);
                let p2 = transform(*x2, *y2);
                draw_segment(bitmap, p1, p2, stroke, fg);
            }
            Element::Circle { cx, cy, r } => {
                let p2 = transform(*cx, *cy);
                let radius = *r * scale;
                let mut points = Vec::with_capacity(49);
                for step in 0..=48 {
                    let angle = std::f32::consts::TAU * step as f32 / 48.0;
                    points.push((p2.0 + angle.cos() * radius, p2.1 + angle.sin() * radius));
                }
                draw_polyline_closed(bitmap, &points, false, stroke, fg);
            }
            Element::Dot { cx, cy } => {
                let center = transform(*cx, *cy);
                let radius = (0.85 * scale).max(1.1);
                draw_disc(bitmap, center, radius, fg);
            }
            Element::Poly { pts, closed } => {
                let points: Vec<(f32, f32)> =
                    pts.iter().map(|&(vx, vy)| transform(vx, vy)).collect();
                draw_polyline_closed(bitmap, &points, *closed, stroke, fg);
            }
            Element::Rect { x, y, w, h } => {
                let corners = [
                    transform(*x, *y),
                    transform(*x + *w, *y),
                    transform(*x + *w, *y + *h),
                    transform(*x, *y + *h),
                ];
                draw_polyline_closed(bitmap, &corners, true, stroke, fg);
            }
            Element::Path(d) => {
                for subpath in parse_path(d) {
                    let points: Vec<(f32, f32)> = subpath
                        .into_iter()
                        .map(|(vx, vy)| transform(vx, vy))
                        .collect();
                    draw_polyline_closed(bitmap, &points, false, stroke, fg);
                }
            }
        }
    }
}

fn blend_pixel(bitmap: &mut Bitmap, px: i32, py: i32, coverage: f32, fg: u8) {
    if px < 0 || py < 0 || px >= bitmap.width as i32 || py >= bitmap.height as i32 {
        return;
    }
    let coverage = coverage.clamp(0.0, 1.0);
    if coverage <= 0.0 {
        return;
    }
    let idx = py as usize * bitmap.width as usize + px as usize;
    let old = bitmap.pixels[idx] as f32;
    let new = old * (1.0 - coverage) + fg as f32 * coverage;
    bitmap.pixels[idx] = new.round().clamp(0.0, 255.0) as u8;
}

fn draw_disc(bitmap: &mut Bitmap, center: (f32, f32), radius: f32, fg: u8) {
    let x0 = (center.0 - radius - 1.0).floor() as i32;
    let x1 = (center.0 + radius + 1.0).ceil() as i32;
    let y0 = (center.1 - radius - 1.0).floor() as i32;
    let y1 = (center.1 + radius + 1.0).ceil() as i32;
    for py in y0..=y1 {
        for px in x0..=x1 {
            let dx = px as f32 + 0.5 - center.0;
            let dy = py as f32 + 0.5 - center.1;
            let distance = (dx * dx + dy * dy).sqrt();
            let coverage = (radius + 0.5 - distance).clamp(0.0, 1.0);
            blend_pixel(bitmap, px, py, coverage, fg);
        }
    }
}

fn draw_segment(bitmap: &mut Bitmap, a: (f32, f32), b: (f32, f32), width: f32, fg: u8) {
    let half = width / 2.0;
    let x0 = (a.0.min(b.0) - half - 1.0).floor() as i32;
    let x1 = (a.0.max(b.0) + half + 1.0).ceil() as i32;
    let y0 = (a.1.min(b.1) - half - 1.0).floor() as i32;
    let y1 = (a.1.max(b.1) + half + 1.0).ceil() as i32;
    let abx = b.0 - a.0;
    let aby = b.1 - a.1;
    let len_sq = abx * abx + aby * aby;
    for py in y0..=y1 {
        for px in x0..=x1 {
            let qx = px as f32 + 0.5;
            let qy = py as f32 + 0.5;
            let t = if len_sq > 0.0 {
                (((qx - a.0) * abx + (qy - a.1) * aby) / len_sq).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let cx = a.0 + t * abx;
            let cy = a.1 + t * aby;
            let distance = ((qx - cx).powi(2) + (qy - cy).powi(2)).sqrt();
            let coverage = (half + 0.5 - distance).clamp(0.0, 1.0);
            blend_pixel(bitmap, px, py, coverage, fg);
        }
    }
}

fn draw_polyline_closed(
    bitmap: &mut Bitmap,
    points: &[(f32, f32)],
    closed: bool,
    width: f32,
    fg: u8,
) {
    if points.len() < 2 {
        return;
    }
    for pair in points.windows(2) {
        draw_segment(bitmap, pair[0], pair[1], width, fg);
    }
    if closed && points.len() > 2 {
        draw_segment(bitmap, points[points.len() - 1], points[0], width, fg);
    }
}

fn next_number(input: &str, pos: &mut usize) -> Option<f32> {
    let bytes = input.as_bytes();
    while *pos < bytes.len() && (bytes[*pos].is_ascii_whitespace() || bytes[*pos] == b',') {
        *pos += 1;
    }
    if *pos >= bytes.len() {
        return None;
    }
    let start = *pos;
    if bytes[*pos] == b'+' || bytes[*pos] == b'-' {
        *pos += 1;
    }
    let mut digits = false;
    while *pos < bytes.len() && bytes[*pos].is_ascii_digit() {
        *pos += 1;
        digits = true;
    }
    if *pos < bytes.len() && bytes[*pos] == b'.' {
        *pos += 1;
        while *pos < bytes.len() && bytes[*pos].is_ascii_digit() {
            *pos += 1;
            digits = true;
        }
    }
    if !digits {
        return None;
    }
    if *pos < bytes.len() && (bytes[*pos] == b'e' || bytes[*pos] == b'E') {
        let save = *pos;
        *pos += 1;
        if *pos < bytes.len() && (bytes[*pos] == b'+' || bytes[*pos] == b'-') {
            *pos += 1;
        }
        let exp_start = *pos;
        while *pos < bytes.len() && bytes[*pos].is_ascii_digit() {
            *pos += 1;
        }
        if *pos == exp_start {
            *pos = save;
        }
    }
    input[start..*pos].parse().ok()
}

fn vector_angle(ux: f32, uy: f32, vx: f32, vy: f32) -> f32 {
    let dot = ux * vx + uy * vy;
    let len = (ux * ux + uy * uy).sqrt() * (vx * vx + vy * vy).sqrt();
    if len == 0.0 {
        return 0.0;
    }
    let mut angle = (dot / len).clamp(-1.0, 1.0).acos();
    if ux * vy - uy * vx < 0.0 {
        angle = -angle;
    }
    angle
}

fn sample_arc(
    from: (f32, f32),
    rx: f32,
    ry: f32,
    rotation: f32,
    large_arc: bool,
    sweep: bool,
    to: (f32, f32),
) -> Vec<(f32, f32)> {
    let (x0, y0) = from;
    let (x, y) = to;
    let mut rx = rx.abs();
    let mut ry = ry.abs();
    if rx == 0.0 || ry == 0.0 || (x0 - x).abs() + (y0 - y).abs() < 1e-6 {
        return vec![to];
    }
    let phi = rotation.to_radians();
    let (sin_phi, cos_phi) = phi.sin_cos();
    let dx2 = (x0 - x) / 2.0;
    let dy2 = (y0 - y) / 2.0;
    let x1p = cos_phi * dx2 + sin_phi * dy2;
    let y1p = -sin_phi * dx2 + cos_phi * dy2;
    let lambda = x1p * x1p / (rx * rx) + y1p * y1p / (ry * ry);
    if lambda > 1.0 {
        let scale = lambda.sqrt();
        rx *= scale;
        ry *= scale;
    }
    let rx2 = rx * rx;
    let ry2 = ry * ry;
    let x1p2 = x1p * x1p;
    let y1p2 = y1p * y1p;
    let numerator = (rx2 * ry2 - rx2 * y1p2 - ry2 * x1p2).max(0.0);
    let denominator = rx2 * y1p2 + ry2 * x1p2;
    let coefficient = if denominator > 0.0 {
        let sign = if large_arc != sweep { 1.0 } else { -1.0 };
        sign * (numerator / denominator).sqrt()
    } else {
        0.0
    };
    let cxp = coefficient * rx * y1p / ry;
    let cyp = coefficient * -ry * x1p / rx;
    let cx = cos_phi * cxp - sin_phi * cyp + (x0 + x) / 2.0;
    let cy = sin_phi * cxp + cos_phi * cyp + (y0 + y) / 2.0;
    let ux = (x1p - cxp) / rx;
    let uy = (y1p - cyp) / ry;
    let vx = (-x1p - cxp) / rx;
    let vy = (-y1p - cyp) / ry;
    let theta1 = vector_angle(1.0, 0.0, ux, uy);
    let mut delta = vector_angle(ux, uy, vx, vy);
    if !sweep && delta > 0.0 {
        delta -= std::f32::consts::TAU;
    } else if sweep && delta < 0.0 {
        delta += std::f32::consts::TAU;
    }
    let steps = ((delta.abs() / std::f32::consts::TAU) * 48.0)
        .ceil()
        .max(6.0) as usize;
    let mut points = Vec::with_capacity(steps + 1);
    for step in 1..=steps {
        let angle = theta1 + delta * step as f32 / steps as f32;
        let (sin_a, cos_a) = angle.sin_cos();
        let px = cx + rx * cos_a * cos_phi - ry * sin_a * sin_phi;
        let py = cy + rx * cos_a * sin_phi + ry * sin_a * cos_phi;
        points.push((px, py));
    }
    points
}

fn parse_path(input: &str) -> Vec<Vec<(f32, f32)>> {
    let bytes = input.as_bytes();
    let mut pos = 0usize;
    let mut subpaths: Vec<Vec<(f32, f32)>> = Vec::new();
    let mut current: Vec<(f32, f32)> = Vec::new();
    let mut cursor = (0.0f32, 0.0f32);
    let mut start = (0.0f32, 0.0f32);
    let mut command = b' ';

    while pos < bytes.len() {
        while pos < bytes.len() && (bytes[pos].is_ascii_whitespace() || bytes[pos] == b',') {
            pos += 1;
        }
        if pos >= bytes.len() {
            break;
        }
        if bytes[pos].is_ascii_alphabetic() {
            command = bytes[pos];
            pos += 1;
            if command == b'Z' || command == b'z' {
                if !current.is_empty() {
                    current.push(start);
                    subpaths.push(std::mem::take(&mut current));
                }
                cursor = start;
                continue;
            }
        }
        let command_upper = command.to_ascii_uppercase();
        let relative = command.is_ascii_lowercase();
        match command_upper {
            b'M' => {
                let Some(mut x) = next_number(input, &mut pos) else {
                    break;
                };
                let Some(mut y) = next_number(input, &mut pos) else {
                    break;
                };
                if relative {
                    x += cursor.0;
                    y += cursor.1;
                }
                if !current.is_empty() {
                    subpaths.push(std::mem::take(&mut current));
                }
                cursor = (x, y);
                start = cursor;
                current.push(cursor);
                command = if relative { b'l' } else { b'L' };
            }
            b'L' => {
                let Some(mut x) = next_number(input, &mut pos) else {
                    break;
                };
                let Some(mut y) = next_number(input, &mut pos) else {
                    break;
                };
                if relative {
                    x += cursor.0;
                    y += cursor.1;
                }
                cursor = (x, y);
                current.push(cursor);
            }
            b'H' => {
                let Some(mut x) = next_number(input, &mut pos) else {
                    break;
                };
                if relative {
                    x += cursor.0;
                }
                cursor.0 = x;
                current.push(cursor);
            }
            b'V' => {
                let Some(mut y) = next_number(input, &mut pos) else {
                    break;
                };
                if relative {
                    y += cursor.1;
                }
                cursor.1 = y;
                current.push(cursor);
            }
            b'C' => {
                let mut numbers = [0.0f32; 6];
                let mut ok = true;
                for number in &mut numbers {
                    if let Some(value) = next_number(input, &mut pos) {
                        *number = value;
                    } else {
                        ok = false;
                        break;
                    }
                }
                if !ok {
                    break;
                }
                let mut values = numbers;
                if relative {
                    for chunk in values.chunks_mut(2) {
                        chunk[0] += cursor.0;
                        chunk[1] += cursor.1;
                    }
                }
                let p0 = cursor;
                let p1 = (values[0], values[1]);
                let p2 = (values[2], values[3]);
                let p3 = (values[4], values[5]);
                for step in 1..=16 {
                    let t = step as f32 / 16.0;
                    let mt = 1.0 - t;
                    let x = mt * mt * mt * p0.0
                        + 3.0 * mt * mt * t * p1.0
                        + 3.0 * mt * t * t * p2.0
                        + t * t * t * p3.0;
                    let y = mt * mt * mt * p0.1
                        + 3.0 * mt * mt * t * p1.1
                        + 3.0 * mt * t * t * p2.1
                        + t * t * t * p3.1;
                    current.push((x, y));
                }
                cursor = p3;
            }
            b'A' => {
                let Some(rx) = next_number(input, &mut pos) else {
                    break;
                };
                let Some(ry) = next_number(input, &mut pos) else {
                    break;
                };
                let Some(rotation) = next_number(input, &mut pos) else {
                    break;
                };
                let Some(large_arc) = next_number(input, &mut pos) else {
                    break;
                };
                let Some(sweep) = next_number(input, &mut pos) else {
                    break;
                };
                let Some(mut x) = next_number(input, &mut pos) else {
                    break;
                };
                let Some(mut y) = next_number(input, &mut pos) else {
                    break;
                };
                if relative {
                    x += cursor.0;
                    y += cursor.1;
                }
                let arc = sample_arc(
                    cursor,
                    rx,
                    ry,
                    rotation,
                    large_arc != 0.0,
                    sweep != 0.0,
                    (x, y),
                );
                current.extend(arc);
                cursor = (x, y);
            }
            _ => break,
        }
    }
    if !current.is_empty() {
        subpaths.push(current);
    }
    subpaths
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_iconmcp_primitives() {
        for icon in [
            Icon::Settings,
            Icon::Info,
            Icon::Grid,
            Icon::Sliders,
            Icon::Eye,
            Icon::Folder,
            Icon::Refresh,
            Icon::Moon,
            Icon::Sun,
            Icon::Lock,
            Icon::Wifi,
            Icon::WifiOff,
            Icon::ServerTower,
            Icon::Router,
            Icon::Plus,
            Icon::Minus,
            Icon::LogOut,
            Icon::Bolt,
            Icon::Clock,
            Icon::Globe,
            Icon::Battery,
            Icon::BatteryLow,
            Icon::BatteryMedium,
            Icon::BatteryFull,
            Icon::BatteryCharging,
            Icon::List,
            Icon::Search,
            Icon::File,
            Icon::ArrowUp,
            Icon::Bookmark,
            Icon::ChevronLeft,
            Icon::ChevronRight,
        ] {
            let mut bitmap = Bitmap::new(64, 64, 255);
            draw(&mut bitmap, icon, 8, 8, 48, 0);
            assert!(bitmap.ink_ratio() > 0.002, "icon {icon:?} should draw ink");
            assert_eq!(bitmap.pixels[0], 255, "icon {icon:?} must stay in bounds");
        }
    }
}
