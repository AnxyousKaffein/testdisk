//! C ABI de `ntfs.c`, escrita a mano (mismo patron que
//! `batch103-rs`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Disk = c_void;
pub type Partition = c_void;

const PART_UPART: usize = 476;
const PART_SIZE: usize = 392;
const PART_BLOCKSIZE: usize = 420;
const PART_FSNAME: usize = 0;
const PART_INFO: usize = 256;
const PART_SBORG: usize = 400;
const PART_SBOFF: usize = 408;
const SB_SIZE_OFF: usize = 416;
const PT_GPT: usize = 440;
const PT_I386: usize = 460;
const PART_OFFSET: usize = 384;
const PART_ARCH: usize = 496;
const DISK_PREAD_FN: usize = 336;
const DISK_SECTOR_SIZE: usize = 472;
const DISK_GEOM: usize = 256;
const GEOM_HEADS: usize = 8;
const GEOM_SPH: usize = 12;

const UP_NTFS: i32 = 34;
const DEFAULT_SECTOR_SIZE: u64 = 0x200;

const GPT_MS_BASIC_DATA: [u8; 16] = [
    0xa2, 0xa0, 0xd0, 0xeb, 0xe5, 0xb9, 0x33, 0x44, 0x87, 0xc0, 0x68, 0xb6, 0xb7, 0x26, 0x99, 0xc7,
];

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_info(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_error(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_warning(level: c_uint, fmt: *const c_char, ...);
    fn offset2cylinder(disk: *const Disk, offset: u64) -> c_uint;
    fn offset2head(disk: *const Disk, offset: u64) -> c_uint;
    fn offset2sector(disk: *const Disk, offset: u64) -> c_uint;
    fn dump_log(data: *const c_void, len: c_uint);
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn screen_buffer_add(fmt: *const c_char, ...);
    fn arch_i386();
}

type PreadFn = unsafe extern "C" fn(*mut Disk, *mut c_void, c_uint, u64) -> c_int;

// SAFETY: contrato C.
unsafe fn disk_pread(disk: *mut Disk, buf: *mut c_void, size: usize, off: u64) -> usize {
    // SAFETY: contrato C.
    unsafe {
        let base = disk as *const u8;
        let fp = (base.add(DISK_PREAD_FN) as *const PreadFn).read_unaligned();
        let r = fp(disk, buf, size as c_uint, off);
        if r < 0 { 0 } else { r as usize }
    }
}
unsafe fn w32(p: *mut u8, off: usize, v: i32) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut i32, v) }
}
unsafe fn wu32(p: *mut u8, off: usize, v: u32) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut u32, v) }
}
unsafe fn w64(p: *mut u8, off: usize, v: u64) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut u64, v) }
}
unsafe fn r64(p: *const u8, off: usize) -> u64 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const u64).read_unaligned() }
}
unsafe fn wbyte(p: *mut u8, off: usize, v: u8) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut u8, v) }
}
unsafe fn set_info(base: *mut u8, text: &str) {
    // SAFETY: info@256, 128 bytes.
    unsafe {
        let dst = base.add(PART_INFO);
        let bytes = text.as_bytes();
        let n = bytes.len().min(127);
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), dst, n);
        *dst.add(n) = 0;
    }
}
unsafe fn set_guid(base: *mut u8, off: usize, guid: &[u8; 16]) {
    // SAFETY: offsets medidos.
    unsafe {
        std::ptr::copy_nonoverlapping(guid.as_ptr(), base.add(off), 16);
    }
}
unsafe fn le64_at(b: &[u8], off: usize) -> u64 {
    b.get(off..off + 8)
        .map(|s| u64::from_le_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]]))
        .unwrap_or(0)
}
unsafe fn le16_at(b: &[u8], off: usize) -> u16 {
    b.get(off..off + 2)
        .map(|s| u16::from_le_bytes([s[0], s[1]]))
        .unwrap_or(0)
}

