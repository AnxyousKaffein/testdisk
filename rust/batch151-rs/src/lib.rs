//! C ABI de `pdiskseln.c`/`ppartseln.c`/`psearchn.c`/
//! `tdisksel.c`/`tdiskop.c` (build sin ncurses), escrita a mano.
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe Rust.
//!
//! Sin ncurses, `pdiskseln`/`ppartseln`/`tdisksel`/
//! `tdiskop` conservan su tronco CLI y `psearchn`
//! (`photorec_aux`) su motor de bucle completo; las
//! pantallas interactivas desaparecen como en la C.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Disk = c_void;
pub type Partition = c_void;
pub type ListPart = c_void;
pub type ListDisk = c_void;
pub type Params = c_void;
pub type Options = c_void;
pub type AllocData = c_void;
pub type FileRecovery = c_void;

const DISK_ARCH: usize = 368;
const DISK_DESC_FN: usize = 320;
const DISK_PREAD_FN: usize = 336;
const DISK_DEVICE: usize = 288;
const DISK_SECTOR_SIZE: usize = 472;
const PART_OFFSET: usize = 384;
const PART_SIZE: usize = 392;
const PART_SBORG: usize = 400;
const PART_SBOFF: usize = 408;
const PART_SBSIZE: usize = 416;
const PART_BLOCKSIZE: usize = 420;
const PART_UPART: usize = 476;
const PART_STATUS: usize = 480;
const LP_PART: usize = 0;
const LP_PREV: usize = 8;
const LP_NEXT: usize = 16;
const LD_DISK: usize = 0;
const LD_PREV: usize = 8;
const LD_NEXT: usize = 16;
const PP_CMD_DEVICE: usize = 0;
const PP_CMD_RUN: usize = 8;
const PP_DISK: usize = 16;
const PP_PARTITION: usize = 24;
const PP_FREEONLY: usize = 32;
const PP_BLOCKSIZE: usize = 36;
const PP_PASS: usize = 40;
const PP_STATUS: usize = 44;
const PP_RECUP_DIR: usize = 56;
const PP_DIR_NUM: usize = 64;
const PP_FILE_NBR: usize = 68;
const PP_OFFSET: usize = 80;
const PO_PARANOID: usize = 0;
const PO_MODE_EXT2: usize = 8;
const PO_EXPERT: usize = 12;
const PO_LOWNMEM: usize = 16;
const PO_VERBOSE: usize = 20;
const AD_LIST_NEXT: usize = 0;
const AD_LIST_PREV: usize = 8;
const AD_START: usize = 16;
const AD_END: usize = 24;
const AD_FILE_STAT: usize = 32;
const FR_LOCATION: usize = 2048;
const FR_LOCATION_START: usize = 2064;
const FR_FILE_STAT: usize = 2088;
const FR_HANDLE: usize = 2096;
const FR_FILE_SIZE: usize = 2112;
const FR_DATA_CHECK: usize = 2168;
const FR_BLOCKSIZE: usize = 2204;
const FS_HINT: usize = 8;
const FH_MAX: usize = 16;

