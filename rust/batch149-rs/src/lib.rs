//! C ABI de `apfs_common.c`/`bfs.c`/`refs.c`/
//! `pdisksel.c`/`tanalyse.c`/`toptions.c`/`tpartwr.c`
//! (build sin ncurses), escrita a mano.
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Disk = c_void;
pub type Partition = c_void;
pub type ListPart = c_void;
pub type ListDisk = c_void;

const DISK_ARCH: usize = 368;
const DISK_DESC_FN: usize = 320;
const DISK_PREAD_FN: usize = 336;
const DISK_DEVICE: usize = 288;
const DISK_SECTOR_SIZE: usize = 472;
const PART_FSNAME: usize = 0;
const PART_PARTNAME: usize = 128;
const PART_INFO: usize = 256;
const PART_OFFSET: usize = 384;
const PART_SIZE: usize = 392;
const PART_SBORG: usize = 400;
const PART_SBOFF: usize = 408;
const PART_SBSIZE: usize = 416;
const PART_BLOCKSIZE: usize = 420;
const PART_TYPE_GPT: usize = 440;
const PART_TYPE_I386: usize = 460;
const PART_TYPE_MAC: usize = 464;
const PART_UPART: usize = 476;
const PART_STATUS: usize = 480;
const LP_PART: usize = 0;
const LP_NEXT: usize = 16;
const LD_DISK: usize = 0;
const LD_NEXT: usize = 16;
const AD_LIST_NEXT: usize = 0;
const AD_START: usize = 16;
const AD_END: usize = 24;
const NX_MAGIC: usize = 32;
const NX_XPDESC: usize = 104;
const NX_XPDATA: usize = 108;
const NX_BLOCK_COUNT: usize = 40;
const NX_BLOCK_SIZE: usize = 36;
const BFS_MAGIC1: usize = 32;
const BFS_MAGIC2: usize = 68;
const BFS_MAGIC3: usize = 112;
const BFS_BLOCK_SHIFT: usize = 44;
const BFS_NUM_BLOCKS: usize = 48;
const BFS_NAME: usize = 0;
const REFS_FSNAME: usize = 3;
const REFS_IDENT: usize = 16;
const ARCH_READ_PART: usize = 24;
const ARCH_WRITE_PART: usize = 32;
const ARCH_PART_NAME: usize = 0;

