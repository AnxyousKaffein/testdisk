//! C ABI de `photorec.c`, escrita a mano (mismo patron que
//! `batch120-rs`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.
//!
//! Variante Linux del arbol (ENABLE_DFXML=1,
//! HAVE_FTRUNCATE=1, HAVE_LIBNTFS no definido: la rama
//! ntfs_remove_used_space queda tras #if en la C y no se
//! compila aqui tampoco... en realidad HAVE_LIBNTFS3G
//! puede estar definido; se enlaza extern igual).

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};
use std::sync::Mutex;

pub type Disk = c_void;
pub type Partition = c_void;
pub type ListPart = c_void;
pub type Params = c_void;
pub type Options = c_void;
pub type AllocData = c_void;
pub type AllocList = c_void;
pub type FileRecovery = c_void;

const PP_CMD_RUN: usize = 8;
const PP_DISK: usize = 16;
const PP_PARTITION: usize = 24;
const PP_CARVE_FREE: usize = 32;
const PP_BLOCKSIZE: usize = 36;
const PP_STATUS: usize = 44;
const PP_REAL_START: usize = 48;
const PP_RECUP_DIR: usize = 56;
const PP_DIR_NUM: usize = 64;
const PP_FILE_NBR: usize = 68;
const PP_FILE_STATS: usize = 72;
const PP_OFFSET: usize = 80;
const PO_PARANOID: usize = 0;
const PO_KEEP_CORRUPTED: usize = 4;
const PO_MODE_EXT2: usize = 8;
const PO_VERBOSE: usize = 20;
const PO_LIST_FILE_FORMAT: usize = 24;
const AD_LIST_NEXT: usize = 0;
const AD_LIST_PREV: usize = 8;
const AD_START: usize = 16;
const AD_END: usize = 24;
const AD_FILE_STAT: usize = 32;
const AD_DATA: usize = 40;
const AL_LIST_NEXT: usize = 0;
const AL_LIST_PREV: usize = 8;
const AL_START: usize = 16;
const AL_END: usize = 24;
const AL_DATA: usize = 32;
const FR_FILENAME: usize = 0;
const FR_LOCATION: usize = 2048;
const FR_FILE_STAT: usize = 2088;
const FR_HANDLE: usize = 2096;
const FR_TIME: usize = 2104;
const FR_FILE_SIZE: usize = 2112;
const FR_EXTENSION: usize = 2120;
const FR_MIN_FILESIZE: usize = 2128;
const FR_OFFSET_OK: usize = 2136;
const FR_OFFSET_ERROR: usize = 2144;
const FR_CALCULATED: usize = 2160;
const FR_DATA_CHECK: usize = 2168;
const FR_FILE_CHECK: usize = 2176;
const FR_FILE_RENAME: usize = 2184;
const PART_UPART: usize = 476;
const PART_OFFSET: usize = 384;
const PART_SIZE: usize = 392;
const PART_FSNAME: usize = 0;
const PART_ORDER: usize = 484;
const PART_ARCH: usize = 496;
const DISK_SIZE: usize = 280;
const DISK_REAL: usize = 392;
const DISK_SECTOR_SIZE: usize = 472;
const DISK_ARCH: usize = 368;
const FS_NOT_RECOVERED: usize = 0;
const FS_RECOVERED: usize = 4;
const FS_HINT: usize = 8;
const FH_EXTENSION: usize = 0;
const ARCH_READ_PART: usize = 24;

static GPFH_NBR: Mutex<u64> = Mutex::new(0);
static FREE_LIST_ALLOCATION_END: Mutex<u64> = Mutex::new(0);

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
    fn log_info_nojson(level: c_uint, fmt: *const c_char, ...);
    fn log_flush();
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn memcpy(dst: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    fn memset(s: *mut c_void, c: c_int, n: usize) -> *mut c_void;
    fn strcpy(dst: *mut c_char, src: *const c_char) -> *mut c_char;
    fn strncpy(dst: *mut c_char, src: *const c_char, n: usize) -> *mut c_char;
    fn strlen(s: *const c_char) -> usize;
    fn snprintf(dst: *mut c_char, n: usize, fmt: *const c_char, ...) -> c_int;
    fn qsort(base: *mut c_void, nmemb: usize, size: usize, compar: unsafe extern "C" fn(*const c_void, *const c_void) -> c_int);
    fn exit(code: c_int) -> !;
    fn unlink(pathname: *const c_char) -> c_int;
    fn fclose(stream: *mut c_void) -> c_int;
    fn fflush(stream: *mut c_void) -> c_int;
    fn fileno(stream: *mut c_void) -> c_int;
    fn ftruncate(fd: c_int, length: i64) -> c_int;
    fn fread(ptr: *mut c_void, size: usize, nmemb: usize, stream: *mut c_void) -> usize;
    fn time(t: *mut i64) -> i64;
    fn __errno_location() -> *mut c_int;
    fn mkdir(pathname: *const c_char, mode: u32) -> c_int;
    fn partition_new(arch: *const c_void) -> *mut Partition;
    fn insert_new_partition(list: *mut ListPart, part: *mut Partition, force: c_int, err: *mut c_int) -> *mut ListPart;
    fn reset_file_recovery(fr: *mut FileRecovery);
    fn set_date(pathname: *const c_char, actime: i64, modtime: i64) -> c_int;
    fn xml_log_file_recovered(fr: *const FileRecovery);
    fn header_ignored_cond_reset(start: u64, end: u64);
    fn my_fseek(stream: *mut c_void, offset: i64, whence: c_int) -> c_int;
    fn skip_comma_in_command(cmd: *mut *mut c_char);
    fn fat_remove_used_space(disk: *mut Disk, partition: *const Partition, list: *mut AllocData) -> c_uint;
    fn exfat_remove_used_space(disk: *mut Disk, partition: *const Partition, list: *mut AllocData) -> c_uint;
    fn ntfs_remove_used_space(disk: *mut Disk, partition: *const Partition, list: *mut AllocData) -> c_uint;
    fn ext2_remove_used_space(disk: *mut Disk, partition: *const Partition, list: *mut AllocData) -> c_uint;
    fn init_file_stats(files_enable: *mut c_void) -> *mut c_void;
}

type ReadPartFn = unsafe extern "C" fn(*mut Disk, c_int, c_int) -> *mut ListPart;
type FileFn = unsafe extern "C" fn(*mut FileRecovery);

unsafe fn errno_val() -> c_int {
    // SAFETY: errno TLS.
    unsafe { *__errno_location() }
}
unsafe fn w64(p: *mut u8, off: usize, v: u64) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut u64, v) }
}
unsafe fn wu32(p: *mut u8, off: usize, v: u32) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut u32, v) }
}
unsafe fn wi32(p: *mut u8, off: usize, v: i32) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut i32, v) }
}
unsafe fn r64(p: *const u8, off: usize) -> u64 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const u64).read_unaligned() }
}
unsafe fn rd_i32(p: *const u8, off: usize) -> i32 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const i32).read_unaligned() }
}
unsafe fn set_ptr(p: *mut u8, off: usize, v: usize) {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *mut usize).write_unaligned(v) }
}
unsafe fn get_ptr(p: *const u8, off: usize) -> usize {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const usize).read_unaligned() }
}
unsafe fn list_empty(head_list: *const u8) -> bool {
    // SAFETY: td_list_empty sobre el campo list de la cabeza.
    unsafe { (head_list as *const usize).read_unaligned() == head_list as usize }
}
unsafe fn list_del(node: *mut u8) {
    // SAFETY: contrato C (td_list_del).
    unsafe {
        let next = (node.add(0) as *const usize).read_unaligned() as *mut u8;
        let prev = (node.add(8) as *const usize).read_unaligned() as *mut u8;
        (prev.add(0) as *mut usize).write_unaligned(next as usize);
        (next.add(8) as *mut usize).write_unaligned(prev as usize);
    }
}
unsafe fn list_add_tail(node: *mut u8, head_list: *mut u8) {
    // SAFETY: contrato C (td_list_add_tail).
    unsafe {
        let prev = (head_list.add(8) as *const usize).read_unaligned() as *mut u8;
        (node.add(0) as *mut usize).write_unaligned(head_list as usize);
        (node.add(8) as *mut usize).write_unaligned(prev as usize);
        (head_list.add(8) as *mut usize).write_unaligned(node as usize);
        (prev.add(0) as *mut usize).write_unaligned(node as usize);
    }
}
unsafe fn list_add(node: *mut u8, head_list: *mut u8) {
    // SAFETY: contrato C (td_list_add: tras la cabeza).
    unsafe {
        let next = (head_list.add(0) as *const usize).read_unaligned() as *mut u8;
        (node.add(8) as *mut usize).write_unaligned(head_list as usize);
        (node.add(0) as *mut usize).write_unaligned(next as usize);
        (next.add(8) as *mut usize).write_unaligned(node as usize);
        (head_list.add(0) as *mut usize).write_unaligned(node as usize);
    }
}
unsafe fn next_entry(node: *const u8, list_off: usize) -> *const u8 {
    // SAFETY: td_list_next_entry: next - offsetof(list).
    unsafe { ((node.add(list_off) as *const usize).read_unaligned() - list_off) as *const u8 }
}
unsafe fn prev_entry(node: *const u8, list_off: usize) -> *const u8 {
    // SAFETY: td_list_prev_entry.
    unsafe { ((node.add(list_off + 8) as *const usize).read_unaligned() - list_off) as *const u8 }
}

