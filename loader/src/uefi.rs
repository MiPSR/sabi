#![allow(dead_code)]

use core::ffi::c_void;

#[repr(C)]
pub struct SystemTable {
    _header: [u8; 24],
    _firmware_vendor: *const u16,
    _firmware_revision: u32,
    _pad: u32,
    _console_in_handle: *mut c_void,
    pub con_in: *mut SimpleTextInputProtocol,
    _console_out_handle: *mut c_void,
    pub con_out: *mut SimpleTextOutputProtocol,
    _stderr_handle: *mut c_void,
    pub std_err: *mut SimpleTextOutputProtocol,
    pub runtime_services: *mut RuntimeServices,
    pub boot_services: *mut BootServices,
    pub number_of_table_entries: usize,
    pub configuration_table: *mut c_void,
}

#[repr(C)]
pub struct InputKey {
    pub scan_code: u16,
    pub unicode_char: u16,
}

#[repr(C)]
pub struct SimpleTextInputProtocol {
    pub reset: usize,
    pub read_key_stroke: extern "efiapi" fn(*mut Self, *mut InputKey) -> usize,
    pub wait_for_key: usize,
    pub mode: *mut c_void,
}

#[repr(C)]
pub struct SimpleTextOutputProtocol {
    pub reset: usize,
    pub output_string: extern "efiapi" fn(*mut Self, *const u16) -> usize,
    pub test_string: usize,
    pub query_mode: usize,
    pub set_mode: usize,
    pub set_attribute: usize,
    pub clear_screen: extern "efiapi" fn(*mut Self) -> usize,
    pub set_cursor_position: extern "efiapi" fn(*mut Self, usize, usize) -> usize,
    pub enable_cursor: extern "efiapi" fn(*mut Self, bool) -> usize,
}

#[repr(C)]
pub struct Guid {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct PixelBitMask {
    pub red_mask: u32,
    pub green_mask: u32,
    pub blue_mask: u32,
    pub reserved_mask: u32,
}

#[derive(Clone, Copy)]
#[repr(u32)]
pub enum PixelFormat {
    Rgb = 0,
    Bgr = 1,
    BitMask = 2,
    BltOnly = 3,
}

#[repr(C)]
pub struct GraphicsOutputModeInformation {
    pub version: u32,
    pub horizontal_resolution: u32,
    pub vertical_resolution: u32,
    pub pixel_format: PixelFormat,
    pub pixel_information: PixelBitMask,
    pub pixels_per_scan_line: u32,
}

#[repr(C)]
pub struct GraphicsOutputMode {
    pub max_mode: u32,
    pub mode: u32,
    pub info: *mut GraphicsOutputModeInformation,
    pub size_of_info: usize,
    pub frame_buffer_base: usize,
    pub frame_buffer_size: usize,
}

#[repr(C)]
pub struct GraphicsOutputProtocol {
    pub query_mode: usize,
    pub set_mode: usize,
    pub blt: usize,
    pub mode: *mut GraphicsOutputMode,
}

#[repr(C)]
pub struct BootServices {
    _header: [u8; 24],
    _first_28: [usize; 28],
    pub stall: extern "efiapi" fn(usize) -> usize,
    _next_8: [usize; 8],
    pub locate_protocol: extern "efiapi" fn(*const Guid, *mut c_void, *mut *mut c_void) -> usize,
}

#[repr(u32)]
pub enum ResetType {
    Cold = 0,
    Warm = 1,
    Shutdown = 2,
}

#[repr(C)]
pub struct RuntimeServices {
    _header: [u8; 24],
    _get_time: usize,
    _set_time: usize,
    _get_wakeup_time: usize,
    _set_wakeup_time: usize,
    _set_virtual_address_map: usize,
    _convert_pointer: usize,
    _get_variable: usize,
    _get_next_variable_name: usize,
    _set_variable: usize,
    _get_next_high_monotonic_count: usize,
    pub reset_system: extern "efiapi" fn(ResetType, usize, usize, *const c_void),
}
