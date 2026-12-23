#![no_std]

use core::ffi::c_void;
use core::ptr;
use core::ptr::NonNull;
use nacreos_abi::{Disk, DiskStream, EINVARG, NACREOS_SECTOR_SIZE};

struct DiskStreamState {
    position: u32,
    disk: NonNull<Disk>,
    sector_buffer: NonNull<u8>,
}

// get c stuff
unsafe extern "C" {
    fn disk_get(index: i32) -> *mut Disk;
    fn disk_read_block(disk: *mut Disk, lba: u32, total: i32, buf: *mut c_void) -> i32;
    fn kzalloc(size: usize) -> *mut c_void;
    fn kfree(ptr: *mut c_void);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn create_disk_stream(id: i32) -> *mut DiskStream {
    let disk = unsafe { disk_get(id) };
    let Some(disk) = NonNull::new(disk) else {
        return ptr::null_mut();
    };

    let sector_size = NACREOS_SECTOR_SIZE;
    if !sector_size.is_power_of_two() || sector_size == 0 {
        return ptr::null_mut();
    }

    let stream =
        unsafe { kzalloc(core::mem::size_of::<DiskStreamState>()) }.cast::<DiskStreamState>();
    let Some(stream) = NonNull::new(stream) else {
        return ptr::null_mut();
    };

    let Some(sector_buffer) = NonNull::new(unsafe { kzalloc(sector_size as usize) }.cast::<u8>())
    else {
        unsafe { kfree(stream.as_ptr().cast::<c_void>()) };
        return ptr::null_mut();
    };

    unsafe {
        stream.write(DiskStreamState {
            position: 0,
            disk,
            sector_buffer,
        });
    }
    stream.as_ptr().cast::<DiskStream>()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn seek_disk_stream(stream: *mut DiskStream, pos: i32) -> i32 {
    let Some(mut stream) = NonNull::new(stream.cast::<DiskStreamState>()) else {
        return -EINVARG;
    };
    if pos < 0 {
        return -EINVARG;
    }

    unsafe { stream.as_mut() }.position = pos as u32;
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn read_disk_stream(
    stream: *mut DiskStream,
    out: *mut c_void,
    total: i32,
) -> i32 {
    let Some(mut stream) = NonNull::new(stream.cast::<DiskStreamState>()) else {
        return -EINVARG;
    };
    if total < 0 || (total > 0 && out.is_null()) {
        return -EINVARG;
    }

    let mut remaining = total as usize;
    let mut output = out.cast::<u8>();

    while remaining > 0 {
        let state = unsafe { stream.as_mut() };
        let (disk, position, sector_buffer) = (state.disk, state.position, state.sector_buffer);
        let sector_size = NACREOS_SECTOR_SIZE;
        if sector_size == 0 || !sector_size.is_power_of_two() {
            return -EINVARG;
        }

        let sector_shift = sector_size.trailing_zeros();
        let offset = (position & (sector_size - 1)) as usize;
        let chunk_size = remaining.min(sector_size as usize - offset);
        let result = unsafe {
            disk_read_block(
                disk.as_ptr(),
                position >> sector_shift,
                1,
                sector_buffer.as_ptr().cast::<c_void>(),
            )
        };
        if result < 0 {
            return result;
        }

        unsafe { ptr::copy_nonoverlapping(sector_buffer.as_ptr().add(offset), output, chunk_size) };
        output = unsafe { output.add(chunk_size) };
        remaining -= chunk_size;
        state.position = match position.checked_add(chunk_size as u32) {
            Some(next) => next,
            None => return -EINVARG,
        };
    }

    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn close_disk_stream(stream: *mut DiskStream) -> i32 {
    let Some(stream) = NonNull::new(stream.cast::<DiskStreamState>()) else {
        return -EINVARG;
    };
    unsafe {
        kfree(stream.as_ref().sector_buffer.as_ptr().cast::<c_void>());
        kfree(stream.as_ptr().cast::<c_void>());
    }
    0
}
