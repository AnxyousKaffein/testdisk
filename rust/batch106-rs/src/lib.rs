//! C ABI de `fat.c`, escrita a mano (mismo patron que
//! `batch105-rs`). Todo el `unsafe` vive en este fichero;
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
const PT_MAC: usize = 464;
const PART_OFFSET: usize = 384;
const PART_ARCH: usize = 496;
const PART_PARTNAME: usize = 128;
const DISK_PREAD_FN: usize = 336;
const DISK_PWRITE_FN: usize = 344;
const DISK_SECTOR_SIZE: usize = 472;
const DISK_GEOM: usize = 256;
const GEOM_HEADS: usize = 8;
const GEOM_SPH: usize = 12;

const UP_FAT12: i32 = 10;
const UP_FAT16: i32 = 11;
const UP_FAT32: i32 = 12;
const UP_OS2MB: i32 = 36;
const DEFAULT_SECTOR_SIZE: u64 = 0x200;

const GPT_MS_BASIC_DATA: [u8; 16] = [
    0xa2, 0xa0, 0xd0, 0xeb, 0xe5, 0xb9, 0x33, 0x44, 0x87, 0xc0, 0x68, 0xb6, 0xb7, 0x26, 0x99, 0xc7,
];
const GPT_EFI: [u8; 16] = [
    // le32(0xc12a7328),le16(0xf81f),le16(0x11d2),ba,4b,{00,a0,c9,3e,c9,3b} — orden host (verificado ADR-124bis)
    0x28, 0x73, 0x2a, 0xc1, 0x1f, 0xf8, 0xd2, 0x11, 0xba, 0x4b, 0x00, 0xa0, 0xc9, 0x3e, 0xc9, 0x3b,
];

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_info(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_error(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_warning(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_critical(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_trace(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_verbose(level: c_uint, fmt: *const c_char, ...);
    fn offset2cylinder(disk: *const Disk, offset: u64) -> c_uint;
    fn offset2head(disk: *const Disk, offset: u64) -> c_uint;
    fn offset2sector(disk: *const Disk, offset: u64) -> c_uint;
    fn dump_log(data: *const c_void, len: c_uint);
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn screen_buffer_add(fmt: *const c_char, ...);
    fn set_part_name_chomp(partition: *mut Partition, name: *const c_char, len: c_uint);
    fn log_partition(disk: *const Disk, partition: *const Partition);
    fn dir_partition_fat_init(
        disk: *mut Disk,
        partition: *const Partition,
        dir_data: *mut c_void,
        verbose: c_int,
    ) -> c_int;
    fn delete_list_file(list: *mut c_void);
    fn arch_i386();
    fn arch_mac();
}

type PreadFn = unsafe extern "C" fn(*mut Disk, *mut c_void, c_uint, u64) -> c_int;
type PwriteFn = unsafe extern "C" fn(*mut Disk, *const c_void, c_uint, u64) -> c_int;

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
unsafe fn disk_pwrite(disk: *mut Disk, buf: *const c_void, size: usize, off: u64) -> usize {
    // SAFETY: contrato C.
    unsafe {
        let base = disk as *const u8;
        let fp = (base.add(DISK_PWRITE_FN) as *const PwriteFn).read_unaligned();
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
    // SAFETY: info@256, 128 bytes (snprintf del C).
    unsafe {
        let dst = base.add(PART_INFO);
        let bytes = text.as_bytes();
        let n = bytes.len().min(127);
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), dst, n);
        *dst.add(n) = 0;
    }
}
unsafe fn append_info(base: *mut u8, suffix: &str) {
    // SAFETY: strcat del C sobre info[128].
    unsafe {
        let dst = base.add(PART_INFO);
        let mut len = 0usize;
        while len < 128 && *dst.add(len) != 0 {
            len += 1;
        }
        for (i, &ch) in suffix.as_bytes().iter().enumerate() {
            if len + i < 127 {
                *dst.add(len + i) = ch;
            }
        }
        let end = (len + suffix.len()).min(127);
        *dst.add(end) = 0;
    }
}
unsafe fn set_guid(base: *mut u8, off: usize, guid: &[u8; 16]) {
    // SAFETY: offsets medidos.
    unsafe {
        std::ptr::copy_nonoverlapping(guid.as_ptr(), base.add(off), 16);
    }
}
unsafe fn le16_at(b: &[u8], off: usize) -> u16 {
    b.get(off..off + 2)
        .map(|s| u16::from_le_bytes([s[0], s[1]]))
        .unwrap_or(0)
}
unsafe fn le32_at(b: &[u8], off: usize) -> u32 {
    b.get(off..off + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
        .unwrap_or(0)
}
unsafe fn fsname_bytes(base: *const u8) -> Vec<u8> {
    // SAFETY: fsname@0, 128 bytes.
    unsafe {
        let mut n = 0usize;
        while n < 128 && *base.add(n) != 0 {
            n += 1;
        }
        std::slice::from_raw_parts(base, n).to_vec()
    }
}

/// `fat32_get_free_count` (`src/fat.c`): le32 en boot[sector_size+488].
/// # Safety (C ABI): boot_fat32 valido con >= sector_size+492 bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fat32_get_free_count_impl(
    boot_fat32: *const c_void,
    sector_size: c_uint,
) -> u64 {
    // SAFETY: contrato C.
    unsafe {
        let p = (boot_fat32 as *const u8).add(sector_size as usize + 488);
        u64::from(u32::from_le_bytes([*p, *p.add(1), *p.add(2), *p.add(3)]))
    }
}
/// `fat32_get_next_free` (`src/fat.c`).
/// # Safety (C ABI): boot_fat32 valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fat32_get_next_free_impl(
    boot_fat32: *const c_void,
    sector_size: c_uint,
) -> u64 {
    // SAFETY: contrato C.
    unsafe {
        let p = (boot_fat32 as *const u8).add(sector_size as usize + 492);
        u64::from(u32::from_le_bytes([*p, *p.add(1), *p.add(2), *p.add(3)]))
    }
}
unsafe fn fat32_set_part_name_impl(
    disk: *mut Disk,
    partition: *mut Partition,
    boot: &[u8],
) {
    // SAFETY: contrato C (fat32_set_part_name).
    unsafe {
        let base = partition as *mut u8;
        *base.add(PART_FSNAME) = 0;
        let spc = boot.get(13).copied().unwrap_or(0) as u32;
        let disk_sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
        if spc > 0 && spc <= 128 {
            let cluster_size = (spc as u64 * disk_sector) as usize;
            let buffer = malloc(cluster_size);
            if !buffer.is_null() {
                let reserved = u64::from(le16_at(boot, 14) as c_uint);
                let fats = u64::from(boot.get(16).copied().unwrap_or(0));
                let fat32_len = u64::from(le32_at(boot, 36));
                let root_cluster = u64::from(le32_at(boot, 44));
                let off = r64(base, PART_OFFSET)
                    + (reserved + fats * fat32_len + (root_cluster - 2) * u64::from(spc))
                        * disk_sector;
                if disk_pread(disk, buffer, cluster_size, off) != cluster_size {
                    log_error(128, c"fat32_set_part_name() cannot read FAT32 root cluster.\n".as_ptr());
                } else {
                    let raw = std::slice::from_raw_parts(buffer as *const u8, cluster_size);
                    let mut stop = false;
                    let mut i = 0usize;
                    while i < 16 * spc as usize && !stop {
                        let attr = raw[i * 0x20 + 0xB];
                        if (attr & 0x0f) != 0x0f && (attr & 0x08) != 0 && raw[i * 0x20] != 0xE5 {
                            set_part_name_chomp(
                                partition,
                                raw.as_ptr().add(i * 0x20) as *const c_char,
                                11,
                            );
                            let nb = fsname_bytes(base);
                            if port::check_vfat_volume_name(&nb, 11) {
                                *base.add(PART_FSNAME) = 0;
                            }
                        }
                        if raw[i * 0x20] == 0 {
                            stop = true;
                        }
                        i += 1;
                    }
                }
                libc_free(buffer);
            }
        }
        if *base.add(PART_FSNAME) == 0 {
            log_info(8, c"set_FAT_info: name from BS used\n".as_ptr());
            set_part_name_chomp(partition, boot.as_ptr().add(71) as *const c_char, 11);
            let nb = fsname_bytes(base);
            if port::check_vfat_volume_name(&nb, 11) {
                *base.add(PART_FSNAME) = 0;
            }
        }
    }
}
unsafe fn set_fat_info_impl(disk: *mut Disk, partition: *mut Partition, boot: &[u8]) {
    // SAFETY: contrato C (set_FAT_info).
    unsafe {
        let base = partition as *mut u8;
        let g = port::fat_geom(boot);
        *base.add(PART_FSNAME) = 0;
        let disk_sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
        let _ = disk_sector;
        let blocksize = port::fat_sector_size(boot) * u32::from(boot.get(13).copied().unwrap_or(0));
        wu32(base, PART_BLOCKSIZE, blocksize);
        match g.kind {
            12 => {
                w32(base, PART_UPART, UP_FAT12);
                set_info(base, &format!("FAT12, blocksize={blocksize}"));
                if boot.get(38).copied().unwrap_or(0) == 0x29 {
                    set_part_name_chomp(partition, boot.as_ptr().add(43) as *const c_char, 11);
                    let nb = fsname_bytes(base);
                    if port::check_vfat_volume_name(&nb, 11) {
                        *base.add(PART_FSNAME) = 0;
                    }
                }
            }
            16 => {
                w32(base, PART_UPART, UP_FAT16);
                set_info(base, &format!("FAT16, blocksize={blocksize}"));
                if boot.get(38).copied().unwrap_or(0) == 0x29 {
                    set_part_name_chomp(partition, boot.as_ptr().add(43) as *const c_char, 11);
                    let nb = fsname_bytes(base);
                    if port::check_vfat_volume_name(&nb, 11) {
                        *base.add(PART_FSNAME) = 0;
                    }
                }
            }
            _ => {
                w32(base, PART_UPART, UP_FAT32);
                let sb_offset = r64(base, PART_SBOFF);
                if sb_offset == 0 {
                    set_info(base, &format!("FAT32, blocksize={blocksize}"));
                } else {
                    set_info(
                        base,
                        &format!("FAT32 found using backup sector, blocksize={blocksize}"),
                    );
                }
                fat32_set_part_name_impl(disk, partition, boot);
            }
        }
    }
}
unsafe fn log_fat_info_inner(
    fh1: &[u8],
    fh2: Option<&[u8]>,
    upart_type: i32,
    sector_size: u32,
) {
    // SAFETY: contrato C (log_fat_info / log_fat2_info, sin el DEBUG de FramaC).
    unsafe {
        let one = |h: &[u8]| -> (u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32) {
            (
                port::fat_sector_size(h),
                u32::from(h.get(13).copied().unwrap_or(0)),
                u32::from(le16_at(h, 14) as c_uint),
                u32::from(h.get(16).copied().unwrap_or(0)),
                port::get_dir_entries(h),
                port::fat_sectors(h),
                u32::from(h.get(21).copied().unwrap_or(0)),
                u32::from(le16_at(h, 22) as c_uint),
                u32::from(le16_at(h, 24) as c_uint),
                u32::from(le16_at(h, 26) as c_uint),
                le32_at(h, 28),
                le32_at(h, 32),
            )
        };
        let (ss, cs, rv, ft, de, sc, md, fl, st, hd, hid, ts) = one(fh1);
        match fh2 {
            None => {
                log_info(8, c"sector_size  %u\n".as_ptr(), ss);
                log_info(8, c"cluster_size %u\n".as_ptr(), cs);
                log_info(8, c"reserved     %u\n".as_ptr(), rv);
                log_info(8, c"fats         %u\n".as_ptr(), ft);
                log_info(8, c"dir_entries  %u\n".as_ptr(), de);
                log_info(8, c"sectors      %u\n".as_ptr(), sc);
                log_info(8, c"media        %02X\n".as_ptr(), md);
                log_info(8, c"fat_length   %u\n".as_ptr(), fl);
                log_info(8, c"secs_track   %u\n".as_ptr(), st);
                log_info(8, c"heads        %u\n".as_ptr(), hd);
                log_info(8, c"hidden       %u\n".as_ptr(), hid);
                log_info(8, c"total_sect   %u\n".as_ptr(), ts);
                if upart_type == UP_FAT32 {
                    log_info(8, c"fat32_length %u\n".as_ptr(), le32_at(fh1, 36));
                    log_info(8, c"flags        %04X\n".as_ptr(), le16_at(fh1, 40) as c_uint);
                    log_info(
                        8,
                        c"version      %u.%u\n".as_ptr(),
                        fh1.get(42).copied().unwrap_or(0) as u32,
                        fh1.get(43).copied().unwrap_or(0) as u32,
                    );
                    log_info(8, c"root_cluster %u\n".as_ptr(), le32_at(fh1, 44));
                    log_info(8, c"info_sector  %u\n".as_ptr(), le16_at(fh1, 48) as c_uint);
                    log_info(8, c"backup_boot  %u\n".as_ptr(), le16_at(fh1, 50) as c_uint);
                    let fc = fat32_get_free_count_impl(fh1.as_ptr() as *const c_void, sector_size);
                    if fc == 0xffff_ffff {
                        log_info(8, c"free_count   uninitialised\n".as_ptr());
                    } else {
                        log_info(8, c"free_count   %lu\n".as_ptr(), fc);
                    }
                    let nf = fat32_get_next_free_impl(fh1.as_ptr() as *const c_void, sector_size);
                    if nf == 0xffff_ffff {
                        log_info(8, c"next_free    uninitialised\n".as_ptr());
                    } else {
                        log_info(8, c"next_free    %lu\n".as_ptr(), nf);
                    }
                }
            }
            Some(h2) => {
                let (ss2, cs2, rv2, ft2, de2, sc2, md2, fl2, st2, hd2, hid2, ts2) = one(h2);
                let name = match upart_type {
                    10 => c"FAT12".as_ptr(),
                    11 => c"FAT16".as_ptr(),
                    12 => c"FAT32".as_ptr(),
                    _ => return,
                };
                log_info(8, c"\n%s\n".as_ptr(), name);
                log_info(8, c"sector_size  %u %u\n".as_ptr(), ss, ss2);
                log_info(8, c"cluster_size %u %u\n".as_ptr(), cs, cs2);
                log_info(8, c"reserved     %u %u\n".as_ptr(), rv, rv2);
                log_info(8, c"fats         %u %u\n".as_ptr(), ft, ft2);
                log_info(8, c"dir_entries  %u %u\n".as_ptr(), de, de2);
                log_info(8, c"sectors      %u %u\n".as_ptr(), sc, sc2);
                log_info(8, c"media        %02X %02X\n".as_ptr(), md, md2);
                log_info(8, c"fat_length   %u %u\n".as_ptr(), fl, fl2);
                log_info(8, c"secs_track   %u %u\n".as_ptr(), st, st2);
                log_info(8, c"heads        %u %u\n".as_ptr(), hd, hd2);
                log_info(8, c"hidden       %u %u\n".as_ptr(), hid, hid2);
                log_info(8, c"total_sect   %u %u\n".as_ptr(), ts, ts2);
                if upart_type == UP_FAT32 {
                    log_info(8, c"fat32_length %u %u\n".as_ptr(), le32_at(fh1, 36), le32_at(h2, 36));
                    log_info(8, c"flags        %04X %04X\n".as_ptr(), le16_at(fh1, 40) as c_uint, le16_at(h2, 40) as c_uint);
                    log_info(
                        8,
                        c"version      %u.%u  %u.%u\n".as_ptr(),
                        fh1.get(42).copied().unwrap_or(0) as u32,
                        fh1.get(43).copied().unwrap_or(0) as u32,
                        h2.get(42).copied().unwrap_or(0) as u32,
                        h2.get(43).copied().unwrap_or(0) as u32,
                    );
                    log_info(8, c"root_cluster %u %u\n".as_ptr(), le32_at(fh1, 44), le32_at(h2, 44));
                    log_info(8, c"info_sector  %u %u\n".as_ptr(), le16_at(fh1, 48) as c_uint, le16_at(h2, 48) as c_uint);
                    log_info(8, c"backup_boot  %u %u\n".as_ptr(), le16_at(fh1, 50) as c_uint, le16_at(h2, 50) as c_uint);
                    log_info(8, c"free_count   ".as_ptr());
                    let fc1 = fat32_get_free_count_impl(fh1.as_ptr() as *const c_void, sector_size);
                    if fc1 == 0xffff_ffff {
                        log_info(8, c"uninitialised ".as_ptr());
                    } else {
                        log_info(8, c"%lu ".as_ptr(), fc1);
                    }
                    let fc2 = fat32_get_free_count_impl(h2.as_ptr() as *const c_void, sector_size);
                    if fc2 == 0xffff_ffff {
                        log_info(8, c"uninitialised".as_ptr());
                    } else {
                        log_info(8, c"%lu".as_ptr(), fc2);
                    }
                    log_info(8, c"\nnext_free    ".as_ptr());
                    let nf1 = fat32_get_next_free_impl(fh1.as_ptr() as *const c_void, sector_size);
                    if nf1 == 0xffff_ffff {
                        log_info(8, c"uninitialised ".as_ptr());
                    } else {
                        log_info(8, c"%lu ".as_ptr(), nf1);
                    }
                    let nf2 = fat32_get_next_free_impl(h2.as_ptr() as *const c_void, sector_size);
                    if nf2 == 0xffff_ffff {
                        log_info(8, c"uninitialised\n".as_ptr());
                    } else {
                        log_info(8, c"%lu\n".as_ptr(), nf2);
                    }
                }
            }
        }
    }
}
/// `log_fat_info` (estatica en C; expuesta para el harness).
/// # Safety (C ABI): fh1 valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn log_fat_info_impl(
    fh1: *const c_void,
    upart_type: c_int,
    sector_size: c_uint,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let slice = std::slice::from_raw_parts(fh1 as *const u8, 1024);
        log_fat_info_inner(slice, None, upart_type, sector_size);
    }
    0
}
/// `log_fat2_info` (`src/fat.c`).
/// # Safety (C ABI): fh1/fh2 validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn log_fat2_info_impl(
    fh1: *const c_void,
    fh2: *const c_void,
    upart_type: c_int,
    sector_size: c_uint,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        if !matches!(upart_type, 10 | 11 | 12) {
            return 1;
        }
        let s1 = std::slice::from_raw_parts(fh1 as *const u8, 1024);
        let s2 = std::slice::from_raw_parts(fh2 as *const u8, 1024);
        log_fat_info_inner(s1, Some(s2), upart_type, sector_size);
    }
    0
}
unsafe fn comp_fat_impl(
    disk: *mut Disk,
    partition: *const Partition,
    fat_size: u64,
    sect_res: u64,
) -> c_int {
    // SAFETY: contrato C (comp_FAT).
    unsafe {
        let sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
        let b1 = malloc(16 * sector as usize);
        let b2 = malloc(16 * sector as usize);
        if b1.is_null() || b2.is_null() {
            libc_free(b1);
            libc_free(b2);
            return 1;
        }
        let part_off = r64(partition as *const u8, PART_OFFSET);
        let mut hd1 = part_off + sect_res * sector;
        let mut hd2 = hd1 + fat_size * sector;
        let mut reste = if fat_size > 1000 { 1000 } else { fat_size } * sector;
        while reste > 0 {
            let read_size = if reste > 16 * sector { 16 * sector } else { reste } as usize;
            reste -= read_size as u64;
            if disk_pread(disk, b1, read_size, hd1) != read_size {
                log_error(128, c"comp_FAT: can't read FAT1\n".as_ptr());
                libc_free(b1);
                libc_free(b2);
                return 1;
            }
            if disk_pread(disk, b2, read_size, hd2) != read_size {
                log_error(128, c"comp_FAT: can't read FAT2\n".as_ptr());
                libc_free(b1);
                libc_free(b2);
                return 1;
            }
            let s1 = std::slice::from_raw_parts(b1 as *const u8, read_size);
            let s2 = std::slice::from_raw_parts(b2 as *const u8, read_size);
            if s1 != s2 {
                log_error(
                    128,
                    c"FAT differs, FAT sectors=%lu-%lu/%lu\n".as_ptr(),
                    ((hd1 - part_off) / sector - sect_res) as u64,
                    ((hd1 - part_off + read_size as u64) / sector - sect_res) as u64,
                    fat_size,
                );
                libc_free(b1);
                libc_free(b2);
                return 1;
            }
            hd1 += read_size as u64;
            hd2 += read_size as u64;
        }
        libc_free(b1);
        libc_free(b2);
    }
    0
}
/// `comp_FAT` (`src/fat.c`).
/// # Safety (C ABI): disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn comp_FAT_impl(
    disk: *mut Disk,
    partition: *const Partition,
    fat_size: u64,
    sect_res: u64,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { comp_fat_impl(disk, partition, fat_size, sect_res) }
}
/// `get_next_cluster` (`src/fat.c`).
/// # Safety (C ABI): disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_next_cluster_impl(
    disk: *mut Disk,
    partition: *const Partition,
    upart_type: c_int,
    offset: c_int,
    cluster: c_uint,
) -> c_uint {
    // SAFETY: contrato C.
    unsafe {
        let sector = r64(disk as *const u8, DISK_SECTOR_SIZE) as usize;
        let part_off = r64(partition as *const u8, PART_OFFSET);
        let (offset_s, offset_o, bufsize) = match upart_type {
            10 => (
                ((cluster as usize + (cluster as usize) / 2) / sector) as u64,
                ((cluster as usize + (cluster as usize) / 2) % sector) as usize,
                2 * sector,
            ),
            11 => (
                (cluster as usize / (sector / 2)) as u64,
                (cluster as usize % (sector / 2)) * 2,
                sector,
            ),
            12 => (
                (cluster as usize / (sector / 4)) as u64,
                (cluster as usize % (sector / 4)) * 4,
                sector,
            ),
            _ => {
                log_critical(512, c"fat.c get_next_cluster unknown fat type\n".as_ptr());
                return 0;
            }
        };
        let buffer = malloc(bufsize);
        if buffer.is_null() {
            return 0;
        }
        let off = part_off + (offset as u64 + offset_s) * sector as u64;
        if disk_pread(disk, buffer, bufsize, off) != bufsize {
            log_error(128, match upart_type {
                10 => c"get_next_cluster_fat12 read error\n".as_ptr(),
                11 => c"get_next_cluster_fat16 read error\n".as_ptr(),
                _ => c"get_next_cluster_fat32 read error\n".as_ptr(),
            });
            libc_free(buffer);
            return 0;
        }
        let raw = std::slice::from_raw_parts(buffer as *const u8, bufsize);
        let next = match upart_type {
            10 => {
                let v = u16::from_le_bytes([raw[offset_o], raw[offset_o + 1]]);
                if cluster & 1 != 0 { (v >> 4) as u32 } else { (v & 0x0fff) as u32 }
            }
            11 => u32::from(u16::from_le_bytes([raw[offset_o], raw[offset_o + 1]])),
            _ => {
                let v = u32::from_le_bytes([
                    raw[offset_o],
                    raw[offset_o + 1],
                    raw[offset_o + 2],
                    raw[offset_o + 3],
                ]);
                v & 0x0fff_ffff
            }
        };
        libc_free(buffer);
        next
    }
}
/// `set_next_cluster` (`src/fat.c`).
/// # Safety (C ABI): disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn set_next_cluster_impl(
    disk: *mut Disk,
    partition: *const Partition,
    upart_type: c_int,
    offset: c_int,
    cluster: c_uint,
    next_cluster: c_uint,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let sector = r64(disk as *const u8, DISK_SECTOR_SIZE) as usize;
        let bufsize = if upart_type == 10 { 2 * sector } else { sector };
        let (offset_s, offset_o) = match upart_type {
            10 => (
                ((cluster as usize + (cluster as usize) / 2) / sector) as u64,
                ((cluster as usize + (cluster as usize) / 2) % sector),
            ),
            11 => (
                (cluster as usize / (sector / 2)) as u64,
                (cluster as usize % (sector / 2)) * 2,
            ),
            12 => (
                (cluster as usize / (sector / 4)) as u64,
                (cluster as usize % (sector / 4)) * 4,
            ),
            _ => {
                log_critical(512, c"fat.c set_next_cluster unknown fat type\n".as_ptr());
                return 1;
            }
        };
        let buffer = malloc(bufsize) as *mut u8;
        if buffer.is_null() {
            return 1;
        }
        let part_off = r64(partition as *const u8, PART_OFFSET);
        let off = part_off + (offset as u64 + offset_s) * sector as u64;
        if disk_pread(disk, buffer.cast::<c_void>(), bufsize, off) != bufsize {
            log_error(128, c"set_next_cluster read error\n".as_ptr());
            libc_free(buffer.cast::<c_void>());
            return 1;
        }
        match upart_type {
            10 => {
                let cur = u16::from_le_bytes([*buffer.add(offset_o), *buffer.add(offset_o + 1)]);
                let nv = if cluster & 1 != 0 {
                    ((next_cluster << 4) | (cur as u32 & 0xF)) as u16
                } else {
                    (next_cluster | (cur as u32 & 0xF000)) as u16
                };
                let b = nv.to_le_bytes();
                *buffer.add(offset_o) = b[0];
                *buffer.add(offset_o + 1) = b[1];
            }
            11 => {
                let b = (next_cluster as u16).to_le_bytes();
                *buffer.add(offset_o) = b[0];
                *buffer.add(offset_o + 1) = b[1];
            }
            _ => {
                let b = next_cluster.to_le_bytes();
                for k in 0..4 {
                    *buffer.add(offset_o + k) = b[k];
                }
            }
        }
        if disk_pwrite(disk, buffer.cast::<c_void>(), bufsize, off) != bufsize {
            log_error(128, c"Write error: set_next_cluster write error\n".as_ptr());
            libc_free(buffer.cast::<c_void>());
            return 1;
        }
        libc_free(buffer.cast::<c_void>());
    }
    0
}
/// `fat32_get_prev_cluster` (`src/fat.c`).
/// # Safety (C ABI): disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fat32_get_prev_cluster_impl(
    disk: *mut Disk,
    partition: *const Partition,
    fat_offset: c_uint,
    cluster: c_uint,
    no_of_cluster: c_uint,
) -> c_uint {
    // SAFETY: contrato C.
    unsafe {
        let sector = r64(disk as *const u8, DISK_SECTOR_SIZE) as usize;
        let mut hd_offset = r64(partition as *const u8, PART_OFFSET)
            + fat_offset as u64 * sector as u64;
        let buffer = malloc(sector);
        if buffer.is_null() {
            return 0;
        }
        let mut prev = 2u32;
        while prev <= no_of_cluster + 1 {
            let offset_o = (prev as usize % (sector / 4)) * 4;
            if offset_o == 0 || prev == 2 {
                if disk_pread(disk, buffer, sector, hd_offset) != sector {
                    log_error(128, c"fat32_get_prev_cluster error\n".as_ptr());
                    libc_free(buffer);
                    return 0;
                }
                hd_offset += sector as u64;
            }
            let raw = std::slice::from_raw_parts(buffer as *const u8, sector);
            let v = u32::from_le_bytes([
                raw[offset_o],
                raw[offset_o + 1],
                raw[offset_o + 2],
                raw[offset_o + 3],
            ]) & 0x0fff_ffff;
            if v == cluster {
                libc_free(buffer);
                return prev;
            }
            prev += 1;
        }
        libc_free(buffer);
    }
    0
}
/// `fat32_free_info` (`src/fat.c`).
/// # Safety (C ABI): disk/partition validos; next_free/free_count validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fat32_free_info_impl(
    disk: *mut Disk,
    partition: *const Partition,
    fat_offset: c_uint,
    no_of_cluster: c_uint,
    next_free: *mut c_uint,
    free_count: *mut c_uint,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let sector = r64(disk as *const u8, DISK_SECTOR_SIZE) as usize;
        let mut hd_offset = r64(partition as *const u8, PART_OFFSET)
            + fat_offset as u64 * sector as u64;
        let buffer = malloc(sector);
        if buffer.is_null() {
            return 1;
        }
        *next_free = 0;
        *free_count = 0;
        let mut prev = 2u32;
        while prev <= no_of_cluster + 1 {
            let offset_o = (prev as usize % (sector / 4)) * 4;
            if offset_o == 0 || prev == 2 {
                if disk_pread(disk, buffer, sector, hd_offset) != sector {
                    log_error(128, c"fat32_free_info read error\n".as_ptr());
                    *next_free = 0xffff_ffff;
                    *free_count = 0xffff_ffff;
                    libc_free(buffer);
                    return 1;
                }
                hd_offset += sector as u64;
            }
            let raw = std::slice::from_raw_parts(buffer as *const u8, sector);
            let v = u32::from_le_bytes([
                raw[offset_o],
                raw[offset_o + 1],
                raw[offset_o + 2],
                raw[offset_o + 3],
            ]) & 0x0fff_ffff;
            if v == 0 {
                *free_count = (*free_count).wrapping_add(1);
                if *next_free == 0 {
                    *next_free = prev;
                }
            }
            prev += 1;
        }
        log_info(8, c"next_free %u, free_count %u\n".as_ptr(), *next_free, *free_count);
        libc_free(buffer);
    }
    0
}
unsafe fn test_fat_impl(
    disk: *const Disk,
    boot: &[u8],
    partition: *const Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C (test_FAT).
    unsafe {
        let g = port::fat_geom(boot);
        let sector_size = port::fat_sector_size(boot);
        let sector_hd = r64(disk as *const u8, DISK_SECTOR_SIZE);
        let media = boot.get(21).copied().unwrap_or(0);
        let fats = boot.get(16).copied().unwrap_or(0);
        if !(le16_at(boot, 510) == 0xAA55
            && (boot.get(0).copied().unwrap_or(0) == 0xeb || boot.get(0).copied().unwrap_or(0) == 0xe9)
            && (fats == 1 || fats == 2))
        {
            return 1;
        }
        if verbose > 1 || dump_ind != 0 {
            log_trace(2, c"test_FAT\n".as_ptr());
            log_partition(disk, partition);
        }
        if dump_ind != 0 {
            dump_log(boot.as_ptr() as *const c_void, DEFAULT_SECTOR_SIZE as c_uint);
        }
        if !((boot.get(0).copied().unwrap_or(0) == 0xeb && boot.get(2).copied().unwrap_or(0) == 0x90)
            || boot.get(0).copied().unwrap_or(0) == 0xe9)
        {
            screen_buffer_add(c"check_FAT: Bad jump in FAT partition\n".as_ptr());
            log_error(128, c"check_FAT: Bad jump in FAT partition\n".as_ptr());
            return 1;
        }
        if !matches!(boot.get(13).copied().unwrap_or(0), 1 | 2 | 4 | 8 | 16 | 32 | 64 | 128) {
            screen_buffer_add(c"check_FAT: Bad number of sectors per cluster\n".as_ptr());
            log_error(128, c"check_FAT: Bad number of sectors per cluster\n".as_ptr());
            return 1;
        }
        match fats {
            1 => {
                screen_buffer_add(c"check_FAT: Unusual, only one FAT\n".as_ptr());
                log_warning(64, c"check_FAT: Unusual, only one FAT\n".as_ptr());
            }
            2 => {}
            _ => {
                screen_buffer_add(c"check_FAT: Bad number %u of FAT\n".as_ptr(), fats as u32);
                log_error(128, c"check_FAT: Bad number %u of FAT\n".as_ptr(), fats as u32);
                return 1;
            }
        }
        if sector_size as u64 != sector_hd {
            screen_buffer_add(
                c"check_FAT: number of bytes per sector mismatches %u (FAT) != %u (HD)\n".as_ptr(),
                sector_size,
                sector_hd as u32,
            );
            log_error(
                128,
                c"check_FAT: number of bytes per sector mismatches %u (FAT) != %u (HD)\n".as_ptr(),
                sector_size,
                sector_hd as u32,
            );
            return 1;
        }
        if media != 0xF0 && media < 0xF8 {
            screen_buffer_add(
                c"check_FAT: Bad media descriptor (0x%02x!=0xf8)\n".as_ptr(),
                media as u32,
            );
            log_error(
                128,
                c"check_FAT: Bad media descriptor (0x%02x!=0xf8)\n".as_ptr(),
                media as u32,
            );
            return 1;
        }
        let part_off = r64(partition as *const u8, PART_OFFSET);
        let fat_length_calc = port::fat_length_calc(boot, g.kind, g.no_of_cluster);
        let start_fat2 = g.start_fat1 + if fats > 1 { g.fat_length } else { 0 };
        let end_data = g.start_data + g.no_of_cluster * u64::from(boot.get(13).copied().unwrap_or(0)) - 1;
        let off_cyl = |o: u64| offset2cylinder(disk, o);
        let off_head = |o: u64| offset2head(disk, o);
        let off_sec = |o: u64| offset2sector(disk, o);
        match g.kind {
            12 => {
                if verbose > 0 {
                    log_info(8, c"FAT12 at %u/%u/%u\n".as_ptr(), off_cyl(part_off), off_head(part_off), off_sec(part_off));
                }
                if port::fat_sectors(boot) == 0 {
                    screen_buffer_add(c"check_FAT: Incorrect size of partition\n".as_ptr());
                    log_error(128, c"check_FAT: Incorrect size of partition\n".as_ptr());
                }
                if le16_at(boot, 14) != 1 {
                    screen_buffer_add(
                        c"check_FAT: Unusual number of reserved sectors %u (FAT), should be 1.\n".as_ptr(),
                        le16_at(boot, 14) as u32,
                    );
                    log_warning(
                        64,
                        c"check_FAT: Unusual number of reserved sectors %u (FAT), should be 1.\n".as_ptr(),
                        le16_at(boot, 14) as u32,
                    );
                }
                if port::get_dir_entries(boot) == 0 || port::get_dir_entries(boot) % 16 != 0 {
                    screen_buffer_add(c"check_FAT: Bad number of entries in root dir\n".as_ptr());
                    log_error(128, c"check_FAT: Bad number of entries in root dir\n".as_ptr());
                    return 1;
                }
                if le16_at(boot, 22) > 256 || le16_at(boot, 22) == 0 {
                    screen_buffer_add(c"check_FAT: Incorrect number of sectors per FAT\n".as_ptr());
                    log_error(128, c"check_FAT: Incorrect number of sectors per FAT\n".as_ptr());
                    return 1;
                }
                let _ = start_fat2;
                if boot.get(54..62) != Some(b"FAT12   ") {
                    screen_buffer_add(c"Should be marked as FAT12\n".as_ptr());
                    log_warning(64, c"Should be marked as FAT12\n".as_ptr());
                }
                if media != 0xF0 {
                    screen_buffer_add(
                        c"check_FAT: Unusual media descriptor (0x%02x!=0xf0)\n".as_ptr(),
                        media as u32,
                    );
                    log_warning(
                        64,
                        c"check_FAT: Unusual media descriptor (0x%02x!=0xf0)\n".as_ptr(),
                        media as u32,
                    );
                }
            }
            16 => {
                if verbose > 0 {
                    log_info(8, c"FAT16 at %u/%u/%u\n".as_ptr(), off_cyl(part_off), off_head(part_off), off_sec(part_off));
                }
                if le16_at(boot, 14) != 1 {
                    screen_buffer_add(
                        c"check_FAT: Unusual number of reserved sectors %u (FAT), should be 1.\n".as_ptr(),
                        le16_at(boot, 14) as u32,
                    );
                    log_warning(
                        64,
                        c"check_FAT: Unusual number of reserved sectors %u (FAT), should be 1.\n".as_ptr(),
                        le16_at(boot, 14) as u32,
                    );
                }
                if le16_at(boot, 22) == 0 {
                    screen_buffer_add(c"check_FAT: Incorrect number of sectors per FAT\n".as_ptr());
                    log_error(128, c"check_FAT: Incorrect number of sectors per FAT\n".as_ptr());
                    return 1;
                }
                if port::get_dir_entries(boot) == 0 || port::get_dir_entries(boot) % 16 != 0 {
                    screen_buffer_add(c"check_FAT: Bad number of entries in root dir\n".as_ptr());
                    log_error(128, c"check_FAT: Bad number of entries in root dir\n".as_ptr());
                    return 1;
                }
                let _ = start_fat2;
                if boot.get(54..62) != Some(b"FAT16   ") {
                    screen_buffer_add(c"Should be marked as FAT16\n".as_ptr());
                    log_warning(64, c"Should be marked as FAT16\n".as_ptr());
                }
                if media != 0xF8 {
                    screen_buffer_add(
                        c"check_FAT: Unusual media descriptor (0x%02x!=0xf8)\n".as_ptr(),
                        media as u32,
                    );
                    log_warning(
                        64,
                        c"check_FAT: Unusual media descriptor (0x%02x!=0xf8)\n".as_ptr(),
                        media as u32,
                    );
                }
            }
            _ => {
                if verbose > 0 {
                    log_info(8, c"FAT32 at %u/%u/%u\n".as_ptr(), off_cyl(part_off), off_head(part_off), off_sec(part_off));
                }
                if port::fat_sectors(boot) != 0 {
                    screen_buffer_add(c"check_FAT: Incorrect size of partition\n".as_ptr());
                    log_error(128, c"check_FAT: Incorrect size of partition\n".as_ptr());
                    return 1;
                }
                if port::get_dir_entries(boot) != 0 {
                    screen_buffer_add(c"check_FAT: Bad number of entries in root dir\n".as_ptr());
                    log_error(128, c"check_FAT: Bad number of entries in root dir\n".as_ptr());
                    return 1;
                }
                if boot.get(42).copied().unwrap_or(0) != 0 || boot.get(43).copied().unwrap_or(0) != 0 {
                    screen_buffer_add(c"check_FAT: Bad FAT32 version, should be 0.0\n".as_ptr());
                    log_error(128, c"check_FAT: Bad FAT32 version, should be 0.0\n".as_ptr());
                }
                let rc = le32_at(boot, 44) as u64;
                if rc < 2 || rc >= 2 + g.no_of_cluster {
                    screen_buffer_add(c"Bad root_cluster\n".as_ptr());
                    log_error(128, c"Bad root_cluster\n".as_ptr());
                    return 1;
                }
                let _start_rootdir = g.start_data + (rc - 2) * u64::from(boot.get(13).copied().unwrap_or(0));
                if boot.get(82..90) != Some(b"FAT32   ") {
                    screen_buffer_add(c"Should be marked as FAT32\n".as_ptr());
                    log_warning(64, c"Should be marked as FAT32\n".as_ptr());
                }
                if media != 0xF8 {
                    screen_buffer_add(
                        c"check_FAT: Unusual media descriptor (0x%02x!=0xf8)\n".as_ptr(),
                        media as u32,
                    );
                    log_warning(
                        64,
                        c"check_FAT: Unusual media descriptor (0x%02x!=0xf8)\n".as_ptr(),
                        media as u32,
                    );
                }
                let drv = boot.get(64).copied().unwrap_or(0);
                if drv != 0 && !(0x80..=0x87).contains(&drv) {
                    screen_buffer_add(
                        c"Warning: Unusual drive number (0x%02x!=0x80)\n".as_ptr(),
                        drv as u32,
                    );
                    log_warning(
                        64,
                        c"Warning: Unusual drive number (0x%02x!=0x80)\n".as_ptr(),
                        drv as u32,
                    );
                }
                let _ = start_fat2;
            }
        }
        let part_size_p = r64(partition as *const u8, PART_SIZE);
        if part_size_p > 0 {
            if g.part_size > part_size_p / u64::from(sector_size) {
                screen_buffer_add(
                    c"Error: size boot_sector %lu > partition %lu\n".as_ptr(),
                    g.part_size,
                    part_size_p / u64::from(sector_size),
                );
                log_error(
                    128,
                    c"test_FAT size boot_sector %lu > partition %lu\n".as_ptr(),
                    g.part_size,
                    part_size_p / u64::from(sector_size),
                );
                return 1;
            } else if verbose > 0 && g.part_size != part_size_p {
                log_info(
                    8,
                    c"Info: size boot_sector %lu, partition %lu\n".as_ptr(),
                    g.part_size,
                    part_size_p / u64::from(sector_size),
                );
            }
        }
        if verbose > 0 {
            log_info(8, c"FAT1 : %lu-%lu\n".as_ptr(), g.start_fat1, g.start_fat1 + g.fat_length - 1);
            log_info(8, c"FAT2 : %lu-%lu\n".as_ptr(), start_fat2, start_fat2 + g.fat_length - 1);
            if g.kind == 32 {
                log_info(
                    8,
                    c"start_rootdir : %lu root cluster : %u".as_ptr(),
                    g.start_data + (u64::from(le32_at(boot, 44)) - 2) * u64::from(boot.get(13).copied().unwrap_or(0)),
                    le32_at(boot, 44),
                );
            } else {
                log_info(8, c"start_rootdir : %lu".as_ptr(), start_fat2 + g.fat_length);
            }
            log_info(8, c"\nData : %lu-%lu\n".as_ptr(), g.start_data, end_data);
            log_info(8, c"sectors : %lu\n".as_ptr(), g.part_size);
            log_info(8, c"cluster_size : %u\n".as_ptr(), boot.get(13).copied().unwrap_or(0) as u32);
            log_info(8, c"no_of_cluster : %lu (2 - %lu)\n".as_ptr(), g.no_of_cluster, g.no_of_cluster + 1);
            log_info(8, c"fat_length %lu calculated %lu\n".as_ptr(), g.fat_length, fat_length_calc);
        }
        if g.fat_length < fat_length_calc {
            screen_buffer_add(c"check_FAT: Incorrect number of sectors per FAT\n".as_ptr());
            return 1;
        }
        if fats > 1 {
            comp_fat_impl(disk as *mut Disk, partition, g.fat_length, g.start_fat1);
        }
        let heads_hd = (disk as *const u8).add(DISK_GEOM + GEOM_HEADS).cast::<u32>().read_unaligned();
        if le16_at(boot, 26) as u32 != heads_hd {
            screen_buffer_add(
                c"Warning: number of heads/cylinder mismatches %u (FAT) != %u (HD)\n".as_ptr(),
                le16_at(boot, 26) as u32,
                heads_hd,
            );
            log_warning(
                64,
                c"heads/cylinder %u (FAT) != %u (HD)\n".as_ptr(),
                le16_at(boot, 26) as u32,
                heads_hd,
            );
        }
        let sph_hd = (disk as *const u8).add(DISK_GEOM + GEOM_SPH).cast::<u32>().read_unaligned();
        if le16_at(boot, 24) as u32 != sph_hd {
            screen_buffer_add(
                c"Warning: number of sectors per track mismatches %u (FAT) != %u (HD)\n".as_ptr(),
                le16_at(boot, 24) as u32,
                sph_hd,
            );
            log_warning(
                64,
                c"sect/track %u (FAT) != %u (HD)\n".as_ptr(),
                le16_at(boot, 24) as u32,
                sph_hd,
            );
        }
    }
    0
}
/// `test_FAT` (`src/fat.c`).
/// # Safety (C ABI): disk/partition/boot validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn test_FAT_impl(
    disk: *const Disk,
    boot: *const c_void,
    partition: *const Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let slice = std::slice::from_raw_parts(boot as *const u8, 512);
        test_fat_impl(disk, slice, partition, verbose, dump_ind)
    }
}
/// `check_FAT` (`src/fat.c`). # Safety: disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_FAT_impl(
    disk: *mut Disk,
    partition: *mut Partition,
    verbose: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
        let buf = malloc(3 * sector as usize);
        if buf.is_null() {
            return 1;
        }
        let off = r64(partition as *const u8, PART_OFFSET);
        if disk_pread(disk, buf, 3 * sector as usize, off) != 3 * sector as usize {
            screen_buffer_add(c"check_FAT: can't read FAT boot sector\n".as_ptr());
            log_error(128, c"check_FAT: can't read FAT boot sector\n".as_ptr());
            libc_free(buf);
            return 1;
        }
        let slice = std::slice::from_raw_parts(buf as *const u8, 512);
        if test_fat_impl(disk, slice, partition, verbose, 0) != 0 {
            if verbose > 0 {
                log_error(128, c"\n\ntest_FAT()\n".as_ptr());
                log_partition(disk, partition);
                let upart = (partition as *const u8).add(PART_UPART).cast::<i32>().read_unaligned();
                log_fat_info_inner(slice, None, upart, sector as u32);
            }
            libc_free(buf);
            return 1;
        }
        set_fat_info_impl(disk, partition, slice);
        libc_free(buf);
    }
    0
}
unsafe fn fat_has_efi_entry_impl(disk: *mut Disk, partition: *const Partition, verbose: c_int) -> c_int {
    // SAFETY: contrato C (fat_has_EFI_entry via dir_partition_fat_init).
    unsafe {
        let mut dir_data = [0u8; 1096];
        let dd = dir_data.as_mut_ptr() as *mut c_void;
        if dir_partition_fat_init(disk, partition, dd, verbose) != 0 {
            return 0;
        }
        // dir_data.get_dir(disk, partition, &dir_data, 0, &dir_list) y buscar "EFI"
        // get_dir es el fn ptr en dir_data_t: offset medido en el harness (get_dir @24 aprox).
        // Se invoca via el puntero de funcion enlazado:
        let get_dir_fp = (dd as *const u8).add(24).cast::<usize>().read_unaligned();
        let mut found = 0;
        if get_dir_fp != 0 {
            let mut dir_list = [0u8; 48];
            // TD_INIT_LIST_HEAD(&dir_list.list): list@0, next/prev = &list
            let lp = dir_list.as_mut_ptr() as usize;
            (dir_list.as_mut_ptr() as *mut usize).write_unaligned(lp);
            (dir_list.as_mut_ptr().add(1) as *mut usize).write_unaligned(lp);
            let f: unsafe extern "C" fn(*mut Disk, *const Partition, *mut c_void, c_int, *mut c_void) =
                std::mem::transmute(get_dir_fp);
            f(disk, partition, dd, 0, dir_list.as_mut_ptr() as *mut c_void);
            // recorrer file_info_t: name@? — se usa el helper enlazado delete_list_file
            let mut cur = (dir_list.as_ptr() as *const usize).read_unaligned() as *const u8;
            let head = dir_list.as_ptr();
            while cur != head {
                let name_ptr = (cur.add(16) as *const *const c_char).read_unaligned();
                if !name_ptr.is_null() {
                    let mut n = 0usize;
                    while *name_ptr.add(n) != 0 {
                        n += 1;
                    }
                    let name = std::slice::from_raw_parts(name_ptr as *const u8, n);
                    if name == b"EFI" {
                        found = 1;
                        break;
                    }
                }
                cur = (cur as *const usize).read_unaligned() as *const u8;
            }
            delete_list_file(dir_list.as_mut_ptr() as *mut c_void);
        }
        // dir_data.close
        let close_fp = (dd as *const u8).add(1072).cast::<usize>().read_unaligned();
        if close_fp != 0 {
            let f: unsafe extern "C" fn(*mut c_void) = std::mem::transmute(close_fp);
            f(dd);
        }
        found
    }
}
/// `recover_FAT` (`src/fat.c`).
/// # Safety (C ABI): disk/partition/boot validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn recover_FAT_impl(
    disk: *mut Disk,
    boot: *const c_void,
    partition: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
    backup: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let slice = std::slice::from_raw_parts(boot as *const u8, 512);
        if test_fat_impl(disk, slice, partition, verbose, dump_ind) != 0 {
            return 1;
        }
        let part_size = {
            let s16 = u64::from(port::fat_sectors(slice));
            if s16 > 0 { s16 } else { u64::from(le32_at(slice, 32)) }
        } * u64::from(port::fat_sector_size(slice));
        let base = partition as *mut u8;
        w64(base, PART_SIZE, part_size);
        w64(base, PART_SBORG, 0);
        wu32(base, SB_SIZE_OFF, 512);
        w64(base, PART_SBOFF, 0);
        set_fat_info_impl(disk, partition, slice);
        let upart = (base.add(PART_UPART) as *const i32).read_unaligned();
        let part_off = r64(base, PART_OFFSET);
        match upart {
            10 => {
                if verbose != 0 || dump_ind != 0 {
                    log_info(
                        8,
                        c"\nFAT12 at %u/%u/%u\n".as_ptr(),
                        offset2cylinder(disk, part_off),
                        offset2head(disk, part_off),
                        offset2sector(disk, part_off),
                    );
                }
                wbyte(base, PT_I386, 0x01);
                set_guid(base, PT_GPT, &GPT_MS_BASIC_DATA);
            }
            11 => {
                if verbose != 0 || dump_ind != 0 {
                    log_info(
                        8,
                        c"\nFAT16 at %u/%u/%u\n".as_ptr(),
                        offset2cylinder(disk, part_off),
                        offset2head(disk, part_off),
                        offset2sector(disk, part_off),
                    );
                }
                if port::fat_sectors(slice) != 0 {
                    wbyte(base, PT_I386, 0x04);
                } else if offset2cylinder(disk, part_off + part_size - 1) <= 1024 {
                    wbyte(base, PT_I386, 0x06);
                } else {
                    wbyte(base, PT_I386, 0x0e);
                }
                set_guid(base, PT_GPT, &GPT_MS_BASIC_DATA);
            }
            12 => {
                if verbose != 0 || dump_ind != 0 {
                    log_info(
                        8,
                        c"\nFAT32 at %u/%u/%u\n".as_ptr(),
                        offset2cylinder(disk, part_off),
                        offset2head(disk, part_off),
                        offset2sector(disk, part_off),
                    );
                }
                if offset2cylinder(disk, part_off + part_size - 1) <= 1024 {
                    wbyte(base, PT_I386, 0x0b);
                } else {
                    wbyte(base, PT_I386, 0x0c);
                }
                wbyte(base, PT_MAC, 0xaf);
                set_guid(base, PT_GPT, &GPT_MS_BASIC_DATA);
                if backup != 0 {
                    w64(base, PART_SBOFF, 6 * 512);
                    w64(base, PART_OFFSET, part_off - 6 * 512);
                }
            }
            _ => {
                log_critical(512, c"recover_FAT unknown FAT type\n".as_ptr());
                return 1;
            }
        }
        let mut efi = 0;
        let fsname = fsname_bytes(base);
        if fsname.len() >= 4 && &fsname[..4] == b"EFI\0" {
            efi = 1;
        } else if fsname == b"EFI" {
            efi = 1;
        }
        if efi == 0 {
            efi = fat_has_efi_entry_impl(disk, partition, verbose);
        }
        if efi != 0 {
            set_guid(base, PT_GPT, &GPT_EFI);
            let txt = b"EFI System Partition\0";
            std::ptr::copy_nonoverlapping(txt.as_ptr(), base.add(PART_PARTNAME), txt.len());
        }
    }
    0
}
unsafe fn test_os2mb_impl(
    disk: *const Disk,
    boot: &[u8],
    partition: *const Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C (test_OS2MB).
    unsafe {
        if le16_at(boot, 510) == 0xAA55 && boot.get(54..62) == Some(b"FAT     ") {
            if verbose != 0 || dump_ind != 0 {
                let off = r64(partition as *const u8, PART_OFFSET);
                log_info(
                    8,
                    c"OS2MB at %u/%u/%u\n".as_ptr(),
                    offset2cylinder(disk, off),
                    offset2head(disk, off),
                    offset2sector(disk, off),
                );
            }
            if dump_ind != 0 {
                dump_log(boot.as_ptr() as *const c_void, DEFAULT_SECTOR_SIZE as c_uint);
            }
            return 0;
        }
    }
    1
}
/// `check_OS2MB` (`src/fat.c`). # Safety: disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_OS2MB_impl(
    disk: *mut Disk,
    partition: *mut Partition,
    verbose: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let sector = r64(disk as *const u8, DISK_SECTOR_SIZE) as usize;
        let buf = malloc(sector);
        if buf.is_null() {
            return 1;
        }
        let off = r64(partition as *const u8, PART_OFFSET);
        if disk_pread(disk, buf, sector, off) != sector {
            screen_buffer_add(c"check_OS2MB: Read error\n".as_ptr());
            log_error(128, c"check_OS2MB: Read error\n".as_ptr());
            libc_free(buf);
            return 1;
        }
        let slice = std::slice::from_raw_parts(buf as *const u8, sector);
        if test_os2mb_impl(disk, slice, partition, verbose, 0) != 0 {
            if verbose > 0 {
                log_info(8, c"\n\ntest_OS2MB()\n".as_ptr());
                log_partition(disk, partition);
            }
            libc_free(buf);
            return 1;
        }
        w32(partition as *mut u8, PART_UPART, UP_OS2MB);
        libc_free(buf);
    }
    0
}
/// `recover_OS2MB` (`src/fat.c`).
/// # Safety (C ABI): disk/partition/boot validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn recover_OS2MB_impl(
    disk: *const Disk,
    boot: *const c_void,
    partition: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let slice = std::slice::from_raw_parts(boot as *const u8, 512);
        if test_os2mb_impl(disk, slice, partition, verbose, dump_ind) != 0 {
            return 1;
        }
        let base = partition as *mut u8;
        w32(base, PART_UPART, UP_OS2MB);
        let heads = (disk as *const u8).add(DISK_GEOM + GEOM_HEADS).cast::<u32>().read_unaligned();
        let sph = (disk as *const u8).add(DISK_GEOM + GEOM_SPH).cast::<u32>().read_unaligned();
        let sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
        w64(base, PART_SIZE, u64::from(heads) * u64::from(sph) * sector);
        wbyte(base, PT_I386, 0x0a);
        *base.add(PART_FSNAME) = 0;
        *base.add(PART_INFO) = 0;
    }
    0
}
unsafe fn is_part_fat12_impl(partition: *const Partition) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let arch = (partition as *const u8).add(PART_ARCH).cast::<usize>().read_unaligned();
        if arch == arch_i386 as *const () as usize {
            let t = *(partition as *const u8).add(PT_I386);
            if t == 0x01 || t == 0x11 {
                return 1;
            }
        }
    }
    0
}
unsafe fn is_part_fat16_impl(partition: *const Partition) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let arch = (partition as *const u8).add(PART_ARCH).cast::<usize>().read_unaligned();
        if arch == arch_i386 as *const () as usize {
            let t = *(partition as *const u8).add(PT_I386);
            if matches!(t, 0x04 | 0x14 | 0x0e | 0x06 | 0x16 | 0x1e) {
                return 1;
            }
        }
    }
    0
}
unsafe fn is_part_fat32_impl(partition: *const Partition) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let arch = (partition as *const u8).add(PART_ARCH).cast::<usize>().read_unaligned();
        if arch == arch_i386 as *const () as usize {
            let t = *(partition as *const u8).add(PT_I386);
            if matches!(t, 0x0b | 0x0c | 0x1b | 0x1c) {
                return 1;
            }
        }
        if arch == arch_mac as *const () as usize {
            let t = *(partition as *const u8).add(PT_MAC);
            if t == 13 { // PMAC_FAT32
                return 1;
            }
        }
    }
    0
}
/// `is_fat` (`src/fat.c`). # Safety: partition valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_fat_impl(partition: *const Partition) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let upart = (partition as *const u8).add(PART_UPART).cast::<i32>().read_unaligned();
        if is_part_fat12_impl(partition) != 0 || upart == UP_FAT12 {
            return 1;
        }
        if is_part_fat16_impl(partition) != 0 || upart == UP_FAT16 {
            return 1;
        }
        if is_part_fat32_impl(partition) != 0 || upart == UP_FAT32 {
            return 1;
        }
    }
    0
}
/// `is_part_fat` (`src/fat.c`). # Safety: partition valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_part_fat_impl(partition: *const Partition) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        if is_part_fat12_impl(partition) != 0
            || is_part_fat16_impl(partition) != 0
            || is_part_fat32_impl(partition) != 0
        {
            return 1;
        }
    }
    0
}
/// `is_part_fat12` (`src/fat.c`). # Safety: partition valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_part_fat12_impl_pub(partition: *const Partition) -> c_int {
    // SAFETY: contrato C.
    unsafe { is_part_fat12_impl(partition) }
}
/// `is_part_fat16` (`src/fat.c`). # Safety: partition valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_part_fat16_impl_pub(partition: *const Partition) -> c_int {
    // SAFETY: contrato C.
    unsafe { is_part_fat16_impl(partition) }
}
/// `is_part_fat32` (`src/fat.c`). # Safety: partition valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_part_fat32_impl_pub(partition: *const Partition) -> c_int {
    // SAFETY: contrato C.
    unsafe { is_part_fat32_impl(partition) }
}
/// `check_VFAT_volume_name` (`src/fat.c`).
/// # Safety (C ABI): name valido con max_size bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_VFAT_volume_name_impl(name: *const c_char, max_size: c_uint) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let slice = std::slice::from_raw_parts(name as *const u8, max_size as usize);
        if port::check_vfat_volume_name(slice, max_size as usize) { 1 } else { 0 }
    }
}

