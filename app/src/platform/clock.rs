//! Local wall-clock formatting for the status header.

fn local_time() -> Option<libc::tm> {
    unsafe {
        let now = libc::time(std::ptr::null_mut());
        if now == -1 {
            return None;
        }
        let mut tm: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&now, &mut tm).is_null() {
            return None;
        }
        Some(tm)
    }
}

pub fn unix_now() -> Option<i64> {
    unsafe {
        let now = libc::time(std::ptr::null_mut());
        (now != -1).then_some(now as i64)
    }
}

pub fn local_hm() -> Option<(u8, u8)> {
    let tm = local_time()?;
    Some((tm.tm_hour as u8, tm.tm_min as u8))
}

fn format_time(hour: u32, minute: u32, hour24: bool) -> String {
    if hour24 {
        format!("{hour:02}:{minute:02}")
    } else {
        let suffix = if hour < 12 { "AM" } else { "PM" };
        let hour12 = match hour % 12 {
            0 => 12,
            value => value,
        };
        format!("{hour12}:{minute:02} {suffix}")
    }
}

pub fn now_text(hour_24: bool, manual: Option<(u8, u8, i64)>) -> Option<String> {
    let (hour, minute) = if let Some((hour, minute, epoch)) = manual {
        let now = unix_now()?;
        let elapsed_minutes = (now - epoch).max(0) / 60;
        let total = (hour as i64 * 60 + minute as i64 + elapsed_minutes).rem_euclid(1440);
        ((total / 60) as u32, (total % 60) as u32)
    } else {
        let tm = local_time()?;
        (tm.tm_hour as u32, tm.tm_min as u32)
    };
    Some(format_time(hour, minute, hour_24))
}

#[cfg(test)]
mod tests {
    use super::format_time;

    #[test]
    fn formats_24h_and_12h_clocks() {
        assert_eq!(format_time(0, 5, true), "00:05");
        assert_eq!(format_time(13, 7, true), "13:07");
        assert_eq!(format_time(0, 5, false), "12:05 AM");
        assert_eq!(format_time(12, 7, false), "12:07 PM");
        assert_eq!(format_time(13, 7, false), "1:07 PM");
    }
}
