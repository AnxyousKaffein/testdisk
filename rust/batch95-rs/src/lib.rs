//! C ABI del bloque crc/hfs/chgarch, escrita a mano (mismo
//! patron que `batch94-rs`). Todo el `unsafe` vive en este
//! fichero; `port.rs` es safe Rust.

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
const PT_GPT: usize = 440;
const PT_I386: usize = 460;
const PT_MAC: usize = 464;
const PART_OFFSET: usize = 384;
const DISK_ARCH: usize = 368;
const DISK_PREAD_FN: usize = 336;
const DISK_SECTOR_SIZE: usize = 472;
const DISK_DESC_SHORT: usize = 328;
const ARCH_PART_NAME: usize = 0;
const ARCH_PART_NAME_OPTION: usize = 8;

const UP_HFS: i32 = 17;
const DEFAULT_SECTOR_SIZE: u64 = 0x200;

const GPT_MAC_HFS: [u8; 16] = [
    0x00, 0x53, 0x46, 0x48, 0x00, 0x00, 0xaa, 0x11, 0xaa, 0x11, 0x00, 0x30, 0x65, 0x43, 0xec, 0xac,
];

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_info(level: c_uint, fmt: *const c_char, ...);
    fn offset2cylinder(disk: *const Disk, offset: u64) -> c_uint;
    fn offset2head(disk: *const Disk, offset: u64) -> c_uint;
    fn offset2sector(disk: *const Disk, offset: u64) -> c_uint;
    fn dump_log(data: *const c_void, len: c_uint);
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn check_command(cmd: *mut *mut c_char, needle: *const c_char, len: usize) -> c_int;
    fn skip_comma_in_command(cmd: *mut *mut c_char);
    fn autoset_unit(disk: *mut Disk);
    fn hd_update_geometry(disk: *mut Disk, verbose: c_int);
    fn arch_i386();
    fn arch_gpt();
    fn arch_humax();
    fn arch_mac();
    fn arch_none();
    fn arch_sun();
    fn arch_xbox();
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

/// `get_crc32` (`src/crc.c`).
/// # Safety (C ABI): buf legible con len bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_crc32_impl(buf: *const c_void, len: c_uint, seed: u32) -> c_uint {
    // SAFETY: contrato C.
    unsafe {
        let slice = std::slice::from_raw_parts(buf as *const u8, len as usize);
        port::crc32(slice, seed)
    }
}

unsafe fn set_hfs_info_impl(partition: *mut Partition, slice: &[u8]) {
    // SAFETY: contrato C.
    unsafe {
        let base = partition as *mut u8;
        let (blocksize, name) = port::hfs_info(slice);
        w32(base, PART_UPART, UP_HFS);
        wu32(base, PART_BLOCKSIZE, blocksize);
        set_info(base, &format!("HFS blocksize={blocksize}"));
        // memcpy(fsname, &drVN[0]+1, name_size) sin NUL forzado en el C.
        std::ptr::copy_nonoverlapping(
            name.as_ptr(),
            base.add(PART_FSNAME),
            name.len().min(27),
        );
    }
}
unsafe fn test_hfs_impl(
    disk: *const Disk,
    mdb: *const c_void,
    partition: *const Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C (test_HFS de hfs.c).
    unsafe {
        let slice = std::slice::from_raw_parts(mdb as *const u8, 162);
        let (ok, _size) = port::test_hfs(slice);
        if !ok {
            return 1;
        }
        if verbose > 0 || dump_ind != 0 {
            let off = r64(partition as *const u8, PART_OFFSET);
            log_info(
                8,
                c"\nHFS magic value at %u/%u/%u\n".as_ptr(),
                offset2cylinder(disk, off),
                offset2head(disk, off),
                offset2sector(disk, off),
            );
        }
        if dump_ind != 0 {
            dump_log(mdb, DEFAULT_SECTOR_SIZE as c_uint);
        }
        if verbose > 1 {
            let be = |o: usize, n: usize| -> u32 {
                let mut v = 0u32;
                for i in 0..n {
                    v = (v << 8) | u32::from(slice[o + i]);
                }
                v
            };
            log_info(8, c"drNmAlBlks %u\n".as_ptr(), be(18, 2));
            log_info(8, c"drAlBlkSiz %u\n".as_ptr(), be(20, 4));
            log_info(8, c"drAlBlSt %u\n".as_ptr(), be(28, 2));
            log_info(8, c"drFreeBks %u\n".as_ptr(), be(34, 2));
        }
    }
    0
}

