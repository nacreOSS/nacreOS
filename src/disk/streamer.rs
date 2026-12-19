#![no_std]

use core::ffi::c_void;
use core::ptr;
use nacreos_abi::{Disk, DiskStream};

struct DiskStreamState {
    position: u32,
    disk: *mut Disk,
    sector_buffer: *mut u8,
}

// get c stuff
unsafe extern "C" {
    static EINVARG_RS: i32;
    static NACREOS_SECTOR_SIZE_RS: u32;
    fn disk_get(index: i32) -> *mut Disk;
    fn disk_read_block(disk: *mut Disk, lba: u32, total: i32, buf: *mut c_void) -> i32;
    fn kzalloc(size: usize) -> *mut c_void;
    fn kfree(ptr: *mut c_void);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn create_disk_stream(id: i32) -> *mut DiskStream {
    let disk = unsafe { disk_get(id) };
    if disk.is_null() {
        return ptr::null_mut();
    }

    let sector_size = unsafe { NACREOS_SECTOR_SIZE_RS };
    if !sector_size.is_power_of_two() {
        return ptr::null_mut();
    }

    let stream = unsafe { kzalloc(core::mem::size_of::<DiskStreamState>()) }
        .cast::<DiskStreamState>();
    if stream.is_null() {
        return ptr::null_mut();
    }

    let sector_buffer = unsafe { kzalloc(sector_size as usize) }.cast::<u8>();
    if sector_buffer.is_null() {
        unsafe { kfree(stream.cast::<c_void>()) };
        return ptr::null_mut();
    }

    unsafe {
        stream.write(DiskStreamState {
            position: 0,
            disk,
            sector_buffer,
        });
    }
    stream.cast::<DiskStream>()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn seek_disk_stream(stream: *mut DiskStream, pos: i32) -> i32 {
    if stream.is_null() || pos < 0 {
        return unsafe { -EINVARG_RS };
    }

    unsafe { (*stream.cast::<DiskStreamState>()).position = pos as u32 };
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn read_disk_stream(
    stream: *mut DiskStream,
    out: *mut c_void,
    total: i32,
) -> i32 {
    if stream.is_null() || total < 0 || (total > 0 && out.is_null()) {
        return unsafe { -EINVARG_RS };
    }

    let mut remaining = total as usize;
    let mut output = out.cast::<u8>();

    while remaining > 0 {
        let stream = stream.cast::<DiskStreamState>();
        let (disk, position, sector_buffer) =
            unsafe { ((*stream).disk, (*stream).position, (*stream).sector_buffer) };
        let sector_size = unsafe { NACREOS_SECTOR_SIZE_RS };
        if disk.is_null() {
            return unsafe { -EINVARG_RS };
        }
        if !sector_size.is_power_of_two() {
            return unsafe { -EINVARG_RS };
        }

        let sector_shift = sector_size.trailing_zeros();
        let offset = (position & (sector_size - 1)) as usize;
        let chunk_size = remaining.min(sector_size as usize - offset);
        let result = unsafe {
            disk_read_block(
                disk,
                position >> sector_shift,
                1,
                sector_buffer.cast::<c_void>(),
            )
        };
        if result < 0 {
            return result;
        }

        let mut source = sector_buffer.wrapping_add(offset);
        for _ in 0..chunk_size {
            let byte = unsafe { *source };
            unsafe { output.write(byte) };
            source = source.wrapping_add(1);
            output = output.wrapping_add(1);
        }
        remaining -= chunk_size;
        unsafe {
            (*stream).position = match position.checked_add(chunk_size as u32) {
                Some(next) => next,
                None => return -EINVARG_RS,
            };
        }
    }

    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn close_disk_stream(stream: *mut DiskStream) -> i32 {
    if stream.is_null() {
        return unsafe { -EINVARG_RS };
    }
    let stream = stream.cast::<DiskStreamState>();
    unsafe {
        kfree((*stream).sector_buffer.cast::<c_void>());
        kfree(stream.cast::<c_void>());
    }
    0
}