/// `ntfs_sector_size` (`src/ntfs.c`).
/// # Safety (C ABI): header valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ntfs_sector_size_impl(boot: *const c_void) -> c_uint {
    // SAFETY: contrato C.
    unsafe {
        let slice = std::slice::from_raw_parts(boot as *const u8, 512);
        port::ntfs_sector_size(slice)
    }
}
unsafe fn test_ntfs_impl(
    disk: *const Disk,
    boot: *const c_void,
    partition: *const Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C (test_NTFS).
    unsafe {
        let slice = std::slice::from_raw_parts(boot as *const u8, 512);
        if !port::ntfs_boot_ok(slice) {
            return 1;
        }
        let dbase = disk as *const u8;
        if verbose > 0 || dump_ind != 0 {
            let off = r64(partition as *const u8, PART_OFFSET);
            log_info(
                8,
                c"NTFS at %u/%u/%u\n".as_ptr(),
                offset2cylinder(disk, off),
                offset2head(disk, off),
                offset2sector(disk, off),
            );
        }
        let heads_hd = (dbase.add(DISK_GEOM + GEOM_HEADS) as *const u32).read_unaligned();
        let sph_hd = (dbase.add(DISK_GEOM + GEOM_SPH) as *const u32).read_unaligned();
        let heads_ntfs = u32::from(le16_at(slice, 26));
        if heads_ntfs != heads_hd {
            screen_buffer_add(
                c"Warning: number of heads/cylinder mismatches %u (NTFS) != %u (HD)\n".as_ptr(),
                heads_ntfs,
                heads_hd,
            );
            log_warning(64, c"heads/cylinder %u (NTFS) != %u (HD)\n".as_ptr(), heads_ntfs, heads_hd);
        }
        let sph_ntfs = u32::from(le16_at(slice, 24));
        if sph_ntfs != sph_hd {
            screen_buffer_add(
                c"Warning: number of sectors per track mismatches %u (NTFS) != %u (HD)\n".as_ptr(),
                sph_ntfs,
                sph_hd,
            );
            log_warning(64, c"sect/track %u (NTFS) != %u (HD)\n".as_ptr(), sph_ntfs, sph_hd);
        }
        let sector_ntfs = port::ntfs_sector_size(slice);
        let sector_hd = r64(dbase, DISK_SECTOR_SIZE) as u32;
        if sector_ntfs != sector_hd {
            screen_buffer_add(
                c"Warning: number of bytes per sector mismatches %u (NTFS) != %u (HD)\n".as_ptr(),
                sector_ntfs,
                sector_hd,
            );
            log_warning(
                64,
                c"Warning: number of bytes per sector mismatches %u (NTFS) != %u (HD)\n".as_ptr(),
                sector_ntfs,
                sector_hd,
            );
        }
        let part_size = r64(partition as *const u8, PART_SIZE);
        if part_size > 0 {
            let bs_sectors = le64_at(slice, 40) + 1;
            if bs_sectors * u64::from(sector_ntfs) > part_size {
                screen_buffer_add(
                    c"Error: size boot_sector %lu > partition %lu\n".as_ptr(),
                    bs_sectors as u64,
                    part_size / u64::from(sector_hd),
                );
                log_error(
                    128,
                    c"Error: size boot_sector %lu > partition %lu\n".as_ptr(),
                    bs_sectors as u64,
                    part_size / u64::from(sector_hd),
                );
                return 1;
            }
            if verbose > 0 && bs_sectors != part_size / u64::from(sector_hd) {
                log_info(
                    8,
                    c"Info: size boot_sector %lu, partition %lu\n".as_ptr(),
                    bs_sectors as u64,
                    part_size / u64::from(sector_hd),
                );
            }
        }
    }
    0
}
/// `test_NTFS` (`src/ntfs.c`).
/// # Safety (C ABI): disk/partition/boot validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn test_NTFS_impl(
    disk: *const Disk,
    boot: *const c_void,
    partition: *const Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { test_ntfs_impl(disk, boot, partition, verbose, dump_ind) }
}
unsafe fn ntfs_get_volume_name_impl(
    disk: *mut Disk,
    partition: *mut Partition,
    boot: &[u8],
) {
    // SAFETY: contrato C (ntfs_get_volume_name).
    unsafe {
        let base = partition as *mut u8;
        *base.add(PART_FSNAME) = 0;
        let spc = boot.get(13).copied().unwrap_or(0) as u32;
        let sector = port::ntfs_sector_size(boot);
        let clusters_per_mft = boot.get(64).copied().unwrap_or(0) as i8;
        let mft_record_size = if clusters_per_mft > 0 {
            (clusters_per_mft as u32) * spc * sector
        } else {
            1u32 << ((-clusters_per_mft) as u32)
        };
        let reserved = u32::from(le16_at(boot, 14)) as u64;
        let mft_lcn = le64_at(boot, 48);
        let mut mft_pos = r64(base, PART_OFFSET)
            + (reserved + mft_lcn * u64::from(spc)) * u64::from(sector);
        mft_pos += 3 * u64::from(mft_record_size);
        if mft_record_size < 42 {
            log_error(128, c"Invalid MFT record size or NTFS sector size\n".as_ptr());
            return;
        }
        let buffer = malloc(mft_record_size as usize) as *mut u8;
        if buffer.is_null() {
            return;
        }
        if disk_pread(disk, buffer.cast::<c_void>(), mft_record_size as usize, mft_pos)
            != mft_record_size as usize
        {
            log_error(128, c"NTFS: Can't read MFT\n".as_ptr());
            libc_free(buffer.cast::<c_void>());
            return;
        }
        let rec = std::slice::from_raw_parts(buffer, mft_record_size as usize);
        if let Some(attrib_off) = port::ntfs_find_attribute(
            rec,
            port::ntfs_attrs_offset(rec),
            0x60,
        ) {
            let nonresident = rec[attrib_off + 8];
            if nonresident == 0 {
                if let Some((data_off, data_len)) = port::ntfs_resident_data(rec, attrib_off) {
                    let mut vlen = (data_len / 2) as usize;
                    if vlen > 127 {
                        vlen = 127;
                    }
                    let mut dest = base.add(PART_FSNAME);
                    let mut name_it = data_off;
                    while vlen > 0 {
                        let c0 = rec[name_it];
                        let c1 = rec[name_it + 1];
                        if c0 == 0 || c1 != 0 {
                            break;
                        }
                        *dest = c0;
                        dest = dest.add(1);
                        name_it += 2;
                        vlen -= 1;
                    }
                    *dest = 0;
                }
            }
        }
        libc_free(buffer.cast::<c_void>());
    }
}
unsafe fn set_ntfs_info_impl(disk: *mut Disk, boot: &[u8], partition: *mut Partition) {
    // SAFETY: contrato C.
    unsafe {
        let base = partition as *mut u8;
        w32(base, PART_UPART, UP_NTFS);
        *base.add(PART_FSNAME) = 0;
        let spc = boot.get(13).copied().unwrap_or(0) as u32;
        let blocksize = spc * port::ntfs_sector_size(boot);
        wu32(base, PART_BLOCKSIZE, blocksize);
        let sb_offset = r64(base, PART_SBOFF);
        if sb_offset == 0 {
            set_info(base, &format!("NTFS, blocksize={blocksize}"));
        } else {
            set_info(
                base,
                &format!("NTFS found using backup sector, blocksize={blocksize}"),
            );
        }
        ntfs_get_volume_name_impl(disk, partition, boot);
    }
}
/// `log_ntfs_info` (`src/ntfs.c`).
/// # Safety (C ABI): boot valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn log_ntfs_info_impl(boot: *const c_void) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let slice = std::slice::from_raw_parts(boot as *const u8, 512);
        log_info(
            8,
            c"filesystem size           %llu\n".as_ptr(),
            le64_at(slice, 40) + 1,
        );
        log_info(
            8,
            c"sectors_per_cluster       %u\n".as_ptr(),
            slice.get(13).copied().unwrap_or(0) as u32,
        );
        log_info(8, c"mft_lcn                   %lu\n".as_ptr(), le64_at(slice, 48));
        log_info(8, c"mftmirr_lcn               %lu\n".as_ptr(), le64_at(slice, 56));
        log_info(
            8,
            c"clusters_per_mft_record   %d\n".as_ptr(),
            slice.get(64).copied().unwrap_or(0) as i8 as c_int,
        );
        log_info(
            8,
            c"clusters_per_index_record %d\n".as_ptr(),
            slice.get(68).copied().unwrap_or(0) as i8 as c_int,
        );
    }
    0
}
/// `recover_NTFS` (`src/ntfs.c`).
/// # Safety (C ABI): disk/partition/boot validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn recover_NTFS_impl(
    disk: *mut Disk,
    boot: *const c_void,
    partition: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
    backup: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        if test_ntfs_impl(disk, boot, partition, verbose, dump_ind) != 0 {
            return 1;
        }
        if verbose > 0 {
            log_ntfs_info_impl(boot);
        }
        let slice = std::slice::from_raw_parts(boot as *const u8, 512);
        let sector = port::ntfs_sector_size(slice);
        let part_size = (le64_at(slice, 40) + 1) * u64::from(sector);
        let base = partition as *mut u8;
        w64(base, PART_SBORG, 0);
        wu32(base, SB_SIZE_OFF, 512);
        if backup > 0 {
            let disk_sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
            let part_off = r64(base, PART_OFFSET);
            if part_off + disk_sector < part_size {
                log_warning(
                    64,
                    c"NTFS part_offset=%llu, part_size=%llu, sector_size=%u\n".as_ptr(),
                    part_off,
                    part_size,
                    disk_sector as u32,
                );
                log_warning(64, c"NTFS partition cannot be added (part_offset<part_size).\n".as_ptr());
                return 1;
            }
            if verbose > 1 {
                log_info(
                    8,
                    c"NTFS part_offset=%llu, part_size=%llu, sector_size=%u\n".as_ptr(),
                    part_off,
                    part_size,
                    disk_sector as u32,
                );
            }
            let sb_off = part_size - disk_sector;
            w64(base, PART_SBOFF, sb_off);
            w64(base, PART_OFFSET, part_off - sb_off);
            if verbose > 1 {
                log_info(8, c"part_offset=%llu\n".as_ptr(), r64(base, PART_OFFSET));
            }
        }
        w64(base, PART_SIZE, part_size);
        wbyte(base, PT_I386, 0x07);
        set_guid(base, PT_GPT, &GPT_MS_BASIC_DATA);
        set_ntfs_info_impl(disk, slice, partition);
    }
    0
}
/// `check_NTFS` (`src/ntfs.c`). # Safety: disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_NTFS_impl(
    disk: *mut Disk,
    partition: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let buf = malloc(DEFAULT_SECTOR_SIZE as usize);
        if buf.is_null() {
            return 1;
        }
        let off = r64(partition as *const u8, PART_OFFSET);
        if disk_pread(disk, buf, DEFAULT_SECTOR_SIZE as usize, off)
            != DEFAULT_SECTOR_SIZE as usize
        {
            libc_free(buf);
            return 1;
        }
        if test_ntfs_impl(disk, buf, partition, verbose, dump_ind) != 0 {
            libc_free(buf);
            return 1;
        }
        let slice = std::slice::from_raw_parts(buf as *const u8, 512);
        set_ntfs_info_impl(disk, slice, partition);
        libc_free(buf);
    }
    0
}
/// `ntfs_findattribute` (`src/ntfs.c`).
/// # Safety (C ABI): record valido con end = buffer+len.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ntfs_findattribute_impl(
    record: *const c_void,
    attr_type: u32,
    end: *const c_char,
) -> *const c_void {
    // SAFETY: contrato C.
    unsafe {
        if record.is_null() {
            return std::ptr::null();
        }
        let len = (end as usize).saturating_sub(record as usize);
        let slice = std::slice::from_raw_parts(record as *const u8, len.min(1 << 20));
        match port::ntfs_find_attribute(slice, port::ntfs_attrs_offset(slice), attr_type) {
            Some(off) => (record as *const u8).add(off) as *const c_void,
            None => std::ptr::null(),
        }
    }
}
/// `ntfs_getattributedata` (`src/ntfs.c`).
/// # Safety (C ABI): attrib valido con end.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ntfs_getattributedata_impl(
    attrib: *const c_void,
    end: *const c_char,
) -> *const c_char {
    // SAFETY: contrato C.
    unsafe {
        if attrib.is_null() {
            return std::ptr::null();
        }
        let len = (end as usize).saturating_sub(attrib as usize);
        let slice = std::slice::from_raw_parts(attrib as *const u8, len.min(1 << 20));
        match port::ntfs_resident_data(slice, 0) {
            Some((off, _)) => (attrib as *const u8).add(off) as *const c_char,
            None => std::ptr::null(),
        }
    }
}
/// `ntfs_get_first_rl_element` (`src/ntfs.c`).
/// # Safety (C ABI): attrnr valido con end.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ntfs_get_first_rl_element_impl(
    attrnr: *const c_void,
    end: *const c_char,
) -> i64 {
    // SAFETY: contrato C.
    unsafe {
        if attrnr.is_null() {
            return 0;
        }
        let len = (end as usize).saturating_sub(attrnr as usize);
        let slice = std::slice::from_raw_parts(attrnr as *const u8, len.min(1 << 20));
        let (v, err) = port::ntfs_first_rl(slice, 0);
        match err {
            1 => log_error(128, c"Missing length entry in mapping pairs array.\n".as_ptr()),
            2 | 4 => log_error(128, c"Attribut AT_DATA: bad size\n".as_ptr()),
            3 => log_error(128, c"Invalid length in mapping pairs array.\n".as_ptr()),
            5 => log_error(128, c"Invalid LCN < -1 in mapping pairs array.".as_ptr()),
            _ => {}
        }
        if err == 0 && v == 0 {
            // puede ser LCN_HOLE (el C lo loguea cuando el nibble alto es 0)
            let off_runs = le16_at(slice, 32) as usize;
            if off_runs < slice.len() && slice[off_runs] & 0xf0 == 0 {
                log_info(8, c"LCN_HOLE\n".as_ptr());
            }
        }
        v
    }
}
/// `is_part_ntfs` (`src/ntfs.c`).
/// # Safety (C ABI): partition valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_part_ntfs_impl(partition: *const Partition) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let arch = (partition as *const u8).add(PART_ARCH).cast::<usize>().read_unaligned();
        if arch == arch_i386 as *const () as usize {
            let t = *(partition as *const u8).add(PT_I386);
            if t == 0x07 || t == 0x17 {
                return 1;
            }
        }
    }
    0
}
/// `is_ntfs` (`src/ntfs.c`).
/// # Safety (C ABI): partition valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_ntfs_impl(partition: *const Partition) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        if is_part_ntfs_impl(partition) != 0 {
            return 1;
        }
        let upart = (partition as *const u8).add(PART_UPART).cast::<i32>().read_unaligned();
        if upart == UP_NTFS { 1 } else { 0 }
    }
}

