#![no_std]

use core::ffi::{c_int, c_void};
use core::mem::size_of;
use core::ptr;
use nacreos_abi::{Disk, DiskStream, FileMode, Filesystem, PathPart};

mod fat16_types;
use fat16_types::*;

unsafe extern "C" {
    fn kzalloc(size: usize) -> *mut c_void;
    fn memset(ptr: *mut c_void, c: c_int, size: usize) -> *mut c_void;
    fn create_disk_stream(disk_id: c_int) -> *mut DiskStream;
    fn seek_disk_stream(stream: *mut DiskStream, pos: c_int) -> c_int;
    fn read_disk_stream(stream: *mut DiskStream, out: *mut c_void, total: c_int) -> c_int;
    fn close_disk_stream(stream: *mut DiskStream) -> c_int;
    fn kfree(ptr: *mut c_void);
    static EIO_RS: c_int;
    static ENOMEM_RS: c_int;
    static EINVARG_RS: c_int;
    static EFSNOTUS_RS: c_int;
}

#[unsafe(no_mangle)]
pub static mut fat16_fs: Filesystem = Filesystem {
    resolve: Some(fat16_resolve),
    open: Some(fat16_open),
    name: [0; 20],
};

#[unsafe(no_mangle)]
pub extern "C" fn fat16_init() -> *mut Filesystem {
    let name = b"FAT16\0";
    unsafe {
        let name_dest = core::ptr::addr_of_mut!(fat16_fs.name).cast::<u8>();
        for (index, byte) in name.iter().enumerate() {
            *name_dest.add(index) = *byte;
        }
        core::ptr::addr_of_mut!(fat16_fs)
    }
}

fn fat16_init_fat_private(disk: *mut Disk, private: *mut FatPrivate) -> c_int {
    if disk.is_null() || private.is_null() {
        return unsafe { -EINVARG_RS };
    }

    unsafe {
        let _ = memset(private.cast(), 0, size_of::<FatPrivate>());
        let disk_id = (*disk).id;
        (*private).cluster_read_stream = create_disk_stream(disk_id);
        (*private).fat_read_stream = create_disk_stream(disk_id);
        (*private).directory_stream = create_disk_stream(disk_id);
        if (*private).cluster_read_stream.is_null()
            || (*private).fat_read_stream.is_null()
            || (*private).directory_stream.is_null()
        {
            return -ENOMEM_RS;
        }
    }

    0
}

fn fat16_sector_to_absolute(disk: *mut Disk, sector: u32) -> Option<c_int> {
    if disk.is_null() {
        return None;
    }

    let sector_size = unsafe { (*disk).sector_size };
    if sector_size <= 0 {
        return None;
    }

    let byte_position = sector.checked_mul(sector_size as u32)?;
    if byte_position > c_int::MAX as u32 {
        return None;
    }

    Some(byte_position as c_int)
}

fn fat16_get_total_items_for_directory(
    disk: *mut Disk,
    stream: *mut DiskStream,
    directory_start_sector: u32,
    max_items: u32,
) -> c_int {
    let directory_start_pos = match fat16_sector_to_absolute(disk, directory_start_sector) {
        Some(position) => position,
        None => return unsafe { -EINVARG_RS },
    };

    if stream.is_null() || unsafe { seek_disk_stream(stream, directory_start_pos) } != 0 {
        return unsafe { -EIO_RS };
    }

    let mut total_items = 0;
    for _ in 0..max_items {
        let mut item = [0u8; size_of::<FatDirectoryItem>()];
        let result = unsafe {
            read_disk_stream(
                stream,
                item.as_mut_ptr().cast::<c_void>(),
                size_of::<FatDirectoryItem>() as c_int,
            )
        };

        if result != 0 {
            return unsafe { -EIO_RS };
        }

        let first_name_byte = item[0];
        if first_name_byte == 0x00 {
            break;
        }

        if first_name_byte != 0xe5 {
            total_items += 1;
        }
    }

    total_items
}

