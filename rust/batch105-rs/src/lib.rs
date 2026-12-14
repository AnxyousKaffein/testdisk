//! C ABI de `analyse.c`, escrita a mano (mismo patron que
//! `batch104-rs`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.
//!
//! Las funciones `recover_*`/`check_*` enlazadas son las del
//! arbol original (o las de los lotes Rust equivalentes
//! enlazadas en el harness); aqui solo se reproduce la
//! logica de despacho de analyse.c.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Disk = c_void;
pub type Partition = c_void;

const PART_OFFSET: usize = 384;
const PART_SIZE: usize = 392;
const PART_INFO: usize = 256;
const PART_UPART: usize = 476;
const DISK_PREAD_FN: usize = 336;
const DISK_SECTOR_SIZE: usize = 472;

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_trace(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_verbose(level: c_uint, fmt: *const c_char, ...);
    fn recover_APFS(disk: *const Disk, sb: *const c_void, p: *mut Partition, v: c_int, d: c_int) -> c_int;
    fn recover_Linux_SWAP(h: *const c_void, p: *mut Partition) -> c_int;
    fn recover_LVM(disk: *const Disk, pv: *const c_void, p: *mut Partition, v: c_int, d: c_int) -> c_int;
    fn recover_FAT(disk: *const Disk, h: *const c_void, p: *mut Partition, v: c_int, d: c_int, backup: c_int) -> c_int;
    fn recover_exFAT(disk: *const Disk, h: *const c_void, p: *mut Partition) -> c_int;
    fn recover_HPFS(disk: *const Disk, h: *const c_void, p: *mut Partition, v: c_int) -> c_int;
    fn recover_OS2MB(disk: *const Disk, h: *const c_void, p: *mut Partition, v: c_int, d: c_int) -> c_int;
    fn recover_NTFS(disk: *mut Disk, h: *const c_void, p: *mut Partition, v: c_int, d: c_int, backup: c_int) -> c_int;
    fn recover_netware(disk: *const Disk, h: *const c_void, p: *mut Partition) -> c_int;
    fn recover_xfs(disk: *const Disk, h: *const c_void, p: *mut Partition, v: c_int, d: c_int) -> c_int;
    fn recover_FATX(h: *const c_void, p: *mut Partition) -> c_int;
    fn recover_LUKS(disk: *const Disk, h: *const c_void, p: *mut Partition, v: c_int, d: c_int) -> c_int;
    fn recover_ReFS(disk: *const Disk, h: *const c_void, p: *mut Partition) -> c_int;
    fn recover_MD(disk: *const Disk, h: *const c_void, p: *mut Partition, v: c_int, d: c_int) -> c_int;
    fn recover_WBFS(disk: *const Disk, h: *const c_void, p: *mut Partition, v: c_int, d: c_int) -> c_int;
    fn recover_cramfs(disk: *const Disk, h: *const c_void, p: *mut Partition, v: c_int, d: c_int) -> c_int;
    fn recover_i386_logical(disk: *mut Disk, buf: *const c_void, p: *mut Partition) -> c_int;
    fn recover_BSD(disk: *const Disk, h: *const c_void, p: *mut Partition, v: c_int, d: c_int) -> c_int;
    fn recover_BeFS(disk: *const Disk, h: *const c_void, p: *mut Partition, d: c_int) -> c_int;
    fn recover_sysv(disk: *const Disk, h: *const c_void, p: *mut Partition, v: c_int, d: c_int) -> c_int;
    fn recover_LVM2(disk: *const Disk, h: *const c_void, p: *mut Partition, v: c_int, d: c_int) -> c_int;
    fn recover_sun_i386(disk: *const Disk, h: *const c_void, p: *mut Partition, v: c_int, d: c_int) -> c_int;
    fn recover_EXT2(disk: *const Disk, h: *const c_void, p: *mut Partition, v: c_int, d: c_int) -> c_int;
    fn recover_HFS(disk: *const Disk, h: *const c_void, p: *mut Partition, v: c_int, d: c_int, backup: c_int) -> c_int;
    fn recover_HFSP(disk: *const Disk, h: *const c_void, p: *mut Partition, v: c_int, d: c_int, backup: c_int) -> c_int;
    fn recover_f2fs(disk: *const Disk, h: *const c_void, p: *mut Partition) -> c_int;
    fn recover_ufs(disk: *const Disk, h: *const c_void, p: *mut Partition, v: c_int, d: c_int) -> c_int;
    fn recover_ZFS(disk: *const Disk, h: *const c_void, p: *mut Partition, v: c_int, d: c_int) -> c_int;
    fn recover_JFS(disk: *const Disk, h: *const c_void, p: *mut Partition, v: c_int, d: c_int) -> c_int;
    fn recover_rfs(disk: *const Disk, h: *const c_void, p: *mut Partition, v: c_int, d: c_int) -> c_int;
    fn recover_btrfs(disk: *const Disk, h: *const c_void, p: *mut Partition, v: c_int, d: c_int) -> c_int;
    fn recover_gfs2(disk: *const Disk, h: *const c_void, p: *mut Partition, d: c_int) -> c_int;
    fn recover_VMFS(disk: *const Disk, h: *const c_void, p: *mut Partition, v: c_int, d: c_int) -> c_int;
    fn check_JFS(disk: *mut Disk, p: *mut Partition) -> c_int;
    fn check_rfs(disk: *mut Disk, p: *mut Partition, v: c_int) -> c_int;
    fn check_EXT2(disk: *mut Disk, p: *mut Partition, v: c_int) -> c_int;
    fn check_cramfs(disk: *mut Disk, p: *mut Partition, v: c_int) -> c_int;
    fn check_xfs(disk: *mut Disk, p: *mut Partition, v: c_int) -> c_int;
    fn check_LUKS(disk: *mut Disk, p: *mut Partition) -> c_int;
    fn check_btrfs(disk: *mut Disk, p: *mut Partition) -> c_int;
    fn check_f2fs(disk: *mut Disk, p: *mut Partition) -> c_int;
    fn check_gfs2(disk: *mut Disk, p: *mut Partition) -> c_int;
    fn check_ZFS(disk: *mut Disk, p: *mut Partition) -> c_int;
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
unsafe fn r64(p: *const u8, off: usize) -> u64 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const u64).read_unaligned() }
}
unsafe fn w64(p: *mut u8, off: usize, v: u64) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut u64, v) }
}
unsafe fn set_info(base: *mut u8, text: &str) {
    // SAFETY: strncpy(info(128), texto, sizeof) en el C (con NUL final si cabe).
    unsafe {
        let dst = base.add(PART_INFO);
        let bytes = text.as_bytes();
        let n = bytes.len().min(127);
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), dst, n);
        if n < 127 {
            *dst.add(n) = 0;
        }
    }
}
unsafe fn slice_at<'a>(buffer: *const u8, off: usize, len: usize) -> &'a [u8] {
    // SAFETY: contrato C (buffer preleido por el caller).
    unsafe { std::slice::from_raw_parts(buffer.add(off), len) }
}
unsafe fn trace_lba(kind: c_int, disk: *const Disk, partition: *const Partition, verbose: c_int) {
    // SAFETY: contrato C (log_trace si verbose>2).
    unsafe {
        if verbose > 2 {
            let sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
            let lba = r64(partition as *const u8, PART_OFFSET) / sector;
            let fmt = match kind {
                0 => c"search_type_0 lba=%lu\n".as_ptr(),
                1 => c"search_type_1 lba=%lu\n".as_ptr(),
                2 => c"search_type_2 lba=%lu\n".as_ptr(),
                8 => c"search_type_8 lba=%lu\n".as_ptr(),
                16 => c"search_type_16 lba=%lu\n".as_ptr(),
                64 => c"search_type_64 lba=%lu\n".as_ptr(),
                128 => c"search_type_128 lba=%lu\n".as_ptr(),
                _ => c"search_type_2048 lba=%lu\n".as_ptr(),
            };
            log_trace(2, fmt, lba);
        }
    }
}

