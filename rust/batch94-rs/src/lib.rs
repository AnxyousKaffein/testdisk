//! C ABI del bloque ext2/exfat/btrfs/jfs/sysv/iso/poptions,
//! escrita a mano (mismo patron que `batch93-rs`). Todo el
//! `unsafe` vive en este fichero; `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

/// Tipos opacos C (solo direcciones).
pub type Disk = c_void;
pub type Partition = c_void;
pub type ListPart = c_void;
pub type AllocData = c_void;

const PART_UPART: usize = 476;
const PART_SIZE: usize = 392;
const PART_BLOCKSIZE: usize = 420;
const PART_FSNAME: usize = 0;
const PART_INFO: usize = 256;
const PART_SBORG: usize = 400;
const PART_SBOFF: usize = 408;
const SB_SIZE: usize = 416;
const PART_UUID: usize = 424;
const PT_GPT: usize = 440;
const PT_I386: usize = 460;
const PT_MAC: usize = 464;
const PT_SUN: usize = 468;
const PART_OFFSET: usize = 384;
const DISK_ARCH: usize = 368;
const DISK_PREAD_FN: usize = 336;
const DISK_SECTOR_SIZE: usize = 472;
const ALLOC_START: usize = 16;
const ALLOC_END: usize = 24;
const ALLOC_LIST: usize = 0;
const LIST_NEXT_EXT: usize = 0; // td_list_head.next@0 dentro de alloc_data_t.list@0

const UP_EXT2: i32 = 6;
const UP_EXT3: i32 = 7;
const UP_EXT4: i32 = 8;
const UP_EXFAT: i32 = 5;
const UP_BTRFS: i32 = 3;
const UP_JFS: i32 = 22;
const UP_SYSV4: i32 = 43;
const UP_ISO: i32 = 21;
const UP_FAT32: i32 = 12;
const DEFAULT_SECTOR_SIZE: u64 = 0x200;

const GPT_LINUX_DATA: [u8; 16] = [
    0xaf, 0x3d, 0xc6, 0x0f, 0x83, 0x84, 0x72, 0x47, 0x8e, 0x79, 0x3d, 0x69, 0xd8, 0x47, 0x7d, 0xe4,
];
const GPT_MS_BASIC_DATA: [u8; 16] = [
    0xa2, 0xa0, 0xd0, 0xeb, 0xe5, 0xb9, 0x33, 0x44, 0x87, 0xc0, 0x68, 0xb6, 0xb7, 0x26, 0x99, 0xc7,
];

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_info(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_error(level: c_uint, fmt: *const c_char, ...);
    fn offset2cylinder(disk: *const Disk, offset: u64) -> c_uint;
    fn offset2head(disk: *const Disk, offset: u64) -> c_uint;
    fn offset2sector(disk: *const Disk, offset: u64) -> c_uint;
    fn dump_log(data: *const c_void, len: c_uint);
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn free_search_space(list: *mut AllocData);
    fn del_search_space(list: *mut AllocData, start: u64, end: u64);
    fn get_next_cluster(
        disk: *mut Disk,
        partition: *const Partition,
        upart: c_int,
        offset: u64,
        cluster: u32,
    ) -> u32;
    fn set_part_name(partition: *mut Partition, name: *const c_char, len: c_uint);
    fn set_part_name_chomp(partition: *mut Partition, name: *const c_char, len: c_uint);
    fn check_command(cmd: *mut *mut c_char, needle: *const c_char, len: usize) -> c_int;
    fn skip_comma_in_command(cmd: *mut *mut c_char);
    fn arch_none();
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
unsafe fn maybe_dump_fs(
    disk: *const Disk,
    data: *const c_void,
    partition: *const Partition,
    cond: bool,
    fmt: *const c_char,
    dump_len: c_uint,
) {
    // SAFETY: contrato C.
    unsafe {
        if cond {
            if !partition.is_null() && !disk.is_null() {
                let off = r64(partition as *const u8, PART_OFFSET);
                log_info(
                    8,
                    fmt,
                    offset2cylinder(disk, off),
                    offset2head(disk, off),
                    offset2sector(disk, off),
                );
            }
            dump_log(data, dump_len);
        }
    }
}

// ---------------------------------------------------------------------------
// ext2_common
// ---------------------------------------------------------------------------
/// `td_ext2fs_blocks_count` (`src/ext2_common.c`).
/// # Safety (C ABI): sb legible (1024).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn td_ext2fs_blocks_count_impl(sb: *const c_void) -> u64 {
    // SAFETY: contrato C.
    unsafe {
        let slice = std::slice::from_raw_parts(sb as *const u8, 1024);
        port::ext2_blocks_count(slice)
    }
}
/// `td_ext2fs_free_blocks_count`.
/// # Safety (C ABI): sb legible (1024).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn td_ext2fs_free_blocks_count_impl(sb: *const c_void) -> u64 {
    // SAFETY: contrato C.
    unsafe {
        let slice = std::slice::from_raw_parts(sb as *const u8, 1024);
        port::ext2_free_blocks_count(slice)
    }
}
/// `test_EXT2` (`src/ext2_common.c`).
/// # Safety (C ABI): sb legible (1024).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn test_EXT2_impl(sb: *const c_void, partition: *const Partition) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let slice = std::slice::from_raw_parts(sb as *const u8, 1024);
        let (part_size, has) = if partition.is_null() {
            (0, false)
        } else {
            (r64(partition as *const u8, PART_SIZE), true)
        };
        port::test_ext2(slice, part_size, has)
    }
}

