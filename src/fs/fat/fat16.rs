#![no_std]

use core::ffi::{c_int, c_void};
use core::mem::size_of;
use core::ptr;
use nacreos_abi::{Disk, DiskStream, FILE_MODE_READ, FileMode, Filesystem, PathPart};

mod fat16_types;
#[path = "fat16/path.rs"]
mod path;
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
    static ERDONLY_RS: c_int;
    fn strncmp(left: *const i8, right: *const i8, count: usize) -> c_int;
}

#[unsafe(no_mangle)]
pub static mut fat16_fs: Filesystem = Filesystem {
    resolve: Some(fat16_resolve),
    open: Some(fat16_open),
    read: Some(fat16_read),
    seek: Some(fat16_seek),
    close: Some(fat16_close),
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
    disk: *mut Disk,
    path: *mut PathPart,
    mode: FileMode,
) -> *mut c_void {
    if mode != FILE_MODE_READ {
        return unsafe { (-(ERDONLY_RS)) as isize as *mut c_void };
    }
    let item = path::fat16_lookup_path(disk, path);
    if item.is_null() {
        return unsafe { (-(EIO_RS)) as isize as *mut c_void };
    }
    let descriptor = unsafe { kzalloc(size_of::<FatItemDescriptor>()) }.cast::<FatItemDescriptor>();
    if descriptor.is_null() {
        path::fat16_free_item(item);
        return unsafe { (-(ENOMEM_RS)) as isize as *mut c_void };
    }
    unsafe {
        (*descriptor).item = item;
        (*descriptor).pos = 0;
    }
    descriptor.cast()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn fat16_read(
    disk: *mut Disk,
    descriptor: *mut c_void,
    size: u32,
    nmemb: u32,
    out: *mut i8,
) -> c_int {
    if disk.is_null() || descriptor.is_null() || out.is_null() || size == 0 {
        return unsafe { -EINVARG_RS };
    }
    let desc = descriptor.cast::<FatItemDescriptor>();
    let item = unsafe { (*desc).item };
    if item.is_null() || unsafe { (*item).item_type } != FAT_ITEM_TYPE_FILE {
        return unsafe { -EINVARG_RS };
    }
    let entry = unsafe { (*item).data.item };
    let file_size = unsafe { ptr::addr_of!((*entry).filesize).read_unaligned() };
    let private = unsafe { (*disk).fs_private.cast::<FatPrivate>() };
    if private.is_null() {
        return unsafe { -EINVARG_RS };
    }
    let cluster_size = unsafe { (*disk).sector_size as u32 }
        .checked_mul(unsafe { (*private).header.primary_header.sectors_per_cluster as u32 })
        .unwrap_or(0);
    if cluster_size == 0 {
        return unsafe { -EIO_RS };
    }
    let mut completed = 0u32;
    while completed < nmemb {
        let offset = unsafe { (*desc).pos };
        let Some(end) = offset.checked_add(size) else {
            return unsafe { -EIO_RS };
        };
        if end > file_size {
            break;
        }
        let mut cluster = path::fat16_directory_item_cluster(entry);
        let steps = offset.checked_div(cluster_size).unwrap_or(0);
        let mut valid = true;
        for _ in 0..steps {
            let fat_pos =
                match (unsafe { (*private).header.primary_header.reserved_sectors as u32 })
                    .checked_mul(unsafe { (*disk).sector_size as u32 })
                    .and_then(|p| p.checked_add(cluster.saturating_mul(2)))
                {
                    Some(p) if p <= c_int::MAX as u32 => p as c_int,
                    _ => {
                        valid = false;
                        break;
                    }
                };
            let mut next = [0u8; 2];
            let stream = unsafe { (*private).fat_read_stream };
            if unsafe { seek_disk_stream(stream, fat_pos) } != 0
                || unsafe { read_disk_stream(stream, next.as_mut_ptr().cast(), 2) } != 0
            {
                valid = false;
                break;
            }
            cluster = u16::from_le_bytes(next) as u32;
            if !(2..0xfff0).contains(&cluster) || cluster == NACREOS_FAT16_BAD_SECTOR as u32 {
                valid = false;
                break;
            }
        }
        if !valid {
            return unsafe { -EIO_RS };
        }
        let first_data = unsafe { (*private).root_directory.ending_sector_pos as u32 };
        let sector =
            match first_data.checked_add((cluster - 2).saturating_mul(unsafe {
                (*private).header.primary_header.sectors_per_cluster as u32
            })) {
                Some(v) => v,
                None => return unsafe { -EIO_RS },
            };
        let absolute = match sector
            .checked_mul(unsafe { (*disk).sector_size as u32 })
            .and_then(|p| p.checked_add(offset.checked_rem(cluster_size).unwrap_or(0)))
        {
            Some(v) if v <= c_int::MAX as u32 => v as c_int,
            _ => return unsafe { -EIO_RS },
        };
        let chunk = core::cmp::min(
            size,
            cluster_size - offset.checked_rem(cluster_size).unwrap_or(0),
        );
        let stream = unsafe { (*private).cluster_read_stream };
        if unsafe { seek_disk_stream(stream, absolute) } != 0
            || unsafe {
                read_disk_stream(
                    stream,
                    out.add((completed * size) as usize).cast(),
                    chunk as c_int,
                )
            } != 0
        {
            return unsafe { -EIO_RS };
        }
        let mut copied = chunk;
        while copied < size {
            let next_offset = offset + copied;
            let mut next_cluster = path::fat16_directory_item_cluster(entry);
            for _ in 0..(next_offset.checked_div(cluster_size).unwrap_or(0)) {
                let pos = unsafe { (*private).header.primary_header.reserved_sectors as u32 }
                    * unsafe { (*disk).sector_size as u32 }
                    + next_cluster * 2;
                let mut bytes = [0u8; 2];
                let fs = unsafe { (*private).fat_read_stream };
                if unsafe { seek_disk_stream(fs, pos as c_int) } != 0
                    || unsafe { read_disk_stream(fs, bytes.as_mut_ptr().cast(), 2) } != 0
                {
                    return unsafe { -EIO_RS };
                }
                next_cluster = u16::from_le_bytes(bytes) as u32;
                if !(2..0xfff0).contains(&next_cluster) {
                    return unsafe { -EIO_RS };
                }
            }
            let sec = first_data
                + (next_cluster - 2)
                    * unsafe { (*private).header.primary_header.sectors_per_cluster as u32 };
            let pos = sec * unsafe { (*disk).sector_size as u32 }
                + next_offset.checked_rem(cluster_size).unwrap_or(0);
            let take = core::cmp::min(
                size - copied,
                cluster_size - next_offset.checked_rem(cluster_size).unwrap_or(0),
            );
            if unsafe { seek_disk_stream(stream, pos as c_int) } != 0
                || unsafe {
                    read_disk_stream(
                        stream,
                        out.add((completed * size + copied) as usize).cast(),
                        take as c_int,
                    )
                } != 0
            {
                return unsafe { -EIO_RS };
            }
            copied += take;
        }
        unsafe {
            (*desc).pos = end;
        }
        completed += 1;
    }
    completed as c_int
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn fat16_seek(desc: *mut c_void, offset: u32, mode: u32) -> c_int {
    if desc.is_null() {
        return unsafe { -EINVARG_RS };
    }
    let file_desc = desc.cast::<FatItemDescriptor>();
    let current = unsafe { (*file_desc).pos };
    let target = match mode {
        0 => offset,
        1 => match current.checked_add(offset) {
            Some(v) => v,
            None => return unsafe { -EIO_RS },
        },
        _ => return unsafe { -EIO_RS },
    };
    unsafe {
        (*file_desc).pos = target;
    }
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn fat16_close(desc: *mut c_void) -> c_int {
    if desc.is_null() {
        return unsafe { -EINVARG_RS };
    }
    let file_desc = desc.cast::<FatItemDescriptor>();
    path::fat16_free_item(unsafe { (*file_desc).item });
    unsafe {
        kfree(desc);
    }
    0
}