// Getters para el harness shadow.
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_ntfs_sector_size() -> unsafe extern "C" fn(*const c_void) -> c_uint {
    ntfs_sector_size_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_NTFS() -> unsafe extern "C" fn(*mut Disk, *mut Partition, c_int, c_int) -> c_int {
    check_NTFS_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_recover_NTFS() -> unsafe extern "C" fn(*mut Disk, *const c_void, *mut Partition, c_int, c_int, c_int) -> c_int {
    recover_NTFS_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_test_NTFS() -> unsafe extern "C" fn(*const Disk, *const c_void, *const Partition, c_int, c_int) -> c_int {
    test_NTFS_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_ntfs_findattribute() -> unsafe extern "C" fn(*const c_void, u32, *const c_char) -> *const c_void {
    ntfs_findattribute_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_ntfs_getattributedata() -> unsafe extern "C" fn(*const c_void, *const c_char) -> *const c_char {
    ntfs_getattributedata_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_ntfs_get_first_rl_element() -> unsafe extern "C" fn(*const c_void, *const c_char) -> i64 {
    ntfs_get_first_rl_element_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_is_part_ntfs() -> unsafe extern "C" fn(*const Partition) -> c_int {
    is_part_ntfs_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_is_ntfs() -> unsafe extern "C" fn(*const Partition) -> c_int {
    is_ntfs_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_log_ntfs_info() -> unsafe extern "C" fn(*const c_void) -> c_int {
    log_ntfs_info_impl
}
