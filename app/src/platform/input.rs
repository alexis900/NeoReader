//! Direct evdev touchscreen input for the standalone Kindle application.

use std::ffi::CString;
use std::os::raw::c_void;
use std::path::{Path, PathBuf};

use libc::c_int;

const INPUT_DIR: &str = "/dev/input";

const EV_SYN: u16 = 0;
const EV_KEY: u16 = 1;
const EV_ABS: u16 = 3;
const ABS_X: u16 = 0;
const ABS_Y: u16 = 1;
const ABS_MT_POSITION_X: u16 = 53;
const ABS_MT_POSITION_Y: u16 = 54;
const ABS_MT_TRACKING_ID: u16 = 57;
const BTN_TOUCH: u16 = 330;

#[repr(C)]
#[derive(Clone, Copy)]
struct InputAbsinfo {
    value: i32,
    minimum: i32,
    maximum: i32,
    fuzz: i32,
    flat: i32,
    resolution: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct InputEvent {
    time: libc::timeval,
    type_: u16,
    code: u16,
    value: i32,
}

fn bit_is_set(bits: &[u8], bit: u16) -> bool {
    let byte = bits.get(bit as usize / 8).copied().unwrap_or(0);
    byte & (1u8 << (bit % 8)) != 0
}

fn has_touch_capabilities(ev_bits: &[u8], abs_bits: &[u8], key_bits: &[u8]) -> bool {
    if !bit_is_set(ev_bits, EV_ABS) {
        return false;
    }
    let single = bit_is_set(ev_bits, EV_KEY)
        && bit_is_set(key_bits, BTN_TOUCH)
        && bit_is_set(abs_bits, ABS_X)
        && bit_is_set(abs_bits, ABS_Y);
    let multi = bit_is_set(abs_bits, ABS_MT_POSITION_X)
        && bit_is_set(abs_bits, ABS_MT_POSITION_Y)
        && bit_is_set(abs_bits, ABS_MT_TRACKING_ID);
    single || multi
}

fn eviocgbit_request(ev: u16, len: usize) -> libc::c_ulong {
    let nr = 0x20u64 + ev as u64;
    let request = (2u64 << 30) | ((len as u64 & 0x3fff) << 16) | ((b'E' as u64) << 8) | (nr & 0xff);
    request as libc::c_ulong
}

fn device_has_touch_capabilities(fd: c_int) -> Result<bool, String> {
    let mut ev_bits = [0u8; 8];
    let rc = unsafe {
        libc::ioctl(
            fd,
            eviocgbit_request(0, ev_bits.len()) as _,
            ev_bits.as_mut_ptr().cast::<c_void>(),
        )
    };
    if rc < 0 {
        return Err(format!(
            "EVIOCGBIT(EV_SYN): {}",
            std::io::Error::last_os_error()
        ));
    }
    if !bit_is_set(&ev_bits, EV_ABS) {
        return Ok(false);
    }
    let mut abs_bits = [0u8; 8];
    let rc = unsafe {
        libc::ioctl(
            fd,
            eviocgbit_request(EV_ABS, abs_bits.len()) as _,
            abs_bits.as_mut_ptr().cast::<c_void>(),
        )
    };
    if rc < 0 {
        return Err(format!(
            "EVIOCGBIT(EV_ABS): {}",
            std::io::Error::last_os_error()
        ));
    }
    let mut keys = [0u8; BTN_TOUCH as usize / 8 + 1];
    if bit_is_set(&ev_bits, EV_KEY) && !has_touch_capabilities(&ev_bits, &abs_bits, &[]) {
        let rc = unsafe {
            libc::ioctl(
                fd,
                eviocgbit_request(EV_KEY, keys.len()) as _,
                keys.as_mut_ptr().cast::<c_void>(),
            )
        };
        if rc < 0 {
            return Err(format!(
                "EVIOCGBIT(EV_KEY): {}",
                std::io::Error::last_os_error()
            ));
        }
    }
    Ok(has_touch_capabilities(&ev_bits, &abs_bits, &keys))
}

fn axis_range(fd: c_int, code: u16) -> Option<(i32, i32)> {
    let request: libc::c_ulong = 0x8018_4540 + code as libc::c_ulong;
    let mut info = InputAbsinfo {
        value: 0,
        minimum: 0,
        maximum: 0,
        fuzz: 0,
        flat: 0,
        resolution: 0,
    };
    let rc = unsafe {
        libc::ioctl(
            fd,
            request as _,
            &mut info as *mut InputAbsinfo as *mut c_void,
        )
    };
    if rc == 0 && info.maximum > info.minimum {
        Some((info.minimum, info.maximum))
    } else {
        None
    }
}

fn map_axis(value: i32, range: Option<(i32, i32)>, screen: i32) -> i32 {
    if screen <= 1 {
        return 0;
    }
    let max_screen = (screen - 1) as i64;
    match range {
        Some((a, b)) if a != b => {
            let lo = a.min(b) as i64;
            let hi = a.max(b) as i64;
            let scaled = (value as i64 - lo) * max_screen / (hi - lo);
            scaled.clamp(0, max_screen) as i32
        }
        _ => (value as i64).clamp(0, max_screen) as i32,
    }
}

fn open_device(path: &Path) -> Result<c_int, String> {
    let cpath = CString::new(path.to_string_lossy().as_bytes())
        .map_err(|_| "input path contains NUL".to_string())?;
    let fd = unsafe { libc::open(cpath.as_ptr(), libc::O_RDONLY | libc::O_CLOEXEC) };
    if fd < 0 {
        return Err(format!(
            "open input {}: {}",
            path.display(),
            std::io::Error::last_os_error()
        ));
    }
    Ok(fd)
}

fn event_index(name: &str) -> Option<u32> {
    let suffix = name.strip_prefix("event")?;
    if suffix.is_empty() || !suffix.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    suffix.parse::<u32>().ok()
}

fn discover_event_devices(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let entries = std::fs::read_dir(dir).map_err(|err| format!("read {}: {err}", dir.display()))?;
    let mut devices: Vec<(u32, PathBuf)> = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|err| format!("read {}: {err}", dir.display()))?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            continue;
        };
        if let Some(index) = event_index(name) {
            devices.push((index, entry.path()));
        }
    }
    devices.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    Ok(devices.into_iter().map(|(_, path)| path).collect())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TouchEvent {
    Move(i32, i32),
    Tap(i32, i32),
}

