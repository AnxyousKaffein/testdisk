//! C ABI de `phbf.c` (build sin ncurses), escrita a mano
//! (mismo patron que `batch135-rs`). Todo el `unsafe`
//! vive en este fichero; `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Disk = c_void;
pub type Partition = c_void;
pub type Params = c_void;
pub type Options = c_void;
pub type AllocData = c_void;
pub type FileRecovery = c_void;

const DISK_PREAD_FN: usize = 336;
const DISK_SECTOR_SIZE: usize = 472;
const PP_DISK: usize = 16;
const PP_PARTITION: usize = 24;
const PP_BLOCKSIZE: usize = 36;
const PP_PASS: usize = 40;
const PP_FILE_NBR: usize = 68;
const PO_VERBOSE: usize = 20;
const PART_OFFSET: usize = 384;
const PART_SIZE: usize = 392;
const FR_FILENAME: usize = 0;
const FR_LOCATION: usize = 2048;
const FR_FILE_STAT: usize = 2088;
const FR_HANDLE: usize = 2096;
const FR_FILE_SIZE: usize = 2112;
const FR_EXTENSION: usize = 2120;
const FR_OFFSET_OK: usize = 2136;
const FR_OFFSET_ERROR: usize = 2144;
const FR_EXTRA: usize = 2152;
const FR_CALC_SIZE: usize = 2160;
const FR_DATA_CHECK: usize = 2168;
const FR_FILE_CHECK: usize = 2176;
const FR_CHECKPOINT_OFFSET: usize = 2192;
const FR_CHECKPOINT_STATUS: usize = 2200;
const FR_BLOCKSIZE: usize = 2204;
const FR_FLAGS: usize = 2208;
const AD_LIST_NEXT: usize = 0;
const AD_LIST_PREV: usize = 8;
const AD_START: usize = 16;
const AD_END: usize = 24;
const AD_FILE_STAT: usize = 32;
const AD_DATA: usize = 40;
const AL_LIST_NEXT: usize = 0;
const AL_START: usize = 16;
const AL_END: usize = 24;
const AL_DATA: usize = 32;
const FS_HINT: usize = 8;
const FH_EXTENSION: usize = 0;
const FH_DESCRIPTION: usize = 8;
const FH_MAX_FILESIZE: usize = 16;
const FH_RECOVER: usize = 24;
const FC_VALUE: usize = 16;
const FC_LENGTH: usize = 24;
const FC_OFFSET: usize = 28;
const FC_HEADER_CHECK: usize = 32;
const FC_FILE_STAT: usize = 40;
const FCL_FILE_CHECKS: usize = 0;
const FCL_LIST: usize = 12288;
const FCL_OFFSET_FIELD: usize = 12304;
static mut PREVIOUS_TIME_BF: i64 = 0;