/// `test_HFS` (`src/hfs.c`).
/// # Safety (C ABI): disk/partition/mdb validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn test_HFS_impl(
    disk: *const Disk,
    mdb: *const c_void,
    partition: *const Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { test_hfs_impl(disk, mdb, partition, verbose, dump_ind) }
}
/// `recover_HFS` (`src/hfs.c`).
/// # Safety (C ABI): disk/partition/mdb validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn recover_HFS_impl(
    disk: *const Disk,
    mdb: *const c_void,
    partition: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
    backup: c_int,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    unsafe {
        if test_hfs_impl(disk, mdb, partition, verbose, dump_ind) != 0 {
            return 1;
        }
        let slice = std::slice::from_raw_parts(mdb as *const u8, 162);
        let (_, part_size) = port::test_hfs(slice);
        let base = partition as *mut u8;
        w64(base, PART_SBORG, 0x400);
        wu32(base, SB_SIZE, 512);
        if backup > 0 {
            let sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
            let part_off = r64(base, PART_OFFSET);
            if part_off + 2 * sector < part_size {
                return 1;
            }
            w64(base, PART_SBOFF, part_size - 0x400);
            w64(base, PART_OFFSET, part_off + 2 * sector - part_size);
        }
        w64(base, PART_SIZE, part_size);
        set_hfs_info_impl(partition, slice);
        wbyte(base, PT_I386, 0xaf);
        wbyte(base, PT_MAC, 0xaf);
        set_guid(base, PT_GPT, &GPT_MAC_HFS);
        if verbose > 0 {
            let sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
            log_info(8, c"part_size %lu\n".as_ptr(), part_size / sector);
        }
    }
    0
}
/// `check_HFS` (`src/hfs.c`). # Safety: disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_HFS_impl(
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
        if disk_pread(disk, buf, 512, off.wrapping_add(0x400)) != 512 {
            libc_free(buf);
            return 1;
        }
        let slice = std::slice::from_raw_parts(buf as *const u8, 162);
        if test_hfs_impl(disk, buf, partition, verbose, 0) != 0 {
            libc_free(buf);
            return 1;
        }
        set_hfs_info_impl(partition, slice);
        libc_free(buf);
    }
    0
}

/// `change_arch_type_cli` (`src/chgarch.c`).
/// # Safety (C ABI): disk/cmd validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn change_arch_type_cli_impl(
    disk: *mut Disk,
    verbose: c_int,
    current_cmd: *mut *mut c_char,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let arch_list: [*const u8; 7] = [
            arch_i386 as *const () as usize as *const u8,
            arch_gpt as *const () as usize as *const u8,
            arch_humax as *const () as usize as *const u8,
            arch_mac as *const () as usize as *const u8,
            arch_none as *const () as usize as *const u8,
            arch_sun as *const () as usize as *const u8,
            arch_xbox as *const () as usize as *const u8,
        ];
        if (*current_cmd).is_null() {
            return 1;
        }
        let mut keep_asking = true;
        while keep_asking {
            keep_asking = false;
            skip_comma_in_command(current_cmd);
            for &arch in arch_list.iter() {
                let opt = (arch.add(ARCH_PART_NAME_OPTION) as *const *const c_char).read_unaligned();
                if opt.is_null() {
                    continue;
                }
                let mut len = 0usize;
                while *opt.add(len) != 0 {
                    len += 1;
                }
                if check_command(current_cmd, opt, len) == 0 {
                    (disk as *mut u8).add(DISK_ARCH).cast::<usize>().write_unaligned(arch as *const () as usize);
                    keep_asking = true;
                }
            }
            if check_command(current_cmd, c"ask_type".as_ptr(), 8) == 0 {
                return 1;
            }
        }
        autoset_unit(disk);
        hd_update_geometry(disk, verbose);
        let desc_fn = ((disk as *const u8).add(DISK_DESC_SHORT) as *const usize).read_unaligned();
        let desc: *const c_char = if desc_fn != 0 {
            let f: unsafe extern "C" fn(*mut Disk) -> *const c_char = std::mem::transmute(desc_fn);
            f(disk)
        } else {
            std::ptr::null()
        };
        log_info(8, c"%s\n".as_ptr(), desc);
        let arch = ((disk as *const u8).add(DISK_ARCH) as *const *const u8).read_unaligned();
        let name = (arch.add(ARCH_PART_NAME) as *const *const c_char).read_unaligned();
        log_info(8, c"Partition table type: %s\n".as_ptr(), name);
    }
    0
}

// Getters para el harness shadow.
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_get_crc32() -> unsafe extern "C" fn(*const c_void, c_uint, u32) -> c_uint {
    get_crc32_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_test_HFS() -> unsafe extern "C" fn(*const Disk, *const c_void, *const Partition, c_int, c_int) -> c_int {
    test_HFS_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_recover_HFS() -> unsafe extern "C" fn(*const Disk, *const c_void, *mut Partition, c_int, c_int, c_int) -> c_int {
    recover_HFS_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_HFS() -> unsafe extern "C" fn(*mut Disk, *mut Partition, c_int) -> c_int {
    check_HFS_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_change_arch_type_cli() -> unsafe extern "C" fn(*mut Disk, c_int, *mut *mut c_char) -> c_int {
    change_arch_type_cli_impl
}
