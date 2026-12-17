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

const PAGE_SIZE: usize = 4096;
const UPDATE_RETRIES: u32 = 4;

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FbLayout {
    width: u32,
    height: u32,
    line_length: usize,
    xoffset: usize,
    offset: usize,
    map_len: usize,
}

fn cstring(path: &Path) -> Result<CString, String> {
    CString::new(path.to_string_lossy().as_bytes())
        .map_err(|_| "path contains a NUL byte".to_string())
}

fn last_error(context: &str) -> String {
    format!("{context}: {}", std::io::Error::last_os_error())
}

fn align_up(value: usize, align: usize) -> Option<usize> {
    if align == 0 {
        return Some(value);
    }
    let rem = value % align;
    if rem == 0 {
        Some(value)
    } else {
        value.checked_add(align - rem)
    }
}

fn compute_offset(yoffset: usize, line_length: usize, xoffset: usize) -> Option<usize> {
    yoffset.checked_mul(line_length)?.checked_add(xoffset)
}

fn checked_span(line_length: usize, height: usize, offset: usize) -> Option<usize> {
    line_length.checked_mul(height)?.checked_add(offset)
}

/// Validate framebuffer geometry and compute the mapped region.
fn compute_layout(var: &FbVarScreeninfo, fix: &FbFixScreeninfo) -> Result<FbLayout, String> {
    if var.bits_per_pixel != 8 {
        return Err(format!(
            "framebuffer is {} bpp; NeoReader {} expects 8-bit grayscale",
            var.bits_per_pixel,
            env!("CARGO_PKG_VERSION")
        ));
    }
    if var.xres == 0 || var.yres == 0 {
        return Err("framebuffer reported invalid dimensions".into());
    }
    let visible_x = var
        .xoffset
        .checked_add(var.xres)
        .ok_or_else(|| "framebuffer xoffset + xres overflow".to_string())?;
    if visible_x > var.xres_virtual {
        return Err(format!(
            "framebuffer xoffset + xres ({}) exceeds xres_virtual ({})",
            visible_x, var.xres_virtual
        ));
    }
    let visible_y = var
        .yoffset
        .checked_add(var.yres)
        .ok_or_else(|| "framebuffer yoffset + yres overflow".to_string())?;
    if visible_y > var.yres_virtual {
        return Err(format!(
            "framebuffer yoffset + yres ({}) exceeds yres_virtual ({})",
            visible_y, var.yres_virtual
        ));
    }
    if fix.line_length == 0 {
        return Err("framebuffer line_length is 0".into());
    }
    if fix.line_length < visible_x {
        return Err(format!(
            "framebuffer line_length ({}) is smaller than xoffset + xres ({})",
            fix.line_length, visible_x
        ));
    }

    let line_length = fix.line_length as usize;
    let xoffset = var.xoffset as usize;
    let yoffset = var.yoffset as usize;
    let height = var.yres as usize;

    let offset = compute_offset(yoffset, line_length, xoffset)
        .ok_or_else(|| "framebuffer memory offset overflow".to_string())?;
    let needed = checked_span(line_length, height, offset)
        .ok_or_else(|| "framebuffer mapped size overflow".to_string())?;
    if fix.smem_len > 0 && needed > fix.smem_len as usize {
        return Err(format!(
            "framebuffer needs {needed} bytes but smem_len is {}",
            fix.smem_len
        ));
    }
    let map_len = align_up(needed, PAGE_SIZE)
        .ok_or_else(|| "framebuffer page-aligned map size overflow".to_string())?;
    if fix.smem_len > 0 && map_len > fix.smem_len as usize {
        return Err(format!(
            "framebuffer aligned map ({map_len} bytes) exceeds smem_len ({})",
            fix.smem_len
        ));
    }

    Ok(FbLayout {
        width: var.xres,
        height: var.yres,
        line_length,
        xoffset,
        offset,
        map_len,
    })
}

