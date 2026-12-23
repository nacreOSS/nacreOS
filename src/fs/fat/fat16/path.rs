use super::*;
use core::ptr::NonNull;

pub(super) fn fat16_directory_item_cluster(item: *const FatDirectoryItem) -> u32 {
    unsafe {
        (ptr::addr_of!((*item).high_16_bits_first_cluster).read_unaligned() as u32) << 16
            | ptr::addr_of!((*item).low_16_bits_first_cluster).read_unaligned() as u32
    }
}

fn fat16_item_name_matches(item: *const FatDirectoryItem, name: *const i8) -> bool {
    let (Some(item), Some(name)) = (NonNull::new(item.cast_mut()), NonNull::new(name.cast_mut()))
    else {
        return false;
    };
    let mut expected = [0u8; 13];
    let mut used = 0usize;
    unsafe {
        let value = ptr::read_unaligned(item.as_ptr());
        for byte in value.filename {
            if byte == 0 || byte == b' ' {
                break;
            }
            *expected.as_mut_ptr().add(used) = byte.to_ascii_uppercase();
            used += 1;
        }
        if value.ext[0] != 0 && value.ext[0] != b' ' {
            *expected.as_mut_ptr().add(used) = b'.';
            used += 1;
            for byte in value.ext {
                if byte == 0 || byte == b' ' {
                    break;
                }
                *expected.as_mut_ptr().add(used) = byte.to_ascii_uppercase();
                used += 1;
            }
        }
        let mut actual = [0i8; 14];
        let mut n = 0;
        while n < 13 && *name.as_ptr().add(n) != 0 {
            *actual.as_mut_ptr().add(n) = (*name.as_ptr().add(n) as u8).to_ascii_uppercase() as i8;
            n += 1;
        }
        *actual.as_mut_ptr().add(n) = 0;
        *expected.as_mut_ptr().add(used) = 0;
        strncmp(expected.as_ptr().cast(), actual.as_ptr(), 14) == 0
    }
}

fn fat16_find_directory_item(
    directory: *const FatDirectory,
    name: *const i8,
) -> *mut FatDirectoryItem {
    if directory.is_null() {
        return ptr::null_mut();
    }
    unsafe {
        for index in 0..(*directory).total.max(0) as usize {
            let item = (*directory).item.add(index);
            if fat16_item_name_matches(item, name) {
                return item;
            }
        }
    }
    ptr::null_mut()
}

fn fat16_load_directory(disk: *mut Disk, item: *const FatDirectoryItem) -> *mut FatDirectory {
    if disk.is_null() || item.is_null() {
        return ptr::null_mut();
    }
    let attributes = unsafe { ptr::addr_of!((*item).attribute).read() };
    if attributes & FAT_FILE_SUBDIRECTORY == 0 {
        return ptr::null_mut();
    }
    let cluster = fat16_directory_item_cluster(item);
    let private = unsafe { (*disk).fs_private.cast::<FatPrivate>() };
    if private.is_null() || cluster < 2 {
        return ptr::null_mut();
    }
    let spc = unsafe {
        ptr::addr_of!((*private).header.primary_header.sectors_per_cluster).read() as u32
    };
    if spc == 0 {
        return ptr::null_mut();
    }
    let sector = match unsafe { (*private).root_directory.ending_sector_pos as u32 }
        .checked_add((cluster - 2).saturating_mul(spc))
    {
        Some(v) => v,
        None => return ptr::null_mut(),
    };
    let max = unsafe { (*disk).sector_size as u32 }.saturating_mul(spc) / 32;
    let total = fat16_get_total_items_for_directory(
        disk,
        unsafe { (*private).directory_stream },
        sector,
        max,
    );
    if total < 0 {
        return ptr::null_mut();
    }
    let bytes = match (total as usize).checked_mul(size_of::<FatDirectoryItem>()) {
        Some(v) if v > 0 => v,
        _ => return ptr::null_mut(),
    };
    let items = unsafe { kzalloc(bytes) }.cast::<FatDirectoryItem>();
    if items.is_null() {
        return ptr::null_mut();
    }
    let pos = match fat16_sector_to_absolute(disk, sector) {
        Some(p) => p,
        None => {
            unsafe { kfree(items.cast()) };
            return ptr::null_mut();
        }
    };
    let stream = unsafe { (*private).directory_stream };
    if unsafe { seek_disk_stream(stream, pos) } != 0
        || unsafe { read_disk_stream(stream, items.cast(), bytes as c_int) } != 0
    {
        unsafe { kfree(items.cast()) };
        return ptr::null_mut();
    }
    let directory = unsafe { kzalloc(size_of::<FatDirectory>()) }.cast::<FatDirectory>();
    if directory.is_null() {
        unsafe { kfree(items.cast()) };
        return ptr::null_mut();
    }
    unsafe {
        (*directory).item = items;
        (*directory).total = total;
        (*directory).sector_pos = sector as c_int;
        (*directory).ending_sector_pos = sector as c_int + 1;
    }
    directory
}

