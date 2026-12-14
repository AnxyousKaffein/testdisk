//! C ABI del bloque bsd/swap/ext2/lvm/ufs/rfs, escrita a
//! mano (mismo patron que `batch96-rs`). Todo el `unsafe`
//! vive en este fichero; `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

/// Tipos opacos C (solo direcciones).
pub type Disk = c_void;
pub type Partition = c_void;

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
const DISK_PREAD_FN: usize = 336;
const DISK_SECTOR_SIZE: usize = 472;

const UP_FREEBSD: i32 = 14;
const UP_OPENBSD: i32 = 35;
const UP_LINSWAP: i32 = 23;
const UP_LINSWAP2: i32 = 24;
const UP_LINSWAP_8K: i32 = 25;
const UP_LINSWAP2_8K: i32 = 26;
const UP_LINSWAP2_8KBE: i32 = 27;
const UP_LVM: i32 = 29;
const UP_LVM2: i32 = 30;
const UP_UFS_LE: i32 = 46;
const UP_UFS2_LE: i32 = 47;
const UP_UFS: i32 = 44;
const UP_UFS2: i32 = 45;
const UP_RFS: i32 = 38;
const UP_RFS2: i32 = 39;
const UP_RFS3: i32 = 40;
const UP_RFS4: i32 = 41;
const UP_EXT2: i32 = 6;
const UP_EXT3: i32 = 7;
const UP_EXT4: i32 = 8;
const DEFAULT_SECTOR_SIZE: u64 = 0x200;

const GPT_LINUX_DATA: [u8; 16] = [
    0xaf, 0x3d, 0xc6, 0x0f, 0x83, 0x84, 0x72, 0x47, 0x8e, 0x79, 0x3d, 0x69, 0xd8, 0x47, 0x7d, 0xe4,
];
const GPT_LINUX_LVM: [u8; 16] = [
    // le32(0xe6d6d379),le16(0xf507),le16(0x44c2),a2,3c,{23,8f,2a,3d,f9,28}
    0x79, 0xd3, 0xd6, 0xe6, 0x07, 0xf5, 0xc2, 0x44, 0xa2, 0x3c, 0x23, 0x8f, 0x2a, 0x3d, 0xf9, 0x28,
];
const GPT_LINUX_SWAP: [u8; 16] = [
    // le32(0x0657fd6d),le16(0xa4ab),le16(0x43c4),84,e5,{09,33,c8,4b,4f,4f}
    0x6d, 0xfd, 0x57, 0x06, 0xab, 0xa4, 0xc4, 0x43, 0x84, 0xe5, 0x09, 0x33, 0xc8, 0x4b, 0x4f, 0x4f,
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
    fn set_part_name(partition: *mut Partition, name: *const c_char, len: c_uint);
    fn log_CHS_from_LBA(disk: *const Disk, lba: u32);
    #[link_name = "ctest" ]
    fn dummy_ctest();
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
unsafe fn append_info(base: *mut u8, suffix: &str) {
    // SAFETY: info@256 128 bytes (strcat con limite sizeof del C: snprintf previo deja NUL).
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

// ---------------------------------------------------------------------------
// bsd.c
// ---------------------------------------------------------------------------
unsafe fn test_bsd_impl(
    disk: *const Disk,
    h: *const c_void,
    partition: *const Partition,
    verbose: c_int,
    dump_ind: c_int,
    max_partitions: u16,
) -> c_int {
    // SAFETY: contrato C (test_BSD).
    unsafe {
        let slice = std::slice::from_raw_parts(h as *const u8, 512);
        if !port::bsd_magic_ok(slice) {
            return 0;
        }
        if verbose != 0 {
            let off = r64(partition as *const u8, PART_OFFSET);
            let sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
            log_info(
                8,
                c"\nBSD offset %lu, nbr_part %u, CHS=(%u,%u,%u) ".as_ptr(),
                (off / sector) as u64,
                le16_at(slice, 138) as c_uint,
                le32_at(slice, 52),
                le32_at(slice, 48),
                le32_at(slice, 44),
            );
        }
        if le16_at(slice, 138) > max_partitions {
            return 1;
        }
        let crc = port::bsd_crc(slice, le16_at(slice, 138));
        if crc == 0 {
            if verbose > 0 {
                log_info(8, c"CRC Ok\n".as_ptr());
            }
        } else {
            log_error(128, c"Bad CRC! CRC must be xor'd by %04X\n".as_ptr(), crc as c_uint);
        }
        if verbose > 0 {
            for i in 0..le16_at(slice, 138) as usize {
                let (fstype, poff, psize) = port::bsd_part(slice, i);
                if fstype > 0 {
                    let letter = b'a' + (i as u8);
                    log_info(8, c"BSD %c: ".as_ptr(), letter as c_int);
                    match fstype {
                        1 => log_info(8, c"swap".as_ptr()),
                        7 => log_info(8, c"4.2BSD fast filesystem".as_ptr()),
                        9 => log_info(8, c"4.4BSD log-structured filesystem".as_ptr()),
                        _ => log_info(8, c"type %02X".as_ptr(), fstype as c_uint),
                    }
                    log_info(
                        8,
                        c", offset %9u, size %9u ".as_ptr(),
                        poff,
                        psize,
                    );
                    log_CHS_from_LBA(disk, poff);
                    log_info(8, c" -> ".as_ptr());
                    log_CHS_from_LBA(disk, poff + psize - 1);
                    log_info(8, c"\n".as_ptr());
                }
            }
        }
        if crc != 0 {
            return 1;
        }
        if dump_ind != 0 {
            dump_log(h, DEFAULT_SECTOR_SIZE as c_uint);
        }
    }
    0
}
/// `recover_BSD` (`src/bsd.c`).
/// # Safety (C ABI): disk/partition/header validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn recover_BSD_impl(
    disk: *const Disk,
    h: *const c_void,
    partition: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        for (maxp, upart, ptype) in [(8u16, UP_FREEBSD, 0xa5u8), (16u16, UP_OPENBSD, 0xa6u8)] {
            if test_bsd_impl(disk, h, partition, verbose, dump_ind, maxp) == 0 {
                let slice = std::slice::from_raw_parts(h as *const u8, 512);
                let base = partition as *mut u8;
                w32(base, PART_UPART, upart);
                let mut i_max: i64 = -1;
                for i in 0..maxp as usize {
                    let (fstype, poff, _) = port::bsd_part(slice, i);
                    if fstype > 0 && (i_max < 0 || poff > port::bsd_part(slice, i_max as usize).1) {
                        i_max = i as i64;
                    }
                }
                if i_max >= 0 {
                    let (_, mpoff, mpsize) = port::bsd_part(slice, i_max as usize);
                    let sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
                    let po = r64(base, PART_OFFSET);
                    w64(
                        base,
                        PART_SIZE,
                        (u64::from(mpsize) + u64::from(mpoff) - 1) * sector - po,
                    );
                } else {
                    w64(base, PART_SIZE, 0);
                }
                wbyte(base, PT_I386, ptype);
                set_part_name(partition, slice.as_ptr().add(24) as *const c_char, 16);
                *base.add(PART_INFO) = 0;
                return 0;
            }
        }
    }
    1
}
/// `check_BSD` (`src/bsd.c`).
/// # Safety (C ABI): disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_BSD_impl(
    disk: *mut Disk,
    partition: *mut Partition,
    verbose: c_int,
    max_partitions: c_uint,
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
        if test_bsd_impl(disk, buf, partition, verbose, 0, max_partitions as u16) != 0 {
            libc_free(buf);
            return 1;
        }
        let slice = std::slice::from_raw_parts(buf as *const u8, 512);
        set_part_name(partition, slice.as_ptr().add(24) as *const c_char, 16);
        libc_free(buf);
    }
    0
}

