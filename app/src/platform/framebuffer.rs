//! Direct Linux framebuffer / Kindle MTK mxcfb backend.
//! No KOReader or FBInk binary is used.

use std::ffi::{c_void, CString};
use std::path::Path;

use libc::{c_int, c_ulong};
use neoreader_engine::Bitmap;

const FBIOGET_VSCREENINFO: c_ulong = 0x4600;
const FBIOGET_FSCREENINFO: c_ulong = 0x4602;
const MXCFB_SEND_UPDATE_MTK: c_ulong = 1_080_051_246;
const MXCFB_SET_UPDATE_FLAGS_MTK: c_ulong = 1_074_021_947;

const UPDATE_MODE_PARTIAL: u32 = 0;
const UPDATE_MODE_FULL: u32 = 1;
const MTK_WAVEFORM_MODE_GC16: u32 = 2;
const MTK_WAVEFORM_MODE_AUTO: u32 = 257;
const MTK_WAVEFORM_MODE_DU: u32 = 1;
const TEMP_USE_AMBIENT: i32 = 4096;
const UPDATE_FLAGS_FAST_MODE: u32 = 0x8000_0001;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct FbBitfield {
    offset: u32,
    length: u32,
    msb_right: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct FbVarScreeninfo {
    xres: u32,
    yres: u32,
    xres_virtual: u32,
    yres_virtual: u32,
    xoffset: u32,
    yoffset: u32,
    bits_per_pixel: u32,
    grayscale: u32,
    red: FbBitfield,
    green: FbBitfield,
    blue: FbBitfield,
    transp: FbBitfield,
    nonstd: u32,
    activate: u32,
    height: u32,
    width: u32,
    accel_flags: u32,
    pixclock: u32,
    left_margin: u32,
    right_margin: u32,
    upper_margin: u32,
    lower_margin: u32,
    hsync_len: u32,
    vsync_len: u32,
    sync: u32,
    vmode: u32,
    rotate: u32,
    colorspace: u32,
    reserved: [u32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct FbFixScreeninfo {
    id: [u8; 16],
    smem_start: libc::c_ulong,
    smem_len: u32,
    type_: u32,
    type_aux: u32,
    visual: u32,
    xpanstep: u16,
    ypanstep: u16,
    ywrapstep: u16,
    line_length: u32,
    mmio_start: libc::c_ulong,
    mmio_len: u32,
    accel: u32,
    capabilities: u16,
    reserved: [u16; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct FbRect {
    top: u32,
    left: u32,
    width: u32,
    height: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct FbAltBufferData {
    phys_addr: u32,
    width: u32,
    height: u32,
    alt_update_region: FbRect,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct FbSwipeData {
    direction: u32,
    steps: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct UpdateDataMtk {
    update_region: FbRect,
    waveform_mode: u32,
    update_mode: u32,
    update_marker: u32,
    temp: i32,
    flags: u32,
    dither_mode: i32,
    quant_bit: i32,
    alt_buffer_data: FbAltBufferData,
    swipe_data: FbSwipeData,
    hist_bw_waveform_mode: u32,
    hist_gray_waveform_mode: u32,
    ts_pxp: u32,
    ts_epdc: u32,
}

fn cstring(path: &Path) -> Result<CString, String> {
    CString::new(path.to_string_lossy().as_bytes())
        .map_err(|_| "path contains a NUL byte".to_string())
}

fn last_error(context: &str) -> String {
    format!("{context}: {}", std::io::Error::last_os_error())
}

pub struct Framebuffer {
    fd: c_int,
    ptr: *mut u8,
    map_len: usize,
    width: u32,
    height: u32,
    line_length: usize,
    marker: u32,
}

impl Framebuffer {
    pub fn open(path: &Path) -> Result<Self, String> {
        let cpath = cstring(path)?;
        let fd = unsafe { libc::open(cpath.as_ptr(), libc::O_RDWR | libc::O_CLOEXEC) };
        if fd < 0 {
            return Err(last_error("open framebuffer"));
        }

        let mut var = FbVarScreeninfo::default();
        let mut fix = FbFixScreeninfo::default();
        let var_rc = unsafe { libc::ioctl(fd, FBIOGET_VSCREENINFO as _, &mut var) };
        if var_rc < 0 {
            let err = last_error("FBIOGET_VSCREENINFO");
            unsafe { libc::close(fd) };
            return Err(err);
        }
        let fix_rc = unsafe { libc::ioctl(fd, FBIOGET_FSCREENINFO as _, &mut fix) };
        if fix_rc < 0 {
            let err = last_error("FBIOGET_FSCREENINFO");
            unsafe { libc::close(fd) };
            return Err(err);
        }
        if var.bits_per_pixel != 8 {
            unsafe { libc::close(fd) };
            return Err(format!(
                "framebuffer is {} bpp; NeoReader {} expects 8-bit grayscale",
                var.bits_per_pixel,
                env!("CARGO_PKG_VERSION")
            ));
        }
        if var.xres == 0 || var.yres == 0 || fix.line_length == 0 {
            unsafe { libc::close(fd) };
            return Err("framebuffer reported invalid dimensions".into());
        }
        let fb_size = fix.line_length as usize * var.yres as usize;
        let map_len = (fb_size + 4095) & !4095;
        let ptr = unsafe {
            libc::mmap(
                std::ptr::null_mut(),
                map_len,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_SHARED,
                fd,
                0,
            )
        };
        if ptr == libc::MAP_FAILED {
            let err = last_error("mmap framebuffer");
            unsafe { libc::close(fd) };
            return Err(err);
        }

        // Disable silent REAGL promotion on Kindle MTK, as KOReader does.
        let mut flags: u32 = UPDATE_FLAGS_FAST_MODE;
        unsafe {
            libc::ioctl(fd, MXCFB_SET_UPDATE_FLAGS_MTK as _, &mut flags as *mut u32);
        }

        Ok(Self {
            fd,
            ptr: ptr.cast::<u8>(),
            map_len,
            width: var.xres,
            height: var.yres,
            line_length: fix.line_length as usize,
            marker: 0,
        })
    }

    pub fn dimensions(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    pub fn present(&mut self, bitmap: &Bitmap, full_refresh: bool) -> Result<(), String> {
        if bitmap.width != self.width || bitmap.height != self.height {
            return Err(format!(
                "bitmap {}x{} does not match framebuffer {}x{}",
                bitmap.width, bitmap.height, self.width, self.height
            ));
        }
        let screen = unsafe { std::slice::from_raw_parts_mut(self.ptr, self.map_len) };
        let row_bytes = bitmap.width as usize;
        let stride = self.line_length;
        let rows = bitmap.height as usize;
        for row in 0..rows {
            let dst = row * stride;
            let src = row * row_bytes;
            let copy_bytes = row_bytes.min(stride);
            screen[dst..dst + copy_bytes].copy_from_slice(&bitmap.pixels[src..src + copy_bytes]);
            if stride > copy_bytes {
                for byte in &mut screen[dst + copy_bytes..dst + stride] {
                    *byte = 255;
                }
            }
        }

        let mut update = UpdateDataMtk {
            update_region: FbRect {
                top: 0,
                left: 0,
                width: self.width,
                height: self.height,
            },
            ..UpdateDataMtk::default()
        };
        if full_refresh {
            update.waveform_mode = MTK_WAVEFORM_MODE_GC16;
            update.update_mode = UPDATE_MODE_FULL;
        } else {
            update.waveform_mode = MTK_WAVEFORM_MODE_AUTO;
            update.update_mode = UPDATE_MODE_PARTIAL;
        }
        self.marker = self.marker.wrapping_add(1).max(1);
        update.update_marker = self.marker;
        update.temp = TEMP_USE_AMBIENT;
        update.flags = 0;
        update.dither_mode = 0;
        update.quant_bit = 0;
        update.hist_bw_waveform_mode = MTK_WAVEFORM_MODE_DU;
        update.hist_gray_waveform_mode = MTK_WAVEFORM_MODE_GC16;

        let rc = unsafe {
            libc::ioctl(
                self.fd,
                MXCFB_SEND_UPDATE_MTK as _,
                &mut update as *mut UpdateDataMtk,
            )
        };
        if rc < 0 {
            return Err(last_error("MXCFB_SEND_UPDATE_MTK"));
        }
        std::thread::sleep(std::time::Duration::from_millis(if full_refresh {
            250
        } else {
            120
        }));
        Ok(())
    }
}

impl Drop for Framebuffer {
    fn drop(&mut self) {
        if !self.ptr.is_null() {
            unsafe {
                libc::munmap(self.ptr.cast::<c_void>(), self.map_len);
            }
        }
        unsafe {
            libc::close(self.fd);
        }
    }
}
