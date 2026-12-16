//! Monochrome icon renderer (IconMCP 16x16 outlines, MIT License).
//! See `app/assets/ICONMCP_LICENSE.txt`.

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
    Airplane,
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

mod data;
mod draw;

pub use draw::draw;

#[cfg(test)]
mod tests {
    use super::*;
    use neoreader_engine::Bitmap;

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
            Icon::Airplane,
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