// ---------------------------------------------------------------------------
// swap.c
// ---------------------------------------------------------------------------
unsafe fn set_swap_info_impl(partition: *mut Partition, slice: &[u8], variant: u8) -> i32 {
    // SAFETY: contrato C (set_Linux_SWAP_info). Devuelve upart o -1.
    unsafe {
        let base = partition as *mut u8;
        *base.add(PART_FSNAME) = 0;
        let (ver_le, _last) = port::swap_info_ver(slice);
        match variant {
            0 => {
                w32(base, PART_UPART, UP_LINSWAP);
                wu32(base, PART_BLOCKSIZE, 4096);
                set_info(base, &format!("SWAP version {ver_le}, pagesize=4096"));
                UP_LINSWAP
            }
            1 => {
                w32(base, PART_UPART, UP_LINSWAP2);
                wu32(base, PART_BLOCKSIZE, 4096);
                set_info(base, &format!("SWAP2 version {ver_le}, pagesize=4096"));
                UP_LINSWAP2
            }
            2 => {
                w32(base, PART_UPART, UP_LINSWAP_8K);
                wu32(base, PART_BLOCKSIZE, 8192);
                set_info(base, &format!("SWAP version {ver_le}, pagesize=8192"));
                UP_LINSWAP_8K
            }
            _ => {
                wu32(base, PART_BLOCKSIZE, 8192);
                let ver_be = u32::from_be_bytes([slice[1024], slice[1025], slice[1026], slice[1027]]);
                if ver_le <= ver_be {
                    w32(base, PART_UPART, UP_LINSWAP2_8K);
                    set_info(base, &format!("SWAP2 version {ver_le}, pagesize=8192"));
                    UP_LINSWAP2_8K
                } else {
                    w32(base, PART_UPART, UP_LINSWAP2_8KBE);
                    set_info(base, &format!("SWAP2 version {ver_be}, pagesize=8192"));
                    UP_LINSWAP2_8KBE
                }
            }
        }
    }
}
/// `recover_Linux_SWAP` (`src/swap.c`).
/// # Safety (C ABI): header/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn recover_Linux_SWAP_impl(
    h: *const c_void,
    partition: *mut Partition,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let slice = std::slice::from_raw_parts(h as *const u8, 8192);
        let Some(variant) = port::swap_variant(slice) else {
            return 1;
        };
        let upart = set_swap_info_impl(partition, slice, variant);
        let base = partition as *mut u8;
        wbyte(base, PT_I386, 0x82);
        wbyte(base, PT_SUN, 0x82);
        wbyte(base, PT_MAC, 0x82);
        set_guid(base, PT_GPT, &GPT_LINUX_SWAP);
        let (_, last_page) = port::swap_info_ver(slice);
        let last_be = u32::from_be_bytes([slice[1028], slice[1029], slice[1030], slice[1031]]);
        let part_size = match upart {
            x if x == UP_LINSWAP => port::swap_reserved_size(slice, 4096),
            x if x == UP_LINSWAP2 => {
                if last_page == 0 { 4096 } else { (u64::from(last_page) - 1) * 4096 }
            }
            x if x == UP_LINSWAP_8K => port::swap_reserved_size(slice, 8192),
            x if x == UP_LINSWAP2_8K => {
                if last_page == 0 { 8192 } else { (u64::from(last_page) - 1) * 8192 }
            }
            x if x == UP_LINSWAP2_8KBE => {
                if last_be == 0 { 8192 } else { (u64::from(last_be) - 1) * 8192 }
            }
            _ => return 1,
        };
        w64(base, PART_SIZE, part_size);
    }
    0
}
/// `check_Linux_SWAP` (`src/swap.c`).
/// # Safety (C ABI): disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_Linux_SWAP_impl(disk: *mut Disk, partition: *mut Partition) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let buf = malloc(8192);
        if buf.is_null() {
            return 1;
        }
        let off = r64(partition as *const u8, PART_OFFSET);
        if disk_pread(disk, buf, 8192, off) != 8192 {
            libc_free(buf);
            return 1;
        }
        let slice = std::slice::from_raw_parts(buf as *const u8, 8192);
        let Some(variant) = port::swap_variant(slice) else {
            libc_free(buf);
            return 1;
        };
        set_swap_info_impl(partition, slice, variant);
        libc_free(buf);
    }
    0
}

