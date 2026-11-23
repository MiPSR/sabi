use core::ffi::c_void;
use core::ptr::copy_nonoverlapping;

use crate::uefi::{GraphicsOutputProtocol, Guid, PixelFormat, SystemTable};

const GOP_GUID: Guid = Guid {
    data1: 0x9042_a9de,
    data2: 0x23dc,
    data3: 0x4a38,
    data4: [0x96, 0xfb, 0x7a, 0xde, 0xd0, 0x80, 0x51, 0x6a],
};

pub struct Renderer {
    pub width: usize,
    pub height: usize,
    pitch: usize,
    framebuffer: *mut u32,
    mode: PixelFormat,
    bitmask: Option<crate::uefi::PixelBitMask>,
    backbuffer: &'static mut [u32],
}

const MAX_SHADOW_PIXELS: usize = 1920 * 1080;

static mut SHADOW_BUFFER: [u32; MAX_SHADOW_PIXELS] = [0; MAX_SHADOW_PIXELS];

impl Renderer {
    pub unsafe fn new(system_table: &SystemTable) -> Option<Self> {
        let boot_services = system_table.boot_services;
        if boot_services.is_null() {
            return None;
        }

        let mut raw: *mut c_void = core::ptr::null_mut();
        let status = ((*boot_services).locate_protocol)(&GOP_GUID, core::ptr::null_mut(), &mut raw);
        if status != 0 || raw.is_null() {
            return None;
        }

        let gop = &mut *(raw as *mut GraphicsOutputProtocol);
        let mode = &mut *gop.mode;
        let info = &mut *mode.info;
        let needed = info.horizontal_resolution as usize * info.vertical_resolution as usize;
        if needed == 0 || needed > MAX_SHADOW_PIXELS {
            return None;
        }

        let shadow = &mut SHADOW_BUFFER[..needed];
        shadow.fill(0);

        Some(Self {
            width: info.horizontal_resolution as usize,
            height: info.vertical_resolution as usize,
            pitch: info.pixels_per_scan_line as usize,
            framebuffer: mode.frame_buffer_base as *mut u32,
            mode: info.pixel_format,
            bitmask: match info.pixel_format {
                PixelFormat::BitMask => Some(info.pixel_information),
                _ => None,
            },
            backbuffer: shadow,
        })
    }

    pub unsafe fn clear(&mut self, color: u32) {
        self.backbuffer.fill(color);
    }

    pub unsafe fn fill_rect(&self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        let x0 = x.max(0) as usize;
        let y0 = y.max(0) as usize;
        let x1 = (x + w).min(self.width as i32).max(0) as usize;
        let y1 = (y + h).min(self.height as i32).max(0) as usize;

        for yy in y0..y1 {
            let row = self.backbuffer.as_ptr().add(yy * self.width) as *mut u32;
            for xx in x0..x1 {
                row.add(xx).write_volatile(color);
            }
        }
    }

    pub unsafe fn draw_border(&self, color: u32) {
        self.fill_rect(0, 0, self.width as i32, 8, color);
        self.fill_rect(0, 0, 8, self.height as i32, color);
        self.fill_rect((self.width as i32) - 8, 0, 8, self.height as i32, color);
        self.fill_rect(0, (self.height as i32) - 8, self.width as i32, 8, color);
    }

    pub unsafe fn present(&self) {
        for y in 0..self.height {
            let src = self.backbuffer.as_ptr().add(y * self.width);
            let dst = self.framebuffer.add(y * self.pitch);
            copy_nonoverlapping(src, dst, self.width);
        }
    }

    pub fn color(&self, r: u8, g: u8, b: u8) -> u32 {
        match self.mode {
            PixelFormat::Rgb => ((r as u32) << 16) | ((g as u32) << 8) | (b as u32),
            PixelFormat::Bgr | PixelFormat::BltOnly => {
                ((b as u32) << 16) | ((g as u32) << 8) | (r as u32)
            }
            PixelFormat::BitMask => {
                if let Some(mask) = self.bitmask {
                    pack_mask(r, mask.red_mask)
                        | pack_mask(g, mask.green_mask)
                        | pack_mask(b, mask.blue_mask)
                } else {
                    ((b as u32) << 16) | ((g as u32) << 8) | (r as u32)
                }
            }
        }
    }
}

fn pack_mask(value: u8, mask: u32) -> u32 {
    if mask == 0 {
        return 0;
    }

    let shift = mask.trailing_zeros();
    let width = 32 - mask.leading_zeros() - shift;
    let max = if width >= 32 {
        u32::MAX
    } else {
        (1u32 << width) - 1
    };
    let scaled = ((value as u32 * max) + 127) / 255;
    (scaled & max) << shift
}