// ---------------------------------------------------------------------------
// ext2grp
// ---------------------------------------------------------------------------
unsafe fn ext2_fix_common(
    list: *mut AllocData,
    disk: *mut Disk,
    partition: *const Partition,
    inode_mode: bool,
) -> c_uint {
    // SAFETY: contrato C (ext2_fix_group/ext2_fix_inode).
    unsafe {
        let base = partition as *const u8;
        let upart = (base.add(PART_UPART) as *const i32).read_unaligned();
        if upart != UP_EXT2 && upart != UP_EXT3 && upart != UP_EXT4 {
            log_error(128, c"Not a valid ext2/ext3/ext4 filesystem".as_ptr());
            free_search_space(list);
            return 0;
        }
        let buf = malloc(1024);
        if buf.is_null() {
            return 0;
        }
        let off = r64(base, PART_OFFSET);
        if disk_pread(disk, buf, 1024, off.wrapping_add(0x400)) != 1024 {
            libc_free(buf);
            return 0;
        }
        let slice = std::slice::from_raw_parts(buf as *const u8, 1024);
        let (mult, divd, extra) = port::ext2_fix_params(slice);
        // td_list_for_each(search_walker, &list_search_space->list):
        // list_entry = contenedor en list@0 => mismo alloc_data_t.
        let mut walker = *((list as *const u8).add(ALLOC_LIST) as *const *const c_void);
        let head = (list as *const u8).add(ALLOC_LIST) as *const u8;
        let label = if inode_mode { "ext2_inode" } else { "ext2_group" };
        while walker as *const u8 != head {
            let cur = walker as *mut u8;
            let start = r64(cur, ALLOC_START);
            if inode_mode {
                log_info(8, c"ext2_inode: %llu\n".as_ptr(), start);
            } else {
                let _ = label;
                log_info(8, c"ext2_group: %llu\n".as_ptr(), start);
            }
            let new_start = if inode_mode {
                (start / divd) * mult + extra
            } else {
                start * mult + extra
            };
            let end = r64(cur, ALLOC_END);
            let new_end = if inode_mode {
                (end / divd) * mult + mult - 1 + extra
            } else {
                end * mult + mult - 1 + extra
            };
            w64(cur, ALLOC_START, new_start);
            w64(cur, ALLOC_END, new_end);
            walker = *(cur.add(LIST_NEXT_EXT) as *const *const c_void);
        }
        let log_bs = u32::from_le_bytes([slice[24], slice[25], slice[26], slice[27]]);
        let blocksize = 1024u32 << log_bs;
        libc_free(buf);
        blocksize as c_uint
    }
}
/// `ext2_fix_group` (`src/ext2grp.c`).
/// # Safety (C ABI): lista/disco/particion validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ext2_fix_group_impl(
    list: *mut AllocData,
    disk: *mut Disk,
    partition: *const Partition,
) -> c_uint {
    // SAFETY: contrato C.
    unsafe { ext2_fix_common(list, disk, partition, false) }
}
/// `ext2_fix_inode` (`src/ext2grp.c`).
/// # Safety (C ABI): lista/disco/particion validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ext2_fix_inode_impl(
    list: *mut AllocData,
    disk: *mut Disk,
    partition: *const Partition,
) -> c_uint {
    // SAFETY: contrato C.
    unsafe { ext2_fix_common(list, disk, partition, true) }
}