pub struct EvdevInput {
    fd: c_int,
    path: PathBuf,
    screen_width: i32,
    screen_height: i32,
    x_range: Option<(i32, i32)>,
    y_range: Option<(i32, i32)>,
    x: i32,
    y: i32,
    down: bool,
    pending_move: bool,
}

impl EvdevInput {
    fn validate_screen(screen_width: i32, screen_height: i32) -> Result<(), String> {
        if screen_width <= 0 || screen_height <= 0 {
            return Err(format!(
                "invalid screen size {screen_width}x{screen_height} for input"
            ));
        }
        Ok(())
    }

    fn from_fd(fd: c_int, path: &Path, screen_width: i32, screen_height: i32) -> Self {
        let x_range = axis_range(fd, ABS_MT_POSITION_X).or_else(|| axis_range(fd, ABS_X));
        let y_range = axis_range(fd, ABS_MT_POSITION_Y).or_else(|| axis_range(fd, ABS_Y));
        Self {
            fd,
            path: path.to_path_buf(),
            screen_width,
            screen_height,
            x_range,
            y_range,
            x: 0,
            y: 0,
            down: false,
            pending_move: false,
        }
    }

    pub fn open(path: &Path, screen_width: i32, screen_height: i32) -> Result<Self, String> {
        Self::validate_screen(screen_width, screen_height)?;
        let fd = open_device(path)?;
        Ok(Self::from_fd(fd, path, screen_width, screen_height))
    }