// ---------------------------------------------------------------------------
// ext2.c
// ---------------------------------------------------------------------------
unsafe fn set_ext2_info_impl(partition: *mut Partition, slice: &[u8], verbose: c_int) {
    // SAFETY: contrato C (set_EXT2_info).
    unsafe {
        let base = partition as *mut u8;
        let (code, blocksize, info, vol) = port::ext2_info(slice);
        w32(base, PART_UPART, code);
        wu32(base, PART_BLOCKSIZE, blocksize);
        set_part_name(partition, vol.as_ptr() as *const c_char, 16);
        set_info(base, &info);
        let _ = port::ext2_features(slice);
        let bgn = le16_at(slice, 90);
        if bgn != 0 {
            append_info(base, " Backup_SB");
            if verbose > 0 {
                log_warning(64, c"\nblock_group_nr %u\n".as_ptr(), bgn as c_uint);
            }
        }
    }
}
unsafe extern "C" {
    fn test_EXT2(sb: *const c_void, partition: *const Partition) -> c_int;
    fn td_ext2fs_blocks_count(sb: *const c_void) -> u64;
}
/// `recover_EXT2` (`src/ext2.c`).
/// # Safety (C ABI): disk/partition/sb validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn recover_EXT2_impl(
    disk: *const Disk,
    sb: *const c_void,
    partition: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        if test_EXT2(sb, partition) != 0 {
            return 1;
        }
        if dump_ind != 0 {
            if !partition.is_null() && !disk.is_null() {
                let off = r64(partition as *const u8, PART_OFFSET);
                log_info(
                    8,
                    c"\nEXT2/EXT3 magic value at %u/%u/%u\n".as_ptr(),
                    offset2cylinder(disk, off),
                    offset2head(disk, off),
                    offset2sector(disk, off),
                );
            }
            dump_log(sb, DEFAULT_SECTOR_SIZE as c_uint);
        }
        if partition.is_null() {
            return 0;
        }
        let slice = std::slice::from_raw_parts(sb as *const u8, 1024);
        let blocks = td_ext2fs_blocks_count(sb);
        let log_bs = le32_at(slice, 24);
        let blocksize = 1024u64 << log_bs;
        let base = partition as *mut u8;
        set_ext2_info_impl(partition, slice, verbose);
        wbyte(base, PT_I386, 0x83);
        wbyte(base, PT_MAC, 0x83);
        wbyte(base, PT_SUN, 0x83);
        set_guid(base, PT_GPT, &GPT_LINUX_DATA);
        let part_size = blocks * blocksize;
        w64(base, PART_SIZE, part_size);
        let mut uuid = [0u8; 16];
        if let Some(s) = slice.get(104..120) {
            uuid.copy_from_slice(s);
        }
        guid_cpy_extern(base.add(PART_UUID), uuid.as_ptr());
        if verbose > 0 {
            log_info(8, c"\n".as_ptr());
        }
        w64(base, PART_SBORG, 0x400);
        wu32(base, SB_SIZE, 1024);
        let bgn = le16_at(slice, 90);
        if bgn > 0 {
            let block_nr = (le32_at(slice, 20) as u64)
                + u64::from(bgn) * u64::from(le32_at(slice, 32));
            if r64(base, PART_OFFSET) < block_nr * blocksize {
                log_error(128, c"recover_EXT2: part_offset problem\n".as_ptr());
                return 1;
            }
            w64(base, PART_SBOFF, block_nr * blocksize);
            let po = r64(base, PART_OFFSET);
            w64(base, PART_OFFSET, po - block_nr * blocksize);
            let bs = (base.add(PART_BLOCKSIZE) as *const u32).read_unaligned();
            log_warning(
                64,
                c"recover_EXT2: \"e2fsck -b %lu -B %u device\" may be needed\n".as_ptr(),
                block_nr as u64,
                bs,
            );
        } else {
            w64(base, PART_SBOFF, 0);
        }
        if verbose > 0 {
            let bpg = le32_at(slice, 32);
            log_info(
                8,
                c"recover_EXT2: s_block_group_nr=%u/%u, s_mnt_count=%u/%u, s_blocks_per_group=%u, s_inodes_per_group=%u\n"
                    .as_ptr(),
                bgn as c_uint,
                (blocks / u64::from(bpg)) as u32,
                le16_at(slice, 52) as c_uint,
                le16_at(slice, 54) as c_uint,
                bpg,
                le32_at(slice, 40),
            );
            let bs = (base.add(PART_BLOCKSIZE) as *const u32).read_unaligned();
            log_info(8, c"recover_EXT2: s_blocksize=%u\n".as_ptr(), bs);
            log_info(8, c"recover_EXT2: s_blocks_count %lu\n".as_ptr(), blocks);
            let denom = if disk.is_null() {
                DEFAULT_SECTOR_SIZE
            } else {
                r64(disk as *const u8, DISK_SECTOR_SIZE)
            };
            log_info(8, c"recover_EXT2: part_size %lu\n".as_ptr(), part_size / denom);
        }
        let mkfs = le32_at(slice, 264);
        if mkfs > 0 {
            log_info(8, c"Filesystem created: %s".as_ptr(), ctime_str(mkfs as i64));
        }
        let mtime = le32_at(slice, 44);
        if mtime > 0 {
            log_info(8, c"Last mount time:    %s".as_ptr(), ctime_str(mtime as i64));
        }
    }
    0
}

