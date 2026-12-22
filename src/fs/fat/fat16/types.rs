#![allow(dead_code)]

use core::ffi::c_int;
use nacreos_abi::DiskStream;

pub const NACREOS_FAT16_SIGNATURE: u8 = 0x29;
pub const NACREOS_FAT16_FAT_ENTRY_SIZE: usize = 0x02;
pub const NACREOS_FAT16_BAD_SECTOR: u16 = 0x0ff7;
pub const NACREOS_FAT16_UNUSED: u16 = 0x0000;

pub type FatItemType = u32;
pub const FAT_ITEM_TYPE_DIRECTORY: FatItemType = 0;
pub const FAT_ITEM_TYPE_FILE: FatItemType = 1;

pub const FAT_FILE_READ_ONLY: u8 = 0x01;
pub const FAT_FILE_HIDDEN: u8 = 0x02;
pub const FAT_FILE_SYSTEM: u8 = 0x04;
pub const FAT_FILE_VOLUME_LABEL: u8 = 0x08;
pub const FAT_FILE_SUBDIRECTORY: u8 = 0x10;
pub const FAT_FILE_ARCHIVED: u8 = 0x20;
pub const FAT_FILE_DEVICE: u8 = 0x40;
pub const FAT_FILE_RESERVED: u8 = 0x80;

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct FatHeaderExtended {
    pub drive_number: u8,
    pub win_nt_bit: u8,
    pub signature: u8,
    pub volume_id: u32,
    pub volume_id_string: [u8; 11],
    pub system_id_string: [u8; 8],
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct FatHeader {
    pub short_jmp_ins: [u8; 3],
    pub oem_identifier: [u8; 8],
    pub bytes_per_sector: u16,
    pub sectors_per_cluster: u8,
    pub reserved_sectors: u16,
    pub fat_copies: u8,
    pub root_dir_entries: u16,
    pub number_of_sectors: u16,
    pub media_type: u8,
    pub sectors_per_fat: u16,
    pub sectors_per_track: u16,
    pub number_of_heads: u16,
    pub hidden_sectors: u32,
    pub sectors_big: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union FatHeaderExtendedUnion {
    // unions are ffi types here.
    pub extended_header: FatHeaderExtended,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FatH {
    pub primary_header: FatHeader,
    pub shared: FatHeaderExtendedUnion,
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct FatDirectoryItem {
    pub filename: [u8; 8],
    pub ext: [u8; 3],
    pub attribute: u8,
    pub reserved: u8,
    pub creation_time_tenths_of_a_sec: u8,
    pub creation_time: u16,
    pub creation_date: u16,
    pub last_access: u16,
    pub high_16_bits_first_cluster: u16,
    pub last_mod_time: u16,
    pub last_mod_date: u16,
    pub low_16_bits_first_cluster: u16,
    pub filesize: u32,
}

#[repr(C)]
pub struct FatDirectory {
    pub item: *mut FatDirectoryItem,
    pub total: c_int,
    pub sector_pos: c_int,
    pub ending_sector_pos: c_int,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union FatItemData {
    pub item: *mut FatDirectoryItem,
    pub directory: *mut FatDirectory,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FatItem {
    pub data: FatItemData,
    pub item_type: FatItemType,
}

#[repr(C)]
pub struct FatItemDescriptor {
    pub item: *mut FatItem,
    pub pos: u32,
}

#[repr(C)]
pub struct FatPrivate {
    pub header: FatH,
    pub root_directory: FatDirectory,
    pub cluster_read_stream: *mut DiskStream,
    pub fat_read_stream: *mut DiskStream,
    pub directory_stream: *mut DiskStream,
}