/// `search_NTFS_backup` (`src/analyse.c`).
/// # Safety (C ABI): buffer/disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn search_NTFS_backup_impl(
    buffer: *mut u8,
    disk: *mut Disk,
    partition: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let off = r64(partition as *const u8, PART_OFFSET);
        if disk_pread(disk, buffer.cast::<c_void>(), 512, off) != 512 {
            return -1;
        }
        let slice = std::slice::from_raw_parts(buffer, 512);
        if port::has_aa55(slice, 510)
            && recover_NTFS(disk, buffer.cast::<c_void>(), partition, verbose, dump_ind, 1) == 0
        {
            return 1;
        }
    }
    0
}
/// `search_HFS_backup` (`src/analyse.c`).
/// # Safety (C ABI): buffer/disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn search_HFS_backup_impl(
    buffer: *mut u8,
    disk: *mut Disk,
    partition: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let off = r64(partition as *const u8, PART_OFFSET);
        if disk_pread(disk, buffer.cast::<c_void>(), 0x400, off) != 0x400 {
            return -1;
        }
        let base = partition as *mut u8;
        let head = std::slice::from_raw_parts(buffer, 1024);
        let sig_hfs = u16::from_be_bytes([head[0], head[1]]);
        if sig_hfs == 0x4244
            && recover_HFS(disk, buffer.cast::<c_void>(), partition, verbose, dump_ind, 1) == 0
        {
            set_info(base, "HFS found using backup sector!");
            return 1;
        }
        let ver = u16::from_be_bytes([head[2], head[3]]);
        if (ver == 4 || ver == 5)
            && recover_HFSP(disk, buffer.cast::<c_void>(), partition, verbose, dump_ind, 1) == 0
        {
            set_info(base, "HFS+ found using backup sector!");
            return 1;
        }
    }
    0
}
/// `search_exFAT_backup` (`src/analyse.c`).
/// # Safety (C ABI): buffer/disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn search_exFAT_backup_impl(
    buffer: *mut u8,
    disk: *mut Disk,
    partition: *mut Partition,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let off = r64(partition as *const u8, PART_OFFSET);
        if disk_pread(disk, buffer.cast::<c_void>(), 512, off) != 512 {
            return -1;
        }
        let slice = std::slice::from_raw_parts(buffer, 512);
        if port::has_aa55(slice, 510)
            && recover_exFAT(disk, buffer.cast::<c_void>(), partition) == 0
        {
            return 1;
        }
    }
    0
}
/// `search_FAT_backup` (`src/analyse.c`).
/// # Safety (C ABI): buffer/disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn search_FAT_backup_impl(
    buffer: *mut u8,
    disk: *mut Disk,
    partition: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let off = r64(partition as *const u8, PART_OFFSET);
        if disk_pread(disk, buffer.cast::<c_void>(), 512, off) != 512 {
            return -1;
        }
        let slice = std::slice::from_raw_parts(buffer, 512);
        if port::has_aa55(slice, 510)
            && recover_FAT(disk, buffer.cast::<c_void>(), partition, verbose, dump_ind, 1) == 0
        {
            return 1;
        }
    }
    0
}
/// `search_type_0` (`src/analyse.c`).
/// # Safety (C ABI): buffer (8k) /disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn search_type_0_impl(
    buffer: *const u8,
    disk: *mut Disk,
    partition: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        trace_lba(0, disk, partition, verbose);
        let s = slice_at(buffer, 0, 8192);
        if port::is_apfs_magic(s)
            && recover_APFS(disk, buffer.cast::<c_void>(), partition, verbose, dump_ind) == 0
        {
            return 1;
        }
        if port::is_swap4(s)
            && recover_Linux_SWAP(buffer.cast::<c_void>(), partition) == 0
        {
            return 1;
        }
        if port::is_lvm_id(s)
            && recover_LVM(disk, buffer.cast::<c_void>(), partition, verbose, dump_ind) == 0
        {
            return 1;
        }
        if port::has_aa55(s, 510)
            && recover_FAT(disk, buffer.cast::<c_void>(), partition, verbose, dump_ind, 0) == 0
        {
            return 1;
        }
        if port::has_aa55(s, 510)
            && recover_exFAT(disk, buffer.cast::<c_void>(), partition) == 0
        {
            return 1;
        }
        if port::has_aa55(s, 510)
            && recover_HPFS(disk, buffer.cast::<c_void>(), partition, verbose) == 0
        {
            return 1;
        }
        if port::has_aa55(s, 510)
            && recover_OS2MB(disk, buffer.cast::<c_void>(), partition, verbose, dump_ind) == 0
        {
            return 1;
        }
        if port::has_aa55(s, 510)
            && recover_NTFS(disk, buffer.cast::<c_void>(), partition, verbose, dump_ind, 0) == 0
        {
            return 1;
        }
        if s.get(1..13) == Some(b"Nw_PaRtItIoN")
            && recover_netware(disk, buffer.cast::<c_void>(), partition) == 0
        {
            return 1;
        }
        if port::is_xfs(s)
            && recover_xfs(disk, buffer.cast::<c_void>(), partition, verbose, dump_ind) == 0
        {
            return 1;
        }
        if port::is_fatx(s)
            && recover_FATX(buffer.cast::<c_void>(), partition) == 0
        {
            return 1;
        }
        if port::is_luks_magic(s)
            && recover_LUKS(disk, buffer.cast::<c_void>(), partition, verbose, dump_ind) == 0
        {
            return 1;
        }
        if port::is_refs(s)
            && recover_ReFS(disk, buffer.cast::<c_void>(), partition) == 0
        {
            return 1;
        }
        if port::is_md1(s)
            && recover_MD(disk, buffer.cast::<c_void>(), partition, verbose, dump_ind) == 0
        {
            let base = partition as *mut u8;
            let po = r64(base, PART_OFFSET);
            w64(base, PART_OFFSET, po.wrapping_sub(port::md1_super_offset(s) * 512));
            return 1;
        }
        if port::is_wbfs(s)
            && recover_WBFS(disk, buffer.cast::<c_void>(), partition, verbose, dump_ind) == 0
        {
            return 1;
        }
        if port::is_cramfs(s)
            && recover_cramfs(disk, buffer.cast::<c_void>(), partition, verbose, dump_ind) == 0
        {
            return 1;
        }
        if s[0x1fe] == 0x55
            && s[0x1ff] == 0xAA
            && recover_i386_logical(disk, buffer.cast::<c_void>(), partition) == 0
        {
            let upart = (partition as *const u8).add(PART_UPART).cast::<i32>().read_unaligned();
            if upart == 0 {
                return 1;
            }
        }
    }
    0
}
/// `search_type_1` (`src/analyse.c`).
/// # Safety (C ABI): buffer/disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn search_type_1_impl(
    buffer: *const u8,
    disk: *mut Disk,
    partition: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        trace_lba(1, disk, partition, verbose);
        let s = slice_at(buffer, 0, 8192);
        let sub = buffer.add(0x200);
        if port::is_bsd_at_200(s)
            && recover_BSD(disk, sub.cast::<c_void>(), partition, verbose, dump_ind) == 0
        {
            return 1;
        }
        if port::is_beos_at_200(s)
            && recover_BeFS(disk, sub.cast::<c_void>(), partition, dump_ind) == 0
        {
            return 1;
        }
        if port::is_cramfs(slice_at(buffer, 0x200, 512))
            && recover_cramfs(disk, sub.cast::<c_void>(), partition, verbose, dump_ind) == 0
        {
            return 1;
        }
        if port::is_sysv_at_200(s)
            && recover_sysv(disk, sub.cast::<c_void>(), partition, verbose, dump_ind) == 0
        {
            return 1;
        }
        if port::is_lvm2_at_200(s)
            && recover_LVM2(disk, sub.cast::<c_void>(), partition, verbose, dump_ind) == 0
        {
            return 1;
        }
        if port::is_sun_at_200(s)
            && recover_sun_i386(disk, sub.cast::<c_void>(), partition, verbose, dump_ind) == 0
        {
            return 1;
        }
    }
    0
}
/// `search_type_2` (`src/analyse.c`).
/// # Safety (C ABI): buffer/disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn search_type_2_impl(
    buffer: *const u8,
    disk: *mut Disk,
    partition: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        trace_lba(2, disk, partition, verbose);
        let s = slice_at(buffer, 0, 8192);
        let sub = buffer.add(0x400);
        if port::is_ext2_at_400(s)
            && recover_EXT2(disk, sub.cast::<c_void>(), partition, verbose, dump_ind) == 0
        {
            return 1;
        }
        if port::is_hfs_at_400(s)
            && recover_HFS(disk, sub.cast::<c_void>(), partition, verbose, dump_ind, 0) == 0
        {
            return 1;
        }
        if port::is_hfsp_at_400(s)
            && recover_HFSP(disk, sub.cast::<c_void>(), partition, verbose, dump_ind, 0) == 0
        {
            return 1;
        }
        if port::is_f2fs_at_400(s)
            && recover_f2fs(disk, sub.cast::<c_void>(), partition) == 0
        {
            return 1;
        }
    }
    0
}
/// `search_type_8` (`src/analyse.c`).
/// # Safety (C ABI): buffer/disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn search_type_8_impl(
    buffer: *mut u8,
    disk: *mut Disk,
    partition: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        trace_lba(8, disk, partition, verbose);
        let off = r64(partition as *const u8, PART_OFFSET);
        if disk_pread(disk, buffer.cast::<c_void>(), 4096, off + 4096) != 4096 {
            return -1;
        }
        let slice = std::slice::from_raw_parts(buffer, 4096);
        if port::is_md1(slice)
            && recover_MD(disk, buffer.cast::<c_void>(), partition, verbose, dump_ind) == 0
        {
            let base = partition as *mut u8;
            let po = r64(base, PART_OFFSET);
            w64(
                base,
                PART_OFFSET,
                po.wrapping_sub(port::md1_super_offset(slice) * 512 - 4096),
            );
            return 1;
        }
    }
    0
}
/// `search_type_16` (`src/analyse.c`).
/// # Safety (C ABI): buffer/disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn search_type_16_impl(
    buffer: *mut u8,
    disk: *mut Disk,
    partition: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        trace_lba(16, disk, partition, verbose);
        let off = r64(partition as *const u8, PART_OFFSET);
        if disk_pread(disk, buffer.cast::<c_void>(), 1536, off + 16 * 512) != 1536 {
            return -1;
        }
        let slice = std::slice::from_raw_parts(buffer, 1536);
        if port::is_ufs_magic(slice)
            && recover_ufs(disk, buffer.cast::<c_void>(), partition, verbose, dump_ind) == 0
        {
            return 1;
        }
        if port::is_zfs_magic(slice)
            && recover_ZFS(disk, buffer.cast::<c_void>(), partition, verbose, dump_ind) == 0
        {
            return 1;
        }
    }
    0
}
/// `search_type_64` (`src/analyse.c`).
/// # Safety (C ABI): buffer/disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn search_type_64_impl(
    buffer: *mut u8,
    disk: *mut Disk,
    partition: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        trace_lba(64, disk, partition, verbose);
        let off = r64(partition as *const u8, PART_OFFSET);
        if disk_pread(disk, buffer.cast::<c_void>(), 1536, off + 63 * 512) != 1536 {
            return -1;
        }
        let slice = std::slice::from_raw_parts(buffer, 1536);
        if port::is_jfs_at_200(slice)
            && recover_JFS(disk, (buffer.add(0x200)) as *const c_void, partition, verbose, dump_ind) == 0
        {
            return 1;
        }
    }
    0
}
/// `search_type_128` (`src/analyse.c`).
/// # Safety (C ABI): buffer/disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn search_type_128_impl(
    buffer: *mut u8,
    disk: *mut Disk,
    partition: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        trace_lba(128, disk, partition, verbose);
        let off = r64(partition as *const u8, PART_OFFSET);
        if disk_pread(disk, buffer.cast::<c_void>(), 11 * 512, off + 126 * 512) != 11 * 512 {
            return -1;
        }
        let slice = std::slice::from_raw_parts(buffer, 11 * 512);
        let sub = buffer.add(0x400);
        if port::is_reiser_at_400(slice)
            && recover_rfs(disk, sub.cast::<c_void>(), partition, verbose, dump_ind) == 0
        {
            return 1;
        }
        // UFS2 en buffer+0x400: la sonda usa el magic en +0x400+1372 dentro del sub-buffer
        let sub_slice = slice_at(buffer, 0x400, slice.len() - 0x400);
        if port::is_ufs_magic_at(sub_slice)
            && recover_ufs(disk, sub.cast::<c_void>(), partition, verbose, dump_ind) == 0
        {
            return 1;
        }
        if port::is_btrfs_at_400(slice)
            && recover_btrfs(disk, sub.cast::<c_void>(), partition, verbose, dump_ind) == 0
        {
            return 1;
        }
        if port::is_gfs2_at_400(slice)
            && recover_gfs2(disk, sub.cast::<c_void>(), partition, dump_ind) == 0
        {
            return 1;
        }
    }
    0
}
/// `search_type_2048` (`src/analyse.c`).
/// # Safety (C ABI): buffer/disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn search_type_2048_impl(
    buffer: *mut u8,
    disk: *mut Disk,
    partition: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        trace_lba(2048, disk, partition, verbose);
        let off = r64(partition as *const u8, PART_OFFSET);
        if disk_pread(disk, buffer.cast::<c_void>(), 1024, off + 2048 * 512) != 1024 {
            return -1;
        }
        let slice = std::slice::from_raw_parts(buffer, 1024);
        if port::is_vmfs_magic(slice)
            && recover_VMFS(disk, buffer.cast::<c_void>(), partition, verbose, dump_ind) == 0
        {
            return 1;
        }
    }
    0
}
/// `check_linux` (`src/analyse.c`).
/// # Safety (C ABI): disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_linux_impl(
    disk: *mut Disk,
    partition: *mut Partition,
    verbose: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        if check_JFS(disk, partition) == 0
            || check_rfs(disk, partition, verbose) == 0
            || check_EXT2(disk, partition, verbose) == 0
            || check_cramfs(disk, partition, verbose) == 0
            || check_xfs(disk, partition, verbose) == 0
            || check_LUKS(disk, partition) == 0
            || check_btrfs(disk, partition) == 0
            || check_f2fs(disk, partition) == 0
            || check_gfs2(disk, partition) == 0
            || check_ZFS(disk, partition) == 0
        {
            return 0;
        }
    }
    1
}