// ---------------------------------------------------------------------------
// exFAT
// ---------------------------------------------------------------------------
unsafe fn set_exfat_info_impl(partition: *mut Partition, slice: &[u8]) {
    // SAFETY: contrato C.
    unsafe {
        let base = partition as *mut u8;
        let (_, _, _, _, _, _, blocksize_bits, block_per_clus_bits) = port::exfat_fields(slice);
        w32(base, PART_UPART, UP_EXFAT);
        let blocksize = 1u32 << (block_per_clus_bits + blocksize_bits);
        wu32(base, PART_BLOCKSIZE, blocksize);
        *base.add(PART_FSNAME) = 0;
        let sb_offset = r64(base, PART_SBOFF);
        if sb_offset == 0 {
            set_info(base, &format!("exFAT, blocksize={blocksize}"));
        } else {
            set_info(
                base,
                &format!("exFAT found using backup sector, blocksize={blocksize}"),
            );
        }
    }
}
/// `test_exFAT` (`src/exfat.c`).
/// # Safety (C ABI): header legible (512).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn test_exFAT_impl(h: *const c_void) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let slice = std::slice::from_raw_parts(h as *const u8, 512);
        if port::test_exfat(slice) { 0 } else { 1 }
    }
}
/// `exfat_cluster_to_offset` (`src/exfat.c`).
/// # Safety (C ABI): header legible (512).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn exfat_cluster_to_offset_impl(h: *const c_void, cluster: c_uint) -> u64 {
    // SAFETY: contrato C.
    unsafe {
        let slice = std::slice::from_raw_parts(h as *const u8, 512);
        port::exfat_cluster_to_offset(slice, cluster)
    }
}
/// `exfat_read_cluster` (`src/exfat.c`).
/// # Safety (C ABI): disk/partition/header/buffer validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn exfat_read_cluster_impl(
    disk: *mut Disk,
    partition: *const Partition,
    h: *const c_void,
    buffer: *mut c_void,
    cluster: c_uint,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let slice = std::slice::from_raw_parts(h as *const u8, 512);
        let (_, _, _, _, _, _, blocksize_bits, block_per_clus_bits) = port::exfat_fields(slice);
        let size = 1usize << (block_per_clus_bits + blocksize_bits);
        let off = r64(partition as *const u8, PART_OFFSET)
            + port::exfat_cluster_to_offset(slice, cluster);
        disk_pread(disk, buffer, size, off) as c_int
    }
}
/// `recover_exFAT` (`src/exfat.c`).
/// # Safety (C ABI): disk/partition/header validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn recover_exFAT_impl(
    disk: *const Disk,
    h: *const c_void,
    partition: *mut Partition,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    unsafe {
        let slice = std::slice::from_raw_parts(h as *const u8, 512);
        if !port::test_exfat(slice) {
            return 1;
        }
        let (nr_sectors, start_sector, _, _, _, _, blocksize_bits, _) = port::exfat_fields(slice);
        let base = partition as *mut u8;
        w64(base, PART_SBORG, 0);
        wu32(base, SB_SIZE, 12 << blocksize_bits);
        wbyte(base, PT_I386, 0x07);
        set_guid(base, PT_GPT, &GPT_MS_BASIC_DATA);
        let sector_size = r64(disk as *const u8, DISK_SECTOR_SIZE);
        w64(base, PART_SIZE, nr_sectors * sector_size);
        let part_offset = r64(base, PART_OFFSET);
        let arch_is_none = {
            let arch = (r64(disk as *const u8, DISK_ARCH)) as *const () as usize;
            arch == arch_none as *const () as usize
        };
        let cond1 = start_sector * sector_size
            + (12u64 << blocksize_bits)
            == part_offset;
        let cond2 = arch_is_none && (12u64 << blocksize_bits) == part_offset;
        if cond1 || cond2 {
            let sb_off = 12u64 << blocksize_bits;
            w64(base, PART_SBOFF, sb_off);
            w64(base, PART_OFFSET, part_offset - sb_off);
        }
        set_exfat_info_impl(partition, slice);
    }
    0
}
/// `check_exFAT` (`src/exfat.c`). # Safety: disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_exFAT_impl(disk: *mut Disk, partition: *mut Partition) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let buf = malloc(512);
        if buf.is_null() {
            return 1;
        }
        let off = r64(partition as *const u8, PART_OFFSET);
        if disk_pread(disk, buf, 512, off) != 512 {
            libc_free(buf);
            return 1;
        }
        let slice = std::slice::from_raw_parts(buf as *const u8, 512);
        if !port::test_exfat(slice) {
            libc_free(buf);
            return 1;
        }
        set_exfat_info_impl(partition, slice);
        libc_free(buf);
    }
    0
}