    /// Discover the first touchscreen under `/dev/input/event*` by evdev
    /// capabilities, in stable event-number order.
    pub fn open_auto(screen_width: i32, screen_height: i32) -> Result<Self, String> {
        Self::validate_screen(screen_width, screen_height)?;
        let candidates = discover_event_devices(Path::new(INPUT_DIR))?;
        if candidates.is_empty() {
            return Err(format!("no input event devices found in {INPUT_DIR}"));
        }
        let mut rejected = Vec::new();
        for path in &candidates {
            let fd = match open_device(path) {
                Ok(fd) => fd,
                Err(err) => {
                    rejected.push(err);
                    continue;
                }
            };
            match device_has_touch_capabilities(fd) {
                Ok(true) => return Ok(Self::from_fd(fd, path, screen_width, screen_height)),
                Ok(false) => {
                    unsafe { libc::close(fd) };
                    rejected.push(format!("{}: not a touchscreen", path.display()));
                }
                Err(err) => {
                    unsafe { libc::close(fd) };
                    rejected.push(format!("{}: {err}", path.display()));
                }
            }
        }
        Err(format!(
            "no touchscreen input device found in {INPUT_DIR} (tried {} candidates: {})",
            candidates.len(),
            rejected.join("; ")
        ))
    }

    pub fn device_path(&self) -> &Path {
        &self.path
    }

    fn read_event(&self) -> Result<InputEvent, String> {
        let mut event = InputEvent {
            time: libc::timeval {
                tv_sec: 0,
                tv_usec: 0,
            },
            type_: 0,
            code: 0,
            value: 0,
        };
        let size = std::mem::size_of::<InputEvent>();
        let mut read_total = 0usize;
        let bytes = unsafe {
            std::slice::from_raw_parts_mut(&mut event as *mut InputEvent as *mut u8, size)
        };
        while read_total < size {
            let n = unsafe {
                libc::read(
                    self.fd,
                    bytes.as_mut_ptr().add(read_total).cast::<c_void>(),
                    size - read_total,
                )
            };
            if n < 0 {
                let err = std::io::Error::last_os_error();
                if err.kind() == std::io::ErrorKind::Interrupted {
                    continue;
                }
                return Err(format!("read input: {err}"));
            }
            if n == 0 {
                return Err("input device closed".into());
            }
            read_total += n as usize;
        }
        Ok(event)
    }

    /// Wait for one touch release and return screen coordinates.
    pub fn wait_tap(&mut self) -> Result<(i32, i32), String> {
        loop {
            if let Some(TouchEvent::Tap(x, y)) = self.wait_touch_timeout(-1)? {
                return Ok((x, y));
            }
        }
    }

    /// Wait up to `timeout_ms` milliseconds for a touch release. `-1` blocks.
    /// Intermediate finger moves are ignored.
    pub fn wait_tap_timeout(&mut self, timeout_ms: i32) -> Result<Option<(i32, i32)>, String> {
        loop {
            match self.wait_touch_timeout(timeout_ms)? {
                None => return Ok(None),
                Some(TouchEvent::Move(_, _)) => continue,
                Some(TouchEvent::Tap(x, y)) => return Ok(Some((x, y))),
            }
        }
    }

    /// Wait for a touch move while pressed or a touch release. Touch state is
    /// preserved between calls so a press/move event does not lose the release.
    pub fn wait_touch_timeout(&mut self, timeout_ms: i32) -> Result<Option<TouchEvent>, String> {
        loop {
            let mut poll_fd = libc::pollfd {
                fd: self.fd,
                events: libc::POLLIN,
                revents: 0,
            };
            let rc = unsafe { libc::poll(&mut poll_fd, 1, timeout_ms) };
            if rc < 0 {
                let err = std::io::Error::last_os_error();
                if err.kind() == std::io::ErrorKind::Interrupted {
                    continue;
                }
                return Err(format!("poll input: {err}"));
            }
            if rc == 0 {
                return Ok(None);
            }
            let event = self.read_event()?;
            if let Some(event) = self.process_event(event) {
                return Ok(Some(event));
            }
        }
    }

    fn screen_point(&self) -> Option<(i32, i32)> {
        if self.screen_width <= 0 || self.screen_height <= 0 {
            return None;
        }
        let x = map_axis(self.x, self.x_range, self.screen_width);
        let y = map_axis(self.y, self.y_range, self.screen_height);
        if (0..self.screen_width).contains(&x) && (0..self.screen_height).contains(&y) {
            Some((x, y))
        } else {
            None
        }
    }

    fn release_tap(&mut self) -> Option<TouchEvent> {
        self.down = false;
        self.pending_move = false;
        self.screen_point().map(|(x, y)| TouchEvent::Tap(x, y))
    }

