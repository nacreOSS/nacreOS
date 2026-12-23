#![no_std]

mod default8x16;

use core::ffi::c_char;
use core::ptr;

const FONT_WIDTH: u32 = 8;
const FONT_HEIGHT: u32 = 16;
const BLACK: u32 = 0x000000;
const WHITE: u32 = 0xFFFFFF;
const LIGHT_CYAN: u32 = 0x55FFFF;
const LIGHT_RED: u32 = 0xFF5555;
const LIGHT_GREEN: u32 = 0x55FF55;

static mut FRAMEBUFFER: *mut u8 = ptr::null_mut();
static mut FB_WIDTH: u32 = 0;
static mut FB_HEIGHT: u32 = 0;
static mut FB_PITCH: u32 = 0;
static mut FONT: *const u8 = ptr::null();
static mut MAX_COLS: u32 = 0;
static mut MAX_ROWS: u32 = 0;
static mut CURSOR_X: u32 = 0;
static mut CURSOR_Y: u32 = 0;
static mut READY: bool = false;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn vbe_init() -> i32 {
    const BOOT_INFO: *const u32 = 0x500 as *const u32;
    let framebuffer = unsafe { ptr::read_volatile(BOOT_INFO) as *mut u32 };
    let pitch = unsafe { ptr::read_volatile(BOOT_INFO.add(1)) };
    let width = unsafe { ptr::read_volatile(BOOT_INFO.add(2)) };
    let height = unsafe { ptr::read_volatile(BOOT_INFO.add(3)) };
    let font = default8x16::GLYPHS.as_ptr();
    if framebuffer.is_null()
        || font.is_null()
        || width < FONT_WIDTH
        || height < FONT_HEIGHT
        || pitch < width.saturating_mul(4)
    {
        return -1;
    }

    unsafe {
        FRAMEBUFFER = framebuffer.cast();
        FB_WIDTH = width;
        FB_HEIGHT = height;
        FB_PITCH = pitch;
        FONT = font;
        MAX_COLS = width / FONT_WIDTH;
        MAX_ROWS = height / FONT_HEIGHT;
        CURSOR_X = 0;
        CURSOR_Y = 0;
        READY = true;
        clear_screen();
    }
    0
}

unsafe fn put_pixel(x: u32, y: u32, color: u32) {
    let offset = (y as usize) * (unsafe { FB_PITCH as usize }) + (x as usize) * 4;
    unsafe { ptr::write_unaligned(FRAMEBUFFER.add(offset).cast::<u32>(), color) };
}

unsafe fn clear_screen() {
    for y in 0..unsafe { FB_HEIGHT } {
        for x in 0..unsafe { FB_WIDTH } {
            unsafe { put_pixel(x, y, BLACK) };
        }
    }
}

unsafe fn scroll() {
    let rows = unsafe { MAX_ROWS };
    let pitch = unsafe { FB_PITCH as usize };
    let framebuffer = unsafe { FRAMEBUFFER };
    let copy_bytes = unsafe { FB_WIDTH as usize } * 4;
    for y in 0..((rows - 1) * FONT_HEIGHT) as usize {
        let source = (y + FONT_HEIGHT as usize) * pitch;
        let destination = y * pitch;
        for byte in 0..copy_bytes {
            unsafe {
                *framebuffer.wrapping_add(destination + byte) =
                    *framebuffer.wrapping_add(source + byte);
            }
        }
    }
    for y in ((rows - 1) * FONT_HEIGHT)..(rows * FONT_HEIGHT) {
        for x in 0..unsafe { FB_WIDTH } {
            unsafe { put_pixel(x, y, BLACK) };
        }
    }
    unsafe { CURSOR_Y = rows - 1 };
}

unsafe fn advance_line() {
    unsafe {
        CURSOR_X = 0;
        CURSOR_Y += 1;
        if CURSOR_Y >= MAX_ROWS {
            scroll();
        }
    }
}

unsafe fn put_char(ch: u8, color: u32) {
    if ch == b'\n' {
        unsafe { advance_line() };
        return;
    }
    if ch >= 128 {
        return;
    }

    let glyph = unsafe { FONT.add(ch as usize * FONT_HEIGHT as usize) };
    let origin_x = unsafe { CURSOR_X * FONT_WIDTH };
    let origin_y = unsafe { CURSOR_Y * FONT_HEIGHT };
    for row in 0..FONT_HEIGHT {
        let bits = unsafe { *glyph.add(row as usize) };
        for col in 0..FONT_WIDTH {
            let pixel = if bits & (0x80 >> col) != 0 {
                color
            } else {
                BLACK
            };
            unsafe { put_pixel(origin_x + col, origin_y + row, pixel) };
        }
    }
    unsafe {
        CURSOR_X += 1;
        if CURSOR_X >= MAX_COLS {
            advance_line();
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn vbe_print(str: *const c_char, color: u32) {
    if str.is_null() || !unsafe { READY } {
        return;
    }
    let mut i = 0usize;
    loop {
        let ch = unsafe { *str.add(i) as u8 };
        if ch == 0 {
            break;
        }
        unsafe { put_char(ch, color & 0x00FF_FFFF) };
        i += 1;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn vbe_println(str: *const c_char, color: u32) {
    unsafe {
        vbe_print(str, color);
        if READY {
            advance_line();
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn vbe_status_message(str: *const c_char) {
    unsafe {
        vbe_print(b"nacreOS: \0".as_ptr().cast(), LIGHT_CYAN);
        vbe_println(str, WHITE);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn vbe_error_message(str: *const c_char) {
    unsafe {
        vbe_print(b"nacreOS: \0".as_ptr().cast(), LIGHT_RED);
        vbe_println(str, WHITE);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn vbe_test_result(name: *const c_char, passed: i32) {
    unsafe {
        vbe_print(b"[\0".as_ptr().cast(), WHITE);
        if passed != 0 {
            vbe_print(b"PASS\0".as_ptr().cast(), LIGHT_GREEN);
        } else {
            vbe_print(b"FAIL\0".as_ptr().cast(), LIGHT_RED);
        }
        vbe_print(b"] \0".as_ptr().cast(), WHITE);
        vbe_println(name, WHITE);
    }
}