/// `exfat_remove_used_space` (`src/exfatp.c`).
/// # Safety (C ABI): disk/partition/lista validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn exfat_remove_used_space_impl(
    disk: *mut Disk,
    partition: *const Partition,
    list: *mut AllocData,
) -> c_uint {
    // SAFETY: contrato C.
    unsafe {
        let header = malloc(0x200);
        if header.is_null() {
            return 0;
        }
        let off = r64(partition as *const u8, PART_OFFSET);
        if disk_pread(disk, header, 0x200, off) != 0x200 {
            log_error(128, c"Can't read exFAT boot sector.\n".as_ptr());
            libc_free(header);
            return 0;
        }
        let slice = std::slice::from_raw_parts(header as *const u8, 512);
        let (_, _, fat_blocknr, _, total_clusters, rootdir_clusnr, blocksize_bits, block_per_clus_bits) =
            port::exfat_fields(slice);
        let cluster_shift = block_per_clus_bits + blocksize_bits;
        let cluster_size = 1usize << cluster_shift;
        let start =
            off + port::exfat_cluster_to_offset(slice, rootdir_clusnr);
        let rootdir = malloc(cluster_size);
        if rootdir.is_null() {
            libc_free(header);
            return 0;
        }
        if disk_pread(disk, rootdir, cluster_size, start) != cluster_size {
            log_error(128, c"exFAT: Can't root directory cluster.\n".as_ptr());
            libc_free(rootdir);
            libc_free(header);
            return 0;
        }
        let rslice = std::slice::from_raw_parts(rootdir as *const u8, cluster_size);
        let Some(bmp_off) = port::exfat_bitmap_offset(rslice) else {
            log_error(128, c"exFAT: Can't find bitmap.\n".as_ptr());
            libc_free(rootdir);
            libc_free(header);
            return 0;
        };
        let mut cluster_bitmap = u32::from_le_bytes([
            rslice[bmp_off + 20],
            rslice[bmp_off + 21],
            rslice[bmp_off + 22],
            rslice[bmp_off + 23],
        ]);
        log_info(2, c"exfat_remove_used_space\n".as_ptr());
        let buffer = malloc(cluster_size);
        if buffer.is_null() {
            libc_free(rootdir);
            libc_free(header);
            return 0;
        }
        let start_exfat1 = (u64::from(fat_blocknr)) << blocksize_bits;
        let mut start_free: u64 = 0;
        let mut end_free: u64 = 0;
        let bslice = std::slice::from_raw_parts_mut(buffer as *mut u8, cluster_size);
        let mut i = 2u32;
        while i < total_clusters + 2 {
            let offset_o = ((i - 2) % (8 << cluster_shift)) as usize;
            if offset_o == 0 {
                let _ = exfat_read_cluster_impl(
                    disk,
                    partition,
                    header,
                    buffer,
                    cluster_bitmap,
                );
                cluster_bitmap = get_next_cluster(
                    disk,
                    partition,
                    UP_FAT32,
                    start_exfat1,
                    cluster_bitmap,
                );
            }
            if ((bslice[offset_o / 8] >> (offset_o % 8)) & 1) != 0 {
                let coff = off + port::exfat_cluster_to_offset(slice, i);
                if end_free + 1 == coff {
                    end_free += cluster_size as u64;
                } else {
                    if start_free != end_free {
                        del_search_space(list, start_free, end_free);
                    }
                    start_free = coff;
                    end_free = start_free + cluster_size as u64 - 1;
                }
            }
            i += 1;
        }
        libc_free(buffer);
        if start_free != end_free {
            del_search_space(list, start_free, end_free);
        }
        libc_free(rootdir);
        libc_free(header);
        cluster_size as c_uint
    }
}