type PreadFn = unsafe extern "C" fn(*mut Disk, *mut c_void, c_uint, u64) -> c_int;
type DescFn = unsafe extern "C" fn(*mut Disk) -> *const c_char;
type ReadPartFn = unsafe extern "C" fn(*mut Disk, c_int, c_int) -> *mut ListPart;

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_info(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_flush_fn(level: c_uint, fmt: *const c_char, ...);
    fn log_flush() -> c_int;
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn memset(s: *mut c_void, c: c_int, n: usize) -> *mut c_void;
    fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> c_int;
    fn memcpy(dst: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    fn strcmp(a: *const c_char, b: *const c_char) -> c_int;
    fn snprintf(dst: *mut c_char, n: usize, fmt: *const c_char, ...) -> c_int;
    fn dump_log(data: *const c_void, len: c_uint);
    fn display_message(msg: *const c_char);
    fn log_partition(disk: *const Disk, part: *const Partition);
    fn screen_buffer_reset();
    fn screen_buffer_add(fmt: *const c_char, ...);
    fn screen_buffer_to_log();
    fn skip_comma_in_command(cmd: *mut *mut c_char);
    fn check_command(cmd: *mut *mut c_char, needle: *const c_char, len: usize) -> c_int;
    fn set_part_name(part: *mut Partition, name: *const c_char, len: usize);
    fn offset2cylinder(disk: *const Disk, off: u64) -> c_uint;
    fn offset2head(disk: *const Disk, off: u64) -> c_uint;
    fn offset2sector(disk: *const Disk, off: u64) -> c_uint;
    fn autodetect_arch(disk: *mut Disk, arch: *const c_void);
    fn aff_part_buffer(flags: c_int, disk: *const Disk, part: *const Partition);
    fn partition_save(disk: *mut Disk, list: *mut ListPart, verbose: c_int) -> c_int;
    static arch_none: u8;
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
unsafe fn disk_desc(disk: *mut Disk) -> *const c_char {
    // SAFETY: contrato C (description puede ser NULL en el fixture).
    unsafe {
        let f = rptr(disk as *const u8, DISK_DESC_FN);
        if f == 0 {
            return c"".as_ptr();
        }
        let fun: DescFn = std::mem::transmute(f as *const c_void);
        fun(disk)
    }
}
/// `fletcher64` estatica de apfs_common.c sobre palabras LE.
unsafe fn fletcher64_words(data: &[u32], init: u64) -> u64 {
    port::fletcher64(data, init)
}
/// `VerifyBlock` estatica de apfs_common.c (4096 bytes).
unsafe fn verify_block(sb: *const u8) -> u64 {
    // SAFETY: contrato C (bloque de 4096 valido).
    unsafe {
        let mut words = [0u32; 1024];
        std::ptr::copy_nonoverlapping(sb as *const u32, words.as_mut_ptr(), 1024);
        // le32 es identidad en x86_64 (host LE).
        let cs = fletcher64_words(&words[2..], 0);
        fletcher64_words(&words[..2], cs)
    }
}
/// `test_APFS` (`src/apfs_common.c`).
/// # Safety (C ABI): sb valido (4096B), partition puede ser NULL.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn test_apfs_impl(sb: *const u8, _partition: *const Partition) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        if r32(sb, NX_MAGIC) != 0x4253_584e {
            return 1;
        }
        let xp = r32(sb, NX_XPDESC) as u64 + r32(sb, NX_XPDATA) as u64;
        if xp > r64(sb, NX_BLOCK_COUNT) {
            return 2;
        }
        let bs = r32(sb, NX_BLOCK_SIZE);
        if bs < port::NX_MINIMUM_BLOCK_SIZE || bs > port::NX_MAXIMUM_BLOCK_SIZE {
            return 3;
        }
        if verify_block(sb) != 0 {
            return 4;
        }
        0
    }
}
unsafe fn set_befs_info_impl(beos: *const u8, partition_: *mut u8) {
    // SAFETY: contrato C (set_BeFS_info estatica).
    unsafe {
        w32(partition_, PART_UPART, port::UP_BEOS as u32);
        let bs = 1u32 << r32(beos, BFS_BLOCK_SHIFT);
        w32(partition_, PART_BLOCKSIZE, bs);
        *partition_.add(PART_INFO) = 0;
        snprintf(
            partition_.add(PART_INFO) as *mut c_char,
            128,
            c"BeFS blocksize=%u".as_ptr(),
            bs,
        );
        set_part_name(
            partition_.cast::<Partition>(),
            beos.add(BFS_NAME) as *const c_char,
            32,
        );
    }
}
unsafe fn test_befs_impl(
    disk_car: *mut Disk,
    beos: *const u8,
    partition_: *const Partition,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C (test_BeFS estatica).
    unsafe {
        if r32(beos, BFS_MAGIC1) != 0x4246_5331
            && r32(beos, BFS_MAGIC2) != 0xdd12_1031
            && r32(beos, BFS_MAGIC3) != 0x15b6_830e
        {
            return 1;
        }
        if partition_.is_null() {
            return 0;
        }
        if dump_ind != 0 {
            let off = r64(partition_ as *const u8, PART_OFFSET);
            log_info(
                8,
                c"\nBeFS magic value at %u/%u/%u\n".as_ptr(),
                offset2cylinder(disk_car, off),
                offset2head(disk_car, off),
                offset2sector(disk_car, off),
            );
            dump_log(beos.cast::<c_void>(), 512);
        }
        0
    }
}
/// `check_BeFS` (`src/bfs.c`).
/// # Safety (C ABI): disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_befs_impl(disk_car: *mut Disk, partition_: *mut Partition) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let buffer = malloc(port::BFS_SUPERBLOCK_SIZE) as *mut u8;
        let off = r64(partition_ as *const u8, PART_OFFSET);
        if disk_pread(disk_car, buffer.cast::<c_void>(), port::BFS_SUPERBLOCK_SIZE, off + 0x200) != port::BFS_SUPERBLOCK_SIZE {
            libc_free(buffer.cast::<c_void>());
            return 1;
        }
        if test_befs_impl(disk_car, buffer, partition_, 0) != 0 {
            libc_free(buffer.cast::<c_void>());
            return 1;
        }
        set_befs_info_impl(buffer, partition_ as *mut u8);
        libc_free(buffer.cast::<c_void>());
        0
    }
}
/// `recover_BeFS` (`src/bfs.c`).
/// # Safety (C ABI): beos/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn recover_befs_impl(
    disk_car: *mut Disk,
    beos: *const u8,
    partition_: *mut Partition,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        if test_befs_impl(disk_car, beos, partition_, dump_ind) != 0 {
            return 1;
        }
        let pb = partition_ as *mut u8;
        set_befs_info_impl(beos, pb);
        w64(pb, PART_SIZE, r64(beos, BFS_NUM_BLOCKS) << r32(beos, BFS_BLOCK_SHIFT));
        *pb.add(PART_TYPE_I386) = port::P_BEOS;
        *pb.add(PART_TYPE_MAC) = port::PMAC_BEOS;
        memcpy(
            pb.add(PART_TYPE_GPT).cast::<c_void>(),
            port::GPT_BEOS_BFS.as_ptr().cast::<c_void>(),
            16,
        );
        0
    }
}
unsafe fn set_refs_info_impl(partition_: *mut u8) {
    // SAFETY: contrato C (set_ReFS_info estatica).
    unsafe {
        w32(partition_, PART_UPART, port::UP_REFS as u32);
        *partition_.add(PART_FSNAME) = 0;
        *partition_.add(PART_INFO) = 0;
        snprintf(partition_.add(PART_INFO) as *mut c_char, 128, c"ReFS".as_ptr());
    }
}
unsafe fn test_refs_impl(hdr: *const u8) -> c_int {
    // SAFETY: contrato C (test_ReFS estatica; be32 sobre host LE = byteswap).
    unsafe {
        if r32(hdr, REFS_FSNAME) != 0x5265_4653u32.swap_bytes() {
            return 1;
        }
        if r32(hdr, REFS_IDENT) != 0x4653_5253u32.swap_bytes() {
            return 1;
        }
        0
    }
}
/// `check_ReFS` (`src/refs.c`).
/// # Safety (C ABI): disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_refs_impl(disk: *mut Disk, partition_: *mut Partition) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let buffer = malloc(port::REFS_BS_SIZE) as *mut u8;
        let off = r64(partition_ as *const u8, PART_OFFSET);
        if disk_pread(disk, buffer.cast::<c_void>(), port::REFS_BS_SIZE, off) != port::REFS_BS_SIZE {
            libc_free(buffer.cast::<c_void>());
            return 1;
        }
        if test_refs_impl(buffer) != 0 {
            libc_free(buffer.cast::<c_void>());
            return 1;
        }
        set_refs_info_impl(partition_ as *mut u8);
        libc_free(buffer.cast::<c_void>());
        0
    }
}
/// `recover_ReFS` (`src/refs.c`).
/// # Safety (C ABI): hdr/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn recover_refs_impl(
    disk: *mut Disk,
    hdr: *const u8,
    partition_: *mut Partition,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        if test_refs_impl(hdr) != 0 {
            return 1;
        }
        let pb = partition_ as *mut u8;
        w64(pb, PART_SBORG, 0);
        w32(pb, PART_SBSIZE, 0x200);
        *pb.add(PART_TYPE_I386) = port::P_NTFS;
        memcpy(
            pb.add(PART_TYPE_GPT).cast::<c_void>(),
            port::GPT_MS_BASIC.as_ptr().cast::<c_void>(),
            16,
        );
        let sector = r32(disk as *const u8, DISK_SECTOR_SIZE) as u64;
        w64(pb, PART_SIZE, sector);
        set_refs_info_impl(pb);
        0
    }
}
/// `photorec_disk_selection_cli` (`src/pdisksel.c`).
/// # Safety (C ABI): cmd_device/list_disk/list_search_space validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn photorec_disk_selection_cli_impl(
    cmd_device: *const c_char,
    list_disk: *const ListDisk,
    list_search_space: *mut c_void,
) -> *mut Disk {
    // SAFETY: contrato C.
    unsafe {
        let mut disk: *mut Disk = std::ptr::null_mut();
        let mut element = list_disk as usize;
        while element != 0 {
            let eb = element as *const u8;
            let d = rptr(eb, LD_DISK) as *mut Disk;
            let dev = rptr(d as *const u8, DISK_DEVICE) as *const c_char;
            if strcmp(dev, cmd_device) == 0 {
                disk = d;
            }
            element = rptr(eb, LD_NEXT);
        }
        if disk.is_null() {
            return std::ptr::null_mut();
        }
        let sector_size = r32(disk as *const u8, DISK_SECTOR_SIZE) as u64;
        let head = list_search_space as *const u8;
        let mut walker = rptr(head, AD_LIST_NEXT);
        while walker != head as usize {
            let start = r64(walker as *const u8, AD_START);
            let end = r64(walker as *const u8, AD_END);
            w64(walker as *mut u8, AD_START, start * sector_size);
            w64(walker as *mut u8, AD_END, end * sector_size + sector_size - 1);
            walker = rptr(walker as *const u8, AD_LIST_NEXT);
        }
        autodetect_arch(disk, std::ptr::addr_of!(arch_none) as *const c_void);
        disk
    }
}
unsafe fn interface_analyse_aux_impl(
    disk_car: *mut Disk,
    verbose: c_int,
    saveheader: c_int,
    current_cmd: *mut *mut c_char,
) -> *mut ListPart {
    // SAFETY: contrato C (interface_analyse_ncurses estatica, sin ncurses).
    unsafe {
        screen_buffer_reset();
        let arch = rptr(disk_car as *const u8, DISK_ARCH);
        let read_part: ReadPartFn = std::mem::transmute(
            (arch as *const u8).add(ARCH_READ_PART).cast::<usize>().read_unaligned() as *const c_void,
        );
        let list_part = read_part(disk_car, verbose, saveheader);
        log_info(8, c"Current partition structure:\n".as_ptr());
        screen_buffer_to_log();
        let mut command: c_int = b'Q' as c_int;
        if !current_cmd.is_null() && !(*current_cmd).is_null() {
            skip_comma_in_command(current_cmd);
            if check_command(current_cmd, c"backup".as_ptr(), 6) == 0 && !list_part.is_null() {
                command = b'B' as c_int;
            }
        } else {
            log_flush();
        }
        if command == b'B' as c_int {
            log_info(8, c"Backup partition structure\n".as_ptr());
            if partition_save(disk_car, list_part, verbose) < 0 {
                display_message(c"Can't create backup.log.\n".as_ptr());
            }
        }
        list_part
    }
}
/// `interface_analyse` (`src/tanalyse.c`, sin ncurses).
/// # Safety (C ABI): disk/current_cmd validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn interface_analyse_impl(
    disk_car: *mut Disk,
    verbose: c_int,
    saveheader: c_int,
    current_cmd: *mut *mut c_char,
) -> *mut ListPart {
    // SAFETY: contrato C.
    unsafe {
        log_info(8, c"\nAnalyse ".as_ptr());
        log_info(8, c"%s\n".as_ptr(), disk_desc(disk_car));
        interface_analyse_aux_impl(disk_car, verbose, saveheader, current_cmd)
    }
}
/// `interface_options` (`src/toptions.c`, sin ncurses).
/// # Safety (C ABI): dump_ind/align/expert/current_cmd validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn interface_options_impl(
    dump_ind: *mut c_int,
    align: *mut c_int,
    expert: *mut c_uint,
    current_cmd: *mut *mut c_char,
) {
    // SAFETY: contrato C. Divergencia: current_cmd NULL tratado
    // como sin comando (la C hace assert + desreferencia).
    unsafe {
        if !current_cmd.is_null() && !(*current_cmd).is_null() {
            let mut keep_asking: c_int = 1;
            while keep_asking > 0 {
                skip_comma_in_command(current_cmd);
                if check_command(current_cmd, c"dump".as_ptr(), 4) == 0 {
                    *dump_ind = 1;
                } else if check_command(current_cmd, c"nodump".as_ptr(), 6) == 0 {
                    *dump_ind = 0;
                } else if check_command(current_cmd, c"align".as_ptr(), 5) == 0 {
                    *align = 1;
                } else if check_command(current_cmd, c"noalign".as_ptr(), 7) == 0 {
                    *align = 0;
                } else if check_command(current_cmd, c"expert".as_ptr(), 6) == 0 {
                    *expert = 1;
                } else if check_command(current_cmd, c"noexpert".as_ptr(), 8) == 0 {
                    *expert = 0;
                } else {
                    keep_asking = 0;
                }
            }
        }
        log_info(8, c"New options :\n".as_ptr());
        log_info(8, c" Dump : %s\n".as_ptr(), if *dump_ind != 0 { c"Yes".as_ptr() } else { c"No".as_ptr() });
        log_info(8, c" Align partition: %s\n".as_ptr(), if *align != 0 { c"Yes".as_ptr() } else { c"No".as_ptr() });
        log_info(8, c" Expert mode : %s\n".as_ptr(), if *expert != 0 { c"Yes".as_ptr() } else { c"No".as_ptr() });
    }
}
/// `interface_write` (`src/tpartwr.c`, sin ncurses).
/// # Safety (C ABI): disk/list/cmd validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn interface_write_impl(
    disk_car: *mut Disk,
    list_part: *mut ListPart,
    can_search_deeper: c_int,
    can_ask_minmax_ext: c_int,
    no_confirm: *mut c_int,
    current_cmd: *mut *mut c_char,
    menu: *mut c_uint,
) -> c_int {
    // SAFETY: contrato C. Divergencia: *current_cmd NULL tratado
    // como sin comando (la C desreferencia sin comprobar).
    unsafe {
        let _ = (can_ask_minmax_ext, menu);
        log_info(8, c"\ninterface_write()\n".as_ptr());
        screen_buffer_reset();
        let mut parts = list_part as usize;
        while parts != 0 {
            let pb = rptr(parts as *const u8, LP_PART) as *const u8;
            if r32(pb, PART_STATUS) as i32 != port::STATUS_LOG {
                aff_part_buffer(port::AFF_PART_ORDER_STATUS as c_int, disk_car, pb as *const Partition);
            }
            parts = rptr(parts as *const u8, LP_NEXT);
        }
        let mut parts2 = list_part as usize;
        while parts2 != 0 {
            let pb = rptr(parts2 as *const u8, LP_PART) as *const u8;
            if r32(pb, PART_STATUS) as i32 == port::STATUS_LOG {
                aff_part_buffer(port::AFF_PART_ORDER_STATUS as c_int, disk_car, pb as *const Partition);
            }
            parts2 = rptr(parts2 as *const u8, LP_NEXT);
        }
        let mut command: c_int = b'Q' as c_int;
        let has_cmd = !current_cmd.is_null() && !(*current_cmd).is_null();
        let arch = rptr(disk_car as *const u8, DISK_ARCH);
        let has_write = arch != 0 && arch_fn(arch, ARCH_WRITE_PART) != 0;
        if list_part.is_null() {
            screen_buffer_add(c" \nNo partition found or selected for recovery".as_ptr());
            screen_buffer_to_log();
            if has_cmd {
                skip_comma_in_command(current_cmd);
                if check_command(current_cmd, c"search".as_ptr(), 6) == 0 {
                    command = b'S' as c_int;
                }
            } else {
                log_flush();
                // Sin ncurses: command queda 'Q'.
            }
            let _ = can_search_deeper;
        } else if has_cmd {
            loop {
                command = b'Q' as c_int;
                skip_comma_in_command(current_cmd);
                if check_command(current_cmd, c"search".as_ptr(), 6) == 0 {
                    if can_search_deeper != 0 {
                        command = b'S' as c_int;
                    }
                } else if check_command(current_cmd, c"noconfirm".as_ptr(), 9) == 0 {
                    command = 0;
                    *no_confirm = 1;
                } else if check_command(current_cmd, c"write".as_ptr(), 5) == 0 {
                    if has_write {
                        command = b'W' as c_int;
                    }
                }
                if command != 0 {
                    break;
                }
            }
            screen_buffer_to_log();
        } else {
            if !has_write {
                screen_buffer_add(
                    c" \nWrite isn't available because the partition table type \"%s\" has been selected.".as_ptr(),
                    (arch as *const u8).add(ARCH_PART_NAME).cast::<*const c_char>().read_unaligned(),
                );
            }
            screen_buffer_to_log();
            log_flush();
            command = b'Q' as c_int;
        }
        command
    }
}
unsafe fn arch_fn(arch: usize, off: usize) -> usize {
    // SAFETY: offsets medidos.
    unsafe { (arch as *const u8).add(off).cast::<usize>().read_unaligned() }
}