unsafe extern "C" {
    #[link_name = "ctime"]
    fn libc_ctime(timer: *const i64) -> *const c_char;
}
unsafe fn ctime_str(t: i64) -> *const c_char {
    // SAFETY: contrato C (ctime estatico del proceso).
    unsafe { libc_ctime(&t) }
}
unsafe extern "C" {
    #[link_name = "guid_cpy"]
    fn guid_cpy_extern(dst: *mut u8, src: *const u8);
}
/// `check_EXT2` (`src/ext2.c`).
/// # Safety (C ABI): disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_EXT2_impl(
    disk: *mut Disk,
    partition: *mut Partition,
    verbose: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let buf = malloc(1024);
        if buf.is_null() {
            return 1;
        }
        let off = r64(partition as *const u8, PART_OFFSET);
        if disk_pread(disk, buf, 1024, off.wrapping_add(0x400)) != 1024 {
            libc_free(buf);
            return 1;
        }
        if test_EXT2(buf, partition) != 0 {
            libc_free(buf);
            return 1;
        }
        let slice = std::slice::from_raw_parts(buf as *const u8, 1024);
        set_ext2_info_impl(partition, slice, verbose);
        libc_free(buf);
    }
    0
}

// ---------------------------------------------------------------------------
// lvm.c
// ---------------------------------------------------------------------------
unsafe fn set_lvm_info_impl(partition: *mut Partition) {
    // SAFETY: contrato C.
    unsafe {
        let base = partition as *mut u8;
        w32(base, PART_UPART, UP_LVM);
        *base.add(PART_FSNAME) = 0;
        set_info(base, "LVM");
    }
}
unsafe fn set_lvm2_info_impl(partition: *mut Partition) {
    // SAFETY: contrato C.
    unsafe {
        let base = partition as *mut u8;
        w32(base, PART_UPART, UP_LVM2);
        *base.add(PART_FSNAME) = 0;
        set_info(base, "LVM2");
    }
}
/// `recover_LVM` (`src/lvm.c`).
/// # Safety (C ABI): disk/partition/pv validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn recover_LVM_impl(
    disk: *const Disk,
    pv: *const c_void,
    partition: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let slice = std::slice::from_raw_parts(pv as *const u8, 1024);
        // test_LVM loguea el marker tras id/version (antes de los demas checks)
        {
            let id_ok = slice.get(0..2) == Some(b"HM");
            let ver = le16_at(slice, 2);
            if id_ok && (ver == 1 || ver == 2) {
                if verbose > 0 || dump_ind != 0 {
                    let off = r64(partition as *const u8, PART_OFFSET);
                    log_info(
                        8,
                        c"\nLVM magic value at %u/%u/%u\n".as_ptr(),
                        offset2cylinder(disk, off),
                        offset2head(disk, off),
                        offset2sector(disk, off),
                    );
                }
                if dump_ind != 0 {
                    dump_log(pv, DEFAULT_SECTOR_SIZE as c_uint);
                }
            }
        }
        if !port::test_lvm(slice) {
            return 1;
        }
        let base = partition as *mut u8;
        set_lvm_info_impl(partition);
        wbyte(base, PT_I386, 0x8e);
        wbyte(base, PT_SUN, 0x8e);
        set_guid(base, PT_GPT, &GPT_LINUX_LVM);
        let sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
        let part_size = u64::from(le32_at(slice, 444)) * sector;
        w64(base, PART_SIZE, part_size);
        let uuid = port::lvm_uuid(slice);
        guid_cpy_extern(base.add(PART_UUID), uuid.as_ptr());
        if verbose > 0 {
            log_info(8, c"part_size %lu\n".as_ptr(), part_size / sector);
        }
    }
    0
}
/// `check_LVM` (`src/lvm.c`). # Safety: disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_LVM_impl(
    disk: *mut Disk,
    partition: *mut Partition,
    verbose: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let buf = malloc(1024);
        if buf.is_null() {
            return 1;
        }
        let off = r64(partition as *const u8, PART_OFFSET);
        if disk_pread(disk, buf, 1024, off) != 1024 {
            libc_free(buf);
            return 1;
        }
        let slice = std::slice::from_raw_parts(buf as *const u8, 1024);
        {
            let id_ok = slice.get(0..2) == Some(b"HM");
            let ver = le16_at(slice, 2);
            if id_ok && (ver == 1 || ver == 2) && verbose > 0 {
                log_info(
                    8,
                    c"\nLVM magic value at %u/%u/%u\n".as_ptr(),
                    offset2cylinder(disk, off),
                    offset2head(disk, off),
                    offset2sector(disk, off),
                );
            }
        }
        if !port::test_lvm(slice) {
            libc_free(buf);
            return 1;
        }
        set_lvm_info_impl(partition);
        libc_free(buf);
    }
    0
}
/// `recover_LVM2` (`src/lvm.c`).
/// # Safety (C ABI): disk/partition/buf validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn recover_LVM2_impl(
    disk: *const Disk,
    ptr: *const c_void,
    partition: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let slice = std::slice::from_raw_parts(ptr as *const u8, 512);
        let (ok, offset_xl) = port::test_lvm2(slice);
        if !ok {
            return 1;
        }
        if verbose > 0 || dump_ind != 0 {
            let off = r64(partition as *const u8, PART_OFFSET);
            log_info(
                8,
                c"\nLVM2 magic value at %u/%u/%u\n".as_ptr(),
                offset2cylinder(disk, off),
                offset2head(disk, off),
                offset2sector(disk, off),
            );
            if dump_ind != 0 {
                dump_log(ptr, DEFAULT_SECTOR_SIZE as c_uint);
            }
        }
        let base = partition as *mut u8;
        set_lvm2_info_impl(partition);
        wbyte(base, PT_I386, 0x8e);
        wbyte(base, PT_SUN, 0x8e);
        set_guid(base, PT_GPT, &GPT_LINUX_LVM);
        // device_size_xl le64 en buf+offset_xl+32 (pv_uuid[32] antes: lvm.h)
        let dev_off = offset_xl as usize;
        let pv_slice = std::slice::from_raw_parts((ptr as *const u8).add(dev_off), 64);
        let device_size = u64::from_le_bytes([
            pv_slice[32], pv_slice[33], pv_slice[34], pv_slice[35], pv_slice[36], pv_slice[37],
            pv_slice[38], pv_slice[39],
        ]);
        w64(base, PART_SIZE, device_size);
        if verbose > 0 {
            let sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
            log_info(8, c"part_size %lu\n".as_ptr(), device_size / sector);
        }
    }
    0
}
/// `check_LVM2` (`src/lvm.c`). # Safety: disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_LVM2_impl(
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
        let (ok, _) = port::test_lvm2(slice);
        if !ok {
            libc_free(buf);
            return 1;
        }
        if verbose > 0 {
            log_info(
                8,
                c"\nLVM2 magic value at %u/%u/%u\n".as_ptr(),
                offset2cylinder(disk, off),
                offset2head(disk, off),
                offset2sector(disk, off),
            );
        }
        set_lvm2_info_impl(partition);
        libc_free(buf);
    }
    0
}

