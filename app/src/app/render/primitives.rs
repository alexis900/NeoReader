use crate::app::prelude::*;

impl App {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw_text(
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

    pub(crate) fn draw_text_centered(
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

    pub(crate) fn draw_frame(&self, bitmap: &mut Bitmap, rect: Rect, thickness: i32, value: u8) {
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

    pub(crate) fn draw_button(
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

    pub(crate) fn draw_icon_button(
        &self,
        bitmap: &mut Bitmap,
        rect: Rect,
        label: &str,
        icon: Icon,
        action: Action,
        targets: &mut Vec<HitTarget>,
    ) {
        self.draw_icon_toggle_button(bitmap, rect, label, icon, false, action, targets);
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw_icon_toggle_button(
        &self,
        bitmap: &mut Bitmap,
        rect: Rect,
        label: &str,
        icon: Icon,
        active: bool,
        action: Action,
        targets: &mut Vec<HitTarget>,
    ) {
        let foreground = if active {
            bitmap.fill_rect(rect.x, rect.y, rect.w as u32, rect.h as u32, 0);
            255
        } else {
            self.draw_frame(bitmap, rect, 2, 0);
            0
        };
        let icon_size = if rect.h >= 100 {
            52.min(rect.h - 20)
        } else if rect.h >= 70 {
            44.min(rect.h - 20)
        } else {
            34.min(rect.h - 18)
        };
        let icon_x = rect.x + 18;
        let icon_y = rect.y + (rect.h - icon_size) / 2;
        icons::draw(bitmap, icon, icon_x, icon_y, icon_size, foreground);
        let text_x = icon_x + icon_size + 6;
        let text_right = rect.x + rect.w - 12;
        let text_region = Rect {
            x: text_x,
            y: rect.y,
            w: (text_right - text_x).max(1),
            h: rect.h,
        };
        let base_size = if rect.h >= 100 {
            34.0
        } else if rect.h >= 90 {
            32.0
        } else if rect.h >= 70 {
            28.0
        } else {
            24.0
        };
        let mut font_size = base_size;
        while font_size > 18.0
            && self.engine.measure_text(label, font_size, true) > text_region.w as f32
        {
            font_size -= 2.0;
        }
        self.draw_text_centered(bitmap, label, text_region, font_size, true, foreground);
        targets.push(HitTarget { rect, action });
    }

    pub(crate) fn draw_icon_only_button(
        &self,
        bitmap: &mut Bitmap,
        rect: Rect,
        icon: Icon,
        action: Action,
        targets: &mut Vec<HitTarget>,
    ) {
        self.draw_frame(bitmap, rect, 2, 0);
        let icon_size = 52.min(rect.h - 20);
        icons::draw(
            bitmap,
            icon,
            rect.x + (rect.w - icon_size) / 2,
            rect.y + (rect.h - icon_size) / 2,
            icon_size,
            0,
        );
        targets.push(HitTarget { rect, action });
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw_tab(
        &self,
        bitmap: &mut Bitmap,
        rect: Rect,
        label: &str,
        icon: Icon,
        active: bool,
        action: Action,
        targets: &mut Vec<HitTarget>,
    ) {
        let foreground = if active {
            bitmap.fill_rect(rect.x, rect.y, rect.w as u32, rect.h as u32, 0);
            255
        } else {
            self.draw_frame(bitmap, rect, 2, 0);
            0
        };
        let icon_size = 36;
        icons::draw(
            bitmap,
            icon,
            rect.x + 30,
            rect.y + (rect.h - icon_size) / 2,
            icon_size,
            foreground,
        );
        self.draw_text_centered(bitmap, label, rect, 28.0, true, foreground);
        targets.push(HitTarget { rect, action });
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw_icon_key(
        &self,
        bitmap: &mut Bitmap,
        rect: Rect,
        icon: Icon,
        active: bool,
        action: Action,
        targets: &mut Vec<HitTarget>,
    ) {
        let foreground = if active {
            bitmap.fill_rect(rect.x, rect.y, rect.w as u32, rect.h as u32, 0);
            255
        } else {
            self.draw_frame(bitmap, rect, 2, 0);
            0
        };
        let size = 42.min(rect.h - 34);
        icons::draw(
            bitmap,
            icon,
            rect.x + (rect.w - size) / 2,
            rect.y + (rect.h - size) / 2,
            size,
            foreground,
        );
        targets.push(HitTarget { rect, action });
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw_choice_button(
        &self,
        bitmap: &mut Bitmap,
        rect: Rect,
        label: &str,
        active: bool,
        action: Action,
        targets: &mut Vec<HitTarget>,
    ) {
        let foreground = if active {
            bitmap.fill_rect(rect.x, rect.y, rect.w as u32, rect.h as u32, 0);
            255
        } else {
            self.draw_frame(bitmap, rect, 2, 0);
            0
        };
        self.draw_text_centered(bitmap, label, rect, 26.0, true, foreground);
        targets.push(HitTarget { rect, action });
    }

    pub(crate) fn draw_key(
        &self,
        bitmap: &mut Bitmap,
        rect: Rect,
        label: &str,
        action: Action,
        targets: &mut Vec<HitTarget>,
    ) {
        self.draw_frame(bitmap, rect, 2, 0);
        let size = if label.chars().count() <= 2 {
            32.0
        } else {
            26.0
        };
        self.draw_text_centered(bitmap, label, rect, size, true, 0);
        targets.push(HitTarget { rect, action });
    }

    pub(crate) fn draw_section_title(
        &self,
        bitmap: &mut Bitmap,
        icon: Icon,
        title: &str,
        baseline: i32,
    ) {
        icons::draw(bitmap, icon, MARGIN, baseline - 28, 36, 0);
        self.draw_text(bitmap, title, MARGIN + 50, baseline, 26.0, true, 0);
    }

    pub(crate) fn draw_battery_indicator(
        &self,
        bitmap: &mut Bitmap,
        right_edge: i32,
        top: i32,
    ) -> i32 {
        let text = match self.diag.battery {
            Some(level) => format!("{level}%"),
            None => "—".to_string(),
        };
        let text_size = 26.0;
        let text_width = self.engine.measure_text(&text, text_size, true);
        let icon_size = 32;
        let gap = 8;
        let icon_x = right_edge - icon_size - gap - text_width as i32;
        icons::draw(bitmap, battery_icon(&self.diag), icon_x, top, icon_size, 0);
        self.engine.draw_text(
            bitmap,
            &text,
            (icon_x + icon_size + gap) as f32,
            top as f32 + 26.0,
            text_size,
            true,
            0,
        );
        icon_x
    }

    pub(crate) fn draw_wifi_indicator(
        &self,
        bitmap: &mut Bitmap,
        right_edge: i32,
        top: i32,
    ) -> i32 {
        let (icon, label) = if !self.wifi_status.enabled {
            (Icon::WifiOff, self.t("home.wifi_airplane").to_string())
        } else if self.wifi_status.connected {
            match self
                .wifi_status
                .ssid
                .as_deref()
                .filter(|ssid| !ssid.is_empty())
            {
                Some(ssid) => (Icon::Wifi, self.tf("home.wifi_connected", &[ssid])),
                None => (Icon::Wifi, self.t("home.wifi").to_string()),
            }
        } else {
            (Icon::Wifi, self.t("home.wifi_disconnected").to_string())
        };
        let text_size = 22.0;
        let label = self.truncate_text(&label, 320.0, text_size, false);
        let text_width = self.engine.measure_text(&label, text_size, false);
        let icon_size = 32;
        let gap = 8;
        let left = right_edge - icon_size - gap - text_width as i32;
        icons::draw(bitmap, icon, left, top, icon_size, 0);
        self.draw_text(
            bitmap,
            &label,
            left + icon_size + gap,
            top + 26,
            text_size,
            false,
            0,
        );
        left
    }

    pub(crate) fn draw_wifi_icon_indicator(
        &self,
        bitmap: &mut Bitmap,
        right_edge: i32,
        top: i32,
    ) -> i32 {
        let icon = if self.wifi_status.enabled {
            Icon::Wifi
        } else {
            Icon::WifiOff
        };
        let size = 32;
        let left = right_edge - size;
        icons::draw(bitmap, icon, left, top, size, 0);
        left
    }

    pub(crate) fn draw_status_indicators(
        &self,
        bitmap: &mut Bitmap,
        battery_right_edge: i32,
        top: i32,
        compact_wifi: bool,
    ) {
        let battery_left = self.draw_battery_indicator(bitmap, battery_right_edge, top);
        if compact_wifi {
            self.draw_wifi_icon_indicator(bitmap, battery_left - 12, top);
        } else {
            self.draw_wifi_indicator(bitmap, battery_left - 28, top);
        }
    }

    pub(crate) fn draw_light_slider(
        &self,
        bitmap: &mut Bitmap,
        targets: &mut Vec<HitTarget>,
        label_baseline: i32,
    ) {
        let content_w = PAGE_W - 2 * MARGIN;
        let max = self.light_status.max.max(1);
        let label = self.tf(
            "settings.frontlight_level",
            &[
                &self.light_status.level.min(max).to_string(),
                &max.to_string(),
            ],
        );
        self.draw_text(bitmap, &label, MARGIN, label_baseline, 26.0, true, 0);
        let track = Rect {
            x: MARGIN,
            y: label_baseline + 18,
            w: content_w,
            h: 72,
        };
        self.draw_frame(bitmap, track, 2, 0);
        let inner_x = track.x + 4;
        let inner_y = track.y + 4;
        let inner_w = track.w - 8;
        let inner_h = track.h - 8;
        let level = self.light_status.level.min(max) as i32;
        let fill_w = ((inner_w as f32) * (level as f32 / max as f32)).round() as i32;
        if fill_w > 0 {
            bitmap.fill_rect(inner_x, inner_y, fill_w as u32, inner_h as u32, 0);
        }
        let knob_x = (inner_x + fill_w - 7).clamp(inner_x, inner_x + inner_w - 14);
        bitmap.fill_rect(knob_x, track.y - 8, 14, (track.h + 16) as u32, 0);
        let segments = max as i32 + 1;
        for index in 0..segments {
            let x0 = track.x + track.w * index / segments;
            let x1 = track.x + track.w * (index + 1) / segments;
            targets.push(HitTarget {
                rect: Rect {
                    x: x0,
                    y: track.y - 10,
                    w: (x1 - x0).max(1),
                    h: track.h + 20,
                },
                action: Action::SetLightLevel(index as u8),
            });
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw_nav_button(
        &self,
        bitmap: &mut Bitmap,
        rect: Rect,
        title: &str,
        subtitle: &str,
        icon: Icon,
        action: Action,
        targets: &mut Vec<HitTarget>,
    ) {
        self.draw_frame(bitmap, rect, 2, 0);
        let icon_size = 52.min(rect.h - 20);
        icons::draw(
            bitmap,
            icon,
            rect.x + 36,
            rect.y + (rect.h - icon_size) / 2,
            icon_size,
            0,
        );
        self.draw_text(bitmap, title, rect.x + 114, rect.y + 58, 32.0, true, 0);
        let subtitle = self.truncate_text(subtitle, (rect.w - 250) as f32, 24.0, false);
        self.draw_text(
            bitmap,
            &subtitle,
            rect.x + 114,
            rect.y + 100,
            24.0,
            false,
            0,
        );
        icons::draw(
            bitmap,
            Icon::ChevronRight,
            rect.x + rect.w - 68,
            rect.y + (rect.h - 40) / 2,
            40,
            0,
        );
        targets.push(HitTarget { rect, action });
    }

    pub(crate) fn truncate_text(
        &self,
        text: &str,
        max_width: f32,
        size: f32,
        bold: bool,
    ) -> String {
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

    pub(crate) fn wrap_text_lines(
        &self,
        text: &str,
        max_width: f32,
        size: f32,
        bold: bool,
        max_lines: usize,
    ) -> Vec<String> {
        let mut lines = Vec::new();
        let mut current = String::new();
        for word in text.split_whitespace() {
            let candidate = if current.is_empty() {
                word.to_string()
            } else {
                format!("{current} {word}")
            };
            if self.engine.measure_text(&candidate, size, bold) <= max_width {
                current = candidate;
            } else {
                if !current.is_empty() {
                    lines.push(std::mem::take(&mut current));
                    if lines.len() >= max_lines {
                        break;
                    }
                }
                if self.engine.measure_text(word, size, bold) <= max_width {
                    current = word.to_string();
                } else {
                    current = self.truncate_text(word, max_width, size, bold);
                }
            }
        }
        if lines.len() < max_lines && !current.is_empty() {
            lines.push(current);
        }
        lines
    }
}