fn fat16_get_root_directory(
    disk: *mut Disk,
    private: *mut FatPrivate,
    directory: *mut FatDirectory,
) -> c_int {
    if disk.is_null() || private.is_null() || directory.is_null() {
        return unsafe { -EINVARG_RS };
    }

    let (fat_copies, sectors_per_fat, reserved_sectors, root_entries) = unsafe {
        (
            ptr::addr_of!((*private).header.primary_header.fat_copies).read_unaligned() as u32,
            ptr::addr_of!((*private).header.primary_header.sectors_per_fat).read_unaligned() as u32,
            ptr::addr_of!((*private).header.primary_header.reserved_sectors).read_unaligned()
                as u32,
            ptr::addr_of!((*private).header.primary_header.root_dir_entries).read_unaligned()
                as u32,
        )
    };

    let root_dir_sector_pos = fat_copies
        .checked_mul(sectors_per_fat)
        .and_then(|sectors| sectors.checked_add(reserved_sectors));

    let root_dir_sector_pos = match root_dir_sector_pos {
        Some(position) => position,
        None => return unsafe { -EIO_RS },
    };

    let root_dir_size = match (root_entries as usize).checked_mul(size_of::<FatDirectoryItem>()) {
        Some(size) if size > 0 && size <= c_int::MAX as usize => size,
        _ => return unsafe { -EIO_RS },
    };

    let sector_size = unsafe { (*disk).sector_size };
    if sector_size <= 0 {
        return unsafe { -EIO_RS };
    }
    let sector_size = sector_size as usize;

    let total_sectors = match root_dir_size
        .checked_add(sector_size - 1)
        .and_then(|size| size.checked_div(sector_size))
    {
        Some(count) => count,
        None => return unsafe { -EIO_RS },
    };

    let ending_sector_pos = match root_dir_sector_pos.checked_add(total_sectors as u32) {
        Some(position) if position <= c_int::MAX as u32 => position as c_int,
        _ => return unsafe { -EIO_RS },
    };

    let stream = unsafe { (*private).directory_stream };

    let total_items =
        fat16_get_total_items_for_directory(disk, stream, root_dir_sector_pos, root_entries);
    if total_items < 0 {
        return total_items;
    }

    let items = unsafe { kzalloc(root_dir_size) }.cast::<FatDirectoryItem>();
    if items.is_null() {
        return unsafe { -ENOMEM_RS };
    }

    let directory_start_pos = match fat16_sector_to_absolute(disk, root_dir_sector_pos) {
        Some(position) => position,
        None => {
            unsafe { kfree(items.cast::<c_void>()) };
            return unsafe { -EIO_RS };
        }
    };

    if unsafe { seek_disk_stream(stream, directory_start_pos) } != 0
        || unsafe { read_disk_stream(stream, items.cast::<c_void>(), root_dir_size as c_int) } != 0
    {
        unsafe { kfree(items.cast::<c_void>()) };
        return unsafe { -EIO_RS };
    }

    unsafe {
        (*directory).item = items;
        (*directory).total = total_items;
        (*directory).sector_pos = root_dir_sector_pos as c_int;
        (*directory).ending_sector_pos = ending_sector_pos;
    }
    0
}

fn fat16_free_private(disk: *mut Disk, private: *mut FatPrivate) {
    if private.is_null() {
        return;
    }

    unsafe {
        if !disk.is_null() && (*disk).fs_private == private.cast::<c_void>() {
            (*disk).fs_private = ptr::null_mut();
        }
        if !(*private).cluster_read_stream.is_null() {
            let _ = close_disk_stream((*private).cluster_read_stream);
        }
        if !(*private).fat_read_stream.is_null() {
            let _ = close_disk_stream((*private).fat_read_stream);
        }
        if !(*private).directory_stream.is_null() {
            let _ = close_disk_stream((*private).directory_stream);
        }
        if !(*private).root_directory.item.is_null() {
            kfree((*private).root_directory.item.cast::<c_void>());
        }
        kfree(private.cast::<c_void>());
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn fat16_resolve(disk: *mut Disk) -> c_int {
    if disk.is_null() {
        return unsafe { -EINVARG_RS };
    }

    let private = unsafe { kzalloc(size_of::<FatPrivate>()) }.cast::<FatPrivate>();
    if private.is_null() {
        return unsafe { -ENOMEM_RS };
    }

    unsafe { (*disk).fs_private = private.cast::<c_void>() };

    let mut result = fat16_init_fat_private(disk, private);
    let mut header_stream = ptr::null_mut();
    if result == 0 {
        header_stream = unsafe { create_disk_stream((*disk).id) };
        if header_stream.is_null() {
            result = unsafe { -ENOMEM_RS };
        }
    }

    if result == 0 {
        result = unsafe {
            read_disk_stream(
                header_stream,
                ptr::addr_of_mut!((*private).header).cast::<c_void>(),
                size_of::<FatH>() as c_int,
            )
        };
        if result != 0 {
            result = unsafe { -EIO_RS };
        }
    }

    if result == 0 {
        let signature =
            unsafe { ptr::addr_of!((*private).header.shared.extended_header.signature).read() };
        if signature != NACREOS_FAT16_SIGNATURE {
            result = unsafe { -EFSNOTUS_RS };
        }
    }

    if result == 0 {
        result = fat16_get_root_directory(disk, private, unsafe {
            ptr::addr_of_mut!((*private).root_directory)
        });
    }

    if !header_stream.is_null() {
        unsafe { close_disk_stream(header_stream) };
    }

    if result < 0 {
        fat16_free_private(disk, private);
    }

    result
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn fat16_open(
    _disk: *mut Disk,
    _path: *mut PathPart,
    _mode: FileMode,
) -> *mut c_void {
    core::ptr::null_mut()
}
