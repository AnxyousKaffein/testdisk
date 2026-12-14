//! C ABI de `phcli.c`, escrita a mano (mismo patron que
//! `batch116-rs`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Disk = c_void;
pub type Partition = c_void;
pub type ListPart = c_void;
pub type Params = c_void;
pub type Options = c_void;
pub type AllocData = c_void;

const PP_CMD_RUN: usize = 8;
const PP_DISK: usize = 16;
const PP_PARTITION: usize = 24;
const PP_CARVE_FREE: usize = 32;
const PP_BLOCKSIZE: usize = 36;
const PO_MODE_EXT2: usize = 8;
const PO_LIST_FILE_FORMAT: usize = 24;
const FE_HINT: usize = 0;
const FE_ENABLE: usize = 8;
const FH_EXTENSION: usize = 0;
const AD_LIST_NEXT: usize = 0;
const AD_LIST_PREV: usize = 8;
const AD_START: usize = 16;
const AD_END: usize = 24;
const AD_FILE_STAT: usize = 32;
const AD_DATA: usize = 40;
const LP_PART: usize = 0;
const LP_NEXT: usize = 16;
const PART_ORDER: usize = 484;

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_info(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_error(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_critical(level: c_uint, fmt: *const c_char, ...);
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn strncmp(a: *const c_char, b: *const c_char, n: usize) -> c_int;
    fn strlen(s: *const c_char) -> usize;
    fn skip_comma_in_command(cmd: *mut *mut c_char);
    fn check_command(cmd: *mut *mut c_char, needle: *const c_char, len: usize) -> c_int;
    fn get_int_from_command(cmd: *mut *mut c_char) -> u64;
    fn json_log_partition_info(params: *mut Params);
    fn ext2_fix_group(list: *mut AllocData, disk: *mut Disk, partition: *const Partition) -> c_uint;
    fn ext2_fix_inode(list: *mut AllocData, disk: *mut Disk, partition: *const Partition) -> c_uint;
    fn init_search_space(list: *mut AllocData, disk: *mut Disk, partition: *const Partition);
    fn remove_used_space(disk: *mut Disk, partition: *const Partition, list: *mut AllocData) -> c_uint;
    fn interface_options_photorec_cli(options: *mut Options, cmd: *mut *mut c_char);
    fn change_geometry_cli(disk: *mut Disk, cmd: *mut *mut c_char);
    static need_to_stop: c_int;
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
/// Wrapper C-ABI para spacerange_cmp (td_list_add_sorted_uniq).
/// # Safety (C ABI): nodos alloc_data validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spacerange_cmp_wrap(a: *const c_void, b: *const c_void) -> c_int {
    // SAFETY: contrato C.
    unsafe { spacerange_cmp_impl(a, b) }
}
unsafe fn spacerange_cmp_impl(a: *const c_void, b: *const c_void) -> c_int {
    // SAFETY: contrato C (spacerange_cmp estatica).
    unsafe {
        let sa = (a as *const u8).add(AD_START).cast::<u64>().read_unaligned();
        let ea = (a as *const u8).add(AD_END).cast::<u64>().read_unaligned();
        let sb = (b as *const u8).add(AD_START).cast::<u64>().read_unaligned();
        let eb = (b as *const u8).add(AD_END).cast::<u64>().read_unaligned();
        port::spacerange_cmp(sa, ea, sb, eb)
    }
}
/// `td_list_add_sorted_uniq` (static inline en list_add_sorted_uniq.h).
// SAFETY: contrato C (newe/head son td_list_head validos).
unsafe fn td_list_add_sorted_uniq_impl(
    newe: *mut c_void,
    head: *mut c_void,
    compar: unsafe extern "C" fn(*const c_void, *const c_void) -> c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let mut pos = (head as *const u8).add(AD_LIST_NEXT).cast::<usize>().read_unaligned() as *mut c_void;
        let head_addr = head as usize;
        while (pos as usize) != head_addr {
            let res = compar(newe, pos);
            if res < 0 {
                // __td_list_add(newe, pos->prev, pos)
                let prev = (pos as *const u8).add(AD_LIST_PREV).cast::<usize>().read_unaligned() as *mut u8;
                (newe as *mut u8).add(AD_LIST_NEXT).cast::<usize>().write_unaligned(pos as usize);
                (newe as *mut u8).add(AD_LIST_PREV).cast::<usize>().write_unaligned(prev as usize);
                (pos as *mut u8).add(AD_LIST_PREV).cast::<usize>().write_unaligned(newe as usize);
                (prev.add(AD_LIST_NEXT) as *mut usize).write_unaligned(newe as usize);
                return 0;
            } else if res == 0 {
                return 1;
            }
            pos = (pos as *const u8).add(AD_LIST_NEXT).cast::<usize>().read_unaligned() as *mut c_void;
        }
        // td_list_add_tail(newe, head): __td_list_add(newe, head->prev, head)
        let prev = (head as *const u8).add(AD_LIST_PREV).cast::<usize>().read_unaligned() as *mut u8;
        (newe as *mut u8).add(AD_LIST_NEXT).cast::<usize>().write_unaligned(head_addr);
        (newe as *mut u8).add(AD_LIST_PREV).cast::<usize>().write_unaligned(prev as usize);
        (head as *mut u8).add(AD_LIST_PREV).cast::<usize>().write_unaligned(newe as usize);
        (prev.add(AD_LIST_NEXT) as *mut usize).write_unaligned(newe as usize);
        0
    }
}
unsafe fn list_empty(head: *const c_void) -> bool {
    // SAFETY: td_list_empty: head->next == head.
    unsafe {
        let next = (head as *const u8).add(AD_LIST_NEXT).cast::<usize>().read_unaligned();
        next == head as usize
    }
}
unsafe fn file_select_cli_impl(
    files_enable: *mut c_void,
    current_cmd: *mut *mut c_char,
) -> c_int {
    // SAFETY: contrato C (file_select_cli estatica).
    unsafe {
        log_info(8, c"\nInterface File Select\n".as_ptr());
        let mut keep_asking = false;
        loop {
            keep_asking = false;
            skip_comma_in_command(current_cmd);
            let cur = *current_cmd;
            if cur.is_null() || *cur == 0 {
                return 0;
            }
            if check_command(current_cmd, c"everything".as_ptr(), 10) == 0 {
                keep_asking = true;
                skip_comma_in_command(current_cmd);
                let enable_status: u64 = if check_command(current_cmd, c"enable".as_ptr(), 6) == 0 {
                    1
                } else if check_command(current_cmd, c"disable".as_ptr(), 7) == 0 {
                    0
                } else {
                    log_critical(512, c"Syntax error %s\n".as_ptr(), *current_cmd);
                    return -1;
                };
                let mut fe = files_enable as *mut u8;
                loop {
                    let hint = (fe.add(FE_HINT) as *const usize).read_unaligned();
                    if hint == 0 {
                        break;
                    }
                    (fe.add(FE_ENABLE) as *mut u64).write_unaligned(enable_status);
                    fe = fe.add(16);
                }
            } else {
                let extension = *current_cmd;
                let mut cmd_length = 0usize;
                while *extension.add(cmd_length) != 0 && *extension.add(cmd_length) != b',' as c_char {
                    cmd_length += 1;
                }
                let mut tmp = cmd_length;
                while *extension.add(tmp) == b',' as c_char {
                    tmp += 1;
                }
                let enable: u64;
                if strncmp(extension.add(tmp), c"enable".as_ptr(), 6) == 0 {
                    enable = 1;
                    tmp += 6;
                } else if strncmp(extension.add(tmp), c"disable".as_ptr(), 7) == 0 {
                    enable = 0;
                    tmp += 7;
                } else {
                    return 0;
                }
                let mut fe = files_enable as *mut u8;
                loop {
                    let hint = (fe.add(FE_HINT) as *const usize).read_unaligned();
                    if hint == 0 {
                        break;
                    }
                    let ext_ptr = (hint as *const u8).add(FH_EXTENSION).cast::<*const c_char>().read_unaligned();
                    if !ext_ptr.is_null()
                        && strlen(ext_ptr) == cmd_length
                        && strncmp(extension, ext_ptr, cmd_length) == 0
                    {
                        keep_asking = true;
                        (fe.add(FE_ENABLE) as *mut u64).write_unaligned(enable);
                    }
                    fe = fe.add(16);
                }
                if keep_asking {
                    *current_cmd = extension.add(tmp);
                }
            }
            if !keep_asking {
                break;
            }
        }
        0
    }
}
/// `menu_photorec_cli` (`src/phcli.c`).
/// # Safety (C ABI): list_part/params/options/list_search_space validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn menu_photorec_cli_impl(
    list_part: *mut ListPart,
    params: *mut Params,
    options: *mut Options,
    list_search_space: *mut AllocData,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let pbase = params as *mut u8;
        let mut user_blocksize: u32 = 0;
        let list_head = (list_search_space as *const u8);
        let mut mode_init_space: i32 = if list_empty(list_head as *const c_void) {
            port::INIT_SPACE_WHOLE
        } else {
            port::INIT_SPACE_PREINIT
        };
        let next_node = (list_part as *const u8).add(LP_NEXT).cast::<usize>().read_unaligned();
        let first_part = if next_node != 0 {
            ((next_node as *const u8).add(LP_PART) as *const *mut Partition).read_unaligned()
        } else {
            (*(list_part as *const *const u8)) as *mut Partition
        };
        (pbase.add(PP_PARTITION) as *mut usize).write_unaligned(first_part as usize);
        json_log_partition_info(params);
        loop {
            let cmd_ptr = (pbase.add(PP_CMD_RUN) as *mut *mut c_char).as_mut().unwrap();
            skip_comma_in_command(cmd_ptr);
            if (*cmd_ptr).is_null() || **cmd_ptr == 0 {
                return 0;
            }
            unsafe extern "C" {
                static need_to_stop: c_int;
            }
            if need_to_stop != 0 {
                return 0;
            }
            let disk = (pbase.add(PP_DISK) as *const usize).read_unaligned() as *mut Disk;
            let partition = (pbase.add(PP_PARTITION) as *const usize).read_unaligned() as *const Partition;
            if check_command(cmd_ptr, c"search".as_ptr(), 6) == 0 {
                if mode_init_space == port::INIT_SPACE_EXT2_GROUP {
                    let bs = ext2_fix_group(list_search_space, disk, partition);
                    wu32(pbase, PP_BLOCKSIZE, bs);
                    if bs == 0 {
                        log_error(128, c"Not a valid ext2/ext3/ext4 filesystem".as_ptr());
                        return -1;
                    }
                } else if mode_init_space == port::INIT_SPACE_EXT2_INODE {
                    let bs = ext2_fix_inode(list_search_space, disk, partition);
                    wu32(pbase, PP_BLOCKSIZE, bs);
                    if bs == 0 {
                        log_error(128, c"Not a valid ext2/ext3/ext4 filesystem".as_ptr());
                        return -1;
                    }
                }
                if list_empty(list_head as *const c_void) {
                    init_search_space(list_search_space, disk, partition);
                }
                let carve_free = (pbase.add(PP_CARVE_FREE) as *const i32).read_unaligned();
                if carve_free > 0 {
                    let bs = remove_used_space(disk, partition, list_search_space);
                    wu32(pbase, PP_BLOCKSIZE, bs);
                }
                if user_blocksize > 0 {
                    wu32(pbase, PP_BLOCKSIZE, user_blocksize);
                }
                return 1;
            } else if check_command(cmd_ptr, c"options".as_ptr(), 7) == 0 {
                interface_options_photorec_cli(options, cmd_ptr);
            } else if check_command(cmd_ptr, c"fileopt".as_ptr(), 7) == 0 {
                let list_fmt = (options as *const u8).add(PO_LIST_FILE_FORMAT).cast::<usize>().read_unaligned() as *mut c_void;
                if file_select_cli_impl(list_fmt, cmd_ptr) < 0 {
                    return -1;
                }
            } else if check_command(cmd_ptr, c"blocksize,".as_ptr(), 10) == 0 {
                user_blocksize = get_int_from_command(cmd_ptr) as u32;
            } else if check_command(cmd_ptr, c"geometry,".as_ptr(), 9) == 0 {
                change_geometry_cli(disk, cmd_ptr);
            } else if check_command(cmd_ptr, c"inter".as_ptr(), 5) == 0 {
                (pbase.add(PP_CMD_RUN) as *mut *mut c_char).write_unaligned(std::ptr::null_mut());
                return 0;
            } else if check_command(cmd_ptr, c"wholespace".as_ptr(), 10) == 0 {
                wi32(pbase, PP_CARVE_FREE, 0);
            } else if check_command(cmd_ptr, c"freespace".as_ptr(), 9) == 0 {
                wi32(pbase, PP_CARVE_FREE, 1);
            } else if check_command(cmd_ptr, c"ext2_group,".as_ptr(), 11) == 0 {
                (options as *mut u8).add(PO_MODE_EXT2).cast::<i32>().write_unaligned(1);
                let groupnr = get_int_from_command(cmd_ptr);
                if mode_init_space == port::INIT_SPACE_WHOLE {
                    mode_init_space = port::INIT_SPACE_EXT2_GROUP;
                }
                if mode_init_space == port::INIT_SPACE_EXT2_GROUP {
                    let new_space = malloc(48) as *mut u8;
                    w64(new_space, AD_START, groupnr);
                    w64(new_space, AD_END, groupnr);
                    (new_space.add(AD_FILE_STAT) as *mut usize).write_unaligned(0);
                    (new_space.add(AD_DATA) as *mut u64).write_unaligned(1);
                    if td_list_add_sorted_uniq_impl(
                        new_space as *mut c_void,
                        list_head as *mut c_void,
                        spacerange_cmp_wrap,
                    ) != 0
                    {
                        libc_free(new_space.cast::<c_void>());
                    }
                }
            } else if check_command(cmd_ptr, c"ext2_inode,".as_ptr(), 11) == 0 {
                (options as *mut u8).add(PO_MODE_EXT2).cast::<i32>().write_unaligned(1);
                let inodenr = get_int_from_command(cmd_ptr);
                if mode_init_space == port::INIT_SPACE_WHOLE {
                    mode_init_space = port::INIT_SPACE_EXT2_INODE;
                }
                if mode_init_space == port::INIT_SPACE_EXT2_INODE {
                    let new_space = malloc(48) as *mut u8;
                    w64(new_space, AD_START, inodenr);
                    w64(new_space, AD_END, inodenr);
                    (new_space.add(AD_FILE_STAT) as *mut usize).write_unaligned(0);
                    (new_space.add(AD_DATA) as *mut u64).write_unaligned(1);
                    if td_list_add_sorted_uniq_impl(
                        new_space as *mut c_void,
                        list_head as *mut c_void,
                        spacerange_cmp_wrap,
                    ) != 0
                    {
                        libc_free(new_space.cast::<c_void>());
                    }
                }
            } else if **cmd_ptr >= b'0' as c_char && **cmd_ptr <= b'9' as c_char {
                let order = get_int_from_command(cmd_ptr) as u32;
                let mut el = list_part as usize;
                while el != 0 {
                    let part = (*(el as *const *const u8)) as *const u8;
                    let po = (part.add(PART_ORDER) as *const u32).read_unaligned();
                    if po == order {
                        break;
                    }
                    el = (el as *const u8).add(LP_NEXT).cast::<usize>().read_unaligned();
                }
                if el != 0 {
                    let part = (*(el as *const *const u8)) as *mut Partition;
                    (pbase.add(PP_PARTITION) as *mut usize).write_unaligned(part as usize);
                    json_log_partition_info(params);
                }
            } else {
                log_critical(
                    512,
                    c"Syntax error in command line: %s\n".as_ptr(),
                    *cmd_ptr,
                );
                return -1;
            }
        }
    }
}

/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_menu_photorec_cli() -> unsafe extern "C" fn(*mut ListPart, *mut Params, *mut Options, *mut AllocData) -> c_int {
    menu_photorec_cli_impl
}
/// Wrapper C-ABI para file_select_cli (expuesto al harness).
/// # Safety (C ABI): files_enable/current_cmd validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_select_cli_wrap(
    files_enable: *mut c_void,
    current_cmd: *mut *mut c_char,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { file_select_cli_impl(files_enable, current_cmd) }
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_select_cli() -> unsafe extern "C" fn(*mut c_void, *mut *mut c_char) -> c_int {
    file_select_cli_wrap
}
