//! C ABI de `tlog.c`/`tdelete.c`/`tmbrcode.c`/
//! `ext2_sbn.c` (build sin ncurses), escrita a mano.
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe Rust.
//!
//! `pblocksize.c` compila vacio en este arbol (todo
//! bajo HAVE_NCURSES): unidad vacia verificada por nm.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Disk = c_void;
pub type Partition = c_void;
pub type ListPart = c_void;

const DISK_ARCH: usize = 368;
const DISK_SECTOR_SIZE: usize = 472;
const DISK_PREAD_FN: usize = 336;
const PART_OFFSET: usize = 384;
const PART_SIZE: usize = 392;
const PART_SBORG: usize = 400;
const PART_SBOFF: usize = 408;
const PART_SBSIZE: usize = 416;
const PART_BLOCKSIZE: usize = 420;
const ARCH_ERASE: usize = 120;
const ARCH_WMBR: usize = 64;
const SB_MAGIC: usize = 56;
const SB_LOG_BLOCK: usize = 24;

type EraseFn = unsafe extern "C" fn(*mut Disk) -> c_int;
type WmbrFn = unsafe extern "C" fn(*mut Disk) -> c_int;
type PreadFn = unsafe extern "C" fn(*mut Disk, *mut c_void, c_uint, u64) -> c_int;

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_info(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_error(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_trace(level: c_uint, fmt: *const c_char, ...);
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn partition_new(arch: *const c_void) -> *mut Partition;
    fn dup_partition_t(dst: *mut Partition, src: *const Partition);
    fn insert_new_partition(list: *mut ListPart, part: *mut Partition, force: c_int, err: *mut c_int) -> *mut ListPart;
    fn recover_EXT2(disk: *const Disk, sb: *const c_void, part: *mut Partition, verbose: c_int, dump: c_int) -> c_int;
}

unsafe fn r64(p: *const u8, off: usize) -> u64 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const u64).read_unaligned() }
}
unsafe fn w64(p: *mut u8, off: usize, v: u64) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut u64, v) }
}
unsafe fn r32(p: *const u8, off: usize) -> u32 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const u32).read_unaligned() }
}
unsafe fn w32(p: *mut u8, off: usize, v: u32) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut u32, v) }
}
unsafe fn r16(p: *const u8, off: usize) -> u16 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const u16).read_unaligned() }
}
unsafe fn rptr(p: *const u8, off: usize) -> usize {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const usize).read_unaligned() }
}
unsafe fn disk_pread(disk: *mut Disk, buf: *mut c_void, size: usize, off: u64) -> usize {
    // SAFETY: contrato C.
    unsafe {
        let base = disk as *const u8;
        let fp = (base.add(DISK_PREAD_FN) as *const PreadFn).read_unaligned();
        let r = fp(disk, buf, size as c_uint, off);
        if r < 0 { 0 } else { r as usize }
    }
}
unsafe fn arch_fn(arch: usize, off: usize) -> usize {
    // SAFETY: offsets medidos.
    unsafe { (arch as *const u8).add(off).cast::<usize>().read_unaligned() }
}

