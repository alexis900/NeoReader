use super::Icon;

#[derive(Debug, Clone, Copy)]
pub(super) enum Element {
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

pub(super) struct IconDef {
    pub(super) rotate: f32,
    pub(super) elements: &'static [Element],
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
const AIRPLANE_PTS: &[(f32, f32)] = &[
    (8.0, 1.4),
    (9.0, 2.9),
    (9.0, 5.9),
    (14.5, 8.9),
    (14.5, 10.5),
    (9.0, 8.5),
    (9.0, 12.4),
    (11.0, 13.9),
    (11.0, 15.0),
    (8.0, 14.0),
    (5.0, 15.0),
    (5.0, 13.9),
    (7.0, 12.4),
    (7.0, 8.5),
    (1.5, 10.5),
    (1.5, 8.9),
    (7.0, 5.9),
    (7.0, 2.9),
];
const AIRPLANE: &[Element] = &[Element::Poly {
    pts: AIRPLANE_PTS,
    closed: true,
}];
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
pub(super) fn def(icon: Icon) -> IconDef {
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
        Icon::Airplane => IconDef {
            rotate: 0.0,
            elements: AIRPLANE,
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
