//! C ABI de `intrface.c`/`parthumax.c`/`phbs.c`/
//! `ntfs_fix.c` (build sin ncurses), escrita a mano.
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Disk = c_void;
pub type Partition = c_void;
pub type ListPart = c_void;
pub type Params = c_void;
pub type Options = c_void;
pub type AllocData = c_void;
pub type FileRecovery = c_void;

const DISK_ARCH: usize = 368;
const DISK_DESC_FN: usize = 320;
const DISK_PREAD_FN: usize = 336;
const DISK_PWRITE_FN: usize = 344;
const DISK_SYNC_FN: usize = 352;
const DISK_GEOM_CYL: usize = 256;
const DISK_GEOM_HPC: usize = 264;
const DISK_GEOM_SPH: usize = 268;
const DISK_SECTOR_SIZE: usize = 472;
const PART_OFFSET: usize = 384;
const PART_SIZE: usize = 392;
const PART_SBORG: usize = 400;
const PART_SBOFF: usize = 408;
const PART_SBSIZE: usize = 416;
const PART_BLOCKSIZE: usize = 420;
const PART_TYPE_GPT: usize = 440;
const PART_TYPE_HUMAX: usize = 456;
const PART_TYPE_I386: usize = 460;
const PART_TYPE_MAC: usize = 464;
const PART_UPART: usize = 476;
const PART_STATUS: usize = 480;
const PART_ORDER: usize = 484;
const PART_INFO: usize = 256;
const LP_PART: usize = 0;
const LP_PREV: usize = 8;
const LP_NEXT: usize = 16;
const LP_TOREMOVE: usize = 24;
const ARCH_PART_NAME: usize = 0;
const ARCH_MSG_TYPE: usize = 16;
const ARCH_READ_PART: usize = 24;
const ARCH_WRITE_PART: usize = 32;
const ARCH_TEST_STRUCTURE: usize = 88;
const ARCH_INIT_STRUCTURE: usize = 112;
const PP_DISK: usize = 16;
const PP_PARTITION: usize = 24;
const PP_BLOCKSIZE: usize = 36;
const PP_FILE_NBR: usize = 68;
const PO_VERBOSE: usize = 20;
const AD_LIST_NEXT: usize = 0;
const AD_LIST_PREV: usize = 8;
const AD_START: usize = 16;
const AD_END: usize = 24;
const AD_FILE_STAT: usize = 32;
const FR_LOCATION: usize = 2048;
const FR_FILE_STAT: usize = 2088;
const FR_HANDLE: usize = 2096;
const FR_FILE_SIZE: usize = 2112;
const FR_DATA_CHECK: usize = 2168;
const FR_BLOCKSIZE: usize = 2204;
const FS_HINT: usize = 8;
const FH_MAX: usize = 16;
const FC_VALUE: usize = 16;
const FC_LENGTH: usize = 24;
const FC_OFFSET: usize = 28;
const FC_HEADER_CHECK: usize = 32;
const FC_FILE_STAT: usize = 40;
const FCL_FILE_CHECKS: usize = 0;
const FCL_LIST: usize = 12288;
const FCL_OFFSET_FIELD: usize = 12304;
const NB_RESERVED: usize = 14;
const NB_SPC: usize = 13;
const NB_MFTLCN: usize = 48;
const NB_MIRRLCN: usize = 56;
const NB_CPMFT: usize = 64;
const HUMAX_MAGIC: usize = 0x1BE + 4 * 16;
const HUMAX_PARTS: usize = 0x1BE;
const CHS_CYL: usize = 0;
const CHS_HEAD: usize = 8;
const CHS_SECTOR: usize = 12;
const DD_GET_DIR: usize = 1056;
const DD_CLOSE: usize = 1072;
const DD_CUR_INODE: usize = 1032;