// Getters para el harness shadow.
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_search_NTFS_backup() -> unsafe extern "C" fn(*mut u8, *mut Disk, *mut Partition, c_int, c_int) -> c_int {
    search_NTFS_backup_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_search_HFS_backup() -> unsafe extern "C" fn(*mut u8, *mut Disk, *mut Partition, c_int, c_int) -> c_int {
    search_HFS_backup_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_search_exFAT_backup() -> unsafe extern "C" fn(*mut u8, *mut Disk, *mut Partition) -> c_int {
    search_exFAT_backup_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_search_FAT_backup() -> unsafe extern "C" fn(*mut u8, *mut Disk, *mut Partition, c_int, c_int) -> c_int {
    search_FAT_backup_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_search_type_0() -> unsafe extern "C" fn(*const u8, *mut Disk, *mut Partition, c_int, c_int) -> c_int {
    search_type_0_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_search_type_1() -> unsafe extern "C" fn(*const u8, *mut Disk, *mut Partition, c_int, c_int) -> c_int {
    search_type_1_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_search_type_2() -> unsafe extern "C" fn(*const u8, *mut Disk, *mut Partition, c_int, c_int) -> c_int {
    search_type_2_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_search_type_8() -> unsafe extern "C" fn(*mut u8, *mut Disk, *mut Partition, c_int, c_int) -> c_int {
    search_type_8_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_search_type_16() -> unsafe extern "C" fn(*mut u8, *mut Disk, *mut Partition, c_int, c_int) -> c_int {
    search_type_16_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_search_type_64() -> unsafe extern "C" fn(*mut u8, *mut Disk, *mut Partition, c_int, c_int) -> c_int {
    search_type_64_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_search_type_128() -> unsafe extern "C" fn(*mut u8, *mut Disk, *mut Partition, c_int, c_int) -> c_int {
    search_type_128_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_search_type_2048() -> unsafe extern "C" fn(*mut u8, *mut Disk, *mut Partition, c_int, c_int) -> c_int {
    search_type_2048_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_linux() -> unsafe extern "C" fn(*mut Disk, *mut Partition, c_int) -> c_int {
    check_linux_impl
}
