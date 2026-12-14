//! C ABI de `phrecn.c` (build sin ncurses, con
//! ENABLE_DFXML), escrita a mano (mismo patron que
//! batches anteriores). Todo el `unsafe` vive en
//! este fichero; `port.rs` es safe Rust.
//!
//! Sin ncurses desaparecen las pantallas; quedan
//! `photorec()` completo (bucle de pases con
//! fat_unformat/find_blocksize/photorec_bf/
//! photorec_aux, sesion, DFXML, stats y json_log).

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Disk = c_void;
pub type Partition = c_void;
pub type Params = c_void;
pub type Options = c_void;
pub type AllocData = c_void;

const DISK_SECTOR_SIZE: usize = 472;
const PP_DISK: usize = 16;
const PP_PARTITION: usize = 24;
const PP_BLOCKSIZE: usize = 36;
const PP_PASS: usize = 40;
const PP_STATUS: usize = 44;
const PP_REAL_START: usize = 48;
const PP_RECUP_DIR: usize = 56;
const PP_DIR_NUM: usize = 64;
const PP_FILE_NBR: usize = 68;
const PP_FILE_STATS: usize = 72;
const PP_OFFSET: usize = 80;
const PO_VERBOSE: usize = 20;
const PO_KEEP_CORRUPTED: usize = 4;
const AD_LIST_NEXT: usize = 0;
const AD_START: usize = 16;

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_info(level: c_uint, fmt: *const c_char, ...);
    fn log_flush() -> c_int;
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn strlen(s: *const c_char) -> usize;
    fn strcpy(dst: *mut c_char, src: *const c_char) -> *mut c_char;
    fn strcat(dst: *mut c_char, src: *const c_char) -> *mut c_char;
    fn strcmp(a: *const c_char, b: *const c_char) -> c_int;
    fn unlink(path: *const c_char) -> c_int;
    fn time(t: *mut i64) -> i64;
    fn log_partition(disk: *const Disk, part: *const Partition);
    fn screen_buffer_reset();
    fn skip_comma_in_command(cmd: *mut *mut c_char);
    fn check_command(cmd: *mut *mut c_char, needle: *const c_char, len: usize) -> c_int;
    fn params_reset(params: *mut Params, options: *const Options);
    fn status_to_name(status: c_int) -> *const c_char;
    fn status_inc(params: *mut Params, options: *const Options);
    fn photorec_mkdir(recup_dir: *const c_char, dir_num: c_uint) -> c_uint;
    fn xml_open(recup_dir: *const c_char, dir_num: c_uint) -> *mut c_void;
    fn xml_setup(disk: *const Disk, part: *const Partition);
    fn xml_shutdown();
    fn xml_close();
    fn fat_unformat(params: *mut Params, options: *const Options, l: *mut AllocData) -> c_int;
    fn photorec_find_blocksize(params: *mut Params, options: *const Options, l: *mut AllocData) -> c_int;
    fn find_blocksize(l: *const AllocData, default_bs: c_uint, off: *mut u64) -> c_uint;
    fn update_blocksize(bs: c_uint, l: *mut AllocData, off: u64);
    fn photorec_bf(params: *mut Params, options: *const Options, l: *mut AllocData) -> c_int;
    fn photorec_aux(params: *mut Params, options: *const Options, l: *mut AllocData) -> c_int;
    fn session_save(l: *const AllocData, params: *const Params, options: *const Options) -> c_int;
    fn update_stats(stats: *mut c_void, l: *mut AllocData);
    fn write_stats_log(stats: *const c_void);
    fn json_log_progress(params: *const Params, pass: c_uint, offset: u64);
    fn json_log_completion(params: *const Params, msg: *const c_char);
    fn info_list_search_space(l: *const AllocData, cur: *const AllocData, ss: c_uint, kcf: c_int, verbose: c_int);
    fn free_search_space(l: *mut AllocData);
    fn free_header_check();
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
unsafe fn ri32(p: *const u8, off: usize) -> i32 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const i32).read_unaligned() }
}
unsafe fn rptr(p: *const u8, off: usize) -> usize {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const usize).read_unaligned() }
}
unsafe fn wptr(p: *mut u8, off: usize, v: usize) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut usize, v) }
}
/// `photorec` (`src/phrecn.c`, sin ncurses, con DFXML).
/// # Safety (C ABI): params/options/list_search_space validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn photorec_impl(
    params: *mut Params,
    options: *const Options,
    list_search_space: *mut AllocData,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let pb = params as *mut u8;
        let disk = rptr(pb, PP_DISK) as *mut Disk;
        let sector_size = r32u(disk as *const u8, DISK_SECTOR_SIZE);
        let mut ind_stop: c_int = port::PSTATUS_OK;
        let blocksize_is_known = r32(pb, PP_BLOCKSIZE);
        params_reset(params, options);
        let cmd_run = rptr(pb, 8) as *const c_char;
        if !cmd_run.is_null() && *cmd_run != 0 {
            let mut cr = cmd_run as *mut c_char;
            skip_comma_in_command(&mut cr);
            wptr(pb, 8, cr as usize);
            if check_command(&mut cr, c"status=unformat".as_ptr(), 15) == 0 {
                w32(pb, PP_STATUS, port::STATUS_UNFORMAT as u32);
            } else if check_command(&mut cr, c"status=find_offset".as_ptr(), 18) == 0 {
                w32(pb, PP_STATUS, port::STATUS_FIND_OFFSET as u32);
            } else if check_command(&mut cr, c"status=ext2_on_bf".as_ptr(), 17) == 0 {
                w32(pb, PP_STATUS, port::STATUS_EXT2_ON_BF as u32);
            } else if check_command(&mut cr, c"status=ext2_on_save_everything".as_ptr(), 30) == 0 {
                w32(pb, PP_STATUS, 6);
            } else if check_command(&mut cr, c"status=ext2_on".as_ptr(), 14) == 0 {
                w32(pb, PP_STATUS, 2);
            } else if check_command(&mut cr, c"status=ext2_off_bf".as_ptr(), 18) == 0 {
                w32(pb, PP_STATUS, port::STATUS_EXT2_OFF_BF as u32);
            } else if check_command(&mut cr, c"status=ext2_off_save_everything".as_ptr(), 31) == 0 {
                w32(pb, PP_STATUS, 7);
            } else if check_command(&mut cr, c"status=ext2_off".as_ptr(), 15) == 0 {
                w32(pb, PP_STATUS, 4);
            }
            wptr(pb, 8, cr as usize);
        }
        // Sin ncurses no hay pregunta de unformat al experto.
        screen_buffer_reset();
        log_info(8, c"\nAnalyse\n".as_ptr());
        log_partition(disk, rptr(pb, PP_PARTITION) as *const Partition);
        let recup = rptr(pb, PP_RECUP_DIR) as *const c_char;
        let dir_num0 = r32(pb, PP_DIR_NUM);
        let new_dir_num = photorec_mkdir(recup, dir_num0);
        w32(pb, PP_DIR_NUM, new_dir_num);
        let _ = xml_open(recup, new_dir_num);
        xml_setup(disk, rptr(pb, PP_PARTITION) as *const Partition);
        w32(pb, PP_PASS, 0);
        while ri32(pb, PP_STATUS) != port::STATUS_QUIT {
            let old_file_nbr = r32(pb, PP_FILE_NBR);
            let pass = r32(pb, PP_PASS);
            let bs = r32(pb, PP_BLOCKSIZE);
            log_info(8, c"Pass %u (blocksize=%u) ".as_ptr(), pass, bs);
            log_info(8, c"%s\n".as_ptr(), status_to_name(ri32(pb, PP_STATUS)));
            let status = ri32(pb, PP_STATUS);
            match status {
                port::STATUS_UNFORMAT => {
                    ind_stop = fat_unformat(params, options, list_search_space);
                    w32(pb, PP_BLOCKSIZE, blocksize_is_known);
                }
                port::STATUS_FIND_OFFSET => {
                    let mut start_offset: u64 = 0;
                    if blocksize_is_known > 0 {
                        ind_stop = port::PSTATUS_OK;
                        let head = list_search_space as *const u8;
                        let first = rptr(head, AD_LIST_NEXT);
                        let empty = first == head as usize;
                        if !empty {
                            let bs_now = r32(pb, PP_BLOCKSIZE) as u64;
                            if bs_now != 0 {
                                start_offset = r64(first as *const u8, AD_START) % bs_now;
                            }
                        }
                    } else {
                        ind_stop = photorec_find_blocksize(params, options, list_search_space);
                        let found_bs = find_blocksize(
                            list_search_space,
                            sector_size as c_uint,
                            &mut start_offset,
                        );
                        w32(pb, PP_BLOCKSIZE, found_bs);
                    }
                    let bs_now = r32(pb, PP_BLOCKSIZE);
                    update_blocksize(bs_now, list_search_space, start_offset);
                }
                port::STATUS_EXT2_ON_BF | port::STATUS_EXT2_OFF_BF => {
                    ind_stop = photorec_bf(params, options, list_search_space);
                }
                _ => {
                    ind_stop = photorec_aux(params, options, list_search_space);
                }
            }
            session_save(list_search_space, params, options);
            if need_to_stop != 0 {
                ind_stop = port::PSTATUS_STOP;
            }
            match ind_stop {
                port::PSTATUS_ENOSPC => {
                    // Sin ncurses la C pone STATUS_QUIT directamente.
                    w32(pb, PP_STATUS, port::STATUS_QUIT as u32);
                }
                port::PSTATUS_EACCES => {
                    if port::cannot_create_file() != 0 {
                        w32(pb, PP_STATUS, port::STATUS_QUIT as u32);
                    }
                }
                port::PSTATUS_STOP => {
                    if session_save(list_search_space, params, options) < 0 {
                        w32(pb, PP_STATUS, port::STATUS_QUIT as u32);
                    } else {
                        log_flush();
                        w32(pb, PP_STATUS, port::STATUS_QUIT as u32);
                    }
                }
                port::PSTATUS_OK => {
                    status_inc(params, options);
                    if ri32(pb, PP_STATUS) == port::STATUS_QUIT {
                        unlink(c"photorec.ses".as_ptr());
                    }
                }
                _ => {}
            }
            let current_time = time(std::ptr::null_mut());
            let start = r64(pb, PP_REAL_START) as i64;
            let elapsed = current_time - start;
            log_info(
                8,
                c"Elapsed time %uh%02um%02us\n".as_ptr(),
                (elapsed / 3600) as c_uint,
                ((elapsed / 60) % 60) as c_uint,
                (elapsed % 60) as c_uint,
            );
            let stats = rptr(pb, PP_FILE_STATS) as *mut c_void;
            update_stats(stats, list_search_space);
            let pass_now = r32(pb, PP_PASS);
            if pass_now > 0 {
                let delta = r32(pb, PP_FILE_NBR).wrapping_sub(old_file_nbr);
                log_info(
                    8,
                    c"Pass %u +%u file%s\n".as_ptr(),
                    pass_now,
                    delta,
                    port::pass_plural(delta).as_ptr() as *const c_char,
                );
                write_stats_log(stats as *const c_void);
                json_log_progress(params, pass_now, r64(pb, PP_OFFSET));
            }
            log_flush();
            w32(pb, PP_PASS, pass_now + 1);
        }
        let verbose = (options as *const u8).add(PO_VERBOSE).cast::<i32>().read_unaligned();
        let keep = (options as *const u8).add(PO_KEEP_CORRUPTED).cast::<i32>().read_unaligned();
        info_list_search_space(list_search_space, std::ptr::null(), sector_size as c_uint, keep, verbose);
        free_search_space(list_search_space);
        json_log_completion(params, c"PhotoRec completed recovery".as_ptr());
        let stats = rptr(pb, PP_FILE_STATS);
        if stats != 0 {
            libc_free(stats as *mut c_void);
        }
        wptr(pb, PP_FILE_STATS, 0);
        free_header_check();
        xml_shutdown();
        xml_close();
        0
    }
}

/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_photorec(
) -> unsafe extern "C" fn(*mut Params, *const Options, *mut AllocData) -> c_int {
    photorec_impl
}