// ---------------------------------------------------------------------------
// ufs.c
// ---------------------------------------------------------------------------
unsafe fn set_ufs_info_impl(partition: *mut Partition, slice: &[u8], variant: u8) {
    // SAFETY: contrato C.
    unsafe {
        let base = partition as *mut u8;
        *base.add(PART_FSNAME) = 0;
        *base.add(PART_INFO) = 0;
        let be = variant % 2 == 1;
        let is2 = variant >= 2;
        let fsize = if be {
            u32::from_be_bytes([slice[52], slice[53], slice[54], slice[55]])
        } else {
            le32_at(slice, 52)
        };
        let upart = match variant {
            0 => UP_UFS_LE,
            1 => UP_UFS,
            2 => UP_UFS2_LE,
            _ => UP_UFS2,
        };
        w32(base, PART_UPART, upart);
        wu32(base, PART_BLOCKSIZE, fsize);
        let (_, _, _, mnt, _, _) = port::ufs_fields(slice);
        set_part_name(partition, mnt.as_ptr() as *const c_char, 512);
        set_info(
            base,
            &format!("{} blocksize={}", if is2 { "UFS2" } else { "UFS1" }, fsize),
        );
    }
}
/// `recover_ufs` (`src/ufs.c`).
/// # Safety (C ABI): disk/partition/sb validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn recover_ufs_impl(
    disk: *const Disk,
    sb: *const c_void,
    partition: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let slice = std::slice::from_raw_parts(sb as *const u8, 2048);
        let Some(variant) = port::ufs_variant(slice) else {
            return 1;
        };
        if verbose > 1 {
            let off = r64(partition as *const u8, PART_OFFSET);
            let fmt = ufs_marker_fmt(variant);
            log_info(
                8,
                fmt,
                offset2cylinder(disk, off),
                offset2head(disk, off),
                offset2sector(disk, off),
            );
        }
        if dump_ind != 0 {
            log_info(8, c"recover_ufs\n".as_ptr());
            dump_log(sb, 1377);
        }
        set_ufs_info_impl(partition, slice, variant);
        let base = partition as *mut u8;
        let (size32, fsize32, sblkno32, mnt, size64, sblockloc64) = port::ufs_fields(slice);
        let be32 = |o: usize| u32::from_be_bytes([slice[o], slice[o + 1], slice[o + 2], slice[o + 3]]);
        let be64 = |o: usize| {
            u64::from_be_bytes([
                slice[o], slice[o + 1], slice[o + 2], slice[o + 3], slice[o + 4], slice[o + 5],
                slice[o + 6], slice[o + 7],
            ])
        };
        // fs_fsize segun endian (en set_ufs_info ya; aqui para el tamano):
        let fsz = if variant % 2 == 1 {
            be32(52)
        } else {
            fsize32
        };
        let part_size = match variant {
            0 => u64::from(size32) * u64::from(fsz),
            1 => u64::from(be32(36)) * u64::from(fsz),
            2 => size64 * u64::from(fsz),
            _ => be64(1080) * u64::from(fsz),
        };
        let _ = be32;
        let _sblk = if variant % 2 == 1 { be32(8) } else { sblkno32 };
        let size_log = match variant {
            1 => u64::from(be32(36)),
            2 | 3 => size64,
            _ => u64::from(size32),
        };
        w64(base, PART_SIZE, part_size);
        if verbose > 1 {
            log_info(
                8,
                c"fs_size %lu, fs_fsize %lu\n".as_ptr(),
                size_log,
                fsz as u64,
            );
            log_info(8, c"fs_sblkno %lu\n".as_ptr(), _sblk as u64);
            if variant >= 2 {
                let loc = if variant == 3 { be64(1000) } else { sblockloc64 };
                log_info(8, c"fs_sblockloc %llu\n".as_ptr(), loc);
            }
            let _ = disk;
        }
        // Comparacion de fsname (cadena C hasta NUL o 512)
        let fsname = (base.add(PART_FSNAME) as *const u8);
        let fsname_s = cstrn(fsname, 128);
        let (psun, gpt): (u8, [u8; 16]) = if fsname_s == "/" {
            (2, GPT_SOLARIS_ROOT2)
        } else if fsname_s == "/var" {
            (7, GPT_SOLARIS_VAR)
        } else if fsname_s == "/usr" {
            (4, GPT_SOLARIS_USR2)
        } else if fsname_s == "/export/home" {
            (8, GPT_SOLARIS_HOME)
        } else {
            (2, GPT_SOLARIS_HOME)
        };
        wbyte(base, PT_SUN, psun);
        set_guid(base, PT_GPT, &gpt);
        let _ = mnt;
    }
    0
}