type HeaderCheckFn = unsafe extern "C" fn(
    *const u8,
    c_uint,
    c_uint,
    *const FileRecovery,
    *mut FileRecovery,
) -> c_int;
type DataCheckFn = unsafe extern "C" fn(*const u8, c_uint, *mut FileRecovery) -> c_int;
type FileCheckFn = unsafe extern "C" fn(*mut FileRecovery);

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_info(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_error(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_critical(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_verbose(level: c_uint, fmt: *const c_char, ...);
    fn log_flush() -> c_int;
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn memset(s: *mut c_void, c: c_int, n: usize) -> *mut c_void;
    fn memcpy(dst: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> c_int;
    fn fopen(path: *const c_char, mode: *const c_char) -> *mut c_void;
    fn fclose(f: *mut c_void) -> c_int;
    fn fwrite(ptr: *const c_void, size: usize, n: usize, f: *mut c_void) -> usize;
    fn unlink(path: *const c_char) -> c_int;
    fn strerror(errnum: c_int) -> *mut c_char;
    fn __errno_location() -> *mut c_int;
    fn time(t: *mut i64) -> i64;
    fn my_fseek(f: *mut c_void, off: i64, whence: c_int) -> c_int;
    fn reset_file_recovery(fr: *mut FileRecovery);
    fn set_filename(fr: *mut FileRecovery, params: *mut Params);
    fn file_block_append(
        fr: *mut FileRecovery,
        l: *mut AllocData,
        curp: *mut *mut AllocData,
        offp: *mut u64,
        bs: c_uint,
        data: c_uint,
    );
    fn file_block_truncate_and_move(
        fr: *mut FileRecovery,
        l: *mut AllocData,
        bs: c_uint,
        curp: *mut *mut AllocData,
        offp: *mut u64,
        buf: *mut u8,
    );
    fn file_finish_bf(fr: *mut FileRecovery, params: *mut Params, l: *mut AllocData) -> c_int;
    fn file_finish2(fr: *mut FileRecovery, params: *mut Params, paranoid: c_int, l: *mut AllocData) -> c_int;
    fn info_list_search_space(
        l: *const AllocData,
        cur: *const AllocData,
        ss: c_uint,
        kcf: c_int,
        verbose: c_int,
    );
    static file_check_list: u8;
    static free_list_allocation_end: u64;
    static need_to_stop: c_int;
}

type PreadFn = unsafe extern "C" fn(*mut Disk, *mut c_void, c_uint, u64) -> c_int;

unsafe fn errno_val() -> c_int {
    // SAFETY: errno TLS.
    unsafe { *__errno_location() }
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
unsafe fn wptr(p: *mut u8, off: usize, v: usize) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut usize, v) }
}
unsafe fn list_next(node: *const u8) -> usize {
    // SAFETY: offsets medidos.
    unsafe { (node as *const usize).read_unaligned() }
}
unsafe fn list_prev(node: *const u8) -> usize {
    // SAFETY: offsets medidos.
    unsafe { (node.add(8) as *const usize).read_unaligned() }
}
unsafe fn td_first_entry(head: *const u8) -> usize {
    // SAFETY: lista circular td_list.
    unsafe { (head as *const usize).read_unaligned() }
}
unsafe fn td_last_entry(head: *const u8) -> usize {
    // SAFETY: lista circular td_list.
    unsafe { (head.add(8) as *const usize).read_unaligned() }
}
/// `get_next_header` inline de `pnext.h`.
unsafe fn get_next_header_impl(head: *mut AllocData, curp: *mut *mut AllocData, offp: *mut u64) {
    // SAFETY: contrato C (pnext.h inline).
    unsafe {
        if *curp as usize != head as usize {
            let nxt = list_next(*curp as *const u8);
            *curp = nxt as *mut AllocData;
        }
        let start = r64((*curp) as *const u8, AD_START);
        *offp = start;
    }
}
/// `get_next_sector` inline de `pnext.h`.
unsafe fn get_next_sector_impl(
    head: *const AllocData,
    curp: *mut *mut AllocData,
    offp: *mut u64,
    blocksize: c_uint,
) {
    // SAFETY: contrato C (pnext.h inline).
    unsafe {
        if *curp as usize == head as usize {
            return;
        }
        let cur_off = *offp;
        let end = r64((*curp) as *const u8, AD_END);
        if cur_off + blocksize as u64 <= end {
            *offp = cur_off + blocksize as u64;
        } else {
            get_next_header_impl(head as *mut AllocData, curp, offp);
        }
    }
}
unsafe fn file_recovery_cpy_impl(dst: *mut u8, src: *const u8) {
    // SAFETY: contrato C (memcpy + self-links).
    unsafe {
        memcpy(dst.cast::<c_void>(), src.cast::<c_void>(), port::FILE_RECOVERY_SIZE);
        let loc = dst.add(FR_LOCATION);
        wptr(loc, 8, loc as usize);
        wptr(loc, 0, loc as usize);
    }
}
unsafe fn next_file_impl(search_walker: usize, head: usize) -> usize {
    // SAFETY: contrato C (next_file estatica).
    unsafe {
        let mut tmp = list_next(search_walker as *const u8);
        while tmp != head {
            let tmp_b = tmp as *const u8;
            let fs = rptr(tmp_b, AD_FILE_STAT);
            if fs != 0 {
                let hint = rptr(fs as *const u8, FS_HINT);
                if hint != 0 {
                    return tmp;
                }
            }
            tmp = list_next(tmp_b);
        }
        search_walker
    }
}
unsafe fn get_offset_next_file_impl(search_walker: usize, head: usize) -> u64 {
    // SAFETY: contrato C (get_offset_next_file estatica).
    unsafe {
        let mut tmp = list_next(search_walker as *const u8);
        while tmp != head {
            let tmp_b = tmp as *const u8;
            let fs = rptr(tmp_b, AD_FILE_STAT);
            if fs != 0 {
                let hint = rptr(fs as *const u8, FS_HINT);
                if hint != 0 {
                    return r64(tmp_b, AD_START);
                }
            }
            tmp = list_next(tmp_b);
        }
        0
    }
}
unsafe fn photorec_bf_pad_impl(
    params: *mut Params,
    file_recovery: *mut FileRecovery,
    list_search_space: *mut AllocData,
    phase: c_int,
    file_offset: u64,
    current_search_space: *mut *mut AllocData,
    offset: *mut u64,
    buffer: *mut u8,
    block_buffer: *mut u8,
) -> i32 {
    // SAFETY: contrato C (photorec_bf_pad estatica).
    unsafe {
        let params_b = params as *const u8;
        let disk = rptr(params_b, PP_DISK) as *mut Disk;
        let blocksize = r32(params_b, PP_BLOCKSIZE);
        let fr_b = file_recovery as *mut u8;
        w64(fr_b, FR_OFFSET_ERROR, file_offset);
        loop {
            let mut nbr: u32 = 0;
            let offset_error_tmp = r64(fr_b, FR_OFFSET_ERROR);
            let handle = rptr(fr_b, FR_HANDLE) as *mut c_void;
            if my_fseek(handle, r64(fr_b, FR_FILE_SIZE) as i64, 0) < 0 {
                return port::BF_ENOENT;
            }
            let data_check = rptr(fr_b, FR_DATA_CHECK) as usize;
            if data_check != 0 {
                let dc: DataCheckFn = std::mem::transmute(data_check as *const c_void);
                let mut stop = false;
                memset(buffer.cast::<c_void>(), 0, blocksize as usize);
                while (*current_search_space) as usize != list_search_space as usize
                    && !stop
                    && r64(fr_b, FR_FILE_SIZE) < r64(fr_b, FR_OFFSET_ERROR) + 1000 * blocksize as u64
                {
                    let cur = (*current_search_space) as *const u8;
                    let cur_start = r64(cur, AD_START);
                    let cur_fs = rptr(cur, AD_FILE_STAT);
                    let mut cur_hint: usize = 0;
                    if cur_fs != 0 {
                        cur_hint = rptr(cur_fs as *const u8, FS_HINT);
                    }
                    let skip = (cur_start != *offset && phase != 1)
                        || cur_fs == 0
                        || cur_hint == 0;
                    if skip {
                        disk_pread(disk, block_buffer.cast::<c_void>(), blocksize as usize, *offset);
                        if dc(buffer, 2 * blocksize, file_recovery) != 1 {
                            stop = true;
                        }
                        if fwrite(block_buffer.cast::<c_void>(), 1, blocksize as usize, handle) != blocksize as usize {
                            log_critical(512, c"Cannot write to file %s: %s\n".as_ptr(),
                                fr_b.add(FR_FILENAME) as *const c_char, strerror(errno_val()));
                            fclose(handle);
                            wptr(fr_b, FR_HANDLE, 0);
                            return port::BF_ENOSPC;
                        }
                        file_block_append(file_recovery, list_search_space, current_search_space, offset, blocksize, 1);
                        w64(fr_b, FR_FILE_SIZE, r64(fr_b, FR_FILE_SIZE) + blocksize as u64);
                        nbr += 1;
                        memcpy(buffer.cast::<c_void>(), block_buffer.cast::<c_void>(), blocksize as usize);
                    } else {
                        get_next_sector_impl(list_search_space, current_search_space, offset, blocksize);
                    }
                }
            } else {
                while (*current_search_space) as usize != list_search_space as usize
                    && r64(fr_b, FR_FILE_SIZE) < r64(fr_b, FR_OFFSET_ERROR) + 100 * blocksize as u64
                {
                    let cur = (*current_search_space) as *const u8;
                    let cur_start = r64(cur, AD_START);
                    let cur_fs = rptr(cur, AD_FILE_STAT);
                    let mut cur_hint: usize = 0;
                    if cur_fs != 0 {
                        cur_hint = rptr(cur_fs as *const u8, FS_HINT);
                    }
                    let skip = cur_start != *offset || cur_fs == 0 || cur_hint == 0;
                    if skip {
                        disk_pread(disk, block_buffer.cast::<c_void>(), blocksize as usize, *offset);
                        if fwrite(block_buffer.cast::<c_void>(), 1, blocksize as usize, handle) != blocksize as usize {
                            log_critical(512, c"Cannot write to file %s: %s\n".as_ptr(),
                                fr_b.add(FR_FILENAME) as *const c_char, strerror(errno_val()));
                            fclose(handle);
                            wptr(fr_b, FR_HANDLE, 0);
                            return port::BF_ENOSPC;
                        }
                        file_block_append(file_recovery, list_search_space, current_search_space, offset, blocksize, 1);
                        w64(fr_b, FR_FILE_SIZE, r64(fr_b, FR_FILE_SIZE) + blocksize as u64);
                        nbr += 1;
                    } else {
                        get_next_sector_impl(list_search_space, current_search_space, offset, blocksize);
                    }
                }
            }
            let file_size_backup = r64(fr_b, FR_FILE_SIZE);
            w32(fr_b, FR_FLAGS, 1);
            w64(fr_b, FR_OFFSET_ERROR, 0);
            w64(fr_b, FR_OFFSET_OK, 0);
            w64(fr_b, FR_CALC_SIZE, 0);
            let fc = rptr(fr_b, FR_FILE_CHECK) as usize;
            if fc != 0 {
                let fcf: FileCheckFn = std::mem::transmute(fc as *const c_void);
                fcf(file_recovery);
            }
            w64(fr_b, FR_FILE_SIZE, file_size_backup);
            let cur_err = r64(fr_b, FR_OFFSET_ERROR);
            if !port::pad_continues(cur_err, offset_error_tmp, nbr, blocksize) {
                break;
            }
        }
        if r64(fr_b, FR_OFFSET_ERROR) == 0 {
            file_finish_bf(file_recovery, params, list_search_space);
            return port::BF_OK;
        }
        if port::frag_found(r64(fr_b, FR_OFFSET_ERROR), file_offset, blocksize) {
            return port::BF_FRAG_FOUND;
        }
        port::BF_ENOENT
    }
}
unsafe fn photorec_bf_frag_fast_impl(
    params: *mut Params,
    file_recovery: *mut FileRecovery,
    list_search_space: *mut AllocData,
    start_search_space: *mut AllocData,
    phase: c_int,
    current_search_space: *mut *mut AllocData,
    offset: *mut u64,
    buffer: *mut u8,
    block_buffer: *mut u8,
    frag: c_uint,
) -> i32 {
    // SAFETY: contrato C (photorec_bf_frag_fast estatica).
    unsafe {
        let params_b = params as *const u8;
        let disk = rptr(params_b, PP_DISK) as *mut Disk;
        let blocksize = r32(params_b, PP_BLOCKSIZE);
        let fr_b = file_recovery as *mut u8;
        let original_offset_error = r64(fr_b, FR_OFFSET_ERROR);
        let original_offset_ok = r64(fr_b, FR_OFFSET_OK);
        let blocs_to_skip = (r64(fr_b, FR_EXTRA) / blocksize as u64) as u32;
        log_info(8, c"photorec_bf_frag_fast %s, original_offset_ok=%llu, original_offset_error=%llu, blocs_to_skip=%u, extra=%llu\n".as_ptr(),
            fr_b.add(FR_FILENAME) as *const c_char,
            original_offset_ok, original_offset_error, blocs_to_skip, r64(fr_b, FR_EXTRA));
        w64(fr_b, FR_EXTRA, 0);
        for i in 0..blocs_to_skip {
            *current_search_space = start_search_space;
            *offset = r64(start_search_space as *const u8, AD_START);
            w32(fr_b, FR_CHECKPOINT_STATUS, 0);
            let base_ok = original_offset_ok / blocksize as u64 * blocksize as u64;
            w64(fr_b, FR_CHECKPOINT_OFFSET, base_ok);
            w64(fr_b, FR_CALC_SIZE, 0);
            w64(fr_b, FR_FILE_SIZE, base_ok);
            file_block_truncate_and_move(file_recovery, list_search_space, blocksize, current_search_space, offset, buffer);
            for _j in 0..i {
                get_next_sector_impl(list_search_space, current_search_space, offset, blocksize);
            }
            let mut j = i;
            let k_end = original_offset_error / blocksize as u64;
            let mut k = original_offset_ok / blocksize as u64 + 1;
            while k < k_end {
                disk_pread(disk, block_buffer.cast::<c_void>(), blocksize as usize, *offset);
                let dc = rptr(fr_b, FR_DATA_CHECK) as usize;
                if dc != 0 {
                    let dcf: DataCheckFn = std::mem::transmute(dc as *const c_void);
                    let _ = dcf(buffer, 2 * blocksize, file_recovery);
                }
                let handle = rptr(fr_b, FR_HANDLE) as *mut c_void;
                if fwrite(block_buffer.cast::<c_void>(), 1, blocksize as usize, handle) != blocksize as usize {
                    log_critical(512, c"Cannot write to file %s: %s\n".as_ptr(),
                        fr_b.add(FR_FILENAME) as *const c_char, strerror(errno_val()));
                    fclose(handle);
                    wptr(fr_b, FR_HANDLE, 0);
                    return port::BF_ENOSPC;
                }
                file_block_append(file_recovery, list_search_space, current_search_space, offset, blocksize, 1);
                w64(fr_b, FR_FILE_SIZE, r64(fr_b, FR_FILE_SIZE) + blocksize as u64);
                memcpy(buffer.cast::<c_void>(), block_buffer.cast::<c_void>(), blocksize as usize);
                k += 1;
            }
            while j < blocs_to_skip {
                get_next_sector_impl(list_search_space, current_search_space, offset, blocksize);
                j += 1;
            }
            let mut res = photorec_bf_pad_impl(params, file_recovery, list_search_space, phase, r64(fr_b, FR_OFFSET_ERROR), current_search_space, offset, buffer, block_buffer);
            if res == port::BF_FRAG_FOUND {
                if frag > 5 {
                    return port::BF_ENOENT;
                }
                res = photorec_bf_frag_impl(params, file_recovery, list_search_space, start_search_space, phase, current_search_space, offset, buffer, block_buffer, frag + 1);
            }
            match res {
                port::BF_OK | port::BF_STOP | port::BF_EACCES | port::BF_ENOSPC => return res,
                port::BF_EOF | port::BF_ERANGE => return port::BF_ENOENT,
                _ => continue,
            }
        }
        port::BF_ENOENT
    }
}
unsafe fn photorec_bf_frag_impl(
    params: *mut Params,
    file_recovery: *mut FileRecovery,
    list_search_space: *mut AllocData,
    start_search_space: *mut AllocData,
    phase: c_int,
    current_search_space: *mut *mut AllocData,
    offset: *mut u64,
    buffer: *mut u8,
    block_buffer: *mut u8,
    frag: c_uint,
) -> i32 {
    // SAFETY: contrato C (photorec_bf_frag estatica).
    unsafe {
        let params_b = params as *const u8;
        let blocksize = r32(params_b, PP_BLOCKSIZE);
        let bs = blocksize as u64;
        let fr_b = file_recovery as *mut u8;
        let original_offset_error = r64(fr_b, FR_OFFSET_ERROR);
        if r64(fr_b, FR_EXTRA) > 0
            && original_offset_error / bs > r64(fr_b, FR_OFFSET_OK) / bs
            && r64(fr_b, FR_OFFSET_OK) > 0
        {
            let res = photorec_bf_frag_fast_impl(params, file_recovery, list_search_space, start_search_space, phase, current_search_space, offset, buffer, block_buffer, frag);
            if res != port::BF_ENOENT {
                return res;
            }
        }
        log_info(8, c"photorec_bf_frag %s, original_offset_ok=%llu, original_offset_error=%llu, blocs_to_skip=%llu\n".as_ptr(),
            fr_b.add(FR_FILENAME) as *const c_char,
            r64(fr_b, FR_OFFSET_OK), original_offset_error, r64(fr_b, FR_EXTRA));
        let mut file_offset = original_offset_error / bs * bs;
        let mut backup = [0u8; port::FILE_RECOVERY_SIZE];
        let mut testbf: u64 = 0;
        while file_offset >= bs
            && (original_offset_error <= file_offset + 6 * 512 || original_offset_error < file_offset + 2 * bs)
        {
            w32(fr_b, FR_CHECKPOINT_STATUS, 0);
            w64(fr_b, FR_CHECKPOINT_OFFSET, file_offset);
            w64(fr_b, FR_FILE_SIZE, file_offset);
            file_block_truncate_and_move(file_recovery, list_search_space, blocksize, current_search_space, offset, buffer);
            // extrablock_offset
            let loc_b = fr_b.add(FR_LOCATION);
            let mut extrablock_offset: u64 = 0;
            let empty = list_next(loc_b) == loc_b as usize;
            if !empty {
                let mut last_node = list_prev(loc_b);
                // last entry: prev of head
                let last_b = last_node as *const u8;
                extrablock_offset = r64(last_b, AL_END) / bs * bs;
                let _ = &mut last_node;
            }
            let mut extractblock_search_space = td_first_entry(list_search_space as *const u8) as *mut AllocData;
            while extractblock_search_space as usize != list_search_space as usize {
                let eb = extractblock_search_space as *const u8;
                let st = r64(eb, AD_START);
                let en = r64(eb, AD_END);
                if st <= extrablock_offset && extrablock_offset <= en {
                    break;
                }
                extractblock_search_space = list_next(eb) as *mut AllocData;
            }
            get_next_sector_impl(list_search_space, &mut extractblock_search_space, &mut extrablock_offset, blocksize);
            w64(fr_b, FR_OFFSET_ERROR, 0);
            memcpy(backup.as_mut_ptr().cast::<c_void>(), file_recovery.cast::<c_void>(), port::FILE_RECOVERY_SIZE);
            let mut blocs_to_skip: i32 = -2;
            while blocs_to_skip < 5000
                && (r64(fr_b, FR_OFFSET_ERROR) == 0
                    || (phase == 0 && (r64(fr_b, FR_OFFSET_ERROR) >= file_offset || blocs_to_skip < 16))
                    || (phase == 1 && (r64(fr_b, FR_OFFSET_ERROR) + bs >= file_offset || blocs_to_skip < 100))
                    || (phase == 2 && blocs_to_skip < 10))
            {
                memcpy(file_recovery.cast::<c_void>(), backup.as_ptr().cast::<c_void>(), port::FILE_RECOVERY_SIZE);
                *current_search_space = extractblock_search_space;
                *offset = extrablock_offset;
                file_block_truncate_and_move(file_recovery, list_search_space, blocksize, current_search_space, offset, buffer);
                {
                    let current_time = time(std::ptr::null_mut());
                    // previous_time estatico compartido (como en la C).
                    let prev = std::ptr::addr_of!(PREVIOUS_TIME_BF).read_volatile();
                    if current_time > prev {
                        std::ptr::addr_of_mut!(PREVIOUS_TIME_BF).write_volatile(current_time);
                        if need_to_stop != 0 {
                            w32(fr_b, FR_FLAGS, 0);
                            file_finish_bf(file_recovery, params, list_search_space);
                            log_info(8, c"photorec_bf_aux, user choose to stop\n".as_ptr());
                            return port::BF_STOP;
                        }
                    }
                }
                if blocs_to_skip < 0 {
                    let n = 2 + blocs_to_skip;
                    let mut ii = 0;
                    while ii < n {
                        get_next_header_impl(list_search_space, current_search_space, offset);
                        ii += 1;
                    }
                } else {
                    let mut ii = 0;
                    while ii < blocs_to_skip {
                        get_next_sector_impl(list_search_space, current_search_space, offset, blocksize);
                        if (*current_search_space) as usize == list_search_space as usize {
                            return port::BF_ENOENT;
                        }
                        ii += 1;
                    }
                }
                let mut res = photorec_bf_pad_impl(params, file_recovery, list_search_space, phase, file_offset, current_search_space, offset, buffer, block_buffer);
                if res == port::BF_FRAG_FOUND {
                    if frag > 5 {
                        return port::BF_ENOENT;
                    }
                    res = photorec_bf_frag_impl(params, file_recovery, list_search_space, start_search_space, phase, current_search_space, offset, buffer, block_buffer, frag + 1);
                    if res == port::BF_ERANGE {
                        return port::BF_ENOENT;
                    }
                    if res == port::BF_ENOENT {
                        return port::BF_ENOENT;
                    }
                }
                match res {
                    port::BF_OK | port::BF_STOP | port::BF_ENOSPC | port::BF_EACCES => return res,
                    port::BF_EOF => return port::BF_ENOENT,
                    _ => {}
                }
                blocs_to_skip += 1;
                testbf += 1;
            }
            let cur_err = r64(fr_b, FR_OFFSET_ERROR);
            if cur_err > 0 && cur_err < file_offset {
                return port::BF_ERANGE;
            }
            if file_offset < bs {
                break;
            }
            file_offset -= bs;
        }
        port::BF_ENOENT
    }
}
unsafe fn photorec_bf_aux_impl(
    params: *mut Params,
    file_recovery: *mut FileRecovery,
    list_search_space: *mut AllocData,
    phase: c_int,
) -> i32 {
    // SAFETY: contrato C (photorec_bf_aux estatica).
    unsafe {
        let params_b = params as *const u8;
        let blocksize = r32(params_b, PP_BLOCKSIZE);
        let fr_b = file_recovery as *mut u8;
        let buffer = malloc((2 * blocksize) as usize) as *mut u8;
        let block_buffer = buffer.add(blocksize as usize);
        let mut current_search_space: *mut AllocData = std::ptr::null_mut();
        let mut offset: u64 = 0;
        w64(fr_b, FR_FILE_SIZE, r64(fr_b, FR_OFFSET_ERROR) / blocksize as u64 * blocksize as u64);
        w64(fr_b, FR_OFFSET_ERROR, r64(fr_b, FR_FILE_SIZE));
        file_block_truncate_and_move(file_recovery, list_search_space, blocksize, &mut current_search_space, &mut offset, buffer);
        let ind_stop = photorec_bf_frag_impl(params, file_recovery, list_search_space, current_search_space, phase, &mut current_search_space, &mut offset, buffer, block_buffer, 0);
        libc_free(buffer.cast::<c_void>());
        let _ = file_finish2(file_recovery, params, 1, list_search_space);
        match ind_stop {
            port::BF_STOP => port::PSTATUS_STOP,
            port::BF_EACCES => port::PSTATUS_EACCES,
            port::BF_ENOSPC => port::PSTATUS_ENOSPC,
            _ => port::PSTATUS_OK,
        }
    }
}
/// `photorec_bf` (`src/phbf.c`, sin ncurses).
/// # Safety (C ABI): params/options/list validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn photorec_bf_impl(
    params: *mut Params,
    options: *const Options,
    list_search_space: *mut AllocData,
) -> i32 {
    // SAFETY: contrato C.
    unsafe {
        let params_b = params as *mut u8;
        let disk = rptr(params_b, PP_DISK) as *mut Disk;
        let partition_ = rptr(params_b, PP_PARTITION) as *mut Partition;
        let sector_size = r64(disk as *const u8, DISK_SECTOR_SIZE);
        let part_off = r64(partition_ as *const u8, PART_OFFSET);
        let part_size = r64(partition_ as *const u8, PART_SIZE);
        let blocksize = r32(params_b, PP_BLOCKSIZE);
        let read_size: u32 = if blocksize > 65536 { blocksize } else { 65536 };
        let buffer_size = blocksize as usize + port::READ_SIZE;
        let buffer_start = malloc(buffer_size) as *mut u8;
        let head = list_search_space as *mut u8;
        let mut ind_stop = port::PSTATUS_OK;
        let mut pass2 = r32(params_b, PP_PASS) as i32;
        let overbose = (options as *const u8).add(PO_VERBOSE).cast::<i32>().read_unaligned();
        for phase in 0..2i32 {
            let file_nbr_phase_old = r32(params_b, PP_FILE_NBR);
            let mut search_walker = list_prev(head);
            let mut p = list_prev(search_walker as *const u8);
            while search_walker != head as usize && ind_stop == port::PSTATUS_OK {
                let mut file_recovery_buf = [0u8; port::FILE_RECOVERY_SIZE];
                let file_recovery = file_recovery_buf.as_mut_ptr() as *mut FileRecovery;
                reset_file_recovery(file_recovery);
                w32(file_recovery_buf.as_mut_ptr(), FR_BLOCKSIZE, blocksize);
                let mut current_search_space = search_walker as *mut AllocData;
                let mut offset = r64(current_search_space as *const u8, AD_START);
                let mut buffer_olddata_off: usize = 0;
                let mut buffer_off: usize = blocksize as usize;
                memset(buffer_start.add(buffer_olddata_off).cast::<c_void>(), 0, blocksize as usize);
                disk_pread(disk, buffer_start.add(buffer_off).cast::<c_void>(), port::READ_SIZE, offset);
                info_list_search_space(list_search_space, current_search_space, sector_size as c_uint, 0, overbose);
                log_flush();
                let mut need_to_check_file: c_int = 0;
                let mut go_backward: c_int = 1;
                loop {
                    let old_offset = offset;
                    need_to_check_file = 0;
                    if offset == r64(current_search_space as *const u8, AD_START) {
                        let mut fr_new = [0u8; port::FILE_RECOVERY_SIZE];
                        w32(fr_new.as_mut_ptr(), FR_BLOCKSIZE, blocksize);
                        w64(fr_new.as_mut_ptr(), FR_LOCATION + 16, offset);
                        wptr(fr_new.as_mut_ptr(), FR_FILE_STAT, 0);
                        // recorrer file_check_list.list
                        let fcl_head = std::ptr::addr_of!(file_check_list).add(FCL_LIST) as *const u8;
                        let mut tmpl = (fcl_head as *const usize).read_unaligned();
                        let mut found_new = false;
                        while tmpl != fcl_head as usize && !found_new {
                            let pos_b = tmpl as *const u8;
                            let pos_base = pos_b.sub(FCL_LIST);
                            let pos_offset = r32(pos_base, FCL_OFFSET_FIELD);
                            let first_byte = *buffer_start.add(buffer_off + pos_offset as usize);
                            let bucket = pos_base.add(FCL_FILE_CHECKS + first_byte as usize * 48);
                            let mut tmp = (bucket as *const usize).read_unaligned();
                            while tmp != bucket as usize {
                                let fc_b = tmp as *const u8;
                                let length = r32(fc_b, FC_LENGTH);
                                let value = rptr(fc_b, FC_VALUE) as *const c_void;
                                let mut ok = length == 0;
                                if !ok {
                                    ok = memcmp(
                                        buffer_start.add(buffer_off).add(r32(fc_b, FC_OFFSET) as usize)
                                            .cast::<c_void>(),
                                        value,
                                        length as usize,
                                    ) == 0;
                                }
                                let hc = rptr(fc_b, FC_HEADER_CHECK) as usize;
                                if ok && hc != 0 {
                                    let hcf: HeaderCheckFn = std::mem::transmute(hc as *const c_void);
                                    let fr_new_ptr = fr_new.as_mut_ptr() as *mut FileRecovery;
                                    if hcf(
                                        buffer_start.add(buffer_off),
                                        read_size,
                                        0,
                                        file_recovery,
                                        fr_new_ptr,
                                    ) != 0
                                    {
                                        wptr(fr_new.as_mut_ptr(), FR_FILE_STAT, rptr(fc_b, FC_FILE_STAT));
                                        found_new = true;
                                        break;
                                    }
                                }
                                tmp = list_next(fc_b);
                            }
                            tmpl = list_next(pos_b);
                        }
                        let new_fs = rptr(fr_new.as_ptr(), FR_FILE_STAT);
                        if new_fs != 0 {
                            if overbose > 0 {
                                let ext = rptr(fr_new.as_ptr(), FR_EXTENSION);
                                let desc = if ext != 0 && *(ext as *const u8) != 0 {
                                    ext as *const c_char
                                } else {
                                    let hint = rptr(new_fs as *const u8, FS_HINT);
                                    rptr(hint as *const u8, FH_DESCRIPTION) as *const c_char
                                };
                                log_info(8, c"%s header found at sector %lu\n".as_ptr(), desc,
                                    ((offset - part_off) / sector_size) as usize);
                            }
                            if rptr(file_recovery_buf.as_ptr(), FR_FILE_STAT) == 0 {
                                file_recovery_cpy_impl(file_recovery as *mut u8, fr_new.as_ptr());
                            } else if rptr(new_fs as *const u8, FS_HINT) != 0 {
                                if overbose > 0 {
                                    log_verbose(16, c"New file found => stop the recovery of current file\n".as_ptr());
                                }
                                need_to_check_file = 1;
                            }
                        } else if rptr(file_recovery_buf.as_ptr(), FR_FILE_STAT) == 0 {
                            need_to_check_file = 1;
                        }
                    }
                    if rptr(file_recovery_buf.as_ptr(), FR_FILE_STAT) != 0
                        && rptr(file_recovery_buf.as_ptr(), FR_HANDLE) == 0
                    {
                        set_filename(file_recovery, params);
                        let fs = rptr(file_recovery_buf.as_ptr(), FR_FILE_STAT);
                        let hint = rptr(fs as *const u8, FS_HINT);
                        if (hint as *const u8).add(FH_RECOVER).cast::<i32>().read_unaligned() == 1
                        {
                            let fname = file_recovery_buf.as_ptr().add(FR_FILENAME) as *const c_char;
                            let h = fopen(fname, c"w+b".as_ptr());
                            if h.is_null() {
                                log_critical(512, c"Cannot create file %s: %s\n".as_ptr(), fname, strerror(errno_val()));
                                ind_stop = port::PSTATUS_EACCES;
                            } else {
                                wptr(file_recovery_buf.as_mut_ptr(), FR_HANDLE, h as usize);
                            }
                        }
                    }
                    if need_to_check_file == 0
                        && rptr(file_recovery_buf.as_ptr(), FR_HANDLE) != 0
                        && rptr(file_recovery_buf.as_ptr(), FR_FILE_STAT) != 0
                    {
                        let handle = rptr(file_recovery_buf.as_ptr(), FR_HANDLE) as *mut c_void;
                        if fwrite(buffer_start.add(buffer_off).cast::<c_void>(), blocksize as usize, 1, handle) < 1 {
                            log_critical(512, c"Cannot write to file %s: %s\n".as_ptr(),
                                file_recovery_buf.as_ptr().add(FR_FILENAME) as *const c_char, strerror(errno_val()));
                            ind_stop = port::PSTATUS_ENOSPC;
                        }
                        let mut res: i32 = 1; // DC_CONTINUE
                        file_block_append(file_recovery, list_search_space, &mut current_search_space, &mut offset, blocksize, 1);
                        let dc = rptr(file_recovery_buf.as_ptr(), FR_DATA_CHECK) as usize;
                        if dc != 0 {
                            let dcf: DataCheckFn = std::mem::transmute(dc as *const c_void);
                            res = dcf(
                                buffer_start.add(buffer_olddata_off),
                                2 * blocksize,
                                file_recovery,
                            );
                        }
                        w64(file_recovery_buf.as_mut_ptr(), FR_FILE_SIZE,
                            r64(file_recovery_buf.as_ptr(), FR_FILE_SIZE) + blocksize as u64);
                        if res == 2 || res == 3 {
                            need_to_check_file = 1;
                        }
                        let fs = rptr(file_recovery_buf.as_ptr(), FR_FILE_STAT);
                        let hint = rptr(fs as *const u8, FS_HINT);
                        let maxfs = r64(hint as *const u8, FH_MAX_FILESIZE);
                        if maxfs > 0 && r64(file_recovery_buf.as_ptr(), FR_FILE_SIZE) >= maxfs {
                            log_verbose(16, c"File should not be bigger than %llu, stop adding data\n".as_ptr(), maxfs);
                            need_to_check_file = 1;
                        }
                    } else {
                        get_next_sector_impl(list_search_space, &mut current_search_space, &mut offset, blocksize);
                    }
                    if current_search_space as usize == head as usize {
                        need_to_check_file = 1;
                    }
                    if need_to_check_file == 0 {
                        buffer_olddata_off += blocksize as usize;
                        buffer_off += blocksize as usize;
                        if old_offset + blocksize as u64 != offset
                            || buffer_off + read_size as usize > buffer_size
                        {
                            memcpy(buffer_start.cast::<c_void>(),
                                buffer_start.add(buffer_olddata_off).cast::<c_void>(),
                                blocksize as usize);
                            buffer_olddata_off = 0;
                            buffer_off = blocksize as usize;
                            if overbose > 1 {
                                log_verbose(16, c"Reading sector %10llu/%llu\n".as_ptr(),
                                    (offset - part_off) / sector_size,
                                    (part_size - 1) / sector_size);
                            }
                            disk_pread(disk, buffer_start.add(buffer_off).cast::<c_void>(), port::READ_SIZE, offset);
                        }
                    }
                    if need_to_check_file != 0 {
                        break;
                    }
                }
                if need_to_check_file == 1 {
                    let cur_list = (current_search_space as *const u8).add(AD_LIST_NEXT) as usize;
                    let offset_next_file = get_offset_next_file_impl(cur_list, head as usize);
                    let file_nbr_old = r32(params_b, PP_FILE_NBR);
                    w32(file_recovery_buf.as_mut_ptr(), FR_FLAGS, 1);
                    if file_finish_bf(file_recovery, params, list_search_space) < 0 {
                        ind_stop = photorec_bf_aux_impl(params, file_recovery, list_search_space, phase);
                        pass2 += 1;
                        let _ = pass2;
                        if file_nbr_old < r32(params_b, PP_FILE_NBR)
                            && free_list_allocation_end > offset_next_file
                        {
                            go_backward = 0;
                        }
                    }
                }
                let handle_now = rptr(file_recovery_buf.as_ptr(), FR_HANDLE);
                if handle_now != 0 {
                    fclose(handle_now as *mut c_void);
                    wptr(file_recovery_buf.as_mut_ptr(), FR_HANDLE, 0);
                    unlink(file_recovery_buf.as_ptr().add(FR_FILENAME) as *const c_char);
                }
                search_walker = p;
                if go_backward == 0 {
                    search_walker = next_file_impl(search_walker, head as usize);
                }
                p = list_prev(search_walker as *const u8);
            }
            log_info(8, c"phase=%d +%u\n".as_ptr(), phase, r32(params_b, PP_FILE_NBR) - file_nbr_phase_old);
        }
        libc_free(buffer_start.cast::<c_void>());
        ind_stop
    }
}

/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_photorec_bf(
) -> unsafe extern "C" fn(*mut Params, *const Options, *mut AllocData) -> i32 {
    photorec_bf_impl
}