pub struct Framebuffer {
    fd: c_int,
    ptr: *mut u8,
    map_len: usize,
    width: u32,
    height: u32,
    line_length: usize,
    xoffset: usize,
    offset: usize,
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
        let layout = match compute_layout(&var, &fix) {
            Ok(layout) => layout,
            Err(err) => {
                unsafe { libc::close(fd) };
                return Err(err);
            }
        };
        let ptr = unsafe {
            libc::mmap(
                std::ptr::null_mut(),
                layout.map_len,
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
        let flags_rc =
            unsafe { libc::ioctl(fd, MXCFB_SET_UPDATE_FLAGS_MTK as _, &mut flags as *mut u32) };
        if flags_rc < 0 {
            let err = last_error("MXCFB_SET_UPDATE_FLAGS_MTK");
            unsafe {
                libc::munmap(ptr, layout.map_len);
                libc::close(fd);
            }
            return Err(err);
        }

        Ok(Self {
            fd,
            ptr: ptr.cast::<u8>(),
            map_len: layout.map_len,
            width: layout.width,
            height: layout.height,
            line_length: layout.line_length,
            xoffset: layout.xoffset,
            offset: layout.offset,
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
        let row_bytes = self.width as usize;
        let expected = row_bytes
            .checked_mul(self.height as usize)
            .ok_or_else(|| "bitmap dimensions overflow".to_string())?;
        if bitmap.pixels.len() < expected {
            return Err(format!(
                "bitmap pixel buffer has {} bytes but {}x{} needs {expected}",
                bitmap.pixels.len(),
                self.width,
                self.height
            ));
        }

        let screen = unsafe { std::slice::from_raw_parts_mut(self.ptr, self.map_len) };
        for row in 0..self.height as usize {
            let dst_start = self.offset + row * self.line_length;
            let dst_end = dst_start + row_bytes;
            let src_start = row * row_bytes;
            let src_end = src_start + row_bytes;
            let dst = screen
                .get_mut(dst_start..dst_end)
                .ok_or_else(|| "framebuffer write out of bounds".to_string())?;
            let src = bitmap
                .pixels
                .get(src_start..src_end)
                .ok_or_else(|| "bitmap pixel read out of bounds".to_string())?;
            dst.copy_from_slice(src);
            let line_end = self.offset - self.xoffset + (row + 1) * self.line_length;
            if dst_end < line_end {
                let pad = screen
                    .get_mut(dst_end..line_end)
                    .ok_or_else(|| "framebuffer padding out of bounds".to_string())?;
                pad.fill(255);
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

        let mut attempt = 0;
        loop {
            attempt += 1;
            let rc = unsafe {
                libc::ioctl(
                    self.fd,
                    MXCFB_SEND_UPDATE_MTK as _,
                    &mut update as *mut UpdateDataMtk,
                )
            };
            if rc == 0 {
                break;
            }
            let err = std::io::Error::last_os_error();
            if err.kind() == std::io::ErrorKind::Interrupted && attempt < UPDATE_RETRIES {
                continue;
            }
            return Err(format!("MXCFB_SEND_UPDATE_MTK: {err}"));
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
        if !self.ptr.is_null() && self.ptr != libc::MAP_FAILED.cast::<u8>() {
            unsafe {
                libc::munmap(self.ptr.cast::<c_void>(), self.map_len);
            }
        }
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

    fn valid_var() -> FbVarScreeninfo {
        FbVarScreeninfo {
            xres: 1236,
            yres: 1648,
            xres_virtual: 1236,
            yres_virtual: 1648,
            bits_per_pixel: 8,
            ..FbVarScreeninfo::default()
        }
    }

    fn valid_fix() -> FbFixScreeninfo {
        FbFixScreeninfo {
            line_length: 1236,
            smem_len: align_up(1236 * 1648, PAGE_SIZE).unwrap() as u32,
            ..FbFixScreeninfo::default()
        }
    }

    #[test]
    fn computes_valid_layout() {
        let layout = compute_layout(&valid_var(), &valid_fix()).unwrap();
        assert_eq!((layout.width, layout.height), (1236, 1648));
        assert_eq!(layout.line_length, 1236);
        assert_eq!(layout.xoffset, 0);
        assert_eq!(layout.offset, 0);
        assert_eq!(layout.map_len, align_up(1236 * 1648, PAGE_SIZE).unwrap());
    }

    #[test]
    fn applies_offsets_to_memory_layout() {
        let var = FbVarScreeninfo {
            xres: 1000,
            yres: 700,
            xres_virtual: 1200,
            yres_virtual: 800,
            xoffset: 100,
            yoffset: 5,
            bits_per_pixel: 8,
            ..FbVarScreeninfo::default()
        };
        let needed = 5 * 1280 + 100 + 700 * 1280;
        let fix = FbFixScreeninfo {
            line_length: 1280,
            smem_len: align_up(needed, PAGE_SIZE).unwrap() as u32,
            ..FbFixScreeninfo::default()
        };
        let layout = compute_layout(&var, &fix).unwrap();
        assert_eq!(layout.offset, 5 * 1280 + 100);
        assert_eq!(layout.xoffset, 100);
        assert_eq!(layout.map_len, align_up(needed, PAGE_SIZE).unwrap());
    }

    #[test]
    fn rejects_invalid_dimensions_and_bpp() {
        let fix = valid_fix();
        let mut var = valid_var();
        var.xres = 0;
        assert!(compute_layout(&var, &fix).is_err());
        let mut var = valid_var();
        var.yres = 0;
        assert!(compute_layout(&var, &fix).is_err());
        let mut var = valid_var();
        var.bits_per_pixel = 16;
        assert!(compute_layout(&var, &fix).is_err());
        let mut fix = valid_fix();
        fix.line_length = 0;
        assert!(compute_layout(&valid_var(), &fix).is_err());
    }

    #[test]
    fn rejects_offsets_outside_virtual_and_line_length() {
        let mut var = valid_var();
        var.xres_virtual = var.xres - 1;
        assert!(compute_layout(&var, &valid_fix()).is_err());

        let mut var = valid_var();
        var.yres_virtual = var.yres - 1;
        assert!(compute_layout(&var, &valid_fix()).is_err());

        let mut var = valid_var();
        var.xoffset = 10;
        var.xres_virtual = var.xres + 10;
        var.yres_virtual = var.yres;
        let mut fix = valid_fix();
        fix.line_length = var.xres + 9;
        fix.smem_len = 0;
        assert!(compute_layout(&var, &fix).is_err());

        var.xoffset = u32::MAX;
        var.xres_virtual = u32::MAX;
        assert!(compute_layout(&var, &valid_fix()).is_err());

        let mut var = valid_var();
        var.yoffset = u32::MAX;
        var.yres_virtual = u32::MAX;
        assert!(compute_layout(&var, &valid_fix()).is_err());
    }

    #[test]
    fn respects_smem_len_and_checks_overflow() {
        let mut fix = valid_fix();
        let needed = 1236usize * 1648usize;
        fix.smem_len = (needed - 1) as u32;
        assert!(compute_layout(&valid_var(), &fix).is_err());

        fix.smem_len = align_up(needed, PAGE_SIZE).unwrap() as u32;
        assert!(compute_layout(&valid_var(), &fix).is_ok());

        fix.smem_len = 0;
        assert!(compute_layout(&valid_var(), &fix).is_ok());

        assert!(compute_offset(usize::MAX, 2, 0).is_none());
        assert!(checked_span(usize::MAX, 2, 0).is_none());
        assert!(checked_span(usize::MAX, 1, 1).is_none());
        assert!(align_up(usize::MAX, PAGE_SIZE).is_none());
    }
}