/// `file_block_log` (`src/photorec.c`).
/// # Safety (C ABI): file_recovery valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_block_log_impl(file_recovery: *const FileRecovery, sector_size: c_uint) {
    // SAFETY: contrato C.
    unsafe {
        let base = file_recovery as *const u8;
        if *base.add(FR_FILENAME) == 0 {
            return;
        }
        log_info_nojson(8, c"%s\t".as_ptr(), base.add(FR_FILENAME) as *const c_char);
        let head = base.add(FR_LOCATION);
        let mut cur = (head as *const usize).read_unaligned() as *const u8;
        while cur != head {
            let sd = rd_i32(cur, AL_DATA) as u64;
            let start = r64(cur, AL_START);
            let end = r64(cur, AL_END);
            if sd > 0 {
                log_info_nojson(8, c" %lu-%lu".as_ptr(), start / sector_size as u64, end / sector_size as u64);
            } else {
                log_info_nojson(8, c" (%lu-%lu)".as_ptr(), start / sector_size as u64, end / sector_size as u64);
            }
            cur = (cur.add(AL_LIST_NEXT) as *const usize).read_unaligned() as *const u8;
        }
        log_info(8, c"\n".as_ptr());
    }
}
unsafe fn update_search_space_aux_impl(
    list_search_space: *mut AllocData,
    start: u64,
    end: u64,
    new_current_search_space: *mut *mut AllocData,
    offset: *mut u64,
) {
    // SAFETY: contrato C (update_search_space_aux estatica, recursiva).
    unsafe {
        if start > end {
            return;
        }
        let head = (list_search_space as *mut u8).add(AD_LIST_NEXT);
        // td_list_for_each_prev: desde prev hacia head.
        let mut walker = (head.add(8) as *const usize).read_unaligned() as *mut u8;
        while walker != head {
            let cur = (walker as usize - AD_LIST_NEXT) as *mut u8;
            let cur_start = r64(cur, AD_START);
            let cur_end = r64(cur, AD_END);
            if cur_start == start {
                let pivot = cur_end.wrapping_add(1);
                if end < cur_end {
                    if !offset.is_null() && !new_current_search_space.is_null() {
                        let off = *offset;
                        if cur_start <= off && off <= end {
                            *new_current_search_space = cur as *mut AllocData;
                            *offset = end + 1;
                        }
                    }
                    w64(cur, AD_START, end + 1);
                    set_ptr(cur, AD_FILE_STAT, 0);
                    return;
                }
                if !offset.is_null() && !new_current_search_space.is_null() {
                    let off = *offset;
                    if cur_start <= off && off <= cur_end {
                        *new_current_search_space = next_entry(cur, AD_LIST_NEXT) as *mut AllocData;
                        *offset = r64(*new_current_search_space as *const u8, AD_START);
                    }
                }
                list_del(walker);
                libc_free(cur.cast::<c_void>());
                update_search_space_aux_impl(list_search_space, pivot, end, new_current_search_space, offset);
                return;
            }
            if cur_end == end {
                let pivot = cur_start.wrapping_sub(1);
                if cur_start < start {
                    if !offset.is_null() && !new_current_search_space.is_null() {
                        let off = *offset;
                        if start <= off && off <= cur_end {
                            *new_current_search_space = next_entry(cur, AD_LIST_NEXT) as *mut AllocData;
                            *offset = r64(*new_current_search_space as *const u8, AD_START);
                        }
                    }
                    w64(cur, AD_END, start - 1);
                    return;
                }
                if !offset.is_null() && !new_current_search_space.is_null() {
                    let off = *offset;
                    if cur_start <= off && off <= cur_end {
                        *new_current_search_space = next_entry(cur, AD_LIST_NEXT) as *mut AllocData;
                        *offset = r64(*new_current_search_space as *const u8, AD_START);
                    }
                }
                list_del(walker);
                libc_free(cur.cast::<c_void>());
                update_search_space_aux_impl(list_search_space, start, pivot, new_current_search_space, offset);
                return;
            }
            if start < cur_start && cur_start <= end {
                let pivot = cur_start;
                update_search_space_aux_impl(list_search_space, start, pivot - 1, new_current_search_space, offset);
                update_search_space_aux_impl(list_search_space, pivot, end, new_current_search_space, offset);
                return;
            }
            if start <= cur_end && cur_end < end {
                let pivot = cur_end;
                update_search_space_aux_impl(list_search_space, start, pivot, new_current_search_space, offset);
                update_search_space_aux_impl(list_search_space, pivot + 1, end, new_current_search_space, offset);
                return;
            }
            if cur_start < start && end < cur_end {
                let new_sp = malloc(48) as *mut u8;
                if new_sp.is_null() {
                    return;
                }
                w64(new_sp, AD_START, start);
                w64(new_sp, AD_END, cur_end);
                set_ptr(new_sp, AD_FILE_STAT, 0);
                w64(new_sp, AD_DATA, 1);
                w64(cur, AD_END, start - 1);
                list_add(new_sp.add(AD_LIST_NEXT), walker);
                if !offset.is_null() && !new_current_search_space.is_null() {
                    let off = *offset;
                    let ns = r64(new_sp, AD_START);
                    let ne = r64(new_sp, AD_END);
                    if ns <= off && off <= ne {
                        *new_current_search_space = new_sp as *mut AllocData;
                    }
                }
                update_search_space_aux_impl(list_search_space, start, end, new_current_search_space, offset);
                return;
            }
            walker = (walker.add(8) as *const usize).read_unaligned() as *mut u8;
        }
    }
}
/// `del_search_space` (`src/photorec.c`).
/// # Safety (C ABI): list_search_space valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn del_search_space_impl(list_search_space: *mut AllocData, start: u64, end: u64) {
    // SAFETY: contrato C.
    unsafe { update_search_space_aux_impl(list_search_space, start, end, std::ptr::null_mut(), std::ptr::null_mut()) }
}
/// `init_search_space` (`src/photorec.c`).
/// # Safety (C ABI): list/disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_search_space_impl(
    list_search_space: *mut AllocData,
    disk: *const Disk,
    partition: *const Partition,
) {
    // SAFETY: contrato C.
    unsafe {
        let new_sp = malloc(48) as *mut u8;
        if new_sp.is_null() {
            return;
        }
        let part = partition as *const u8;
        let dbase = disk as *const u8;
        let start = r64(part, PART_OFFSET);
        let mut end = start.wrapping_add(r64(part, PART_SIZE)).wrapping_sub(1);
        let dsize = r64(dbase, DISK_SIZE);
        if dsize > 0 && end > dsize - 1 {
            end = dsize - 1;
        }
        let dreal = r64(dbase, DISK_REAL);
        if dreal > 0 && end > dreal - 1 {
            end = dreal - 1;
        }
        w64(new_sp, AD_START, start);
        w64(new_sp, AD_END, end);
        set_ptr(new_sp, AD_FILE_STAT, 0);
        w64(new_sp, AD_DATA, 1);
        (new_sp.add(AD_LIST_PREV) as *mut usize).write_unaligned(new_sp.add(AD_LIST_NEXT) as usize);
        (new_sp.add(AD_LIST_NEXT) as *mut usize).write_unaligned(new_sp.add(AD_LIST_NEXT) as usize);
        let head = (list_search_space as *mut u8).add(AD_LIST_NEXT);
        list_add_tail(new_sp.add(AD_LIST_NEXT), head);
    }
}
/// `free_list_search_space` (`src/photorec.c`).
/// # Safety (C ABI): list valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn free_list_search_space_impl(list_search_space: *mut AllocData) {
    // SAFETY: contrato C.
    unsafe {
        let head = (list_search_space as *mut u8).add(AD_LIST_NEXT);
        let mut cur = (head as *const usize).read_unaligned() as *mut u8;
        while cur != head {
            let next = (cur.add(0) as *const usize).read_unaligned() as *mut u8;
            list_del(cur);
            libc_free((cur as usize - AD_LIST_NEXT) as *mut c_void);
            cur = next;
        }
    }
}
/// `photorec_mkdir` (`src/photorec.c`).
/// # Safety (C ABI): recup_dir valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn photorec_mkdir_impl(recup_dir: *const c_char, initial_dir_num: c_uint) -> c_uint {
    // SAFETY: contrato C (Linux: mkdir(...,0775)).
    unsafe {
        let mut dir_num = initial_dir_num;
        loop {
            let mut working = [0u8; 2048];
            snprintf(
                working.as_mut_ptr() as *mut c_char,
                2047,
                c"%s.%u".as_ptr(),
                recup_dir,
                dir_num,
            );
            working[2047] = 0;
            if mkdir(working.as_ptr() as *const c_char, 0o775) == 0 || errno_val() != 17 {
                return dir_num;
            }
            if dir_num == u32::MAX {
                dir_num = 0;
            } else {
                dir_num += 1;
            }
        }
    }
}
/// `get_prev_file_header` (`src/photorec.c`).
/// # Safety (C ABI): list/current/offset validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_prev_file_header_impl(
    list_search_space: *const AllocData,
    current_search_space: *mut *mut AllocData,
    offset: *mut u64,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let mut file_space = (*current_search_space) as *const u8;
        let mut size: u64 = 0;
        *GPFH_NBR.lock().unwrap() += 1;
        for _nbr in 0..3 {
            if size >= 200 * 1024 * 1024 {
                break;
            }
            file_space = prev_entry(file_space, AD_LIST_NEXT);
            if file_space == list_search_space as *const u8 {
                return -1;
            }
            size += r64(file_space, AD_END) - r64(file_space, AD_START) + 1;
            if get_ptr(file_space, AD_FILE_STAT) != 0 {
                *current_search_space = file_space as *mut AllocData;
                *offset = r64(file_space, AD_START);
                return 0;
            }
        }
        -1
    }
}
/// `forget` (`src/photorec.c`).
/// # Safety (C ABI): listas validas.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn forget_impl(list_search_space: *const AllocData, current_search_space: *mut AllocData) {
    // SAFETY: contrato C.
    unsafe {
        if current_search_space == list_search_space as *mut AllocData {
            return;
        }
        let mut nbr = 0;
        let mut walker = (current_search_space as *mut u8).add(AD_LIST_NEXT);
        let head = (list_search_space as *mut u8).add(AD_LIST_NEXT);
        while walker != head {
            let prev = (walker.add(8) as *const usize).read_unaligned() as *mut u8;
            if nbr > 10000 {
                let tmp = (walker as usize - AD_LIST_NEXT) as *mut u8;
                list_del(walker);
                libc_free(tmp.cast::<c_void>());
            } else {
                nbr += 1;
            }
            walker = prev;
        }
    }
}
/// `remove_used_space` (`src/photorec.c`).
/// # Safety (C ABI): disk/partition/list validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn remove_used_space_impl(
    disk: *mut Disk,
    partition: *const Partition,
    list_search_space: *mut AllocData,
) -> c_uint {
    // SAFETY: contrato C (sin FramaC; NTFS solo si HAVE_LIBNTFS[3G]).
    unsafe {
        let up = rd_i32(partition as *const u8, PART_UPART);
        match up {
            10 | 11 | 12 => fat_remove_used_space(disk, partition, list_search_space),
            5 => exfat_remove_used_space(disk, partition, list_search_space),
            // HAVE_LIBNTFS3G=1 en este arbol; HAVE_LIBEXT2FS no definido.
            34 => ntfs_remove_used_space(disk, partition, list_search_space),
            _ => 0,
        }
    }
}
/// `update_stats` (`src/photorec.c`).
/// # Safety (C ABI): file_stats/list validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn update_stats_impl(file_stats: *mut c_void, list_search_space: *mut AllocData) {
    // SAFETY: contrato C.
    unsafe {
        let mut i = 0usize;
        loop {
            let slot = (file_stats as *mut u8).add(i * 16);
            if get_ptr(slot, FS_HINT) == 0 {
                break;
            }
            wu32(slot, FS_NOT_RECOVERED, 0);
            i += 1;
        }
        let head = (list_search_space as *mut u8).add(AD_LIST_NEXT);
        let mut cur = (head as *const usize).read_unaligned() as *mut u8;
        while cur != head {
            let node = (cur as usize - AD_LIST_NEXT) as *mut u8;
            let fs = get_ptr(node, AD_FILE_STAT);
            if fs != 0 {
                let v = rd_i32(fs as *const u8, FS_NOT_RECOVERED);
                wi32(fs as *mut u8, FS_NOT_RECOVERED, v + 1);
            }
            cur = (cur.add(0) as *const usize).read_unaligned() as *mut u8;
        }
    }
}
/// `sorfile_stat_ts` (`src/photorec.c`).
/// # Safety (C ABI): file_stat validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sorfile_stat_ts_impl(p1: *const c_void, p2: *const c_void) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let a = rd_i32(p1 as *const u8, FS_RECOVERED) as u32;
        let b = rd_i32(p2 as *const u8, FS_RECOVERED) as u32;
        port::sorfile_stat_cmp(a, b)
    }
}
/// `write_stats_log` (`src/photorec.c`).
/// # Safety (C ABI): file_stats valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn write_stats_log_impl(file_stats: *const c_void) {
    // SAFETY: contrato C.
    unsafe {
        let mut i = 0usize;
        loop {
            let slot = (file_stats as *const u8).add(i * 16);
            if get_ptr(slot, FS_HINT) == 0 {
                break;
            }
            i += 1;
        }
        if i == 0 {
            return;
        }
        let nbr = i;
        let new_stats = malloc(nbr * 16) as *mut u8;
        if new_stats.is_null() {
            return;
        }
        memcpy(new_stats.cast::<c_void>(), file_stats, nbr * 16);
        qsort(new_stats.cast::<c_void>(), nbr, 16, sorfile_stat_ts_impl);
        let mut file_nbr: u32 = 0;
        for j in 0..nbr {
            let slot = new_stats.add(j * 16);
            let rec = rd_i32(slot, FS_RECOVERED) as u32;
            let nrec = rd_i32(slot, FS_NOT_RECOVERED) as u32;
            if rec + nrec > 0 {
                file_nbr += rec;
                let hint = get_ptr(slot, FS_HINT);
                let ext_ptr = if hint == 0 {
                    c"".as_ptr()
                } else {
                    let e = get_ptr(hint as *const u8, FH_EXTENSION);
                    if e == 0 { c"".as_ptr() } else { e as *const c_char }
                };
                log_info(
                    8,
                    c"%s: %u/%u recovered\n".as_ptr(),
                    ext_ptr,
                    rec,
                    rec + nrec,
                );
            }
        }
        libc_free(new_stats.cast::<c_void>());
        if file_nbr != 1 {
            log_info(8, c"Total: %u files found\n\n".as_ptr(), file_nbr);
        } else {
            log_info(8, c"Total: %u file found\n\n".as_ptr(), file_nbr);
        }
    }
}
/// `new_whole_disk` (`src/photorec.c`).
/// # Safety (C ABI): disk valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn new_whole_disk_impl(disk: *const Disk) -> *mut Partition {
    // SAFETY: contrato C.
    unsafe {
        let arch = get_ptr(disk as *const u8, DISK_ARCH);
        let fake = partition_new(arch as *const c_void);
        if fake.is_null() {
            return std::ptr::null_mut();
        }
        let base = fake as *mut u8;
        w64(base, PART_OFFSET, 0);
        w64(base, PART_SIZE, r64(disk as *const u8, DISK_SIZE));
        strncpy(base.add(PART_FSNAME) as *mut c_char, c"Whole disk".as_ptr(), 127);
        fake
    }
}
/// `find_blocksize` (`src/photorec.c`).
/// # Safety (C ABI): list/offset validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn find_blocksize_impl(
    list_search_space: *const AllocData,
    default_blocksize: c_uint,
    offset_out: *mut u64,
) -> c_uint {
    // SAFETY: contrato C.
    unsafe {
        let mut blocksize: u32 = 128 * 512;
        *offset_out = 0;
        let head = (list_search_space as *const u8).add(AD_LIST_NEXT);
        if list_empty(head) {
            return default_blocksize;
        }
        let first_node = (head as *const usize).read_unaligned() as *const u8;
        let first = (first_node as usize - AD_LIST_NEXT) as *const u8;
        *offset_out = r64(first, AD_START) % blocksize as u64;
        loop {
            let mut run_again = false;
            let mut cur = (head as *const usize).read_unaligned() as *const u8;
            while cur != head {
                let node = (cur as usize - AD_LIST_NEXT) as *const u8;
                if get_ptr(node, AD_FILE_STAT) != 0 {
                    let st = r64(node, AD_START);
                    if st % blocksize as u64 != *offset_out && blocksize > default_blocksize {
                        blocksize >>= 1;
                        *offset_out = st % blocksize as u64;
                        run_again = true;
                    }
                }
                cur = (cur.add(0) as *const usize).read_unaligned() as *const u8;
            }
            if !run_again {
                break;
            }
        }
        blocksize
    }
}
/// `update_blocksize` (`src/photorec.c`).
/// # Safety (C ABI): list valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn update_blocksize_impl(
    blocksize: c_uint,
    list_search_space: *mut AllocData,
    offset: u64,
) {
    // SAFETY: contrato C.
    unsafe {
        let head = (list_search_space as *mut u8).add(AD_LIST_NEXT);
        let bs = blocksize as u64;
        let off_mod = offset % bs;
        log_info(8, c"blocksize=%u, offset=%u\n".as_ptr(), blocksize, off_mod as u32);
        // Align end of last range (round up)
        {
            let walker = (head.add(8) as *const usize).read_unaligned() as *mut u8;
            let cur = (walker as usize - AD_LIST_NEXT) as *mut u8;
            let cur_end = r64(cur, AD_END);
            let new_end = (cur_end + 1 - off_mod + bs - 1) / bs * bs + off_mod - 1;
            w64(cur, AD_END, new_end);
        }
        // Align start of each range (prev-safe)
        {
            let mut walker = (head.add(8) as *const usize).read_unaligned() as *mut u8;
            while walker != head {
                let prev_walker = (walker.add(8) as *const usize).read_unaligned() as *mut u8;
                let cur = (walker as usize - AD_LIST_NEXT) as *mut u8;
                let cur_start = r64(cur, AD_START);
                let aligned = (cur_start - off_mod + bs - 1) / bs * bs + off_mod;
                if cur_start != aligned {
                    let prev_node = (prev_walker as usize - AD_LIST_NEXT) as *mut u8;
                    // prev_search_space es el nodo anterior en la lista
                    // (td_list_entry(search_walker_prev)): search_walker_prev
                    // es el nodo-list previo, cuya base es prev_node.
                    let prev_end = if prev_walker == head {
                        // entrada = cabeza de la lista: td_list_entry daria
                        // la cabeza misma (list_search_space); su end es el
                        // ultimo nodo... en la C esto es UB-ish pero fiel:
                        // se lee el campo end de la cabeza (0 en la practica
                        // si la cabeza es el centinela con end sin usar).
                        r64(head as usize as *mut u8, AD_END - AD_LIST_NEXT)
                    } else {
                        r64(prev_node, AD_END)
                    };
                    if prev_end + 1 == cur_start && prev_walker != head {
                        w64(prev_node, AD_END, r64(cur, AD_END));
                        list_del(walker);
                        libc_free(cur.cast::<c_void>());
                    } else if prev_walker == head && prev_end + 1 == cur_start {
                        // cabeza como prev: merge imposible en la C real
                        // (la cabeza nunca es un alloc_data real con end
                        // util); se replica el comportamiento de la rama
                        // else: alinear start.
                        w64(cur, AD_START, aligned);
                        set_ptr(cur, AD_FILE_STAT, 0);
                        if r64(cur, AD_START) >= r64(cur, AD_END) {
                            list_del(walker);
                            libc_free(cur.cast::<c_void>());
                        }
                    } else {
                        w64(cur, AD_START, aligned);
                        set_ptr(cur, AD_FILE_STAT, 0);
                        if r64(cur, AD_START) >= r64(cur, AD_END) {
                            list_del(walker);
                            libc_free(cur.cast::<c_void>());
                        }
                    }
                }
                walker = prev_walker;
            }
        }
        // Align end of each range (truncate, prev-safe)
        {
            let mut walker = (head.add(8) as *const usize).read_unaligned() as *mut u8;
            while walker != head {
                let prev_walker = (walker.add(8) as *const usize).read_unaligned() as *mut u8;
                let cur = (walker as usize - AD_LIST_NEXT) as *mut u8;
                let cur_end = r64(cur, AD_END);
                let new_end = (cur_end + 1 - off_mod) / bs * bs + off_mod - 1;
                w64(cur, AD_END, new_end);
                if r64(cur, AD_START) >= r64(cur, AD_END) {
                    list_del(walker);
                    libc_free(cur.cast::<c_void>());
                }
                walker = prev_walker;
            }
        }
    }
}
unsafe fn file_block_free_impl(list_allocation: *mut AllocList) {
    // SAFETY: contrato C (file_block_free estatica).
    unsafe {
        let head = (list_allocation as *mut u8).add(AL_LIST_NEXT);
        let mut cur = (head as *const usize).read_unaligned() as *mut u8;
        while cur != head {
            let next = (cur.add(0) as *const usize).read_unaligned() as *mut u8;
            let node = (cur as usize - AL_LIST_NEXT) as *mut u8;
            header_ignored_cond_reset(r64(node, AL_START), r64(node, AL_END));
            *FREE_LIST_ALLOCATION_END.lock().unwrap() = r64(node, AL_END);
            list_del(cur);
            libc_free(node.cast::<c_void>());
            cur = next;
        }
    }
}
unsafe fn file_finish_aux_impl(file_recovery: *mut FileRecovery, params: *mut Params, paranoid: c_int) {
    // SAFETY: contrato C (file_finish_aux estatica).
    unsafe {
        let base = file_recovery as *mut u8;
        let pbase = params as *mut u8;
        let status = rd_i32(pbase, PP_STATUS);
        let file_stat = get_ptr(base, FR_FILE_STAT);
        let file_check = get_ptr(base, FR_FILE_CHECK);
        if status != port::STATUS_EXT2_ON_SAVE_EVERYTHING
            && status != port::STATUS_EXT2_OFF_SAVE_EVERYTHING
            && file_stat != 0
            && file_check != 0
            && paranoid > 0
        {
            let f: FileFn = std::mem::transmute(file_check);
            f(file_recovery);
        }
        let disk = get_ptr(pbase, PP_DISK) as *const u8;
        let mut fsize = r64(base, FR_FILE_SIZE);
        let dsize = r64(disk, DISK_SIZE);
        if fsize > dsize {
            fsize = dsize;
        }
        let dreal = r64(disk, DISK_REAL);
        if fsize > dreal {
            fsize = dreal;
        }
        w64(base, FR_FILE_SIZE, fsize);
        let min_fs = r64(base, FR_MIN_FILESIZE);
        if file_stat != 0 && fsize > 0 && fsize < min_fs {
            log_info(
                8,
                c"%s File too small ( %llu < %llu), reject it\n".as_ptr(),
                base.add(FR_FILENAME) as *const c_char,
                fsize,
                min_fs,
            );
            w64(base, FR_FILE_SIZE, 0);
            fsize = 0;
        }
        if fsize == 0 {
            if paranoid == 2 {
                return;
            }
            let handle = get_ptr(base, FR_HANDLE) as *mut c_void;
            if !handle.is_null() {
                fclose(handle);
            }
            set_ptr(base, FR_HANDLE, 0);
            unlink(base.add(FR_FILENAME) as *const c_char);
            return;
        }
        let handle = get_ptr(base, FR_HANDLE) as *mut c_void;
        fflush(handle);
        let fd = fileno(handle);
        if ftruncate(fd, fsize as i64) < 0 {
            log_critical(512, c"ftruncate failed.\n".as_ptr());
        }
        fclose(handle);
        set_ptr(base, FR_HANDLE, 0);
        let timev = r64(base, FR_TIME) as i64;
        if timev != 0 && timev != -1 {
            set_date(base.add(FR_FILENAME) as *const c_char, timev, timev);
        }
        let rename_fn = get_ptr(base, FR_FILE_RENAME);
        if rename_fn != 0 {
            let f: FileFn = std::mem::transmute(rename_fn);
            f(file_recovery);
        }
        let file_nbr = (pbase.add(PP_FILE_NBR) as *const u32).read_unaligned() + 1;
        wu32(pbase, PP_FILE_NBR, file_nbr);
        if file_nbr % port::MAX_FILES_PER_DIR == 0 {
            let dir_num = (pbase.add(PP_DIR_NUM) as *const u32).read_unaligned();
            let recup = (pbase.add(PP_RECUP_DIR) as *const *const c_char).read_unaligned();
            let next = photorec_mkdir_impl(recup, dir_num + 1);
            wu32(pbase, PP_DIR_NUM, next);
        }
        if status != port::STATUS_EXT2_ON_SAVE_EVERYTHING
            && status != port::STATUS_EXT2_OFF_SAVE_EVERYTHING
            && file_stat != 0
        {
            let rec = rd_i32(file_stat as *const u8, FS_RECOVERED);
            wi32(file_stat as *mut u8, FS_RECOVERED, rec + 1);
        }
    }
}
unsafe fn file_block_truncate_aux_impl(start: u64, end: u64, list_search_space: *mut AllocData) {
    // SAFETY: contrato C (file_block_truncate_aux estatica).
    unsafe {
        if start >= end {
            return;
        }
        let head = (list_search_space as *mut u8).add(AD_LIST_NEXT);
        let mut cur_node = (head as *const usize).read_unaligned() as *mut u8;
        while cur_node != head {
            let next_node = (cur_node.add(0) as *const usize).read_unaligned() as *mut u8;
            let tmp = (cur_node as usize - AD_LIST_NEXT) as *mut u8;
            if r64(tmp, AD_START) == end + 1 && get_ptr(tmp, AD_FILE_STAT) == 0 {
                w64(tmp, AD_START, start);
                return;
            }
            if r64(tmp, AD_END) + 1 == start {
                w64(tmp, AD_END, end);
                return;
            }
            if end < r64(tmp, AD_START) {
                let new_sp = malloc(48) as *mut u8;
                if new_sp.is_null() {
                    return;
                }
                w64(new_sp, AD_START, start);
                w64(new_sp, AD_END, end);
                set_ptr(new_sp, AD_FILE_STAT, 0);
                w64(new_sp, AD_DATA, 1);
                (new_sp.add(AD_LIST_PREV) as *mut usize).write_unaligned(new_sp.add(AD_LIST_NEXT) as usize);
                (new_sp.add(AD_LIST_NEXT) as *mut usize).write_unaligned(new_sp.add(AD_LIST_NEXT) as usize);
                // td_list_add(&new_sp->list, tmp->list.prev)
                let prev_node = (cur_node.add(8) as *const usize).read_unaligned() as *mut u8;
                list_add(new_sp.add(AD_LIST_NEXT), prev_node);
                return;
            }
            cur_node = next_node;
        }
        let new_sp = malloc(48) as *mut u8;
        if new_sp.is_null() {
            return;
        }
        w64(new_sp, AD_START, start);
        w64(new_sp, AD_END, end);
        set_ptr(new_sp, AD_FILE_STAT, 0);
        w64(new_sp, AD_DATA, 1);
        (new_sp.add(AD_LIST_PREV) as *mut usize).write_unaligned(new_sp.add(AD_LIST_NEXT) as usize);
        (new_sp.add(AD_LIST_NEXT) as *mut usize).write_unaligned(new_sp.add(AD_LIST_NEXT) as usize);
        list_add_tail(new_sp.add(AD_LIST_NEXT), head);
    }
}
unsafe fn file_block_truncate_zero_aux_impl(start: u64, end: u64, list_search_space: *mut AllocData, file_stat: usize) {
    // SAFETY: contrato C (file_block_truncate_zero_aux estatica).
    unsafe {
        if start >= end {
            return;
        }
        let head = (list_search_space as *mut u8).add(AD_LIST_NEXT);
        let mut cur_node = (head as *const usize).read_unaligned() as *mut u8;
        while cur_node != head {
            let tmp = (cur_node as usize - AD_LIST_NEXT) as *mut u8;
            if r64(tmp, AD_START) == end + 1 && get_ptr(tmp, AD_FILE_STAT) == 0 {
                w64(tmp, AD_START, start);
                set_ptr(tmp, AD_FILE_STAT, file_stat);
                return;
            }
            if end < r64(tmp, AD_START) {
                let new_sp = malloc(48) as *mut u8;
                if new_sp.is_null() {
                    return;
                }
                w64(new_sp, AD_START, start);
                w64(new_sp, AD_END, end);
                set_ptr(new_sp, AD_FILE_STAT, file_stat);
                w64(new_sp, AD_DATA, 1);
                (new_sp.add(AD_LIST_PREV) as *mut usize).write_unaligned(new_sp.add(AD_LIST_NEXT) as usize);
                (new_sp.add(AD_LIST_NEXT) as *mut usize).write_unaligned(new_sp.add(AD_LIST_NEXT) as usize);
                let prev_node = (cur_node.add(8) as *const usize).read_unaligned() as *mut u8;
                list_add(new_sp.add(AD_LIST_NEXT), prev_node);
                return;
            }
            cur_node = (cur_node.add(0) as *const usize).read_unaligned() as *mut u8;
        }
        let new_sp = malloc(48) as *mut u8;
        if new_sp.is_null() {
            return;
        }
        w64(new_sp, AD_START, start);
        w64(new_sp, AD_END, end);
        set_ptr(new_sp, AD_FILE_STAT, file_stat);
        w64(new_sp, AD_DATA, 1);
        (new_sp.add(AD_LIST_PREV) as *mut usize).write_unaligned(new_sp.add(AD_LIST_NEXT) as usize);
        (new_sp.add(AD_LIST_NEXT) as *mut usize).write_unaligned(new_sp.add(AD_LIST_NEXT) as usize);
        list_add_tail(new_sp.add(AD_LIST_NEXT), head);
    }
}
unsafe fn file_block_truncate_zero_impl(file_recovery: *const FileRecovery, list_search_space: *mut AllocData) {
    // SAFETY: contrato C (file_block_truncate_zero estatica).
    unsafe {
        let base = file_recovery as *const u8;
        let head = base.add(FR_LOCATION);
        let mut first = true;
        let mut cur = (head as *const usize).read_unaligned() as *mut u8;
        while (cur as usize) != (head as usize) {
            let next = (cur.add(0) as *const usize).read_unaligned() as *mut u8;
            let element = (cur as usize - AL_LIST_NEXT) as *mut u8;
            if first {
                file_block_truncate_zero_aux_impl(r64(element, AL_START), r64(element, AL_END), list_search_space, get_ptr(base, FR_FILE_STAT));
                first = false;
            } else {
                file_block_truncate_aux_impl(r64(element, AL_START), r64(element, AL_END), list_search_space);
            }
            list_del(cur);
            libc_free(element.cast::<c_void>());
            cur = next;
        }
    }
}
unsafe fn file_block_truncate_impl(
    file_recovery: *const FileRecovery,
    list_search_space: *mut AllocData,
    blocksize: c_uint,
) -> c_int {
    // SAFETY: contrato C (file_block_truncate estatica).
    unsafe {
        let base = file_recovery as *const u8;
        let head = base.add(FR_LOCATION);
        let mut size: u64 = 0;
        let mut file_truncated = 0;
        let file_size = r64(base, FR_FILE_SIZE);
        let mut cur = (head as *const usize).read_unaligned() as *mut u8;
        while (cur as usize) != (head as usize) {
            let next = (cur.add(0) as *const usize).read_unaligned() as *mut u8;
            let element = (cur as usize - AL_LIST_NEXT) as *mut u8;
            if size >= file_size {
                file_block_truncate_aux_impl(r64(element, AL_START), r64(element, AL_END), list_search_space);
                list_del(cur);
                libc_free(element.cast::<c_void>());
                file_truncated = 1;
            } else if rd_i32(element, AL_DATA) > 0 {
                let span = r64(element, AL_END) - r64(element, AL_START) + 1;
                if size + span > file_size {
                    let bs = blocksize as u64;
                    let diff = (file_size - size + bs - 1) / bs * bs;
                    file_block_truncate_aux_impl(r64(element, AL_START) + diff, r64(element, AL_END), list_search_space);
                    let new_end = r64(element, AL_START) + diff - 1;
                    w64(element, AL_END, new_end);
                    size = file_size;
                } else {
                    size += span;
                }
            }
            cur = next;
        }
        file_truncated
    }
}
/// `file_finish_bf` (`src/photorec.c`).
/// # Safety (C ABI): file_recovery/params/list validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_finish_bf_impl(
    file_recovery: *mut FileRecovery,
    params: *mut Params,
    list_search_space: *mut AllocData,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let base = file_recovery as *mut u8;
        if get_ptr(base, FR_FILE_STAT) == 0 {
            return 0;
        }
        if get_ptr(base, FR_HANDLE) != 0 {
            file_finish_aux_impl(file_recovery, params, 2);
        }
        if r64(base, FR_FILE_SIZE) == 0 {
            if r64(base, FR_OFFSET_ERROR) != 0 {
                return -1;
            }
            file_block_truncate_zero_impl(file_recovery, list_search_space);
            let handle = get_ptr(base, FR_HANDLE);
            if handle != 0 {
                fclose(handle as *mut c_void);
                unlink(base.add(FR_FILENAME) as *const c_char);
            }
            reset_file_recovery(file_recovery);
            return 0;
        }
        let blocksize = (params as *const u8).add(PP_BLOCKSIZE).cast::<u32>().read_unaligned();
        file_block_truncate_impl(file_recovery, list_search_space, blocksize);
        let sector = r64(get_ptr(params as *const u8, PP_DISK) as *const u8, DISK_SECTOR_SIZE);
        file_block_log_impl(file_recovery, sector as c_uint);
        xml_log_file_recovered(file_recovery);
        file_block_free_impl(base.add(FR_LOCATION) as *mut AllocList);
        1
    }
}
/// `file_recovery_aborted` (`src/photorec.c`).
/// # Safety (C ABI): file_recovery/params/list validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_recovery_aborted_impl(
    file_recovery: *mut FileRecovery,
    params: *mut Params,
    list_search_space: *mut AllocData,
) {
    // SAFETY: contrato C.
    unsafe {
        let base = file_recovery as *mut u8;
        if get_ptr(base, FR_FILE_STAT) == 0 {
            return;
        }
        let start = r64(base.add(FR_LOCATION), AD_START);
        w64(params as *mut u8, PP_OFFSET, start);
        let handle = get_ptr(base, FR_HANDLE);
        if handle != 0 {
            fclose(handle as *mut c_void);
            set_ptr(base, FR_HANDLE, 0);
            unlink(base.add(FR_FILENAME) as *const c_char);
        }
        file_block_truncate_zero_impl(file_recovery, list_search_space);
        reset_file_recovery(file_recovery);
    }
}
/// `file_finish2` (`src/photorec.c`).
/// # Safety (C ABI): file_recovery/params/list validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_finish2_impl(
    file_recovery: *mut FileRecovery,
    params: *mut Params,
    paranoid: c_int,
    list_search_space: *mut AllocData,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let base = file_recovery as *mut u8;
        if get_ptr(base, FR_FILE_STAT) == 0 {
            return port::PFSTATUS_BAD;
        }
        if get_ptr(base, FR_HANDLE) != 0 {
            file_finish_aux_impl(file_recovery, params, if paranoid == 0 { 0 } else { 1 });
        }
        if r64(base, FR_FILE_SIZE) == 0 {
            file_block_truncate_zero_impl(file_recovery, list_search_space);
            reset_file_recovery(file_recovery);
            return port::PFSTATUS_BAD;
        }
        let blocksize = (params as *const u8).add(PP_BLOCKSIZE).cast::<u32>().read_unaligned();
        let file_truncated = file_block_truncate_impl(file_recovery, list_search_space, blocksize);
        let sector = r64(get_ptr(params as *const u8, PP_DISK) as *const u8, DISK_SECTOR_SIZE);
        file_block_log_impl(file_recovery, sector as c_uint);
        xml_log_file_recovered(file_recovery);
        file_block_free_impl(base.add(FR_LOCATION) as *mut AllocList);
        reset_file_recovery(file_recovery);
        if file_truncated > 0 { port::PFSTATUS_OK_TRUNCATED } else { port::PFSTATUS_OK }
    }
}
/// `info_list_search_space` (`src/photorec.c`).
/// # Safety (C ABI): listas validas.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn info_list_search_space_impl(
    list_search_space: *const AllocData,
    current_search_space: *const AllocData,
    sector_size: c_uint,
    keep_corrupted_file: c_int,
    verbose: c_int,
) {
    // SAFETY: contrato C.
    unsafe {
        let head = (list_search_space as *const u8).add(AD_LIST_NEXT);
        let mut nbr_headers: u64 = 0;
        let mut sectors_unknown: u64 = 0;
        let ss = sector_size as u64;
        let mut cur = (head as *const usize).read_unaligned() as *const u8;
        while cur != head {
            let node = (cur as usize - AD_LIST_NEXT) as *const u8;
            let fs = get_ptr(node, AD_FILE_STAT);
            if fs != 0 {
                nbr_headers += 1;
                let v = rd_i32(fs as *const u8, FS_NOT_RECOVERED);
                wi32(fs as *mut u8, FS_NOT_RECOVERED, v + 1);
            }
            sectors_unknown += (r64(node, AD_END) - r64(node, AD_START) + ss - 1) / ss;
            if verbose > 0 {
                if node == current_search_space as *const u8 {
                    log_info(8, c"* ".as_ptr());
                }
                let ext: *const c_char = if fs != 0 {
                    let hint = get_ptr(fs as *const u8, FS_HINT);
                    if hint != 0 {
                        let e = get_ptr(hint as *const u8, FH_EXTENSION);
                        if e != 0 { e as *const c_char } else { c"".as_ptr() }
                    } else {
                        c"(null)".as_ptr()
                    }
                } else {
                    c"(null)".as_ptr()
                };
                log_info_nojson(
                    8,
                    c"%lu-%lu: %s\n".as_ptr(),
                    r64(node, AD_START) / ss,
                    r64(node, AD_END) / ss,
                    ext,
                );
            }
            cur = (cur.add(0) as *const usize).read_unaligned() as *const u8;
        }
        log_info(
            8,
            c"%llu sectors contain unknown data, %lu invalid files found %s.\n".as_ptr(),
            sectors_unknown,
            nbr_headers,
            if keep_corrupted_file > 0 { c"but saved".as_ptr() } else { c"and rejected".as_ptr() },
        );
    }
}
/// `free_search_space` (`src/photorec.c`).
/// # Safety (C ABI): list valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn free_search_space_impl(list_search_space: *mut AllocData) {
    // SAFETY: contrato C.
    unsafe {
        let head = (list_search_space as *mut u8).add(AD_LIST_NEXT);
        let mut cur = (head as *const usize).read_unaligned() as *mut u8;
        while cur != head {
            let next = (cur.add(0) as *const usize).read_unaligned() as *mut u8;
            list_del(cur);
            libc_free((cur as usize - AD_LIST_NEXT) as *mut c_void);
            cur = next;
        }
    }
}
/// `set_filename` (`src/photorec.c`).
/// # Safety (C ABI): file_recovery/params validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn set_filename_impl(file_recovery: *mut FileRecovery, params: *mut Params) {
    // SAFETY: contrato C.
    unsafe {
        let base = file_recovery as *mut u8;
        let pbase = params as *mut u8;
        let status = rd_i32(pbase, PP_STATUS);
        let broken = status == port::STATUS_EXT2_ON_SAVE_EVERYTHING || status == port::STATUS_EXT2_OFF_SAVE_EVERYTHING;
        let ext = get_ptr(base, FR_EXTENSION);
        let recup_dir = get_ptr(pbase, PP_RECUP_DIR) as *const c_char;
        let dir_num = (pbase.add(PP_DIR_NUM) as *const u32).read_unaligned();
        let partition = get_ptr(pbase, PP_PARTITION) as *const u8;
        let disk = get_ptr(pbase, PP_DISK) as *const u8;
        let sector = r64(disk, DISK_SECTOR_SIZE);
        let num = (r64(base.add(FR_LOCATION), AD_START) - r64(partition, PART_OFFSET)) / sector;
        let dst = base.add(FR_FILENAME) as *mut c_char;
        if ext == 0 || *(ext as *const u8) == 0 {
            snprintf(dst, 2047, c"%s.%u/%c%07lu".as_ptr(), recup_dir, dir_num, if broken { b'b' as c_int } else { b'f' as c_int }, num as u64);
        } else {
            snprintf(dst, 2047, c"%s.%u/%c%07lu.%s".as_ptr(), recup_dir, dir_num, if broken { b'b' as c_int } else { b'f' as c_int }, num as u64, ext as *const c_char);
        }
    }
}
unsafe fn set_search_start_aux_impl(
    new_current_search_space: *mut *mut AllocData,
    list_search_space: *mut AllocData,
    offset: u64,
) {
    // SAFETY: contrato C (set_search_start_aux estatica).
    unsafe {
        let head = (list_search_space as *mut u8).add(AD_LIST_NEXT);
        let mut cur = (head as *const usize).read_unaligned() as *mut u8;
        while cur != head {
            let node = (cur as usize - AD_LIST_NEXT) as *mut u8;
            if r64(node, AD_START) <= offset && offset <= r64(node, AD_END) {
                *new_current_search_space = node as *mut AllocData;
                return;
            }
            cur = (cur.add(0) as *const usize).read_unaligned() as *mut u8;
        }
        let first = (head as *const usize).read_unaligned() as *mut u8;
        *new_current_search_space = (first as usize - AD_LIST_NEXT) as *mut AllocData;
    }
}
/// `set_search_start` (`src/photorec.c`).
/// # Safety (C ABI): params/list validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn set_search_start_impl(
    params: *mut Params,
    new_current_search_space: *mut *mut AllocData,
    list_search_space: *mut AllocData,
) -> u64 {
    // SAFETY: contrato C.
    unsafe {
        let pbase = params as *mut u8;
        let mut offset = r64((*new_current_search_space) as *const u8, AD_START);
        let poff = r64(pbase, PP_OFFSET) as i64;
        if poff != -1 {
            offset = poff as u64;
            set_search_start_aux_impl(new_current_search_space, list_search_space, offset);
        } else {
            let cmd = pbase.add(PP_CMD_RUN) as *mut *mut c_char;
            if !cmd.is_null() && !(*cmd).is_null() && **cmd != 0 {
                offset = 0;
                skip_comma_in_command(cmd);
                while **cmd >= b'0' as c_char && **cmd <= b'9' as c_char {
                    offset = offset * 10 + (**cmd as u64) - ('0' as u64);
                    *cmd = (*cmd).add(1);
                }
                let sector = r64(get_ptr(pbase, PP_DISK) as *const u8, DISK_SECTOR_SIZE);
                offset *= sector;
                set_search_start_aux_impl(new_current_search_space, list_search_space, offset);
            }
        }
        offset
    }
}
unsafe fn params_reset_aux_impl(params: *mut Params) {
    // SAFETY: contrato C (params_reset_aux estatica).
    unsafe {
        let base = params as *mut u8;
        wu32(base, PP_FILE_NBR, 0);
        wi32(base, PP_STATUS, port::STATUS_FIND_OFFSET);
        let t = time(std::ptr::null_mut());
        w64(base, PP_REAL_START, t as u64);
        wu32(base, PP_DIR_NUM, 1);
        w64(base, PP_OFFSET, u64::MAX);
        if (base.add(PP_BLOCKSIZE) as *const u32).read_unaligned() == 0 {
            let sector = r64(get_ptr(base, PP_DISK) as *const u8, DISK_SECTOR_SIZE) as u32;
            wu32(base, PP_BLOCKSIZE, sector);
        }
    }
}
/// `params_reset` (`src/photorec.c`).
/// # Safety (C ABI): params/options validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn params_reset_impl(params: *mut Params, options: *const Options) {
    // SAFETY: contrato C.
    unsafe {
        let list_fmt = get_ptr(options as *const u8, PO_LIST_FILE_FORMAT);
        let stats = init_file_stats(list_fmt as *mut c_void);
        set_ptr(params as *mut u8, PP_FILE_STATS, stats as usize);
        params_reset_aux_impl(params);
    }
}
/// `status_to_name` (`src/photorec.c`).
/// # Safety (C ABI): puro.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn status_to_name_impl(status: c_int) -> *const c_char {
    match port::status_to_name(status) {
        "STATUS_UNFORMAT" => c"STATUS_UNFORMAT".as_ptr(),
        "STATUS_FIND_OFFSET" => c"STATUS_FIND_OFFSET".as_ptr(),
        "STATUS_EXT2_ON" => c"STATUS_EXT2_ON".as_ptr(),
        "STATUS_EXT2_ON_BF" => c"STATUS_EXT2_ON_BF".as_ptr(),
        "STATUS_EXT2_OFF" => c"STATUS_EXT2_OFF".as_ptr(),
        "STATUS_EXT2_OFF_BF" => c"STATUS_EXT2_OFF_BF".as_ptr(),
        "STATUS_EXT2_ON_SAVE_EVERYTHING" => c"STATUS_EXT2_ON_SAVE_EVERYTHING".as_ptr(),
        "STATUS_EXT2_OFF_SAVE_EVERYTHING" => c"STATUS_EXT2_OFF_SAVE_EVERYTHING".as_ptr(),
        _ => c"STATUS_QUIT".as_ptr(),
    }
}
/// `status_inc` (`src/photorec.c`).
/// # Safety (C ABI): params/options validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn status_inc_impl(params: *mut Params, options: *const Options) {
    // SAFETY: contrato C.
    unsafe {
        let base = params as *mut u8;
        let obase = options as *const u8;
        w64(base, PP_OFFSET, u64::MAX);
        let status = rd_i32(base, PP_STATUS);
        let mode_ext2 = rd_i32(obase, PO_MODE_EXT2);
        let paranoid = rd_i32(obase, PO_PARANOID);
        let keep = rd_i32(obase, PO_KEEP_CORRUPTED);
        let next = match status {
            port::STATUS_UNFORMAT => port::STATUS_FIND_OFFSET,
            port::STATUS_FIND_OFFSET => {
                wu32(base, PP_FILE_NBR, 0);
                if mode_ext2 > 0 { port::STATUS_EXT2_ON } else { port::STATUS_EXT2_OFF }
            }
            port::STATUS_EXT2_ON => {
                if paranoid > 1 {
                    port::STATUS_EXT2_ON_BF
                } else if paranoid == 1 && keep > 0 {
                    port::STATUS_EXT2_ON_SAVE_EVERYTHING
                } else {
                    port::STATUS_QUIT
                }
            }
            port::STATUS_EXT2_ON_BF => {
                if keep > 0 { port::STATUS_EXT2_ON_SAVE_EVERYTHING } else { port::STATUS_QUIT }
            }
            port::STATUS_EXT2_OFF => {
                if paranoid > 1 {
                    port::STATUS_EXT2_OFF_BF
                } else if paranoid == 1 && keep > 0 {
                    port::STATUS_EXT2_OFF_SAVE_EVERYTHING
                } else {
                    port::STATUS_QUIT
                }
            }
            port::STATUS_EXT2_OFF_BF => {
                if keep > 0 { port::STATUS_EXT2_OFF_SAVE_EVERYTHING } else { port::STATUS_QUIT }
            }
            _ => port::STATUS_QUIT,
        };
        wi32(base, PP_STATUS, next);
    }
}
/// `init_list_part` (`src/photorec.c`).
/// # Safety (C ABI): disk valido; options puede ser nulo.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_list_part_impl(disk: *mut Disk, options: *const Options) -> *mut ListPart {
    // SAFETY: contrato C.
    unsafe {
        let mut insert_error: c_int = 0;
        let verbose = if options.is_null() { 0 } else { rd_i32(options as *const u8, PO_VERBOSE) };
        let arch = get_ptr(disk as *const u8, DISK_ARCH);
        let read_fp = (arch as *const u8).add(ARCH_READ_PART).cast::<usize>().read_unaligned();
        let f: ReadPartFn = std::mem::transmute(read_fp);
        let mut list_part = f(disk, verbose, 0);
        let wd = new_whole_disk_impl(disk);
        list_part = insert_new_partition(list_part, wd, 0, &mut insert_error);
        if insert_error > 0 {
            libc_free(wd.cast::<c_void>());
        }
        list_part
    }
}
unsafe fn file_block_remove_from_sp_aux_impl(
    tmp: *mut AllocData,
    new_current_search_space: *mut *mut AllocData,
    offset: *mut u64,
    blocksize: c_uint,
) {
    // SAFETY: contrato C (file_block_remove_from_sp_aux estatica inline).
    unsafe {
        let tbase = tmp as *mut u8;
        if r64(tbase, AD_START) == *offset {
            w64(tbase, AD_START, r64(tbase, AD_START) + blocksize as u64);
            *offset += blocksize as u64;
            set_ptr(tbase, AD_FILE_STAT, 0);
            if r64(tbase, AD_START) <= r64(tbase, AD_END) {
                return;
            }
            *new_current_search_space = next_entry(tbase, AD_LIST_NEXT) as *mut AllocData;
            *offset = r64(*new_current_search_space as *const u8, AD_START);
            list_del(tbase.add(AD_LIST_NEXT));
            libc_free(tmp.cast::<c_void>());
            return;
        }
        if *offset + blocksize as u64 == r64(tbase, AD_END) + 1 {
            w64(tbase, AD_END, r64(tbase, AD_END) - blocksize as u64);
            *new_current_search_space = next_entry(tbase, AD_LIST_NEXT) as *mut AllocData;
            *offset = r64(*new_current_search_space as *const u8, AD_START);
            return;
        }
        let new_sp = malloc(48) as *mut u8;
        if new_sp.is_null() {
            return;
        }
        w64(new_sp, AD_START, *offset + blocksize as u64);
        w64(new_sp, AD_END, r64(tbase, AD_END));
        set_ptr(new_sp, AD_FILE_STAT, 0);
        w64(new_sp, AD_DATA, r64(tbase, AD_DATA));
        (new_sp.add(AD_LIST_PREV) as *mut usize).write_unaligned(new_sp.add(AD_LIST_NEXT) as usize);
        (new_sp.add(AD_LIST_NEXT) as *mut usize).write_unaligned(new_sp.add(AD_LIST_NEXT) as usize);
        w64(tbase, AD_END, *offset - 1);
        list_add(new_sp.add(AD_LIST_NEXT), tbase.add(AD_LIST_NEXT));
        *new_current_search_space = new_sp as *mut AllocData;
        *offset += blocksize as u64;
    }
}
unsafe fn file_block_remove_from_sp_impl(
    list_search_space: *mut AllocData,
    new_current_search_space: *mut *mut AllocData,
    offset: *mut u64,
    blocksize: c_uint,
) {
    // SAFETY: contrato C (file_block_remove_from_sp estatica inline).
    unsafe {
        let cur = (*new_current_search_space) as *mut u8;
        if !cur.is_null() {
            if r64(cur, AD_START) <= *offset && *offset + blocksize as u64 <= r64(cur, AD_END) + 1 {
                file_block_remove_from_sp_aux_impl(cur as *mut AllocData, new_current_search_space, offset, blocksize);
                return;
            }
        }
        let head = (list_search_space as *mut u8).add(AD_LIST_NEXT);
        let mut node = (head as *const usize).read_unaligned() as *mut u8;
        while node != head {
            let tmp = (node as usize - AD_LIST_NEXT) as *mut u8;
            if r64(tmp, AD_START) <= *offset && *offset + blocksize as u64 <= r64(tmp, AD_END) + 1 {
                file_block_remove_from_sp_aux_impl(tmp as *mut AllocData, new_current_search_space, offset, blocksize);
                return;
            }
            node = (node.add(0) as *const usize).read_unaligned() as *mut u8;
        }
        log_critical(
            512,
            c"file_block_remove_from_sp(list_search_space, alloc_data_t **new_current_search_space, uint64_t *offset, const unsigned int blocksize) failed\n".as_ptr(),
        );
        log_flush();
        exit(1);
    }
}
unsafe fn file_block_add_to_file_impl(list: *mut AllocList, offset: u64, blocksize: u64, data: c_uint) {
    // SAFETY: contrato C (file_block_add_to_file estatica inline).
    unsafe {
        let head = (list as *mut u8).add(AL_LIST_NEXT);
        if !list_empty(head) {
            let last_node = (head.add(8) as *const usize).read_unaligned() as *mut u8;
            let prev = (last_node as usize - AL_LIST_NEXT) as *mut u8;
            if r64(prev, AL_END) + 1 == offset && rd_i32(prev, AL_DATA) as u32 == data {
                w64(prev, AL_END, offset + blocksize - 1);
                return;
            }
        }
        let new_list = malloc(40) as *mut u8;
        if new_list.is_null() {
            return;
        }
        w64(new_list, AL_START, offset);
        w64(new_list, AL_END, offset + blocksize - 1);
        wi32(new_list, AL_DATA, data as i32);
        list_add_tail(new_list.add(AL_LIST_NEXT), head);
    }
}
/// `file_block_append` (`src/photorec.c`).
/// # Safety (C ABI): file_recovery/listas/offset validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_block_append_impl(
    file_recovery: *mut FileRecovery,
    list_search_space: *mut AllocData,
    new_current_search_space: *mut *mut AllocData,
    offset: *mut u64,
    blocksize: c_uint,
    data: c_uint,
) {
    // SAFETY: contrato C.
    unsafe {
        let list = (file_recovery as *mut u8).add(FR_LOCATION) as *mut AllocList;
        // location no es un alloc_list_t completo: su campo list esta en
        // FR_LOCATION+0.. simetrico a alloc_list (list@0,start@16... en
        // la estructura location de file_recovery_t el layout es el de
        // alloc_list_t embebido: list@2048, start@2064? -- verificado en
        // el harness contra la C con offsets reales.
        file_block_add_to_file_impl(list, *offset, blocksize as u64, data);
        file_block_remove_from_sp_impl(list_search_space, new_current_search_space, offset, blocksize);
    }
}
unsafe fn file_offset_end_impl(file_recovery: *const FileRecovery) -> u64 {
    // SAFETY: contrato C (file_offset_end estatica).
    unsafe {
        let base = file_recovery as *const u8;
        let head = base.add(FR_LOCATION);
        let last = (head.add(AL_LIST_PREV) as *const usize).read_unaligned() as *const u8;
        let element = (last as usize - AL_LIST_NEXT) as *const u8;
        r64(element, AL_END)
    }
}
unsafe fn file_block_move_impl(
    file_recovery: *const FileRecovery,
    list_search_space: *mut AllocData,
    new_current_search_space: *mut *mut AllocData,
    offset: *mut u64,
) {
    // SAFETY: contrato C (file_block_move estatica).
    unsafe {
        let end = file_offset_end_impl(file_recovery);
        let head = (list_search_space as *mut u8).add(AD_LIST_NEXT);
        let mut cur = (head as *const usize).read_unaligned() as *mut u8;
        while cur != head {
            let node = (cur as usize - AD_LIST_NEXT) as *mut u8;
            if r64(node, AD_START) > end {
                *new_current_search_space = node as *mut AllocData;
                *offset = r64(node, AD_START);
                return;
            }
            cur = (cur.add(0) as *const usize).read_unaligned() as *mut u8;
        }
        *new_current_search_space = list_search_space;
    }
}
/// `file_block_truncate_and_move` (`src/photorec.c`).
/// # Safety (C ABI): file_recovery/list/buffer validos (buffer >= 2*blocksize).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_block_truncate_and_move_impl(
    file_recovery: *mut FileRecovery,
    list_search_space: *mut AllocData,
    blocksize: c_uint,
    new_current_search_space: *mut *mut AllocData,
    offset: *mut u64,
    buffer: *mut u8,
) {
    // SAFETY: contrato C.
    unsafe {
        file_block_truncate_impl(file_recovery, list_search_space, blocksize);
        file_block_move_impl(file_recovery, list_search_space, new_current_search_space, offset);
        let base = file_recovery as *mut u8;
        let fsize = r64(base, FR_FILE_SIZE);
        if r64(base, FR_OFFSET_OK) > fsize {
            w64(base, FR_OFFSET_OK, fsize);
        }
        if r64(base, FR_OFFSET_ERROR) > fsize {
            w64(base, FR_OFFSET_ERROR, 0);
        }
        w64(base, FR_CALCULATED, 0);
        let data_check = get_ptr(base, FR_DATA_CHECK);
        let handle = get_ptr(base, FR_HANDLE) as *mut c_void;
        if data_check != 0 {
            let f: unsafe extern "C" fn(*const u8, c_uint, *mut FileRecovery) -> c_int = std::mem::transmute(data_check);
            let bs = blocksize as u64;
            let block_buffer = buffer.add(blocksize as usize);
            if my_fseek(handle, 0, 0) < 0 {
                return;
            }
            let mut i: u64 = 0;
            while i < fsize {
                if fread(block_buffer as *mut c_void, blocksize as usize, 1, handle) != 1 {
                    return;
                }
                f(buffer, (2 * blocksize) as c_uint, file_recovery);
                if get_ptr(base, FR_DATA_CHECK) == 0 {
                    return;
                }
                memcpy(buffer.cast::<c_void>(), block_buffer as *const c_void, blocksize as usize);
                i += bs;
            }
        } else if my_fseek(handle, fsize as i64, 0) < 0 {
            return;
        }
    }
}