type PreadFn = unsafe extern "C" fn(*mut Disk, *mut c_void, c_uint, u64) -> c_int;
type DescFn = unsafe extern "C" fn(*mut Disk) -> *const c_char;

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
    #[link_name = "log_redirect"]
    fn log_debug_fn(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_verbose_fn(level: c_uint, fmt: *const c_char, ...);
    fn log_flush() -> c_int;
    fn printf(fmt: *const c_char, ...) -> c_int;
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn memset(s: *mut c_void, c: c_int, n: usize) -> *mut c_void;
    fn memcpy(dst: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    fn memset_zero(dst: *mut c_void, c: c_int, n: usize) -> *mut c_void;
    fn strcmp(a: *const c_char, b: *const c_char) -> c_int;
    fn strlen(s: *const c_char) -> usize;
    fn strcpy(dst: *mut c_char, src: *const c_char) -> *mut c_char;
    fn strcat(dst: *mut c_char, src: *const c_char) -> *mut c_char;
    fn strdup(s: *const c_char) -> *mut c_char;
    fn rename(old: *const c_char, new: *const c_char) -> c_int;
    fn time(t: *mut i64) -> i64;
    fn fopen(path: *const c_char, mode: *const c_char) -> *mut c_void;
    fn fclose(f: *mut c_void) -> c_int;
    fn fwrite(ptr: *const c_void, size: usize, n: usize, f: *mut c_void) -> usize;
    fn strerror(errnum: c_int) -> *mut c_char;
    fn __errno_location() -> *mut c_int;
    fn display_message(msg: *const c_char);
    fn log_partition(disk: *const Disk, part: *const Partition);
    fn log_all_partitions(disk: *const Disk, list: *const ListPart);
    fn screen_buffer_reset();
    fn screen_buffer_add(fmt: *const c_char, ...);
    fn screen_buffer_to_log();
    fn skip_comma_in_command(cmd: *mut *mut c_char);
    fn check_command(cmd: *mut *mut c_char, needle: *const c_char, len: usize) -> c_int;
    fn part_free_list(list: *mut ListPart);
    fn isdigit(c: c_int) -> c_int;
    fn get_int_from_command(cmd: *mut *mut c_char) -> u64;
    fn td_getcwd(buf: *mut c_char, size: usize) -> *mut c_char;
    fn session_load(dev: *mut *mut c_char, cmd: *mut *mut c_char, l: *mut AllocData) -> c_int;
    fn free_list_search_space(l: *mut AllocData);
    fn json_log_session_start(params: *const Params, argv: *const *const c_char, argc: c_int);
    fn json_log_disk_info(params: *const Params);
    fn json_log_session_resume(params: *const Params, dev: *const c_char, cmd: *const c_char, regions: c_int);
    fn json_log_partition_info(params: *const Params);
    fn json_log_progress(params: *const Params, pass: c_uint, offset: u64);
    fn regular_session_save(l: *mut AllocData, params: *mut Params, options: *const Options, t: i64) -> i64;
    fn init_search_space(l: *mut AllocData, disk: *const Disk, part: *const Partition);
    fn init_list_part(disk: *mut Disk, options: *const Options) -> *mut ListPart;
    fn remove_used_space(disk: *mut Disk, part: *const Partition, l: *mut AllocData) -> c_uint;
    fn menu_photorec_cli(list: *mut ListPart, params: *mut Params, options: *mut Options, l: *mut AllocData) -> c_int;
    fn photorec(params: *mut Params, options: *const Options, l: *mut AllocData) -> c_int;
    fn header_ignored(arg: *const c_void);
    fn photorec_check_header(fr: *mut FileRecovery, params: *mut Params, options: *const Options, l: *mut AllocData, buffer: *const u8, recovered: *mut c_int, offset: u64) -> c_int;
    fn ind_block(buffer: *const u8, blocksize: c_uint) -> c_int;
    fn file_block_append(fr: *mut FileRecovery, l: *mut AllocData, curp: *mut *mut AllocData, offp: *mut u64, bs: c_uint, data: c_uint);
    fn file_finish2(fr: *mut FileRecovery, params: *mut Params, paranoid: c_int, l: *mut AllocData) -> c_int;
    fn file_recovery_aborted(fr: *mut FileRecovery, params: *mut Params, l: *mut AllocData);
    fn get_prev_file_header(l: *const AllocData, curp: *mut *mut AllocData, offp: *mut u64) -> c_int;
    fn get_prev_location_smart(l: *const AllocData, curp: *mut *mut AllocData, offp: *mut u64, start: u64);
    fn forget(l: *mut AllocData, cur: *mut AllocData);
    fn reset_file_recovery(fr: *mut FileRecovery);
    fn set_search_start(params: *mut Params, curp: *mut *mut AllocData, l: *mut AllocData) -> u64;
    fn info_list_search_space(l: *const AllocData, cur: *const AllocData, ss: c_uint, kcf: c_int, verbose: c_int);
    fn is_fat(part: *const Partition) -> c_int;
    fn is_hpa_or_dco(disk: *const Disk) -> c_int;
    fn autodetect_arch(disk: *mut Disk, arch: *const c_void);
    fn autoset_unit(disk: *mut Disk);
    fn change_arch_type_cli(disk: *mut Disk, verbose: c_int, cmd: *mut *mut c_char) -> c_int;
    fn interface_check_disk_capacity(disk: *mut Disk) -> c_int;
    fn interface_check_disk_access(disk: *mut Disk, cmd: *mut *mut c_char) -> c_int;
    fn interface_analyse(disk: *mut Disk, verbose: c_int, saveheader: c_int, cmd: *mut *mut c_char) -> *mut ListPart;
    fn interface_recovery(disk: *mut Disk, list: *const ListPart, verbose: c_int, dump: c_int, align: c_int, ask_order: c_int, expert: c_uint, cmd: *mut *mut c_char) -> c_int;
    fn interface_adv(disk: *mut Disk, verbose: c_int, dump: c_int, expert: c_uint, cmd: *mut *mut c_char);
    fn interface_options(dump_ind: *mut c_int, align: *mut c_int, expert: *mut c_uint, cmd: *mut *mut c_char);
    fn interface_editor(disk: *mut Disk);
    fn write_clean_table(disk: *mut Disk) -> c_int;
    fn write_MBR_code(disk: *mut Disk) -> c_int;
    fn change_geometry_cli(disk: *mut Disk, cmd: *mut *mut c_char) -> c_int;
    fn dir_partition(disk: *mut Disk, part: *const Partition, verbose: c_int, expert: c_int, cmd: *mut *mut c_char) -> c_int;
    fn io_redir_add_redir(disk: *mut Disk, org: u64, size: c_uint, newoff: u64, mem: *const c_void) -> c_int;
    fn io_redir_del_redir(disk: *mut Disk, org: u64) -> c_int;
    static arch_none: u8;
    static need_to_stop: c_int;
}

type DataCheckFn = unsafe extern "C" fn(*const u8, c_uint, *mut FileRecovery) -> c_int;

unsafe fn errno_val() -> c_int {
    // SAFETY: errno TLS.
    unsafe { *__errno_location() }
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
unsafe fn disk_desc(disk: *mut Disk) -> *const c_char {
    // SAFETY: contrato C (description NULL -> "").
    unsafe {
        let f = rptr(disk as *const u8, DISK_DESC_FN);
        if f == 0 {
            return c"".as_ptr();
        }
        let fun: DescFn = std::mem::transmute(f as *const c_void);
        fun(disk)
    }
}
unsafe fn log_verbose_msg(fmt: *const c_char, a: u64, b: u64) {
    // SAFETY: log_redirect variadico.
    unsafe { log_verbose_fn(16, fmt, a, b) }
}
unsafe fn get_next_header_impl(head: *mut AllocData, curp: *mut *mut AllocData, offp: *mut u64) {
    // SAFETY: pnext.h inline.
    unsafe {
        if *curp as usize != head as usize {
            let nxt = rptr((*curp) as *const u8, AD_LIST_NEXT);
            *curp = nxt as *mut AllocData;
        }
        *offp = r64((*curp) as *const u8, AD_START);
    }
}
unsafe fn get_next_sector_impl(head: *const AllocData, curp: *mut *mut AllocData, offp: *mut u64, blocksize: c_uint) {
    // SAFETY: pnext.h inline.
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
/// `photorec_aux` (`src/psearchn.c`, sin ncurses).
/// # Safety (C ABI): params/options/list validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn photorec_aux_impl(
    params: *mut Params,
    options: *const Options,
    list_search_space: *mut AllocData,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let pb = params as *mut u8;
        let disk = rptr(pb, PP_DISK) as *mut Disk;
        let partition_ = rptr(pb, PP_PARTITION) as *mut Partition;
        let sector_size = r32u(disk as *const u8, DISK_SECTOR_SIZE);
        let blocksize = r32(pb, PP_BLOCKSIZE);
        let buffer_size = blocksize as usize + port::READ_SIZE;
        let read_size: u32 = if blocksize > 65536 { blocksize } else { 65536 };
        let verbose = (options as *const u8).add(PO_VERBOSE).cast::<i32>().read_unaligned();
        let paranoid = (options as *const u8).add(PO_PARANOID).cast::<i32>().read_unaligned();
        let lowmem = (options as *const u8).add(PO_LOWNMEM).cast::<c_uint>().read_unaligned();
        let mut fr = [0u8; 2216];
        reset_file_recovery(fr.as_mut_ptr() as *mut FileRecovery);
        w32(fr.as_mut_ptr(), FR_BLOCKSIZE, blocksize);
        let fr_ptr = fr.as_mut_ptr() as *mut FileRecovery;
        let buffer_start = malloc(buffer_size) as *mut u8;
        let mut buffer_olddata_off: usize = 0;
        let mut buffer_off: usize = blocksize as usize;
        let mut previous_time = time(std::ptr::null_mut());
        let mut next_checkpoint = previous_time + 5 * 60;
        memset(buffer_start.cast::<c_void>(), 0, blocksize as usize);
        let head = list_search_space as *const u8;
        let mut current_search_space = rptr(head, AD_LIST_NEXT) as *mut AllocData;
        let mut offset = set_search_start(params, &mut current_search_space, list_search_space);
        if verbose > 0 {
            info_list_search_space(list_search_space, current_search_space, sector_size as c_uint, 0, verbose);
        }
        let part_off = r64(partition_ as *const u8, PART_OFFSET);
        let part_size = r64(partition_ as *const u8, PART_SIZE);
        if verbose > 1 {
            log_verbose_msg(c"Reading sector %10llu/%llu\n".as_ptr(), (offset - part_off) / sector_size, (part_size - 1) / sector_size);
        }
        disk_pread(disk, buffer_start.add(buffer_off).cast::<c_void>(), port::READ_SIZE, offset);
        header_ignored(std::ptr::null());
        let mut ind_stop: c_int = port::PSTATUS_OK;
        let mut file_recovered_old: c_int = port::PFSTATUS_BAD;
        let mut offset_before_back: u64 = 0;
        let mut back: c_uint = 0;
        while !current_search_space.is_null() && current_search_space as usize != head as usize {
            let mut file_recovered: c_int = port::PFSTATUS_BAD;
            let old_offset = offset;
            let mut data_check_status: c_int = port::DC_SCAN;
            ind_stop = photorec_check_header(fr_ptr, params, options, list_search_space, buffer_start.add(buffer_off), &mut file_recovered, offset);
            if rptr(fr.as_ptr(), FR_FILE_STAT) != 0 {
                let status = r32(pb, PP_STATUS) as i32;
                let fsize = r64(fr.as_ptr(), FR_FILE_SIZE);
                if (status == port::STATUS_EXT2_ON || status == port::STATUS_EXT2_ON_SAVE_EVERYTHING)
                    && fsize >= 12 * blocksize as u64
                    && ind_block(buffer_start.add(buffer_off), blocksize) != 0
                {
                    let mut cur = current_search_space;
                    file_block_append(fr_ptr, list_search_space, &mut cur, &mut offset, blocksize, 0);
                    current_search_space = cur;
                    data_check_status = port::DC_CONTINUE;
                    if verbose > 1 {
                        log_verbose_msg(c"Skipping sector %10lu/%lu\n".as_ptr(), (offset - part_off) / sector_size, (part_size - 1) / sector_size);
                    }
                    memcpy(buffer_start.add(buffer_off).cast::<c_void>(), buffer_start.add(buffer_olddata_off).cast::<c_void>(), blocksize as usize);
                } else {
                    let handle = rptr(fr.as_ptr(), FR_HANDLE) as *mut c_void;
                    if !handle.is_null() {
                        if fwrite(buffer_start.add(buffer_off).cast::<c_void>(), blocksize as usize, 1, handle) < 1 {
                            let en = errno_val();
                            log_critical(512, c"Cannot write to file %s after %llu bytes: %s\n".as_ptr(),
                                fr.as_ptr() as *const c_char, fsize, strerror(en));
                            if en == 27 {
                                data_check_status = port::DC_STOP;
                            } else {
                                ind_stop = port::PSTATUS_ENOSPC;
                                w64(pb, PP_OFFSET, r64(fr.as_ptr(), FR_LOCATION_START));
                            }
                        }
                    }
                    if ind_stop == port::PSTATUS_OK {
                        let mut cur = current_search_space;
                        file_block_append(fr_ptr, list_search_space, &mut cur, &mut offset, blocksize, 1);
                        current_search_space = cur;
                        let dc = rptr(fr.as_ptr(), FR_DATA_CHECK) as usize;
                        if dc != 0 {
                            let dcf: DataCheckFn = std::mem::transmute(dc as *const c_void);
                            data_check_status = dcf(buffer_start.add(buffer_olddata_off), 2 * blocksize, fr_ptr);
                        } else {
                            data_check_status = port::DC_CONTINUE;
                        }
                        let nf = r64(fr.as_ptr(), FR_FILE_SIZE) + blocksize as u64;
                        w64(fr.as_mut_ptr(), FR_FILE_SIZE, nf);
                        if data_check_status == port::DC_STOP && verbose > 1 {
                            log_trace_fn(16, c"EOF found\n".as_ptr());
                        }
                    }
                }
                if data_check_status != port::DC_STOP && data_check_status != port::DC_ERROR {
                    let fs = rptr(fr.as_ptr(), FR_FILE_STAT);
                    let hint = rptr(fs as *const u8, FS_HINT);
                    let maxfs = r64(hint as *const u8, FH_MAX);
                    let nf = r64(fr.as_ptr(), FR_FILE_SIZE);
                    if maxfs > 0 && nf >= maxfs {
                        data_check_status = port::DC_STOP;
                        if verbose > 1 {
                            log_verbose_fn(16, c"File should not be bigger than %llu, stopped adding data\n".as_ptr(), maxfs);
                        }
                        let _ = verbose;
                    }
                    if nf + blocksize as u64 >= port::PHOTOREC_MAX_SIZE_32 && is_fat(partition_) != 0 {
                        data_check_status = port::DC_STOP;
                        if verbose > 1 {
                            log_verbose_fn(16, c"File should not be bigger than %llu, stopped adding data\n".as_ptr(), maxfs);
                        }
                    }
                }
                if data_check_status == port::DC_STOP || data_check_status == port::DC_ERROR {
                    if data_check_status == port::DC_ERROR {
                        w64(fr.as_mut_ptr(), FR_FILE_SIZE, 0);
                    }
                    file_recovered = file_finish2(fr_ptr, params, paranoid, list_search_space);
                    if lowmem > 0 {
                        forget(list_search_space, current_search_space);
                    }
                }
            }
            if ind_stop != port::PSTATUS_OK {
                log_info(8, c"PhotoRec has been stopped\n".as_ptr());
                file_recovery_aborted(fr_ptr, params, list_search_space);
                libc_free(buffer_start.cast::<c_void>());
                return ind_stop;
            }
            if file_recovered == port::PFSTATUS_BAD {
                if data_check_status == port::DC_SCAN {
                    if file_recovered_old == port::PFSTATUS_OK {
                        offset_before_back = offset;
                        if back < 5 && get_prev_file_header(list_search_space, &mut current_search_space, &mut offset) == 0 {
                            back += 1;
                        } else {
                            back = 0;
                            get_prev_location_smart(list_search_space, &mut current_search_space, &mut offset, r64(fr.as_ptr(), FR_LOCATION_START));
                        }
                    } else {
                        get_next_sector_impl(list_search_space, &mut current_search_space, &mut offset, blocksize);
                        if offset > offset_before_back {
                            back = 0;
                        }
                    }
                }
            } else if file_recovered == port::PFSTATUS_OK_TRUNCATED {
                offset_before_back = offset;
                if back < 5 && get_prev_file_header(list_search_space, &mut current_search_space, &mut offset) == 0 {
                    back += 1;
                } else {
                    back = 0;
                    get_prev_location_smart(list_search_space, &mut current_search_space, &mut offset, r64(fr.as_ptr(), FR_LOCATION_START));
                }
            }
            if current_search_space as usize == head as usize {
                file_recovered = file_finish2(fr_ptr, params, paranoid, list_search_space);
                if file_recovered != port::PFSTATUS_BAD {
                    get_prev_location_smart(list_search_space, &mut current_search_space, &mut offset, r64(fr.as_ptr(), FR_LOCATION_START));
                }
                if lowmem > 0 {
                    forget(list_search_space, current_search_space);
                }
            }
            buffer_olddata_off += blocksize as usize;
            buffer_off += blocksize as usize;
            if file_recovered != port::PFSTATUS_BAD
                || old_offset + blocksize as u64 != offset
                || buffer_off + read_size as usize > buffer_size
            {
                if file_recovered != port::PFSTATUS_BAD {
                    memset(buffer_start.cast::<c_void>(), 0, blocksize as usize);
                } else {
                    memcpy(
                        buffer_start.cast::<c_void>(),
                        buffer_start.add(buffer_olddata_off).cast::<c_void>(),
                        blocksize as usize,
                    );
                }
                buffer_olddata_off = 0;
                buffer_off = blocksize as usize;
                if verbose > 1 {
                    log_verbose_msg(c"Reading sector %10llu/%llu\n".as_ptr(), (offset - part_off) / sector_size, (part_size - 1) / sector_size);
                }
                disk_pread(disk, buffer_start.add(buffer_off).cast::<c_void>(), port::READ_SIZE, offset);
                if ind_stop == port::PSTATUS_OK {
                    let current_time = time(std::ptr::null_mut());
                    if current_time > previous_time {
                        previous_time = current_time;
                        json_log_progress(params, r32(pb, PP_PASS), offset);
                        w64(pb, PP_OFFSET, offset);
                        if need_to_stop != 0 || ind_stop != port::PSTATUS_OK {
                            log_info(8, c"PhotoRec has been stopped\n".as_ptr());
                            file_recovery_aborted(fr_ptr, params, list_search_space);
                            libc_free(buffer_start.cast::<c_void>());
                            return port::PSTATUS_STOP;
                        }
                        if current_time >= next_checkpoint {
                            next_checkpoint = regular_session_save(list_search_space, params, options, current_time);
                        }
                    }
                }
            }
            file_recovered_old = file_recovered;
            if current_search_space.is_null() {
                ind_stop = port::PSTATUS_STOP;
                break;
            }
        }
        libc_free(buffer_start.cast::<c_void>());
        ind_stop
    }
}
static mut LIST_SEARCH_SPACE_STATIC: [u8; 48] = [0; 48];
/// `do_curses_photorec` (`src/pdiskseln.c`, sin ncurses).
/// # Safety (C ABI): params/options/list validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn do_curses_photorec_impl(
    params: *mut Params,
    options: *mut Options,
    list_disk: *const ListDisk,
) -> c_int {
    // SAFETY: contrato C (lista estatica de la C).
    unsafe {
        let pb = params as *mut u8;
        let list_search_space = std::ptr::addr_of_mut!(LIST_SEARCH_SPACE_STATIC) as *mut AllocData;
        // Inicializa la cabeza autoenlazada si esta a cero (TD_LIST_HEAD_INIT).
        let head = list_search_space as *mut u8;
        if rptr(head, AD_LIST_NEXT) == 0 {
            wptr(head, AD_LIST_NEXT, head as usize);
            wptr(head, AD_LIST_PREV, head as usize);
        }
        let cmd_run = rptr(pb, PP_CMD_RUN) as *const c_char;
        let resume_session = !cmd_run.is_null() && strcmp(cmd_run, c"resume".as_ptr()) == 0;
        let cmd_device = rptr(pb, PP_CMD_DEVICE) as *const c_char;
        if cmd_device.is_null() || resume_session {
            let mut saved_device: *mut c_char = std::ptr::null_mut();
            let mut saved_cmd: *mut c_char = std::ptr::null_mut();
            session_load(&mut saved_device, &mut saved_cmd, list_search_space);
            let empty = rptr(head, AD_LIST_NEXT) == head as usize;
            if !saved_device.is_null() && !saved_cmd.is_null() && !empty {
                let mut regions: c_int = 0;
                let mut walker = rptr(head, AD_LIST_NEXT);
                while walker != head as usize {
                    regions += 1;
                    walker = rptr(walker as *const u8, AD_LIST_NEXT);
                }
                json_log_session_resume(params, saved_device, saved_cmd, regions);
                wptr(pb, PP_CMD_RUN, saved_cmd as usize);
                wptr(pb, PP_CMD_DEVICE, saved_device as usize);
            } else {
                libc_free(saved_device.cast::<c_void>());
                libc_free(saved_cmd.cast::<c_void>());
                free_list_search_space(list_search_space);
                rename(c"photorec.ses".as_ptr(), c"photorec.se2".as_ptr());
            }
        }
        let cmd_run2 = rptr(pb, PP_CMD_RUN) as *const c_char;
        let cmd_dev2 = rptr(pb, PP_CMD_DEVICE) as *const c_char;
        if !cmd_dev2.is_null() && !cmd_run2.is_null() {
            let disk = photorec_disk_selection_cli_impl(cmd_dev2, list_disk, list_search_space as *mut c_void);
            wptr(pb, PP_DISK, disk as usize);
            if !disk.is_null() {
                json_log_session_start(params, std::ptr::null(), 0);
                json_log_disk_info(params);
            }
            if disk.is_null() {
                log_critical(512, c"No disk found\n".as_ptr());
                return 0;
            }
            let verbose = (options as *const u8).add(PO_VERBOSE).cast::<i32>().read_unaligned();
            let mut cr = rptr(pb, PP_CMD_RUN) as *mut c_char;
            change_arch_type_cli(disk, verbose, &mut cr);
            wptr(pb, PP_CMD_RUN, cr as usize);
            autoset_unit(disk);
            menu_photorec_impl(params, options, list_search_space);
            return 0;
        }
        0
    }
}
/// `photorec_disk_selection_cli` (extern de pdisksel.c, reutilizado aqui).
/// # Safety (C ABI): cmd_device/list validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn photorec_disk_selection_cli_impl(
    cmd_device: *const c_char,
    list_disk: *const ListDisk,
    list_search_space: *mut c_void,
) -> *mut Disk {
    // SAFETY: contrato C (pdisksel.c).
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
        let sector_size = r32u(disk as *const u8, DISK_SECTOR_SIZE);
        let head = list_search_space as *const u8;
        let mut walker = rptr(head, AD_LIST_NEXT);
        while walker != head as usize {
            let st = r64(walker as *const u8, AD_START);
            let en = r64(walker as *const u8, AD_END);
            w64(walker as *mut u8, AD_START, st * sector_size);
            w64(walker as *mut u8, AD_END, en * sector_size + sector_size - 1);
            walker = rptr(walker as *const u8, AD_LIST_NEXT);
        }
        autodetect_arch(disk, std::ptr::addr_of!(arch_none) as *const c_void);
        disk
    }
}
/// `menu_photorec` (`src/ppartseln.c`, sin ncurses).
/// # Safety (C ABI): params/options/list_search_space validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn menu_photorec_impl(
    params: *mut Params,
    options: *mut Options,
    list_search_space: *mut AllocData,
) {
    // SAFETY: contrato C.
    unsafe {
        let pb = params as *mut u8;
        let disk = rptr(pb, PP_DISK) as *mut Disk;
        w32(pb, PP_BLOCKSIZE, 0);
        let list_part = init_list_part(disk, options);
        if list_part.is_null() {
            return;
        }
        log_all_partitions(disk, list_part);
        let cmd_run = rptr(pb, PP_CMD_RUN) as *const c_char;
        if !cmd_run.is_null() {
            if menu_photorec_cli(list_part, params, options, list_search_space) > 0 {
                if rptr(pb, PP_RECUP_DIR) == 0 {
                    let mut dst_path = [0u8; 4096];
                    td_getcwd(dst_path.as_mut_ptr() as *mut c_char, 4096);
                    if dst_path[0] != 0 {
                        let total = strlen(dst_path.as_ptr() as *const c_char) + 1 + port::DEFAULT_RECUP_DIR.len() + 1;
                        let rd = malloc(total) as *mut c_char;
                        strcpy(rd, dst_path.as_ptr() as *const c_char);
                        if strcmp(rd, c"/".as_ptr()) != 0 {
                            strcat(rd, c"/".as_ptr());
                        }
                        strcat(rd, port::DEFAULT_RECUP_DIR.as_ptr() as *const c_char);
                        wptr(pb, PP_RECUP_DIR, rd as usize);
                    }
                }
                if rptr(pb, PP_RECUP_DIR) != 0 {
                    photorec(params, options, list_search_space);
                }
            }
        }
        let cmd_run2 = rptr(pb, PP_CMD_RUN) as *const c_char;
        if !cmd_run2.is_null() {
            let mut cr = cmd_run2 as *mut c_char;
            skip_comma_in_command(&mut cr);
            if check_command(&mut cr, c"inter".as_ptr(), 5) == 0 {
                wptr(pb, PP_CMD_RUN, 0);
            } else {
                wptr(pb, PP_CMD_RUN, cr as usize);
            }
        }
        if rptr(pb, PP_CMD_RUN) != 0 {
            part_free_list(list_part);
            return;
        }
        // Sin ncurses la C no entra en el bucle interactivo.
        log_info(8, c"\n".as_ptr());
        part_free_list(list_part);
    }
}
unsafe fn testdisk_disk_selection_cli_impl(
    verbose: c_int,
    dump_ind: c_int,
    list_disk: *const ListDisk,
    saveheader: c_int,
    cmd_device: *const c_char,
    current_cmd: *mut *mut c_char,
) -> c_int {
    // SAFETY: contrato C (testdisk_disk_selection_cli estatica, sin ncurses).
    unsafe {
        let mut current_disk: usize = 0;
        if !cmd_device.is_null() {
            let mut element = list_disk as usize;
            while element != 0 {
                let eb = element as *const u8;
                let dev = rptr(rptr(eb, LD_DISK) as *const u8, DISK_DEVICE) as *const c_char;
                if strcmp(dev, cmd_device) == 0 {
                    current_disk = element;
                }
                element = rptr(eb, LD_NEXT);
            }
        } else {
            current_disk = list_disk as usize;
        }
        if current_disk == 0 {
            log_critical(512, c"No disk found\n".as_ptr());
            return 0;
        }
        if !(*current_cmd).is_null() {
            skip_comma_in_command(current_cmd);
            let disk = rptr(current_disk as *const u8, LD_DISK) as *mut Disk;
            autodetect_arch(disk, std::ptr::null());
            autoset_unit(disk);
            if interface_check_disk_capacity(disk) == 0
                && interface_check_disk_access(disk, current_cmd) == 0
                && change_arch_type_cli(disk, verbose, current_cmd) == 0
            {
                menu_disk_impl(disk, verbose, dump_ind, saveheader, current_cmd);
            }
        }
        0
    }
}
/// `do_curses_testdisk` (`src/tdisksel.c`, sin ncurses).
/// # Safety (C ABI): list/cmd validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn do_curses_testdisk_impl(
    verbose: c_int,
    dump_ind: c_int,
    list_disk: *const ListDisk,
    saveheader: c_int,
    cmd_device: *const c_char,
    current_cmd: *mut *mut c_char,
) -> c_int {
    // SAFETY: contrato C. Divergencia: *current_cmd NULL tratado sin comando.
    unsafe {
        if !current_cmd.is_null() && !(*current_cmd).is_null() {
            return testdisk_disk_selection_cli_impl(verbose, dump_ind, list_disk, saveheader, cmd_device, current_cmd);
        }
        0
    }
}
unsafe fn menu_disk_cli_impl(
    disk_car: *mut Disk,
    verbose: c_int,
    mut dump_ind: c_int,
    saveheader: c_int,
    current_cmd: *mut *mut c_char,
) -> c_int {
    // SAFETY: contrato C (menu_disk_cli estatica).
    unsafe {
        let mut align: c_int = 1;
        let mut ask_part_order: c_int = 0;
        let mut expert: c_uint = 0;
        loop {
            skip_comma_in_command(current_cmd);
            if check_command(current_cmd, c"analyze".as_ptr(), 7) == 0
                || check_command(current_cmd, c"analyse".as_ptr(), 7) == 0
            {
                let list_part = interface_analyse(disk_car, verbose, saveheader, current_cmd);
                interface_recovery(disk_car, list_part, verbose, dump_ind, align, ask_part_order, expert, current_cmd);
                part_free_list(list_part);
            } else if check_command(current_cmd, c"geometry,".as_ptr(), 9) == 0 {
                change_geometry_cli(disk_car, current_cmd);
            } else if check_command(current_cmd, c"advanced".as_ptr(), 8) == 0 {
                interface_adv(disk_car, verbose, dump_ind, expert, current_cmd);
            } else if check_command(current_cmd, c"options,".as_ptr(), 8) == 0 {
                interface_options(&mut dump_ind, &mut align, &mut expert, current_cmd);
            } else if check_command(current_cmd, c"delete".as_ptr(), 6) == 0 {
                write_clean_table(disk_car);
            } else if check_command(current_cmd, c"mbr_code".as_ptr(), 8) == 0 {
                write_MBR_code(disk_car);
            } else {
                return 0;
            }
        }
    }
}
/// `menu_disk` (`src/tdiskop.c`, sin ncurses).
/// # Safety (C ABI): disk/cmd validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn menu_disk_impl(
    disk_car: *mut Disk,
    verbose: c_int,
    dump_ind: c_int,
    saveheader: c_int,
    current_cmd: *mut *mut c_char,
) -> c_int {
    // SAFETY: contrato C. Divergencia: *current_cmd NULL -> 0.
    unsafe {
        if !current_cmd.is_null() && !(*current_cmd).is_null() {
            return menu_disk_cli_impl(disk_car, verbose, dump_ind, saveheader, current_cmd);
        }
        0
    }
}

/// Getters harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_do_curses_photorec(
) -> unsafe extern "C" fn(*mut Params, *mut Options, *const ListDisk) -> c_int {
    do_curses_photorec_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_menu_photorec(
) -> unsafe extern "C" fn(*mut Params, *mut Options, *mut AllocData) {
    menu_photorec_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_photorec_aux(
) -> unsafe extern "C" fn(*mut Params, *const Options, *mut AllocData) -> c_int {
    photorec_aux_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_do_curses_testdisk(
) -> unsafe extern "C" fn(c_int, c_int, *const ListDisk, c_int, *const c_char, *mut *mut c_char) -> c_int {
    do_curses_testdisk_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_menu_disk(
) -> unsafe extern "C" fn(*mut Disk, c_int, c_int, c_int, *mut *mut c_char) -> c_int {
    menu_disk_impl
}