    fn process_event(&mut self, event: InputEvent) -> Option<TouchEvent> {
        match (event.type_, event.code) {
            (EV_ABS, ABS_X) | (EV_ABS, ABS_MT_POSITION_X) => {
                self.x = event.value;
                if self.down {
                    self.pending_move = true;
                }
                None
            }
            (EV_ABS, ABS_Y) | (EV_ABS, ABS_MT_POSITION_Y) => {
                self.y = event.value;
                if self.down {
                    self.pending_move = true;
                }
                None
            }
            (EV_ABS, ABS_MT_TRACKING_ID) => {
                if event.value >= 0 {
                    self.down = true;
                    self.pending_move = false;
                    None
                } else if self.down {
                    self.release_tap()
                } else {
                    None
                }
            }
            (EV_KEY, BTN_TOUCH) => {
                if event.value == 1 {
                    self.down = true;
                    None
                } else if event.value == 0 && self.down {
                    self.release_tap()
                } else {
                    None
                }
            }
            (EV_SYN, _) if self.down && self.pending_move => {
                self.pending_move = false;
                self.screen_point().map(|(x, y)| TouchEvent::Move(x, y))
            }
            _ => None,
        }
    }
}

impl Drop for EvdevInput {
    fn drop(&mut self) {
        if self.fd >= 0 {
            unsafe {
                libc::close(self.fd);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(type_: u16, code: u16, value: i32) -> InputEvent {
        InputEvent {
            time: libc::timeval {
                tv_sec: 0,
                tv_usec: 0,
            },
            type_,
            code,
            value,
        }
    }

    fn test_input(screen_width: i32, screen_height: i32) -> EvdevInput {
        EvdevInput {
            fd: -1,
            path: PathBuf::from("/dev/input/event-test"),
            screen_width,
            screen_height,
            x_range: None,
            y_range: None,
            x: 0,
            y: 0,
            down: false,
            pending_move: false,
        }
    }

    fn set_bit(bits: &mut [u8], bit: u16) {
        bits[bit as usize / 8] |= 1u8 << (bit % 8);
    }

    #[test]
    fn detects_touch_capabilities_from_bitmasks() {
        let mut ev = [0u8; 8];
        set_bit(&mut ev, EV_ABS);
        let mut single = [0u8; 8];
        set_bit(&mut single, ABS_X);
        set_bit(&mut single, ABS_Y);
        assert!(!has_touch_capabilities(&ev, &single, &[]));
        let mut keys = [0u8; 42];
        let mut single_ev = ev;
        set_bit(&mut single_ev, EV_KEY);
        assert!(!has_touch_capabilities(&single_ev, &single, &keys));
        set_bit(&mut keys, BTN_TOUCH);
        assert!(has_touch_capabilities(&single_ev, &single, &keys));

        let mut multi = [0u8; 8];
        set_bit(&mut multi, ABS_MT_POSITION_X);
        set_bit(&mut multi, ABS_MT_POSITION_Y);
        set_bit(&mut multi, ABS_MT_TRACKING_ID);
        assert!(has_touch_capabilities(&ev, &multi, &[]));

        let mut no_tracking = multi;
        no_tracking[ABS_MT_TRACKING_ID as usize / 8] = 0;
        assert!(!has_touch_capabilities(&ev, &no_tracking, &[]));

        let mut partial_single = [0u8; 8];
        set_bit(&mut partial_single, ABS_X);
        assert!(!has_touch_capabilities(&single_ev, &partial_single, &keys));
        assert_eq!(eviocgbit_request(0, 8), 0x8008_4520);
        assert_eq!(eviocgbit_request(EV_ABS, 8), 0x8008_4523);
    }

    #[test]
    fn rejects_non_touch_devices_and_short_bitmasks() {
        let mut ev_abs = [0u8; 8];
        set_bit(&mut ev_abs, EV_ABS);
        let mut abs_xy = [0u8; 8];
        set_bit(&mut abs_xy, ABS_X);
        set_bit(&mut abs_xy, ABS_Y);

        let mut ev_key = [0u8; 8];
        set_bit(&mut ev_key, EV_KEY);
        assert!(!has_touch_capabilities(&ev_key, &abs_xy, &[]));

        assert!(!has_touch_capabilities(&[], &abs_xy, &[]));
        assert!(!has_touch_capabilities(&ev_abs, &[0u8; 1], &[]));
        assert!(!has_touch_capabilities(&[1 << EV_ABS], &[0b11], &[]));
    }

    #[test]
    fn maps_axes_with_valid_inverted_and_absent_ranges() {
        assert_eq!(map_axis(0, Some((0, 1000)), 101), 0);
        assert_eq!(map_axis(500, Some((0, 1000)), 101), 50);
        assert_eq!(map_axis(1000, Some((0, 1000)), 101), 100);

        assert_eq!(map_axis(0, Some((1000, 0)), 101), 0);
        assert_eq!(map_axis(500, Some((1000, 0)), 101), 50);
        assert_eq!(map_axis(1000, Some((1000, 0)), 101), 100);

        assert_eq!(map_axis(80, None, 101), 80);
        assert_eq!(map_axis(1000, Some((5, 5)), 101), 100);
        assert_eq!(map_axis(5, None, 1), 0);
        assert_eq!(map_axis(5, Some((0, 1000)), 0), 0);
    }

    #[test]
    fn clamps_out_of_range_coordinates() {
        assert_eq!(map_axis(2000, Some((0, 1000)), 101), 100);
        assert_eq!(map_axis(-100, Some((0, 1000)), 101), 0);
        assert_eq!(map_axis(120, None, 101), 100);
        assert_eq!(map_axis(-5, None, 101), 0);
        assert_eq!(map_axis(i32::MAX, Some((i32::MIN, i32::MAX)), 101), 100);
        assert_eq!(map_axis(i32::MIN, Some((i32::MIN, i32::MAX)), 101), 0);
    }

    #[test]
    fn preserves_touch_state_between_move_and_release() {
        let mut input = test_input(1236, 1648);
        assert!(input
            .process_event(event(EV_ABS, ABS_MT_TRACKING_ID, 0))
            .is_none());
        assert!(input
            .process_event(event(EV_ABS, ABS_MT_POSITION_X, 600))
            .is_none());
        assert!(input
            .process_event(event(EV_ABS, ABS_MT_POSITION_Y, 800))
            .is_none());
        assert_eq!(
            input.process_event(event(EV_SYN, 0, 0)),
            Some(TouchEvent::Move(600, 800))
        );
        // Release arrives in a later call, but the press state is retained.
        assert_eq!(
            input.process_event(event(EV_ABS, ABS_MT_TRACKING_ID, -1)),
            Some(TouchEvent::Tap(600, 800))
        );
        assert!(!input.down);
        assert!(!input.pending_move);
        assert_eq!(input.device_path(), Path::new("/dev/input/event-test"));
    }

    #[test]
    fn clamps_emitted_touch_coordinates_to_screen_bounds() {
        let mut input = test_input(100, 200);
        input.x_range = Some((0, 4095));
        input.y_range = Some((0, 4095));
        assert_eq!(input.process_event(event(EV_KEY, BTN_TOUCH, 1)), None);
        assert_eq!(input.process_event(event(EV_ABS, ABS_X, 9999)), None);
        assert_eq!(input.process_event(event(EV_ABS, ABS_Y, -20)), None);
        assert_eq!(
            input.process_event(event(EV_SYN, 0, 0)),
            Some(TouchEvent::Move(99, 0))
        );
        assert_eq!(
            input.process_event(event(EV_KEY, BTN_TOUCH, 0)),
            Some(TouchEvent::Tap(99, 0))
        );
    }

    #[test]
    fn discards_events_with_invalid_screen() {
        let mut input = test_input(0, 1648);
        assert!(input
            .process_event(event(EV_ABS, ABS_MT_TRACKING_ID, 0))
            .is_none());
        assert!(input
            .process_event(event(EV_ABS, ABS_MT_POSITION_X, 10))
            .is_none());
        assert!(input
            .process_event(event(EV_ABS, ABS_MT_POSITION_Y, 10))
            .is_none());
        assert!(input.process_event(event(EV_SYN, 0, 0)).is_none());
        assert!(input
            .process_event(event(EV_ABS, ABS_MT_TRACKING_ID, -1))
            .is_none());
    }
}