unsafe fn cstrn(p: *const u8, max: usize) -> String {
    // SAFETY: lectura acotada.
    unsafe {
        let mut n = 0;
        while n < max && *p.add(n) != 0 {
            n += 1;
        }
        String::from_utf8_lossy(std::slice::from_raw_parts(p, n)).into_owned()
    }
}

// GUIDs Solaris (host order LSB) — ROOT/WAR/USR/HOME medidos en common.h:
// ROOT le32(0x6a85cf4d)... VAR le32(0x6a8ef2e9)... USR le32(0x6a898cc3)...
// HOME le32(0x6a82bd0c)... resto igual 1dd2/11b2/99a6/08 00 20 73 66 31
const GPT_SOLARIS_ROOT2: [u8; 16] = [
    0x4d, 0xcf, 0x85, 0x6a, 0xd2, 0x1d, 0xb2, 0x11, 0x99, 0xa6, 0x08, 0x00, 0x20, 0x73, 0x66, 0x31,
];
const GPT_SOLARIS_VAR: [u8; 16] = [
    0xe9, 0xf2, 0x8e, 0x6a, 0xd2, 0x1d, 0xb2, 0x11, 0x99, 0xa6, 0x08, 0x00, 0x20, 0x73, 0x66, 0x31,
];
const GPT_SOLARIS_USR2: [u8; 16] = [
    0xc3, 0x8c, 0x89, 0x6a, 0xd2, 0x1d, 0xb2, 0x11, 0x99, 0xa6, 0x08, 0x00, 0x20, 0x73, 0x66, 0x31,
];
const GPT_SOLARIS_HOME: [u8; 16] = [
    // le32(0x6a90ba39),le16(0x1dd2),le16(0x11b2),96,a6,...
    0x39, 0xba, 0x90, 0x6a, 0xd2, 0x1d, 0xb2, 0x11, 0x96, 0xa6, 0x08, 0x00, 0x20, 0x73, 0x66, 0x31,
];

