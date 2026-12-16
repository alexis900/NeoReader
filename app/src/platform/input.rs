//! Direct evdev touchscreen input for the standalone Kindle application.

use std::ffi::CString;
use std::os::raw::c_void;
use std::path::Path;

use libc::c_int;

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
    match range {
        Some((min, max)) if max > min => {
            let scaled = (value - min) as i64 * (screen - 1) as i64 / (max - min) as i64;
            scaled.clamp(0, (screen - 1) as i64) as i32
        }
        _ => value.clamp(0, screen - 1),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TouchEvent {
    Move(i32, i32),
    Tap(i32, i32),
}

pub struct EvdevInput {
    fd: c_int,
    screen_width: i32,
    screen_height: i32,
    x_range: Option<(i32, i32)>,
    y_range: Option<(i32, i32)>,
}

impl EvdevInput {
    pub fn open(path: &Path, screen_width: i32, screen_height: i32) -> Result<Self, String> {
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
        let x_range = axis_range(fd, ABS_MT_POSITION_X).or_else(|| axis_range(fd, ABS_X));
        let y_range = axis_range(fd, ABS_MT_POSITION_Y).or_else(|| axis_range(fd, ABS_Y));
        Ok(Self {
            fd,
            screen_width,
            screen_height,
            x_range,
            y_range,
        })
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
    pub fn wait_tap(&self) -> Result<(i32, i32), String> {
        loop {
            if let Some(TouchEvent::Tap(x, y)) = self.wait_touch_timeout(-1)? {
                return Ok((x, y));
            }
        }
    }

    /// Wait up to `timeout_ms` milliseconds for a touch release. `-1` blocks.
    /// Intermediate finger moves are ignored.
    pub fn wait_tap_timeout(&self, timeout_ms: i32) -> Result<Option<(i32, i32)>, String> {
        loop {
            match self.wait_touch_timeout(timeout_ms)? {
                None => return Ok(None),
                Some(TouchEvent::Move(_, _)) => continue,
                Some(TouchEvent::Tap(x, y)) => return Ok(Some((x, y))),
            }
        }
    }

    /// Wait for a touch move while pressed or a touch release.
    pub fn wait_touch_timeout(&self, timeout_ms: i32) -> Result<Option<TouchEvent>, String> {
        let mut x = 0i32;
        let mut y = 0i32;
        let mut down = false;
        let mut pending_move = false;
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
            match (event.type_, event.code) {
                (EV_ABS, ABS_X) | (EV_ABS, ABS_MT_POSITION_X) => {
                    x = event.value;
                    if down {
                        pending_move = true;
                    }
                }
                (EV_ABS, ABS_Y) | (EV_ABS, ABS_MT_POSITION_Y) => {
                    y = event.value;
                    if down {
                        pending_move = true;
                    }
                }
                (EV_ABS, ABS_MT_TRACKING_ID) => {
                    if event.value >= 0 {
                        down = true;
                    } else if down {
                        return Ok(Some(TouchEvent::Tap(
                            map_axis(x, self.x_range, self.screen_width),
                            map_axis(y, self.y_range, self.screen_height),
                        )));
                    }
                }
                (EV_KEY, BTN_TOUCH) => {
                    if event.value == 1 {
                        down = true;
                    } else if event.value == 0 && down {
                        return Ok(Some(TouchEvent::Tap(
                            map_axis(x, self.x_range, self.screen_width),
                            map_axis(y, self.y_range, self.screen_height),
                        )));
                    }
                }
                (EV_SYN, _) if down && pending_move => {
                    return Ok(Some(TouchEvent::Move(
                        map_axis(x, self.x_range, self.screen_width),
                        map_axis(y, self.y_range, self.screen_height),
                    )));
                }
                _ => {}
            }
        }
    }
}

impl Drop for EvdevInput {
    fn drop(&mut self) {
        unsafe {
            libc::close(self.fd);
        }
    }
}
