use super::data::{def, Element};
use super::Icon;
use neoreader_engine::Bitmap;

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