/// `check_ufs` (`src/ufs.c`). # Safety: disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_ufs_impl(
    disk: *mut Disk,
    partition: *mut Partition,
    verbose: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let buf = malloc(2048);
        if buf.is_null() {
            return 1;
        }
        let off = r64(partition as *const u8, PART_OFFSET);
        if disk_pread(disk, buf, 2048, off.wrapping_add(8192)) != 2048 {
            libc_free(buf);
            return 1;
        }
        let slice = std::slice::from_raw_parts(buf as *const u8, 2048);
        let Some(variant) = port::ufs_variant(slice) else {
            libc_free(buf);
            return 1;
        };
        if verbose > 1 {
            let m = r64(partition as *const u8, PART_OFFSET);
            log_info(
                8,
                ufs_marker_fmt(variant),
                offset2cylinder(disk, m),
                offset2head(disk, m),
                offset2sector(disk, m),
            );
        }
        set_ufs_info_impl(partition, slice, variant);
        libc_free(buf);
    }
    0
}
unsafe fn ufs_marker_name(variant: u8) -> &'static str {
    match variant {
        0 => "\nUFS Marker at %u/%u/%u",
        1 => "\nUFS Marker at %u/%u/%u",
        2 => "\nUFS2 Marker at %u/%u/%u",
        _ => "\nUFS2 Marker at %u/%u/%u",
    }
}
unsafe fn ufs_marker_fmt(variant: u8) -> *const c_char {
    match variant {
        0 | 1 => c"\nUFS Marker at %u/%u/%u\n".as_ptr(),
        _ => c"\nUFS2 Marker at %u/%u/%u\n".as_ptr(),
    }
}

// ---------------------------------------------------------------------------
// rfs.c
// ---------------------------------------------------------------------------
unsafe fn set_rfs_info_impl(partition: *mut Partition, slice: &[u8], ver: u8) {
    // SAFETY: contrato C.
    unsafe {
        let base = partition as *mut u8;
        *base.add(PART_FSNAME) = 0;
        let (_, blocksize, state, _, label, sbver) = port::rfs_fields(slice);
        wu32(base, PART_BLOCKSIZE, u32::from(blocksize));
        match ver {
            0 => {
                w32(base, PART_UPART, UP_RFS);
                set_info(
                    base,
                    &format!("ReiserFS 3.5 with standard journal blocksize={blocksize}"),
                );
            }
            1 => {
                w32(base, PART_UPART, UP_RFS2);
                set_info(
                    base,
                    &format!("ReiserFS 3.6 with standard journal blocksize={blocksize}"),
                );
                set_part_name(partition, label.as_ptr() as *const c_char, 16);
            }
            _ => {
                w32(base, PART_UPART, UP_RFS3);
                let info = if sbver == 1 {
                    format!("ReiserFS 3.5 with non standard journal blocksize={blocksize}")
                } else if sbver == 2 {
                    format!("ReiserFS 3.6 with non standard journal blocksize={blocksize}")
                } else {
                    format!("ReiserFS 3.? with non standard journal blocksize={blocksize}")
                };
                set_info(base, &info);
                set_part_name(partition, label.as_ptr() as *const c_char, 16);
            }
        }
        if state == 2 {
            append_info(base, ", need recovery");
        }
    }
}
unsafe fn set_rfs4_info_impl(partition: *mut Partition, slice: &[u8]) {
    // SAFETY: contrato C.
    unsafe {
        let base = partition as *mut u8;
        w32(base, PART_UPART, UP_RFS4);
        *base.add(PART_FSNAME) = 0;
        let bs = le16_at(slice, 18);
        wu32(base, PART_BLOCKSIZE, u32::from(bs));
        set_info(base, &format!("ReiserFS 4 blocksize={bs}"));
    }
}
/// `recover_rfs` (`src/rfs.c`).
/// # Safety (C ABI): disk/partition/sb validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn recover_rfs_impl(
    disk: *const Disk,
    sb: *const c_void,
    partition: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let slice = std::slice::from_raw_parts(sb as *const u8, 4608);
        let (ok, ver) = port::test_rfs(slice);
        if ok {
            if verbose > 0 {
                let o = r64(partition as *const u8, PART_OFFSET);
                log_info(
                    8,
                    c"\nReiserFS Marker at %u/%u/%u\n".as_ptr(),
                    offset2cylinder(disk, o),
                    offset2head(disk, o),
                    offset2sector(disk, o),
                );
            }
            if verbose > 0 || dump_ind != 0 {
                log_info(8, c"\nrecover_rfs\n".as_ptr());
                log_info(8, c"block_count=%u\n".as_ptr(), le32_at(slice, 0));
                log_info(8, c"block_size=%u\n".as_ptr(), le16_at(slice, 44) as c_uint);
                if dump_ind != 0 {
                    dump_log(sb, DEFAULT_SECTOR_SIZE as c_uint);
                }
            }
            let base = partition as *mut u8;
            let (blkcnt, blocksize, _state, uuid, _label, _sbver) = port::rfs_fields(slice);
            w64(base, PART_SIZE, u64::from(blkcnt) * u64::from(blocksize));
            wbyte(base, PT_I386, 0x83);
            wbyte(base, PT_MAC, 0x83);
            wbyte(base, PT_SUN, 0x83);
            set_guid(base, PT_GPT, &GPT_LINUX_DATA);
            guid_cpy_extern(base.add(PART_UUID), uuid.as_ptr());
            set_rfs_info_impl(partition, slice, ver);
            return 0;
        }
        if port::test_rfs4(slice) {
            if verbose > 0 {
                let o = r64(partition as *const u8, PART_OFFSET);
                log_info(
                    8,
                    c"\nReiserFS Marker at %u/%u/%u\n".as_ptr(),
                    offset2cylinder(disk, o),
                    offset2head(disk, o),
                    offset2sector(disk, o),
                );
            }
            let (bs, uuid4, cnt) = port::rfs4_fields(slice);
            if verbose > 0 || dump_ind != 0 {
                log_info(8, c"\nrecover_rfs\n".as_ptr());
                log_info(8, c"block_count=%lu\n".as_ptr(), cnt);
                log_info(8, c"block_size=%u\n".as_ptr(), bs as c_uint);
                if dump_ind != 0 {
                    dump_log(sb, DEFAULT_SECTOR_SIZE as c_uint);
                }
            }
            let base = partition as *mut u8;
            w64(base, PART_SIZE, cnt * u64::from(bs));
            wbyte(base, PT_I386, 0x83);
            wbyte(base, PT_MAC, 0x83);
            wbyte(base, PT_SUN, 0x83);
            set_guid(base, PT_GPT, &GPT_LINUX_DATA);
            guid_cpy_extern(base.add(PART_UUID), uuid4.as_ptr());
            set_rfs4_info_impl(partition, slice);
            return 0;
        }
        let _ = disk;
    }
    1
}
/// `check_rfs` (`src/rfs.c`). # Safety: disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_rfs_impl(
    disk: *mut Disk,
    partition: *mut Partition,
    verbose: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let buf = malloc(4608);
        if buf.is_null() {
            return 1;
        }
        let off = r64(partition as *const u8, PART_OFFSET);
        if disk_pread(disk, buf, 4608, off.wrapping_add(128 * 512)) != 4608 {
            libc_free(buf);
            return 1;
        }
        let slice = std::slice::from_raw_parts(buf as *const u8, 4608);
        let (ok, ver) = port::test_rfs(slice);
        if ok {
            if verbose > 0 {
                let o = r64(partition as *const u8, PART_OFFSET);
                log_info(
                    8,
                    c"\nReiserFS Marker at %u/%u/%u\n".as_ptr(),
                    offset2cylinder(disk, o),
                    offset2head(disk, o),
                    offset2sector(disk, o),
                );
            }
            set_rfs_info_impl(partition, slice, ver);
            libc_free(buf);
            return 0;
        }
        if port::test_rfs4(slice) {
            if verbose > 0 {
                let o = r64(partition as *const u8, PART_OFFSET);
                log_info(
                    8,
                    c"\nReiserFS Marker at %u/%u/%u\n".as_ptr(),
                    offset2cylinder(disk, o),
                    offset2head(disk, o),
                    offset2sector(disk, o),
                );
            }
            set_rfs4_info_impl(partition, slice);
            libc_free(buf);
            return 0;
        }
        libc_free(buf);
    }
    1
}