// ---------------------------------------------------------------------------
// btrfs / JFS / sysv / ISO
// ---------------------------------------------------------------------------
unsafe fn set_btrfs_info_impl(partition: *mut Partition, slice: &[u8]) {
    // SAFETY: contrato C.
    unsafe {
        let base = partition as *mut u8;
        let (bytenr, _fsid, label, sector_size, _) = port::btrfs_fields(slice);
        w32(base, PART_UPART, UP_BTRFS);
        wu32(base, PART_BLOCKSIZE, sector_size);
        set_part_name(partition, label.as_ptr() as *const c_char, 256);
        if bytenr != r64(base, PART_OFFSET) + 0x10000 {
            set_info(
                base,
                &format!("btrfs blocksize={sector_size} Backup superblock"),
            );
        } else {
            set_info(base, &format!("btrfs blocksize={sector_size}"));
        }
    }
}
/// `recover_btrfs` (`src/btrfs.c`).
/// # Safety (C ABI): disk/partition/sb validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn recover_btrfs_impl(
    disk: *const Disk,
    sb: *const c_void,
    partition: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    unsafe {
        let slice = std::slice::from_raw_parts(sb as *const u8, 4096);
        if !port::test_btrfs(slice) {
            return 1;
        }
        if dump_ind != 0 {
            if !partition.is_null() && !disk.is_null() {
                let off = r64(partition as *const u8, PART_OFFSET);
                log_info(
                    8,
                    c"\nbtrfs magic value at %u/%u/%u\n".as_ptr(),
                    offset2cylinder(disk, off),
                    offset2head(disk, off),
                    offset2sector(disk, off),
                );
            }
            dump_log(sb, 4096);
        }
        if partition.is_null() {
            return 0;
        }
        let (_bytenr, fsid, _label, sector_size, total_bytes) = port::btrfs_fields(slice);
        let base = partition as *mut u8;
        set_btrfs_info_impl(partition, slice);
        wbyte(base, PT_I386, 0x83);
        wbyte(base, PT_MAC, 0x83);
        wbyte(base, PT_SUN, 0x83);
        set_guid(base, PT_GPT, &GPT_LINUX_DATA);
        w64(base, PART_SIZE, total_bytes);
        // guid_cpy(&part_uuid, fsid@32)
        guid_cpy_extern(base.add(PART_UUID), fsid.as_ptr());
        if verbose > 0 {
            log_info(8, c"\n".as_ptr());
        }
        w64(base, PART_SBORG, 0x10000);
        wu32(base, SB_SIZE, 4096);
        if verbose > 0 {
            let part_size = r64(base, PART_SIZE);
            let denom = if disk.is_null() {
                u64::from(sector_size)
            } else {
                r64(disk as *const u8, DISK_SECTOR_SIZE)
            };
            log_info(8, c"recover_btrfs: part_size %lu\n".as_ptr(), part_size / denom);
        }
    }
    0
}

unsafe extern "C" {
    #[link_name = "guid_cpy"]
    fn guid_cpy_extern(dst: *mut u8, src: *const u8);
}

/// `check_btrfs` (`src/btrfs.c`). # Safety: disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_btrfs_impl(disk: *mut Disk, partition: *mut Partition) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let buf = malloc(4096);
        if buf.is_null() {
            return 1;
        }
        let off = r64(partition as *const u8, PART_OFFSET);
        if disk_pread(disk, buf, 4096, off.wrapping_add(0x10000)) != 4096 {
            libc_free(buf);
            return 1;
        }
        let slice = std::slice::from_raw_parts(buf as *const u8, 4096);
        if !port::test_btrfs(slice) {
            libc_free(buf);
            return 1;
        }
        set_btrfs_info_impl(partition, slice);
        libc_free(buf);
    }
    0
}