/// `ask_testdisk_log_creation` (`src/tlog.c`, sin ncurses).
/// # Safety (C ABI): puro.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ask_testdisk_log_creation_impl() -> c_int {
    port::ask_log_creation()
}
/// `write_clean_table` (`src/tdelete.c`, sin ncurses).
/// # Safety (C ABI): disk_car valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn write_clean_table_impl(disk_car: *mut Disk) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let arch = rptr(disk_car as *const u8, DISK_ARCH);
        let erase = arch_fn(arch, ARCH_ERASE);
        if erase == 0 {
            log_error(128, c"Partition table clearing is not implemented for this partition type.\n".as_ptr());
            return 1;
        }
        let f: EraseFn = std::mem::transmute(erase as *const c_void);
        if f(disk_car) != 0 {
            log_error(128, c"Write error: Can't clear partition table.\n".as_ptr());
            return 2;
        }
        log_info(8, c"Partition table has been cleared.\nYou have to reboot for the change to take effect.\n".as_ptr());
        0
    }
}
/// `write_MBR_code` (`src/tmbrcode.c`, sin ncurses).
/// # Safety (C ABI): disk_car valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn write_mbr_code_impl(disk_car: *mut Disk) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let arch = rptr(disk_car as *const u8, DISK_ARCH);
        let wmbr = arch_fn(arch, ARCH_WMBR);
        if wmbr == 0 {
            log_error(128, c"Function to write a new MBR code not implemented for this partition type.\n".as_ptr());
            return 1;
        }
        let f: WmbrFn = std::mem::transmute(wmbr as *const c_void);
        if f(disk_car) != 0 {
            log_error(128, c"Write error: Can't write new MBR code.\n".as_ptr());
            return 2;
        }
        log_info(8, c"A new copy of MBR code has been written.\nYou have to reboot for the change to take effect.\n".as_ptr());
        0
    }
}
/// `search_superblock` (`src/ext2_sbn.c`, sin ncurses).
/// # Safety (C ABI): disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn search_superblock_impl(
    disk_car: *mut Disk,
    partition_: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> *mut ListPart {
    // SAFETY: contrato C.
    unsafe {
        let buffer = malloc(2 * 0x200) as *mut u8;
        let sb = buffer;
        let mut nbr_sb: c_int = 0;
        let mut list_part: *mut ListPart = std::ptr::null_mut();
        let mut ind_stop: c_int = 0;
        let arch = rptr(disk_car as *const u8, DISK_ARCH);
        let mut new_partition = partition_new(arch as *const c_void);
        log_trace(2, c"search_superblock\n".as_ptr());
        let part_size = r64(partition_ as *const u8, PART_SIZE);
        let part_off = r64(partition_ as *const u8, PART_OFFSET);
        let mut hd_offset: u64 = 0;
        while hd_offset < part_size && nbr_sb < 10 && ind_stop == 0 {
            if disk_pread(disk_car, buffer.cast::<c_void>(), 1024, part_off + hd_offset) == 1024 {
                if r16(sb, SB_MAGIC) == 0xEF53 {
                    dup_partition_t(new_partition, partition_ as *const Partition);
                    let cur_off = r64(new_partition as *const u8, PART_OFFSET);
                    w64(new_partition as *mut u8, PART_OFFSET, cur_off + hd_offset);
                    if recover_EXT2(disk_car, sb.cast::<c_void>(), new_partition, verbose, dump_ind) == 0 {
                        let mut insert_error: c_int = 0;
                        if hd_offset <= (port::EXT2_MIN_BLOCK_SIZE << 2) {
                            let o = r64(new_partition as *const u8, PART_OFFSET);
                            w64(new_partition as *mut u8, PART_OFFSET, o - hd_offset);
                        }
                        if r32(partition_ as *const u8, PART_BLOCKSIZE) == 0 {
                            w64(partition_ as *mut u8, PART_SBORG, r64(new_partition as *const u8, PART_SBORG));
                            w64(partition_ as *mut u8, PART_SBOFF, r64(new_partition as *const u8, PART_SBOFF));
                            w32(partition_ as *mut u8, PART_SBSIZE, r32(new_partition as *const u8, PART_SBSIZE));
                            w32(partition_ as *mut u8, PART_BLOCKSIZE, r32(new_partition as *const u8, PART_BLOCKSIZE));
                        }
                        let log_bs = r32(sb, SB_LOG_BLOCK);
                        log_info(
                            8,
                            c"Ext2 superblock found at sector %llu (block=%llu, blocksize=%u)\n".as_ptr(),
                            hd_offset / port::DEFAULT_SECTOR_SIZE,
                            hd_offset >> (port::EXT2_MIN_BLOCK_LOG_SIZE + log_bs as u64),
                            (port::EXT2_MIN_BLOCK_SIZE << log_bs) as c_uint,
                        );
                        list_part = insert_new_partition(list_part, new_partition, 1, &mut insert_error);
                        new_partition = partition_new(arch as *const c_void);
                        nbr_sb += 1;
                    }
                }
            }
            hd_offset = port::next_sb(hd_offset);
        }
        libc_free(new_partition.cast::<c_void>());
        libc_free(buffer.cast::<c_void>());
        list_part
    }
}

/// Getters harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_ask_testdisk_log_creation() -> unsafe extern "C" fn() -> c_int {
    ask_testdisk_log_creation_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_write_clean_table() -> unsafe extern "C" fn(*mut Disk) -> c_int {
    write_clean_table_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_write_mbr_code() -> unsafe extern "C" fn(*mut Disk) -> c_int {
    write_mbr_code_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_search_superblock(
) -> unsafe extern "C" fn(*mut Disk, *mut Partition, c_int, c_int) -> *mut ListPart {
    search_superblock_impl
}