// Getters para el harness shadow.
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_recover_BSD() -> unsafe extern "C" fn(*const Disk, *const c_void, *mut Partition, c_int, c_int) -> c_int {
    recover_BSD_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_BSD() -> unsafe extern "C" fn(*mut Disk, *mut Partition, c_int, c_uint) -> c_int {
    check_BSD_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_recover_Linux_SWAP() -> unsafe extern "C" fn(*const c_void, *mut Partition) -> c_int {
    recover_Linux_SWAP_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_Linux_SWAP() -> unsafe extern "C" fn(*mut Disk, *mut Partition) -> c_int {
    check_Linux_SWAP_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_recover_EXT2() -> unsafe extern "C" fn(*const Disk, *const c_void, *mut Partition, c_int, c_int) -> c_int {
    recover_EXT2_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_EXT2() -> unsafe extern "C" fn(*mut Disk, *mut Partition, c_int) -> c_int {
    check_EXT2_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_recover_LVM() -> unsafe extern "C" fn(*const Disk, *const c_void, *mut Partition, c_int, c_int) -> c_int {
    recover_LVM_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_LVM() -> unsafe extern "C" fn(*mut Disk, *mut Partition, c_int) -> c_int {
    check_LVM_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_recover_LVM2() -> unsafe extern "C" fn(*const Disk, *const c_void, *mut Partition, c_int, c_int) -> c_int {
    recover_LVM2_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_LVM2() -> unsafe extern "C" fn(*mut Disk, *mut Partition, c_int) -> c_int {
    check_LVM2_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_recover_ufs() -> unsafe extern "C" fn(*const Disk, *const c_void, *mut Partition, c_int, c_int) -> c_int {
    recover_ufs_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_ufs() -> unsafe extern "C" fn(*mut Disk, *mut Partition, c_int) -> c_int {
    check_ufs_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_recover_rfs() -> unsafe extern "C" fn(*const Disk, *const c_void, *mut Partition, c_int, c_int) -> c_int {
    recover_rfs_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_rfs() -> unsafe extern "C" fn(*mut Disk, *mut Partition, c_int) -> c_int {
    check_rfs_impl
}