unsafe fn set_jfs_info_impl(partition: *mut Partition, slice: &[u8]) {
    // SAFETY: contrato C.
    unsafe {
        let base = partition as *mut u8;
        let (bsize, version, _, _, _uuid, fpack, _, _) = port::jfs_fields(slice);
        w32(base, PART_UPART, UP_JFS);
        wu32(base, PART_BLOCKSIZE, bsize);
        set_info(base, &format!("JFS {version}, blocksize={bsize}"));
        *base.add(PART_FSNAME) = 0;
        if version == 1 {
            set_part_name(partition, fpack.as_ptr() as *const c_char, 11);
        }
    }
}
/// `recover_JFS` (`src/jfs.c`).
/// # Safety (C ABI): disk/partition/sb validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn recover_JFS_impl(
    disk: *const Disk,
    sb: *const c_void,
    partition: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    unsafe {
        let slice = std::slice::from_raw_parts(sb as *const u8, 512);
        if !port::test_jfs(slice) {
            return 1;
        }
        maybe_dump_fs(
            disk,
            sb,
            partition,
            dump_ind != 0,
            c"\nJFS magic value at %u/%u/%u\n".as_ptr(),
            DEFAULT_SECTOR_SIZE as c_uint,
        );
        let base = partition as *mut u8;
        let (bsize, _version, pbsize, size, uuid, _fpack, fscklen, loglen) =
            port::jfs_fields(slice);
        set_jfs_info_impl(partition, slice);
        wbyte(base, PT_I386, 0x83);
        wbyte(base, PT_SUN, 0x83);
        wbyte(base, PT_MAC, 0x83);
        set_guid(base, PT_GPT, &GPT_LINUX_DATA);
        let part_size =
            u64::from(pbsize) * size + u64::from(bsize) * (u64::from(fscklen) + u64::from(loglen));
        w64(base, PART_SIZE, part_size);
        w64(base, PART_SBORG, 64 * 512);
        wu32(base, SB_SIZE, 512);
        w64(base, PART_SBOFF, 0);
        guid_cpy_extern(base.add(PART_UUID), uuid.as_ptr());
        if verbose > 0 {
            let blocksize = (base.add(PART_BLOCKSIZE) as *const u32).read_unaligned();
            log_info(8, c"\n".as_ptr());
            log_info(8, c"recover_JFS: s_blocksize=%u\n".as_ptr(), blocksize);
            log_info(8, c"recover_JFS: s_size %lu\n".as_ptr(), size);
            log_info(8, c"recover_JFS: s_fsckpxd.len:%d\n".as_ptr(), fscklen as i32);
            log_info(8, c"recover_JFS: s_logpxd.len:%d\n".as_ptr(), loglen as i32);
            let sector = if disk.is_null() {
                DEFAULT_SECTOR_SIZE
            } else {
                r64(disk as *const u8, DISK_SECTOR_SIZE)
            };
            log_info(8, c"recover_JFS: part_size %lu\n".as_ptr(), part_size / sector);
        }
    }
    0
}
/// `check_JFS` (`src/jfs.c`). # Safety: disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_JFS_impl(disk: *mut Disk, partition: *mut Partition) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let buf = malloc(512);
        if buf.is_null() {
            return 1;
        }
        let off = r64(partition as *const u8, PART_OFFSET);
        if disk_pread(disk, buf, 512, off.wrapping_add(64 * 512)) != 512 {
            libc_free(buf);
            return 1;
        }
        let slice = std::slice::from_raw_parts(buf as *const u8, 512);
        if !port::test_jfs(slice) {
            libc_free(buf);
            return 1;
        }
        set_jfs_info_impl(partition, slice);
        libc_free(buf);
    }
    0
}

/// `recover_sysv` (`src/sysv.c`).
/// # Safety (C ABI): disk/partition/sbd validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn recover_sysv_impl(
    disk: *const Disk,
    sbd: *const c_void,
    partition: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    unsafe {
        let slice = std::slice::from_raw_parts(sbd as *const u8, 512);
        if !port::test_sysv4(slice) {
            return 1;
        }
        if verbose > 0 && !partition.is_null() {
            let off = r64(partition as *const u8, PART_OFFSET);
            log_info(
                8,
                c"\nSYSV4 Marker at %u/%u/%u\n".as_ptr(),
                offset2cylinder(disk, off),
                offset2head(disk, off),
                offset2sector(disk, off),
            );
        }
        if verbose > 0 || dump_ind != 0 {
            log_info(8, c"\nrecover_sysv4\n".as_ptr());
            if dump_ind != 0 {
                dump_log(sbd, 512);
            }
        }
        let base = partition as *mut u8;
        w64(base, PART_SIZE, port::sysv_part_size(slice));
        w32(base, PART_UPART, UP_SYSV4);
        set_info(base, "SysV4");
        let fname = port::sysv_fname(slice);
        set_part_name(partition, fname.as_ptr() as *const c_char, 6);
        wbyte(base, PT_I386, 0x63);
    }
    0
}
/// `check_sysv` (`src/sysv.c`). # Safety: disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_sysv_impl(
    disk: *mut Disk,
    partition: *mut Partition,
    verbose: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let buf = malloc(512);
        if buf.is_null() {
            return 1;
        }
        let off = r64(partition as *const u8, PART_OFFSET);
        if disk_pread(disk, buf, 512, off.wrapping_add(0x200)) != 512 {
            libc_free(buf);
            return 1;
        }
        let slice = std::slice::from_raw_parts(buf as *const u8, 512);
        if !port::test_sysv4(slice) {
            libc_free(buf);
            return 1;
        }
        if verbose > 0 {
            log_info(
                8,
                c"\nSYSV4 Marker at %u/%u/%u\n".as_ptr(),
                offset2cylinder(disk, off),
                offset2head(disk, off),
                offset2sector(disk, off),
            );
        }
        let base = partition as *mut u8;
        w32(base, PART_UPART, UP_SYSV4);
        set_info(base, "SysV4");
        let fname = port::sysv_fname(slice);
        set_part_name(partition, fname.as_ptr() as *const c_char, 6);
        libc_free(buf);
    }
    0
}