// Getters para el harness shadow.
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_log_fat_info() -> unsafe extern "C" fn(*const c_void, c_int, c_uint) -> c_int {
    log_fat_info_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_log_fat2_info() -> unsafe extern "C" fn(*const c_void, *const c_void, c_int, c_uint) -> c_int {
    log_fat2_info_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_FAT() -> unsafe extern "C" fn(*mut Disk, *mut Partition, c_int) -> c_int {
    check_FAT_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_get_next_cluster() -> unsafe extern "C" fn(*mut Disk, *const Partition, c_int, c_int, c_uint) -> c_uint {
    get_next_cluster_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_set_next_cluster() -> unsafe extern "C" fn(*mut Disk, *const Partition, c_int, c_int, c_uint, c_uint) -> c_int {
    set_next_cluster_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_fat32_get_prev_cluster() -> unsafe extern "C" fn(*mut Disk, *const Partition, c_uint, c_uint, c_uint) -> c_uint {
    fat32_get_prev_cluster_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_test_FAT() -> unsafe extern "C" fn(*const Disk, *const c_void, *const Partition, c_int, c_int) -> c_int {
    test_FAT_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_comp_FAT() -> unsafe extern "C" fn(*mut Disk, *const Partition, u64, u64) -> c_int {
    comp_FAT_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_fat32_get_free_count() -> unsafe extern "C" fn(*const c_void, c_uint) -> u64 {
    fat32_get_free_count_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_fat32_get_next_free() -> unsafe extern "C" fn(*const c_void, c_uint) -> u64 {
    fat32_get_next_free_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_recover_FAT() -> unsafe extern "C" fn(*mut Disk, *const c_void, *mut Partition, c_int, c_int, c_int) -> c_int {
    recover_FAT_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_OS2MB() -> unsafe extern "C" fn(*mut Disk, *mut Partition, c_int) -> c_int {
    check_OS2MB_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_recover_OS2MB() -> unsafe extern "C" fn(*const Disk, *const c_void, *mut Partition, c_int, c_int) -> c_int {
    recover_OS2MB_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_is_fat() -> unsafe extern "C" fn(*const Partition) -> c_int {
    is_fat_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_is_part_fat() -> unsafe extern "C" fn(*const Partition) -> c_int {
    is_part_fat_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_is_part_fat12() -> unsafe extern "C" fn(*const Partition) -> c_int {
    is_part_fat12_impl_pub
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_is_part_fat16() -> unsafe extern "C" fn(*const Partition) -> c_int {
    is_part_fat16_impl_pub
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_is_part_fat32() -> unsafe extern "C" fn(*const Partition) -> c_int {
    is_part_fat32_impl_pub
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_fat32_free_info() -> unsafe extern "C" fn(*mut Disk, *const Partition, c_uint, c_uint, *mut c_uint, *mut c_uint) -> c_int {
    fat32_free_info_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_VFAT_volume_name() -> unsafe extern "C" fn(*const c_char, c_uint) -> c_int {
    check_VFAT_volume_name_impl
}