type PreadFn = unsafe extern "C" fn(*mut Disk, *mut c_void, c_uint, u64) -> c_int;
type PwriteFn = unsafe extern "C" fn(*mut Disk, *const c_void, c_uint, u64) -> c_int;
type SyncFn = unsafe extern "C" fn(*mut Disk) -> c_int;
type DescFn = unsafe extern "C" fn(*mut Disk) -> *const c_char;
type ReadPartFn = unsafe extern "C" fn(*mut Disk, c_int, c_int) -> *mut ListPart;
type WritePartFn = unsafe extern "C" fn(*mut Disk, *const ListPart, c_int, c_int) -> c_int;
type HeaderCheckFn = unsafe extern "C" fn(*const u8, c_uint, c_uint, *const FileRecovery, *mut FileRecovery) -> c_int;
type DataCheckFn = unsafe extern "C" fn(*const u8, c_uint, *mut FileRecovery) -> c_int;
type GetDirFn = unsafe extern "C" fn(*mut Disk, *const Partition, *mut u8, u64, *mut u8) -> c_int;
type CloseFn = unsafe extern "C" fn(*mut u8);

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
    fn log_trace_fn(level: c_uint, fmt: *const c_char, ...);
    fn log_flush() -> c_int;
    fn printf(fmt: *const c_char, ...) -> c_int;
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn memset(s: *mut c_void, c: c_int, n: usize) -> *mut c_void;
    fn memcpy(dst: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> c_int;
    fn strcmp(a: *const c_char, b: *const c_char) -> c_int;
    fn strlen(s: *const c_char) -> usize;
    fn time(t: *mut i64) -> i64;
    fn display_message(msg: *const c_char);
    fn dump_log(data: *const c_void, len: c_uint);
    fn log_partition(disk: *const Disk, part: *const Partition);
    fn screen_buffer_reset();
    fn screen_buffer_add(fmt: *const c_char, ...);
    fn screen_buffer_to_log();
    fn skip_comma_in_command(cmd: *mut *mut c_char);
    fn check_command(cmd: *mut *mut c_char, needle: *const c_char, len: usize) -> c_int;
    fn aff_part_buffer(flags: c_int, disk: *const Disk, part: *const Partition);
    fn aff_part_aux(flags: c_int, disk: *const Disk, part: *const Partition) -> *const c_char;
    fn partition_save(disk: *mut Disk, list: *const ListPart, verbose: c_int) -> c_int;
    fn part_free_list(list: *mut ListPart);
    fn part_free_list_only(list: *mut ListPart);
    fn partition_new(arch: *const c_void) -> *mut Partition;
    fn dup_partition_t(dst: *mut Partition, src: *const Partition);
    fn insert_new_partition(list: *mut ListPart, part: *mut Partition, force: c_int, err: *mut c_int) -> *mut ListPart;
    fn gen_sorted_partition_list(list: *const ListPart) -> *mut ListPart;
    fn is_part_overlapping(list: *const ListPart) -> c_int;
    fn only_one_bootable(list: *mut ListPart, boot: *const ListPart);
    fn dir_partition(disk: *mut Disk, part: *const Partition, verbose: c_int, expert: c_int, cmd: *mut *mut c_char) -> c_int;
    fn io_redir_add_redir(disk: *mut Disk, org: u64, size: c_uint, newoff: u64, mem: *const c_void) -> c_int;
    fn io_redir_del_redir(disk: *mut Disk, org: u64) -> c_int;
    fn ask_number_cli(cmd: *mut *mut c_char, cur: u64, lo: u64, hi: u64, prompt: *const c_char) -> u64;
    fn change_part_type_cli(disk: *const Disk, part: *const Partition, cmd: *mut *mut c_char);
    fn CHS2offset(disk: *const Disk, chs: *const u8) -> u64;
    fn reset_file_recovery(fr: *mut FileRecovery);
    fn info_list_search_space(l: *const AllocData, cur: *const AllocData, ss: c_uint, kcf: c_int, verbose: c_int);
    fn file_found(cur: *mut AllocData, off: u64, fstat: *mut c_void) -> *mut AllocData;
    fn is_valid_tar_header(hdr: *const u8) -> c_int;
    fn check_NTFS(disk: *mut Disk, part: *const Partition, verbose: c_int, dump: c_int) -> c_int;
    fn ntfs_sector_size(hdr: *const c_void) -> c_uint;
    fn dir_partition_ntfs_init(disk: *mut Disk, part: *const Partition, dir_data: *mut u8, verbose: c_int, expert: c_int) -> c_int;
    fn dir_aff_log(dir_data: *const u8, list: *const u8) -> c_int;
    fn delete_list_file(list: *mut u8) -> c_uint;
    static arch_none: u8;
    static file_hint_tar: u8;
    static file_check_list: u8;
    static need_to_stop: c_int;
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
unsafe fn r32u(p: *const u8, off: usize) -> u64 {
    // SAFETY: campo u32 leido como u64.
    unsafe { r32(p, off) as u64 }
}
unsafe fn r16(p: *const u8, off: usize) -> u16 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const u16).read_unaligned() }
}
unsafe fn w16(p: *mut u8, off: usize, v: u16) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut u16, v) }
}
unsafe fn rptr(p: *const u8, off: usize) -> usize {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const usize).read_unaligned() }
}
unsafe fn wptr(p: *mut u8, off: usize, v: usize) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut usize, v) }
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
unsafe fn disk_pwrite(disk: *mut Disk, buf: *const c_void, size: usize, off: u64) -> usize {
    // SAFETY: contrato C.
    unsafe {
        let base = disk as *const u8;
        let fp = (base.add(DISK_PWRITE_FN) as *const PwriteFn).read_unaligned();
        let r = fp(disk, buf, size as c_uint, off);
        if r < 0 { 0 } else { r as usize }
    }
}
unsafe fn disk_sync(disk: *mut Disk) {
    // SAFETY: contrato C.
    unsafe {
        let base = disk as *const u8;
        let fp = (base.add(DISK_SYNC_FN) as *const SyncFn).read_unaligned();
        let _ = fp(disk);
    }
}
unsafe fn disk_desc(disk: *mut Disk) -> *const c_char {
    // SAFETY: contrato C (description puede ser NULL en fixture).
    unsafe {
        let f = rptr(disk as *const u8, DISK_DESC_FN);
        if f == 0 {
            return c"".as_ptr();
        }
        let fun: DescFn = std::mem::transmute(f as *const c_void);
        fun(disk)
    }
}
unsafe fn arch_fn(arch: usize, off: usize) -> usize {
    // SAFETY: offsets medidos.
    unsafe { (arch as *const u8).add(off).cast::<usize>().read_unaligned() }
}
// arch_humax propio (144B zerados + callbacks via externs en el harness).
static mut ARCH_HUMAX_LOCAL: [u8; 144] = [0; 144];
unsafe fn arch_humax_ptr() -> usize {
    unsafe { std::ptr::addr_of!(ARCH_HUMAX_LOCAL) as usize }
}
unsafe fn sector_size_of(disk: *const u8) -> u64 {
    unsafe { r32u(disk, DISK_SECTOR_SIZE) }
}
/// `interface_list` (`src/intrface.c`, sin ncurses no aplica: imprime siempre).
/// # Safety (C ABI): disk valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn interface_list_impl(
    disk: *mut Disk,
    verbose: c_int,
    saveheader: c_int,
    backup: c_int,
) {
    // SAFETY: contrato C.
    unsafe {
        log_info(8, c"\nAnalyse ".as_ptr());
        let desc = disk_desc(disk);
        log_info(8, c"%s\n".as_ptr(), desc);
        printf(c"%s\n".as_ptr(), desc);
        printf(c"     Partition\t\t\tStart        End    Size in sectors\n".as_ptr());
        let arch = rptr(disk as *const u8, DISK_ARCH);
        let read_part: ReadPartFn = std::mem::transmute(
            arch_fn(arch, ARCH_READ_PART) as *const c_void,
        );
        let list_part = read_part(disk, verbose, saveheader);
        let mut parts = list_part as usize;
        while parts != 0 {
            let pb = rptr(parts as *const u8, LP_PART) as *const u8;
            let msg = aff_part_aux(port::AFF_ORDER_STATUS, disk, pb as *const Partition);
            printf(c"%s\n".as_ptr(), msg);
            if *pb.add(PART_INFO) != 0 {
                printf(c"     %s\n".as_ptr(), pb.add(PART_INFO) as *const c_char);
            }
            parts = rptr(parts as *const u8, LP_NEXT);
        }
        if backup > 0 {
            partition_save(disk, list_part, verbose);
        }
        part_free_list(list_part);
    }
}
unsafe fn ask_structure_cli_impl(
    disk_car: *mut Disk,
    list_part: *mut ListPart,
    verbose: c_int,
    current_cmd: *mut *mut c_char,
) -> *mut ListPart {
    // SAFETY: contrato C (ask_structure_cli estatica, sin ncurses).
    unsafe {
        let pos = list_part as usize;
        skip_comma_in_command(current_cmd);
        if check_command(current_cmd, c"list".as_ptr(), 4) == 0 && pos != 0 {
            let pb = rptr(pos as *const u8, LP_PART) as *const u8;
            let sb_off = r64(pb, PART_SBOFF);
            let sb_size = r32u(pb, PART_SBSIZE);
            let poff = r64(pb, PART_OFFSET);
            let sborg = r64(pb, PART_SBORG);
            if sb_off == 0 || sb_size == 0 {
                dir_partition(disk_car, pb as *const Partition, verbose, 0, current_cmd);
            } else {
                io_redir_add_redir(disk_car, poff + sborg, sb_size as c_uint, poff + sb_off, std::ptr::null());
                dir_partition(disk_car, pb as *const Partition, verbose, 0, current_cmd);
                io_redir_del_redir(disk_car, poff + sborg);
            }
        }
        list_part
    }
}
/// `ask_structure` (`src/intrface.c`, sin ncurses).
/// # Safety (C ABI): disk/list/cmd validos. Con *cmd==NULL devuelve list_part.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ask_structure_impl(
    disk_car: *mut Disk,
    list_part: *mut ListPart,
    verbose: c_int,
    current_cmd: *mut *mut c_char,
) -> *mut ListPart {
    // SAFETY: contrato C. Divergencia: *current_cmd NULL tratado
    // sin comando (la C desreferencia sin comprobar en este build).
    unsafe {
        if !current_cmd.is_null() && !(*current_cmd).is_null() {
            return ask_structure_cli_impl(disk_car, list_part, verbose, current_cmd);
        }
        list_part
    }
}
unsafe fn test_structure_humax_impl(list_part: *const ListPart) -> c_int {
    // SAFETY: contrato C (test_structure_humax estatica, callbacks via arch).
    unsafe {
        let mut nbr_prim: c_uint = 0;
        let mut element = list_part as usize;
        while element != 0 {
            let pb = rptr(element as *const u8, LP_PART) as *const u8;
            if r32(pb, PART_STATUS) as i32 == port::STATUS_PRIM {
                nbr_prim += 1;
            }
            element = rptr(element as *const u8, LP_NEXT);
        }
        if nbr_prim > 4 {
            return 1;
        }
        let sorted = gen_sorted_partition_list(list_part);
        let res = is_part_overlapping(sorted);
        part_free_list_only(sorted);
        res
    }
}
unsafe fn read_part_humax_impl(disk_car: *mut Disk, _verbose: c_int, _saveheader: c_int) -> *mut ListPart {
    // SAFETY: contrato C (read_part_humax estatico, via arch_humax).
    unsafe {
        let sector = sector_size_of(disk_car as *const u8);
        if sector < 512 {
            return std::ptr::null_mut();
        }
        let buffer = malloc(sector as usize) as *mut u8;
        screen_buffer_reset();
        if disk_pread(disk_car, buffer.cast::<c_void>(), 512, 0) != 512 {
            screen_buffer_add(c"\nRead error\n".as_ptr());
            libc_free(buffer.cast::<c_void>());
            return std::ptr::null_mut();
        }
        // be32 sobre cada u32 (host LE -> byteswap).
        for i in 0..(0x200usize / 4) {
            let v = r32(buffer, i * 4).swap_bytes();
            w32(buffer, i * 4, v);
        }
        dump_log(buffer.cast::<c_void>(), 512);
        if r16(buffer, HUMAX_MAGIC) != 0xAA55 {
            screen_buffer_add(c"Bad HUMAX partition\n".as_ptr());
            libc_free(buffer.cast::<c_void>());
            return std::ptr::null_mut();
        }
        let mut new_list: *mut ListPart = std::ptr::null_mut();
        for i in 0..4usize {
            let base = HUMAX_PARTS + i * 16;
            let num_sectors = r32(buffer, base + 4);
            if num_sectors > 0 {
                let mut insert_error: c_int = 0;
                let new_partition = partition_new(arch_humax_ptr() as *const c_void);
                w32(new_partition as *mut u8, PART_ORDER, (i + 1) as u32);
                *new_partition.cast::<u8>().add(PART_TYPE_HUMAX) = port::PHUMAX_PARTITION;
                let start = r32(buffer, base + 12) as u64;
                w64(new_partition as *mut u8, PART_OFFSET, start * sector);
                w64(new_partition as *mut u8, PART_SIZE, num_sectors as u64 * sector);
                w32(new_partition as *mut u8, PART_STATUS, port::STATUS_PRIM as u32);
                aff_part_buffer(port::AFF_ORDER_STATUS, disk_car, new_partition);
                new_list = insert_new_partition(new_list, new_partition, 0, &mut insert_error);
                if insert_error > 0 {
                    libc_free(new_partition.cast::<c_void>());
                }
            }
        }
        libc_free(buffer.cast::<c_void>());
        new_list
    }
}
unsafe fn write_part_humax_impl(_disk_car: *const Disk, _l: *const ListPart, ro: c_int, _v: c_int) -> c_int {
    // SAFETY: contrato C (write_part_humax estatico).
    if ro == 0 {
        -1
    } else {
        0
    }
}
unsafe fn init_part_order_humax_impl(list_part: *mut ListPart) -> *mut ListPart {
    // SAFETY: contrato C (init_part_order_humax estatico).
    unsafe {
        let mut nbr_prim: c_int = 0;
        let mut element = list_part as usize;
        while element != 0 {
            let pb = rptr(element as *const u8, LP_PART) as *mut u8;
            if r32(pb, PART_STATUS) as i32 == port::STATUS_PRIM {
                w32(pb, PART_ORDER, nbr_prim as u32);
                nbr_prim += 1;
            } else {
                log_critical(512, c"init_part_order_humax: severe error\n".as_ptr());
            }
            element = rptr(element as *const u8, LP_NEXT);
        }
        list_part
    }
}
unsafe fn init_structure_humax_impl(list_part: *mut ListPart) {
    // SAFETY: contrato C (init_structure_humax estatico).
    unsafe {
        let mut element = list_part as usize;
        while element != 0 {
            w32(element as *mut u8, LP_TOREMOVE, 0);
            element = rptr(element as *const u8, LP_NEXT);
        }
        let mut new_list: *mut ListPart = std::ptr::null_mut();
        let mut el = list_part as usize;
        while el != 0 {
            let ep = rptr(el as *const u8, LP_PART) as *const u8;
            let eoff_end = r64(ep, PART_OFFSET) + r64(ep, PART_SIZE) - 1;
            let mut e2 = rptr(el as *const u8, LP_NEXT);
            let mut remove = false;
            while e2 != 0 {
                let e2p = rptr(e2 as *const u8, LP_PART) as *const u8;
                if eoff_end >= r64(e2p, PART_OFFSET) {
                    w32(el as *mut u8, LP_TOREMOVE, 1);
                    w32(e2 as *mut u8, LP_TOREMOVE, 1);
                    remove = true;
                }
                e2 = rptr(e2 as *const u8, LP_NEXT);
            }
            if !remove {
                let mut insert_error: c_int = 0;
                new_list = insert_new_partition(new_list, rptr(el as *const u8, LP_PART) as *mut Partition, 0, &mut insert_error);
            }
            el = rptr(el as *const u8, LP_NEXT);
        }
        let mut n = new_list as usize;
        while n != 0 {
            let np = rptr(n as *const u8, LP_PART) as *mut u8;
            w32(np, PART_STATUS, port::STATUS_PRIM as u32);
            n = rptr(n as *const u8, LP_NEXT);
        }
        if test_structure_humax_impl(new_list) != 0 {
            let mut n2 = new_list as usize;
            while n2 != 0 {
                let np = rptr(n2 as *const u8, LP_PART) as *mut u8;
                w32(np, PART_STATUS, port::STATUS_DELETED as u32);
                n2 = rptr(n2 as *const u8, LP_NEXT);
            }
        }
        part_free_list_only(new_list);
    }
}
/// `add_partition_humax_cli` (`src/parthumax.c`).
/// # Safety (C ABI): disk/current_cmd validos. current_cmd NULL tratado sin comando.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn add_partition_humax_cli_impl(
    disk_car: *const Disk,
    mut list_part: *mut ListPart,
    current_cmd: *mut *mut c_char,
) -> *mut ListPart {
    // SAFETY: contrato C (arch_humax estatica; callbacks via externs).
    unsafe {
        let disk_b = disk_car as *const u8;
        let cyl_max = r64(disk_b, DISK_GEOM_CYL);
        let hpc = r32u(disk_b, DISK_GEOM_HPC);
        let sph = r32u(disk_b, DISK_GEOM_SPH);
        let new_partition = partition_new(arch_humax_ptr() as *const c_void);
        let pb = new_partition as *mut u8;
        let mut start = [0u8; 16];
        let mut end = [0u8; 16];
        w64(start.as_mut_ptr(), CHS_CYL, 0);
        w32(start.as_mut_ptr(), CHS_HEAD, 0);
        w32(start.as_mut_ptr(), CHS_SECTOR, 1);
        w64(end.as_mut_ptr(), CHS_CYL, cyl_max - 1);
        w32(end.as_mut_ptr(), CHS_HEAD, (hpc - 1) as u32);
        w32(end.as_mut_ptr(), CHS_SECTOR, sph as u32);
        loop {
            if current_cmd.is_null() || (*current_cmd).is_null() {
                // Como el else de la C: libera sin insertar. La C aun
                // asi evalua CHS2offset en la condicion else-if
                // (observable); se reproduce esa llamada sin efecto
                // lateral sobre la lista.
                let _ = CHS2offset(disk_car, end.as_ptr());
                libc_free(new_partition.cast::<c_void>());
                return list_part;
            }
            skip_comma_in_command(current_cmd);
            if check_command(current_cmd, c"c,".as_ptr(), 2) == 0 {
                let v = ask_number_cli(current_cmd, r64(start.as_ptr(), CHS_CYL), 0, cyl_max - 1, c"Enter the starting cylinder ".as_ptr());
                w64(start.as_mut_ptr(), CHS_CYL, v);
            } else if check_command(current_cmd, c"C,".as_ptr(), 2) == 0 {
                let v = ask_number_cli(current_cmd, r64(end.as_ptr(), CHS_CYL), r64(start.as_ptr(), CHS_CYL), cyl_max - 1, c"Enter the ending cylinder ".as_ptr());
                w64(end.as_mut_ptr(), CHS_CYL, v);
            } else if check_command(current_cmd, c"T,".as_ptr(), 2) == 0 {
                change_part_type_cli(disk_car, pb as *const Partition, current_cmd);
            } else if CHS2offset(disk_car, end.as_ptr()) > r64(pb, PART_OFFSET) && *pb.add(PART_TYPE_HUMAX) > 0 {
                let mut insert_error: c_int = 0;
                let new_list_part = insert_new_partition(list_part, new_partition, 0, &mut insert_error);
                if insert_error > 0 {
                    libc_free(new_partition.cast::<c_void>());
                    return new_list_part;
                }
                w32(pb, PART_STATUS, port::STATUS_PRIM as u32);
                if test_structure_humax_impl(list_part) != 0 {
                    w32(pb, PART_STATUS, port::STATUS_DELETED as u32);
                }
                return new_list_part;
            } else {
                libc_free(new_partition.cast::<c_void>());
                return list_part;
            }
            list_part = list_part;
        }
    }
}
unsafe fn file_recovery_cpy_impl(dst: *mut u8, src: *const u8) {
    // SAFETY: contrato C (file_recovery_cpy estatica inline).
    unsafe {
        memcpy(dst.cast::<c_void>(), src.cast::<c_void>(), 2216);
        wptr(dst.add(FR_LOCATION), 8, dst.add(FR_LOCATION) as usize);
        wptr(dst.add(FR_LOCATION), 0, dst.add(FR_LOCATION) as usize);
    }
}
fn get_next_sector_impl(head: *const AllocData, curp: *mut *mut AllocData, offp: *mut u64, blocksize: c_uint) {
    // SAFETY: pnext.h inline (get_next_sector).
    unsafe {
        if *curp as usize == head as usize {
            return;
        }
        let cur_off = *offp;
        let end = r64((*curp) as *const u8, AD_END);
        if cur_off + blocksize as u64 <= end {
            *offp = cur_off + blocksize as u64;
        } else if *curp as usize != head as usize {
            let nxt = rptr((*curp) as *const u8, AD_LIST_NEXT);
            *curp = nxt as *mut AllocData;
            *offp = r64((*curp) as *const u8, AD_START);
        }
    }
}
/// `photorec_find_blocksize` (`src/phbs.c`, sin ncurses).
/// # Safety (C ABI): params/options/list validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn photorec_find_blocksize_impl(
    params: *mut Params,
    options: *const Options,
    list_search_space: *mut AllocData,
) -> c_int {
    // SAFETY: contrato C (sin ncurses; need_to_stop del arbol).
    unsafe {
        let pb = params as *mut u8;
        let disk = rptr(pb, PP_DISK) as *mut Disk;
        let partition_ = rptr(pb, PP_PARTITION) as *mut Partition;
        let sector_size = r32u(disk as *const u8, DISK_SECTOR_SIZE);
        let blocksize = r32(pb, PP_BLOCKSIZE);
        let read_size: u32 = if blocksize > 65536 { blocksize } else { 65536 };
        w32(pb, PP_FILE_NBR, 0);
        let mut fr_old = [0u8; 2216];
        let mut fr_new = [0u8; 2216];
        reset_file_recovery(fr_old.as_mut_ptr() as *mut FileRecovery);
        w32(fr_old.as_mut_ptr(), FR_BLOCKSIZE, blocksize);
        let buffer_size = blocksize as usize + port::READ_SIZE;
        let buffer_start = malloc(buffer_size) as *mut u8;
        let mut buffer_olddata_off: usize = 0;
        let mut buffer_off: usize = blocksize as usize;
        memset(buffer_start.cast::<c_void>(), 0, blocksize as usize);
        let head = list_search_space as *const u8;
        let mut current_search_space = rptr(head, AD_LIST_NEXT) as *mut AllocData;
        let mut offset: u64 = 0;
        let mut ind_stop = false;
        if !current_search_space.is_null() && current_search_space as usize != head as usize {
            offset = r64(current_search_space as *const u8, AD_START);
        }
        let verbose = (options as *const u8).add(PO_VERBOSE).cast::<i32>().read_unaligned();
        if verbose > 0 {
            info_list_search_space(list_search_space, current_search_space, sector_size as c_uint, 0, verbose);
        }
        disk_pread(disk, buffer_start.add(buffer_off).cast::<c_void>(), port::READ_SIZE, offset);
        while !ind_stop && !current_search_space.is_null() && current_search_space as usize != head as usize {
            let old_offset = offset;
            w32(fr_new.as_mut_ptr(), FR_BLOCKSIZE, blocksize);
            w64(fr_new.as_mut_ptr(), FR_LOCATION + 16, offset);
            let mut skip_check = false;
            if rptr(fr_old.as_ptr(), FR_FILE_STAT) != 0 {
                let hint = rptr(rptr(fr_old.as_ptr(), FR_FILE_STAT) as *const u8, FS_HINT);
                if hint == std::ptr::addr_of!(file_hint_tar) as usize {
                    if is_valid_tar_header(buffer_start.add(buffer_off).sub(0x200)) != 0 {
                        skip_check = true;
                    }
                }
            }
            if !skip_check {
                wptr(fr_new.as_mut_ptr(), FR_FILE_STAT, 0);
                let fcl_head = std::ptr::addr_of!(file_check_list).add(FCL_LIST) as *const u8;
                let mut tmpl = (fcl_head as *const usize).read_unaligned();
                let mut found = false;
                while tmpl != fcl_head as usize && !found {
                    let pos_base = (tmpl - FCL_LIST) as *const u8;
                    let pos_offset = r32(pos_base, FCL_OFFSET_FIELD) as usize;
                    let first_byte = *buffer_start.add(buffer_off + pos_offset);
                    let bucket = pos_base.add(FCL_FILE_CHECKS + first_byte as usize * 48);
                    let mut tmp = (bucket as *const usize).read_unaligned();
                    while tmp != bucket as usize {
                        let fc_b = tmp as *const u8;
                        let length = r32(fc_b, FC_LENGTH);
                        let value = rptr(fc_b, FC_VALUE) as *const c_void;
                        let mut ok = length == 0;
                        if !ok {
                            ok = memcmp(
                                buffer_start.add(buffer_off).add(r32(fc_b, FC_OFFSET) as usize).cast::<c_void>(),
                                value,
                                length as usize,
                            ) == 0;
                        }
                        let hc = rptr(fc_b, FC_HEADER_CHECK) as usize;
                        if ok && hc != 0 {
                            let hcf: HeaderCheckFn = std::mem::transmute(hc as *const c_void);
                            if hcf(
                                buffer_start.add(buffer_off),
                                read_size,
                                1,
                                fr_old.as_ptr() as *const FileRecovery,
                                fr_new.as_mut_ptr() as *mut FileRecovery,
                            ) != 0
                            {
                                wptr(fr_new.as_mut_ptr(), FR_FILE_STAT, rptr(fc_b, FC_FILE_STAT));
                                found = true;
                                break;
                            }
                        }
                        tmp = rptr(fc_b, AD_LIST_NEXT);
                    }
                    tmpl = rptr(tmpl as *const u8, AD_LIST_NEXT);
                }
                let new_fs = rptr(fr_new.as_ptr(), FR_FILE_STAT);
                if new_fs != 0 && rptr(new_fs as *const u8, FS_HINT) != 0 {
                    current_search_space = file_found(current_search_space, offset, new_fs as *mut c_void);
                    w32(pb, PP_FILE_NBR, r32(pb, PP_FILE_NBR) + 1);
                    file_recovery_cpy_impl(fr_old.as_mut_ptr(), fr_new.as_ptr());
                }
            }
            if rptr(fr_old.as_ptr(), FR_FILE_STAT) != 0 {
                let mut res: c_int = port::DC_CONTINUE;
                let dc = rptr(fr_old.as_ptr(), FR_DATA_CHECK) as usize;
                if dc != 0 {
                    let dcf: DataCheckFn = std::mem::transmute(dc as *const c_void);
                    res = dcf(buffer_start.add(buffer_olddata_off), 2 * blocksize, fr_old.as_mut_ptr() as *mut FileRecovery);
                }
                w64(fr_old.as_mut_ptr(), FR_FILE_SIZE, r64(fr_old.as_ptr(), FR_FILE_SIZE) + blocksize as u64);
                if res == port::DC_STOP || res == port::DC_ERROR {
                    reset_file_recovery(fr_old.as_mut_ptr() as *mut FileRecovery);
                }
            }
            if rptr(fr_old.as_ptr(), FR_FILE_STAT) != 0 {
                let hint = rptr(rptr(fr_old.as_ptr(), FR_FILE_STAT) as *const u8, FS_HINT);
                let maxfs = r64(hint as *const u8, FH_MAX);
                if maxfs > 0 && r64(fr_old.as_ptr(), FR_FILE_SIZE) >= maxfs {
                    reset_file_recovery(fr_old.as_mut_ptr() as *mut FileRecovery);
                }
            }
            if r32(pb, PP_FILE_NBR) >= 10 {
                current_search_space = list_search_space;
            } else {
                get_next_sector_impl(list_search_space, &mut current_search_space, &mut offset, blocksize);
            }
            if current_search_space as usize == head as usize {
                reset_file_recovery(fr_old.as_mut_ptr() as *mut FileRecovery);
            }
            buffer_olddata_off += blocksize as usize;
            buffer_off += blocksize as usize;
            if old_offset + blocksize as u64 != offset || buffer_off + read_size as usize > buffer_size {
                memcpy(
                    buffer_start.cast::<c_void>(),
                    buffer_start.add(buffer_olddata_off).cast::<c_void>(),
                    blocksize as usize,
                );
                buffer_olddata_off = 0;
                buffer_off = blocksize as usize;
                if verbose > 1 {
                    let poff = r64(partition_ as *const u8, PART_OFFSET);
                    let psz = r64(partition_ as *const u8, PART_SIZE);
                    unsafe extern "C" {
                        #[link_name = "log_redirect"]
                        fn log_verbose(level: c_uint, fmt: *const c_char, ...);
                    }
                    log_verbose(16, c"Reading sector %10llu/%llu\n".as_ptr(), (offset - poff) / sector_size, (psz - 1) / sector_size);
                }
                disk_pread(disk, buffer_start.add(buffer_off).cast::<c_void>(), port::READ_SIZE, offset);
                if need_to_stop != 0 {
                    log_info(8, c"PhotoRec has been stopped\n".as_ptr());
                    current_search_space = list_search_space;
                    ind_stop = true;
                }
            }
            if current_search_space.is_null() || current_search_space as usize == head as usize {
                break;
            }
        }
        libc_free(buffer_start.cast::<c_void>());
        port::PSTATUS_OK
    }
}
/// `repair_MFT` (`src/ntfs_fix.c`, sin ncurses).
/// # Safety (C ABI): disk/partition/current_cmd validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn repair_mft_impl(
    disk_car: *mut Disk,
    partition_: *mut Partition,
    verbose: c_int,
    expert: c_uint,
    current_cmd: *mut *mut c_char,
) -> c_int {
    // SAFETY: contrato C (log_trace via log_redirect nivel TRACE=2).
    unsafe {
        log_trace_fn(2, c"repair_MFT\n".as_ptr());
        if check_NTFS(disk_car, partition_, verbose, 0) != 0 {
            display_message(c"Boot sector not valid, can't repair MFT.\n".as_ptr());
            return -1;
        }
        let part_off = r64(partition_ as *const u8, PART_OFFSET);
        let ntfs_header = malloc(512) as *mut u8;
        if disk_pread(disk_car, ntfs_header.cast::<c_void>(), 512, part_off) != 512 {
            libc_free(ntfs_header.cast::<c_void>());
            display_message(c"Can't read NTFS boot sector.\n".as_ptr());
            return -1;
        }
        let spc = *ntfs_header.add(NB_SPC) as u64;
        let reserved = r16(ntfs_header, NB_RESERVED) as u64;
        let mft_lcn = r64(ntfs_header, NB_MFTLCN);
        let mirr_lcn = r64(ntfs_header, NB_MIRRLCN);
        // La C llama a ntfs_sector_size() en cada uso (observable).
        let mft_pos = part_off + (reserved + mft_lcn * spc) * ntfs_sector_size(ntfs_header.cast::<c_void>()) as u64;
        let mftmirr_pos = part_off + (reserved + mirr_lcn * spc) * ntfs_sector_size(ntfs_header.cast::<c_void>()) as u64;
        let cpmft = *ntfs_header.add(NB_CPMFT) as i8 as c_int;
        let mft_record_size: u32 = if cpmft > 0 {
            (cpmft as u32) * (spc as u32) * (ntfs_sector_size(ntfs_header.cast::<c_void>()))
        } else {
            1u32 << (-cpmft)
        };
        if mft_record_size < 42 {
            display_message(c"Invalid NTFS MFT record size.\n".as_ptr());
            log_error(128, c"Invalid NTFS MFT record size.\n".as_ptr());
            libc_free(ntfs_header.cast::<c_void>());
            return -1;
        }
        let cluster_size: u32 = (spc as u32) * ntfs_sector_size(ntfs_header.cast::<c_void>());
        let mftmirr_size: u32 = core::cmp::max(cluster_size, 4 * mft_record_size);
        if mftmirr_size == 0 {
            display_message(c"Invalid NTFS MFT size.\n".as_ptr());
            log_error(128, c"Invalid NTFS MFT size.\n".as_ptr());
            libc_free(ntfs_header.cast::<c_void>());
            return -1;
        }
        let buffer_mft = malloc(mftmirr_size as usize) as *mut u8;
        if disk_pread(disk_car, buffer_mft.cast::<c_void>(), mftmirr_size as usize, mft_pos) != mftmirr_size as usize {
            display_message(c"Can't read NTFS MFT.\n".as_ptr());
            log_error(128, c"Can't read NTFS MFT.\n".as_ptr());
            libc_free(buffer_mft.cast::<c_void>());
            libc_free(ntfs_header.cast::<c_void>());
            return -1;
        }
        let buffer_mirr = malloc(mftmirr_size as usize) as *mut u8;
        if disk_pread(disk_car, buffer_mirr.cast::<c_void>(), mftmirr_size as usize, mftmirr_pos) != mftmirr_size as usize {
            display_message(c"Can't read NTFS MFT mirror.\n".as_ptr());
            log_error(128, c"Can't read NTFS MFT mirror.\n".as_ptr());
            libc_free(buffer_mirr.cast::<c_void>());
            libc_free(buffer_mft.cast::<c_void>());
            libc_free(ntfs_header.cast::<c_void>());
            return -1;
        }
        if memcmp(buffer_mft.cast::<c_void>(), buffer_mirr.cast::<c_void>(), mftmirr_size as usize) == 0 {
            log_info(8, c"MFT and MFT mirror match perfectly.\n".as_ptr());
            if current_cmd.is_null() || (*current_cmd).is_null() {
                display_message(c"MFT and MFT mirror match perfectly.\n".as_ptr());
            }
            libc_free(buffer_mirr.cast::<c_void>());
            libc_free(buffer_mft.cast::<c_void>());
            libc_free(ntfs_header.cast::<c_void>());
            return 0;
        }
        if r64(partition_ as *const u8, PART_SBOFF) != 0 {
            log_info(8, c"Please quit TestDisk and reboot your computer before trying to fix the MFT.\n".as_ptr());
            display_message(c"Please quit TestDisk and reboot your computer before trying to fix the MFT.\n".as_ptr());
            libc_free(buffer_mirr.cast::<c_void>());
            libc_free(buffer_mft.cast::<c_void>());
            libc_free(ntfs_header.cast::<c_void>());
            return -1;
        }
        let mut dir_data = [0u8; 1096];
        io_redir_add_redir(disk_car, mftmirr_pos, mftmirr_size, 0, buffer_mft.cast::<c_void>());
        let mut res1 = dir_partition_ntfs_init(disk_car, partition_, dir_data.as_mut_ptr(), verbose, 0);
        if res1 == -2 {
            display_message(c"Can't determine which MFT is correct, ntfslib is missing.\n".as_ptr());
            log_error(128, c"Can't determine which MFT is correct, ntfslib is missing.\n".as_ptr());
            libc_free(buffer_mirr.cast::<c_void>());
            libc_free(buffer_mft.cast::<c_void>());
            libc_free(ntfs_header.cast::<c_void>());
            io_redir_del_redir(disk_car, mftmirr_pos);
            return 0;
        }
        if res1 == 0 {
            let mut dir_list = [0u8; 80];
            wptr(dir_list.as_mut_ptr(), 0, dir_list.as_ptr() as usize);
            wptr(dir_list.as_mut_ptr(), 8, dir_list.as_ptr() as usize);
            let get_dir_ptr = rptr(dir_data.as_ptr(), DD_GET_DIR) as usize;
            let inode = r64(dir_data.as_ptr(), DD_CUR_INODE);
            if get_dir_ptr != 0 {
                let gd: GetDirFn = std::mem::transmute(get_dir_ptr as *const c_void);
                gd(disk_car, partition_, dir_data.as_mut_ptr(), inode, dir_list.as_mut_ptr());
            }
            let empty = rptr(dir_list.as_ptr(), 0) == dir_list.as_ptr() as usize;
            if !empty {
                log_info(8, c"NTFS listing using MFT:\n".as_ptr());
                dir_aff_log(dir_data.as_ptr(), dir_list.as_ptr());
                if delete_list_file(dir_list.as_mut_ptr()) > 2 {
                    res1 += 1;
                }
            }
            let close_ptr = rptr(dir_data.as_ptr(), DD_CLOSE) as usize;
            if close_ptr != 0 {
                let cf: CloseFn = std::mem::transmute(close_ptr as *const c_void);
                cf(dir_data.as_mut_ptr());
            }
        }
        io_redir_del_redir(disk_car, mftmirr_pos);
        io_redir_add_redir(disk_car, mft_pos, mftmirr_size, 0, buffer_mirr.cast::<c_void>());
        let mut res2 = dir_partition_ntfs_init(disk_car, partition_, dir_data.as_mut_ptr(), verbose, 0);
        if res2 == 0 {
            let mut dir_list = [0u8; 80];
            wptr(dir_list.as_mut_ptr(), 0, dir_list.as_ptr() as usize);
            wptr(dir_list.as_mut_ptr(), 8, dir_list.as_ptr() as usize);
            let get_dir_ptr = rptr(dir_data.as_ptr(), DD_GET_DIR) as usize;
            let inode = r64(dir_data.as_ptr(), DD_CUR_INODE);
            if get_dir_ptr != 0 {
                let gd: GetDirFn = std::mem::transmute(get_dir_ptr as *const c_void);
                gd(disk_car, partition_, dir_data.as_mut_ptr(), inode, dir_list.as_mut_ptr());
            }
            let empty = rptr(dir_list.as_ptr(), 0) == dir_list.as_ptr() as usize;
            if !empty {
                log_info(8, c"NTFS listing using MFT mirror:\n".as_ptr());
                dir_aff_log(dir_data.as_ptr(), dir_list.as_ptr());
                if delete_list_file(dir_list.as_mut_ptr()) > 2 {
                    res2 += 1;
                }
            }
            let close_ptr = rptr(dir_data.as_ptr(), DD_CLOSE) as usize;
            if close_ptr != 0 {
                let cf: CloseFn = std::mem::transmute(close_ptr as *const c_void);
                cf(dir_data.as_mut_ptr());
            }
        }
        io_redir_del_redir(disk_car, mft_pos);
        let mut use_mft: c_int = 0;
        if res1 > res2 && res1 > 0 {
            log_info(8, c"Don't fix MFT mirror.\n".as_ptr());
        } else if res1 < res2 && res2 > 0 {
            log_info(8, c"Don't fix MFT.\n".as_ptr());
        } else {
            if res1 > 0 && res2 > 0 {
                log_error(128, c"Both MFT seems ok but they don't match, use chkdsk.\n".as_ptr());
            } else {
                log_error(128, c"MFT and MFT mirror are bad. Failed to repair them.\n".as_ptr());
            }
            if expert == 0 {
                if res1 > 0 && res2 > 0 {
                    display_message(c"Both MFT seems ok but they don't match, use chkdsk.\n".as_ptr());
                } else {
                    display_message(c"MFT and MFT mirror are bad. Failed to repair them.\n".as_ptr());
                }
            }
            // Sin ncurses, expert>0 no pregunta: use_MFT queda 0.
        }
        if use_mft == 2 {
            if disk_pwrite(disk_car, buffer_mirr.cast::<c_void>(), mftmirr_size as usize, mft_pos) != mftmirr_size as usize {
                display_message(c"Failed to fix MFT: write error.\n".as_ptr());
            } else {
                disk_sync(disk_car);
                display_message(c"MFT fixed.\n".as_ptr());
            }
        } else if use_mft == 1 {
            if disk_pwrite(disk_car, buffer_mft.cast::<c_void>(), mftmirr_size as usize, mftmirr_pos) != mftmirr_size as usize {
                display_message(c"Failed to fix MFT mirror: write error.\n".as_ptr());
            } else {
                disk_sync(disk_car);
                display_message(c"MFT mirror fixed.\n".as_ptr());
            }
        }
        libc_free(buffer_mirr.cast::<c_void>());
        libc_free(buffer_mft.cast::<c_void>());
        libc_free(ntfs_header.cast::<c_void>());
        0
    }
}

/// Getters harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_interface_list() -> unsafe extern "C" fn(*mut Disk, c_int, c_int, c_int) {
    interface_list_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_ask_structure(
) -> unsafe extern "C" fn(*mut Disk, *mut ListPart, c_int, *mut *mut c_char) -> *mut ListPart {
    ask_structure_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_add_partition_humax_cli(
) -> unsafe extern "C" fn(*const Disk, *mut ListPart, *mut *mut c_char) -> *mut ListPart {
    add_partition_humax_cli_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_photorec_find_blocksize(
) -> unsafe extern "C" fn(*mut Params, *const Options, *mut AllocData) -> c_int {
    photorec_find_blocksize_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_repair_mft(
) -> unsafe extern "C" fn(*mut Disk, *mut Partition, c_int, c_uint, *mut *mut c_char) -> c_int {
    repair_mft_impl
}
