#![no_std]

use core::ffi::{c_char, c_int};
use nacreos_abi::EINVARG;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn strlen(str: *const c_char) -> usize {
    let mut len = 0;
    while unsafe { *str.add(len) } != 0 {
        len += 1;
    }
    len
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn strnlen(str: *const c_char, max: usize) -> usize {
    let mut len = 0;
    while unsafe { *str.add(len) } != 0 {
        len += 1;
        if len >= max {
            return len;
        }
    }
    len
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn strcmp(left: *const c_char, right: *const c_char) -> i32 {
    let mut index = 0;
    loop {
        let (left_byte, right_byte) = unsafe { (*left.add(index) as u8, *right.add(index) as u8) };
        if left_byte != right_byte {
            return left_byte as i32 - right_byte as i32;
        }
        if left_byte == 0 {
            return 0;
        }
        index += 1;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn strncmp(left: *const c_char, right: *const c_char, count: usize) -> i32 {
    let mut index = 0;
    while index < count {
        let (left_byte, right_byte) = unsafe { (*left.add(index) as u8, *right.add(index) as u8) };
        if left_byte != right_byte {
            return left_byte as i32 - right_byte as i32;
        }
        if left_byte == 0 {
            return 0;
        }
        index += 1;
    }
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn strcpy(dest: *mut c_char, src: *const c_char) -> *mut c_char {
    let mut index = 0;
    loop {
        let ch = unsafe { *src.add(index) };
        unsafe { *dest.add(index) = ch };
        if ch == 0 {
            return dest;
        }
        index += 1;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn strncpy(
    dest: *mut c_char,
    src: *const c_char,
    count: usize,
) -> *mut c_char {
    if dest.is_null() || src.is_null() {
        return dest;
    }
    if count == 0 {
        return dest;
    }

    let mut index = 0;
    while index + 1 < count {
        let ch = unsafe { *src.add(index) };
        if ch == 0 {
            break;
        }
        unsafe { *dest.add(index) = ch };
        index += 1;
    }
    unsafe { *dest.add(index) = 0 };
    dest
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn isdigit(ch: c_char) -> bool {
    (ch as u8).is_ascii_digit()
}

#[unsafe(no_mangle)]
pub extern "C" fn todigit(c: c_char) -> c_int {
    unsafe {
        if isdigit(c) {
            (c as u8 - b'0') as c_int
        } else {
            -EINVARG
        }
    }
}
