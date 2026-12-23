#![no_std]

// These repr(C) declarations mirror the canonical C definitions in
// types.h. Keep both sides in sync when changing the shared ABI.
use core::ffi::{c_char, c_int, c_void};

pub const EIO: c_int = 1;
pub const EINVARG: c_int = 2;
pub const ENOMEM: c_int = 3;
pub const EFSNOTUS: c_int = 5;
pub const ERDONLY: c_int = 5;
pub const NACREOS_SECTOR_SIZE: u32 = 512;

pub type NacreosDiskType = u32;
pub const NACREOS_DISK_TYPE_REAL: NacreosDiskType = 0;

pub type FileSeekMode = u32;
pub const SEEK_SET: FileSeekMode = 0;
pub const SEEK_CUR: FileSeekMode = 1;
pub const SEEK_END: FileSeekMode = 2;

pub type FileMode = u32;
pub const FILE_MODE_READ: FileMode = 0;
pub const FILE_MODE_WRITE: FileMode = 1;
pub const FILE_MODE_APPEND: FileMode = 2;
pub const FILE_MODE_INVALID: FileMode = 3;

#[repr(C)]
pub struct PathRoot {
    pub drive_no: c_int,
    pub first: *mut PathPart,
}

#[repr(C)]
pub struct PathPart {
    pub part: *const c_char,
    pub next: *mut PathPart,
}

#[repr(C)]
pub struct Disk {
    pub disk_type: NacreosDiskType,
    pub sector_size: c_int,
    pub id: c_int,
    pub filesystem: *mut Filesystem,
    pub fs_private: *mut c_void,
}

pub type FsOpenFunction =
    Option<unsafe extern "C" fn(*mut Disk, *mut PathPart, FileMode) -> *mut c_void>;
pub type FsResolveFunction = Option<unsafe extern "C" fn(*mut Disk) -> c_int>;
pub type FsReadFunction =
    Option<unsafe extern "C" fn(*mut Disk, *mut c_void, u32, u32, *mut c_char) -> c_int>;
pub type FsSeekFunction = Option<unsafe extern "C" fn(*mut c_void, u32, FileSeekMode) -> c_int>;
pub type FsCloseFunction = Option<unsafe extern "C" fn(*mut c_void) -> c_int>;
pub type FsStatFunction = Option<unsafe extern "C" fn(*mut c_void, *mut u32) -> c_int>;

#[repr(C)]
pub struct Filesystem {
    pub resolve: FsResolveFunction,
    pub open: FsOpenFunction,
    pub read: FsReadFunction,
    pub seek: FsSeekFunction,
    pub close: FsCloseFunction,
    pub stat: FsStatFunction,
    pub name: [c_char; 20],
}

#[repr(C)]
pub struct FileDescriptor {
    pub index: c_int,
    pub filesystem: *mut Filesystem,
    pub private: *mut c_void,
    pub disk: *mut Disk,
}

#[repr(C)]
pub struct DiskStream {
    _private: [u8; 0],
}