pub(super) fn fat16_free_item(item: *mut FatItem) {
    if item.is_null() {
        return;
    }
    unsafe {
        if (*item).item_type == FAT_ITEM_TYPE_DIRECTORY {
            let directory = (*item).data.directory;
            if !directory.is_null() {
                if !(*directory).item.is_null() {
                    kfree((*directory).item.cast());
                }
                kfree(directory.cast());
            }
        } else if !(*item).data.item.is_null() {
            kfree((*item).data.item.cast());
        }
        kfree(item.cast());
    }
}

fn fat16_make_item(disk: *mut Disk, entry: *const FatDirectoryItem) -> *mut FatItem {
    let Some(result) = NonNull::new(unsafe { kzalloc(size_of::<FatItem>()) }.cast::<FatItem>())
    else {
        return ptr::null_mut();
    };
    let attrs = unsafe { ptr::addr_of!((*entry).attribute).read() };
    unsafe {
        if attrs & FAT_FILE_SUBDIRECTORY != 0 {
            let dir = fat16_load_directory(disk, entry);
            if dir.is_null() {
                kfree(result.as_ptr().cast());
                return ptr::null_mut();
            }
            (*result.as_ptr()).data.directory = dir;
            (*result.as_ptr()).item_type = FAT_ITEM_TYPE_DIRECTORY;
        } else {
            let copy = kzalloc(size_of::<FatDirectoryItem>()).cast::<FatDirectoryItem>();
            if copy.is_null() {
                kfree(result.as_ptr().cast());
                return ptr::null_mut();
            }
            ptr::copy_nonoverlapping(entry, copy, 1);
            (*result.as_ptr()).data.item = copy;
            (*result.as_ptr()).item_type = FAT_ITEM_TYPE_FILE;
        }
    }
    result.as_ptr()
}

pub(super) fn fat16_lookup_path(disk: *mut Disk, path: *mut PathPart) -> *mut FatItem {
    if disk.is_null() || path.is_null() {
        return ptr::null_mut();
    }
    let private = unsafe { (*disk).fs_private.cast::<FatPrivate>() };
    if private.is_null() {
        return ptr::null_mut();
    }
    let mut directory = unsafe { ptr::addr_of_mut!((*private).root_directory) };
    let mut current: *mut FatItem = ptr::null_mut();
    let mut part = path;
    while !part.is_null() {
        let name = unsafe { (*part).part };
        if name.is_null() {
            fat16_free_item(current);
            return ptr::null_mut();
        }
        if !current.is_null() {
            if unsafe { (*current).item_type } != FAT_ITEM_TYPE_DIRECTORY {
                fat16_free_item(current);
                return ptr::null_mut();
            }
            directory = unsafe { (*current).data.directory };
        }
        let found = fat16_find_directory_item(directory, name);
        if found.is_null() {
            fat16_free_item(current);
            return ptr::null_mut();
        }
        let next = fat16_make_item(disk, found);
        fat16_free_item(current);
        current = next;
        if current.is_null() {
            return current;
        }
        part = unsafe { (*part).next };
    }
    current
}