// Getters para el harness shadow.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_block_log() -> unsafe extern "C" fn(*const FileRecovery, c_uint) {
    file_block_log_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_del_search_space() -> unsafe extern "C" fn(*mut AllocData, u64, u64) {
    del_search_space_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_init_search_space() -> unsafe extern "C" fn(*mut AllocData, *const Disk, *const Partition) {
    init_search_space_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_free_list_search_space() -> unsafe extern "C" fn(*mut AllocData) {
    free_list_search_space_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_photorec_mkdir() -> unsafe extern "C" fn(*const c_char, c_uint) -> c_uint {
    photorec_mkdir_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_get_prev_file_header() -> unsafe extern "C" fn(*const AllocData, *mut *mut AllocData, *mut u64) -> c_int {
    get_prev_file_header_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_forget() -> unsafe extern "C" fn(*const AllocData, *mut AllocData) {
    forget_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_remove_used_space() -> unsafe extern "C" fn(*mut Disk, *const Partition, *mut AllocData) -> c_uint {
    remove_used_space_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_update_stats() -> unsafe extern "C" fn(*mut c_void, *mut AllocData) {
    update_stats_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_write_stats_log() -> unsafe extern "C" fn(*const c_void) {
    write_stats_log_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_sorfile_stat_ts() -> unsafe extern "C" fn(*const c_void, *const c_void) -> c_int {
    sorfile_stat_ts_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_new_whole_disk() -> unsafe extern "C" fn(*const Disk) -> *mut Partition {
    new_whole_disk_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_find_blocksize() -> unsafe extern "C" fn(*const AllocData, c_uint, *mut u64) -> c_uint {
    find_blocksize_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_update_blocksize() -> unsafe extern "C" fn(c_uint, *mut AllocData, u64) {
    update_blocksize_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_finish_bf() -> unsafe extern "C" fn(*mut FileRecovery, *mut Params, *mut AllocData) -> c_int {
    file_finish_bf_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_recovery_aborted() -> unsafe extern "C" fn(*mut FileRecovery, *mut Params, *mut AllocData) {
    file_recovery_aborted_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_finish2() -> unsafe extern "C" fn(*mut FileRecovery, *mut Params, c_int, *mut AllocData) -> c_int {
    file_finish2_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_info_list_search_space() -> unsafe extern "C" fn(*const AllocData, *const AllocData, c_uint, c_int, c_int) {
    info_list_search_space_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_free_search_space() -> unsafe extern "C" fn(*mut AllocData) {
    free_search_space_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_set_filename() -> unsafe extern "C" fn(*mut FileRecovery, *mut Params) {
    set_filename_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_set_search_start() -> unsafe extern "C" fn(*mut Params, *mut *mut AllocData, *mut AllocData) -> u64 {
    set_search_start_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_params_reset() -> unsafe extern "C" fn(*mut Params, *const Options) {
    params_reset_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_status_to_name() -> unsafe extern "C" fn(c_int) -> *const c_char {
    status_to_name_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_status_inc() -> unsafe extern "C" fn(*mut Params, *const Options) {
    status_inc_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_init_list_part() -> unsafe extern "C" fn(*mut Disk, *const Options) -> *mut ListPart {
    init_list_part_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_block_append() -> unsafe extern "C" fn(*mut FileRecovery, *mut AllocData, *mut *mut AllocData, *mut u64, c_uint, c_uint) {
    file_block_append_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_block_truncate_and_move() -> unsafe extern "C" fn(*mut FileRecovery, *mut AllocData, c_uint, *mut *mut AllocData, *mut u64, *mut u8) {
    file_block_truncate_and_move_impl
}