unsafe fn set_iso_info_impl(partition: *mut Partition, slice: &[u8]) {
    // SAFETY: contrato C.
    unsafe {
        let base = partition as *mut u8;
        let (vol_le, vol_be, blk_le, blk_be, vol_id) = port::iso_fields(slice);
        w32(base, PART_UPART, UP_ISO);
        set_part_name_chomp(partition, vol_id.as_ptr() as *const c_char, 32);
        if vol_le == vol_be && blk_le == blk_be {
            wu32(base, PART_BLOCKSIZE, u32::from(blk_le));
            set_info(base, &format!("ISO9660 blocksize={blk_le}"));
        } else {
            set_info(base, "ISO");
        }
    }
}
/// `recover_ISO` (`src/iso.c`).
/// # Safety (C ABI): iso/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn recover_ISO_impl(
    iso: *const c_void,
    partition: *mut Partition,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    unsafe {
        let slice = std::slice::from_raw_parts(iso as *const u8, 2048);
        if !port::test_iso(slice) {
            return 1;
        }
        set_iso_info_impl(partition, slice);
        let (vol_le, vol_be, blk_le, blk_be, _) = port::iso_fields(slice);
        if vol_le == vol_be && blk_le == blk_be {
            w64(
                partition as *mut u8,
                PART_SIZE,
                u64::from(vol_le) * u64::from(blk_le),
            );
        }
    }
    0
}
/// `check_ISO` (`src/iso.c`). # Safety: disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_ISO_impl(disk: *mut Disk, partition: *mut Partition) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let buf = malloc(2048);
        if buf.is_null() {
            return 1;
        }
        let off = r64(partition as *const u8, PART_OFFSET);
        if disk_pread(disk, buf, 2048, off.wrapping_add(64 * 512)) != 2048 {
            libc_free(buf);
            return 1;
        }
        let slice = std::slice::from_raw_parts(buf as *const u8, 2048);
        if !port::test_iso(slice) {
            libc_free(buf);
            return 1;
        }
        set_iso_info_impl(partition, slice);
        libc_free(buf);
    }
    0
}

// ---------------------------------------------------------------------------
// poptions
// ---------------------------------------------------------------------------
#[repr(C)]
struct PhOptions {
    paranoid: c_int,
    keep_corrupted_file: c_int,
    mode_ext2: c_int,
    expert: c_int,
    lowmem: c_int,
}