/// Getters harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_test_apfs() -> unsafe extern "C" fn(*const u8, *const Partition) -> c_int {
    test_apfs_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_befs() -> unsafe extern "C" fn(*mut Disk, *mut Partition) -> c_int {
    check_befs_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_recover_befs(
) -> unsafe extern "C" fn(*mut Disk, *const u8, *mut Partition, c_int) -> c_int {
    recover_befs_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_refs() -> unsafe extern "C" fn(*mut Disk, *mut Partition) -> c_int {
    check_refs_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_recover_refs(
) -> unsafe extern "C" fn(*mut Disk, *const u8, *mut Partition) -> c_int {
    recover_refs_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_photorec_disk_selection_cli(
) -> unsafe extern "C" fn(*const c_char, *const ListDisk, *mut c_void) -> *mut Disk {
    photorec_disk_selection_cli_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_interface_analyse(
) -> unsafe extern "C" fn(*mut Disk, c_int, c_int, *mut *mut c_char) -> *mut ListPart {
    interface_analyse_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_interface_options(
) -> unsafe extern "C" fn(*mut c_int, *mut c_int, *mut c_uint, *mut *mut c_char) {
    interface_options_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_interface_write(
) -> unsafe extern "C" fn(*mut Disk, *mut ListPart, c_int, c_int, *mut c_int, *mut *mut c_char, *mut c_uint) -> c_int {
    interface_write_impl
}
