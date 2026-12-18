#![no_std]

use core::ffi::{c_char, c_int, c_void};

#[repr(C)]
pub struct Disk {
    _private: [u8; 0],
}

#[repr(C)]
pub struct PathPart {
    _private: [u8; 0],
}

pub type FileMode = u32;

pub type FsOpenFunction =
    Option<unsafe extern "C" fn(*mut Disk, *mut PathPart, FileMode) -> *mut c_void>;
pub type FsResolveFunction = Option<unsafe extern "C" fn(*mut Disk) -> c_int>;

#[repr(C)]
pub struct Filesystem {
    pub resolve: FsResolveFunction,
    pub open: FsOpenFunction,
    pub name: [c_char; 20],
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

#[unsafe(no_mangle)]
pub unsafe extern "C" fn fat16_resolve(_disk: *mut Disk) -> c_int {
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn fat16_open(
    _disk: *mut Disk,
    _path: *mut PathPart,
    _mode: FileMode,
) -> *mut c_void {
    core::ptr::null_mut()
}