/// `interface_options_photorec_log` (`src/poptions.c`).
/// # Safety (C ABI): options valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn interface_options_photorec_log_impl(options: *const c_void) {
    // SAFETY: contrato C.
    unsafe {
        let o = &*(options as *const PhOptions);
        log_info(
            8,
            c"New options :\n Paranoid : %s\n".as_ptr(),
            yn(o.paranoid != 0),
        );
        log_info(
            8,
            c" Brute force : %s\n".as_ptr(),
            yn(o.paranoid > 1),
        );
        log_info(
            8,
            c" Keep corrupted files : %s\n ext2/ext3 mode : %s\n Expert mode : %s\n Low memory : %s\n"
                .as_ptr(),
            yn(o.keep_corrupted_file != 0),
            yn(o.mode_ext2 != 0),
            yn(o.expert != 0),
            yn(o.lowmem != 0),
        );
    }
}
unsafe fn yn(b: bool) -> *const c_char {
    if b {
        c"Yes".as_ptr()
    } else {
        c"No".as_ptr()
    }
}
/// `interface_options_photorec_cli` (`src/poptions.c`).
/// # Safety (C ABI): options/cmd validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn interface_options_photorec_cli_impl(
    options: *mut c_void,
    current_cmd: *mut *mut c_char,
) {
    // SAFETY: contrato C.
    unsafe {
        if (*current_cmd).is_null() {
            return;
        }
        let o = &mut *(options as *mut PhOptions);
        loop {
            skip_comma_in_command(current_cmd);
            if check_command(current_cmd, c"paranoid_no".as_ptr(), 11) == 0 {
                o.paranoid = 0;
            } else if check_command(current_cmd, c"paranoid_bf".as_ptr(), 11) == 0 {
                o.paranoid = 2;
            } else if check_command(current_cmd, c"paranoid".as_ptr(), 8) == 0 {
                o.paranoid = 1;
            } else if check_command(current_cmd, c"keep_corrupted_file_no".as_ptr(), 22) == 0 {
                o.keep_corrupted_file = 0;
            } else if check_command(current_cmd, c"keep_corrupted_file".as_ptr(), 19) == 0 {
                o.keep_corrupted_file = 1;
            } else if check_command(current_cmd, c"mode_ext2".as_ptr(), 9) == 0 {
                o.mode_ext2 = 1;
            } else if check_command(current_cmd, c"expert".as_ptr(), 6) == 0 {
                o.expert = 1;
            } else if check_command(current_cmd, c"lowmem".as_ptr(), 6) == 0 {
                o.lowmem = 1;
            } else {
                interface_options_photorec_log_impl(options);
                return;
            }
        }
    }
}

// Getters para el harness shadow.
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_td_ext2fs_blocks_count() -> unsafe extern "C" fn(*const c_void) -> u64 {
    td_ext2fs_blocks_count_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_td_ext2fs_free_blocks_count() -> unsafe extern "C" fn(*const c_void) -> u64 {
    td_ext2fs_free_blocks_count_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_test_EXT2() -> unsafe extern "C" fn(*const c_void, *const Partition) -> c_int {
    test_EXT2_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_ext2_fix_group() -> unsafe extern "C" fn(*mut AllocData, *mut Disk, *const Partition) -> c_uint {
    ext2_fix_group_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_ext2_fix_inode() -> unsafe extern "C" fn(*mut AllocData, *mut Disk, *const Partition) -> c_uint {
    ext2_fix_inode_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_test_exFAT() -> unsafe extern "C" fn(*const c_void) -> c_int {
    test_exFAT_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_exfat_cluster_to_offset() -> unsafe extern "C" fn(*const c_void, c_uint) -> u64 {
    exfat_cluster_to_offset_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_exfat_read_cluster() -> unsafe extern "C" fn(*mut Disk, *const Partition, *const c_void, *mut c_void, c_uint) -> c_int {
    exfat_read_cluster_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_recover_exFAT() -> unsafe extern "C" fn(*const Disk, *const c_void, *mut Partition) -> c_int {
    recover_exFAT_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_exFAT() -> unsafe extern "C" fn(*mut Disk, *mut Partition) -> c_int {
    check_exFAT_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_exfat_remove_used_space() -> unsafe extern "C" fn(*mut Disk, *const Partition, *mut AllocData) -> c_uint {
    exfat_remove_used_space_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_recover_btrfs() -> unsafe extern "C" fn(*const Disk, *const c_void, *mut Partition, c_int, c_int) -> c_int {
    recover_btrfs_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_btrfs() -> unsafe extern "C" fn(*mut Disk, *mut Partition) -> c_int {
    check_btrfs_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_recover_JFS() -> unsafe extern "C" fn(*const Disk, *const c_void, *mut Partition, c_int, c_int) -> c_int {
    recover_JFS_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_JFS() -> unsafe extern "C" fn(*mut Disk, *mut Partition) -> c_int {
    check_JFS_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_recover_sysv() -> unsafe extern "C" fn(*const Disk, *const c_void, *mut Partition, c_int, c_int) -> c_int {
    recover_sysv_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_sysv() -> unsafe extern "C" fn(*mut Disk, *mut Partition, c_int) -> c_int {
    check_sysv_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_recover_ISO() -> unsafe extern "C" fn(*const c_void, *mut Partition) -> c_int {
    recover_ISO_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_ISO() -> unsafe extern "C" fn(*mut Disk, *mut Partition) -> c_int {
    check_ISO_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_interface_options_photorec_cli() -> unsafe extern "C" fn(*mut c_void, *mut *mut c_char) {
    interface_options_photorec_cli_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_interface_options_photorec_log() -> unsafe extern "C" fn(*const c_void) {
    interface_options_photorec_log_impl
}
