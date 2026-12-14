//! C ABI de `dir.c`, escrita a mano (mismo patron que
//! `batch117-rs`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Disk = c_void;
pub type Partition = c_void;
pub type DirData = c_void;
pub type FileInfo = c_void;

const FI_LIST: usize = 0;
const FI_NAME: usize = 16;
const FI_INO: usize = 24;
const FI_MODE: usize = 28;
const FI_UID: usize = 32;
const FI_GID: usize = 36;
const FI_SIZE: usize = 40;
const FI_MTIME: usize = 56;
const FI_STATUS: usize = 72;
const DD_CURDIR: usize = 8;
const DD_CURDIR_LEN: usize = 1024;
const DD_INODE: usize = 1032;
const DD_VERBOSE: usize = 1040;
const DD_PARAM: usize = 1044;
const DD_GET_DIR: usize = 1056;
const DD_COPY_FILE: usize = 1064;
const DD_CLOSE: usize = 1072;
const DD_LOCAL_DIR: usize = 1080;
const MAX_DIR_NBR: u32 = 256;
const FLAG_LIST_PATHNAME: u32 = 8;
const FILE_STATUS_DELETED: u32 = 1;

static mut DIR_NBR: u32 = 0;
static mut INODE_KNOWN: [u64; 256] = [0; 256];

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_info(level: c_uint, fmt: *const c_char, ...);
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn strdup(s: *const c_char) -> *mut c_char;
    fn strlen(s: *const c_char) -> usize;
    fn strcpy(dst: *mut c_char, src: *const c_char) -> *mut c_char;
    fn strcat(dst: *mut c_char, src: *const c_char) -> *mut c_char;
    fn strcmp(a: *const c_char, b: *const c_char) -> c_int;
    fn strncmp(a: *const c_char, b: *const c_char, n: usize) -> c_int;
    fn strncpy(dst: *mut c_char, src: *const c_char, n: usize) -> *mut c_char;
    fn strchr(s: *const c_char, c: c_int) -> *mut c_char;
    fn strrchr(s: *const c_char, c: c_int) -> *mut c_char;
    fn memcpy(dst: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    fn localtime_r(timep: *const i64, result: *mut c_void) -> *mut c_void;
    fn snprintf(dst: *mut c_char, n: usize, fmt: *const c_char, ...) -> c_int;
    fn log_partition(disk: *const Disk, partition: *const Partition);
    fn chmod(pathname: *const c_char, mode: u32) -> c_int;
    fn getcwd(buf: *mut c_char, size: usize) -> *mut c_char;
    fn mkdir(pathname: *const c_char, mode: u32) -> c_int;
    fn fopen(pathname: *const c_char, mode: *const c_char) -> *mut c_void;
    fn __errno_location() -> *mut c_int;
}
unsafe fn errno_val() -> c_int {
    // SAFETY: errno TLS via __errno_location.
    unsafe { *__errno_location() }
}

type GetDirFn = unsafe extern "C" fn(*mut Disk, *const Partition, *mut DirData, u64, *mut FileInfo) -> c_int;
type CopyFileFn = unsafe extern "C" fn(*mut Disk, *const Partition, *mut DirData, *const FileInfo) -> c_int;

unsafe fn rd_u32(p: *const u8, off: usize) -> u32 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const u32).read_unaligned() }
}
unsafe fn rd_u64(p: *const u8, off: usize) -> u64 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const u64).read_unaligned() }
}
unsafe fn cstr_at(p: *const u8, off: usize) -> Vec<u8> {
    // SAFETY: cadena C en el campo.
    unsafe {
        let base = p.add(off) as *const c_char;
        let mut n = 0usize;
        while *base.add(n) != 0 {
            n += 1;
        }
        std::slice::from_raw_parts(base as *const u8, n).to_vec()
    }
}
unsafe fn set_datestr_impl(datestr: *mut c_char, n: usize, timev: i64) -> c_int {
    // SAFETY: contrato C (set_datestr).
    unsafe {
        if timev == 0 {
            strncpy(datestr, c"                 ".as_ptr(), n);
            return 0;
        }
        // struct tm (linux x86_64): tm_sec@0, tm_min@4, tm_hour@8,
        // tm_mday@12, tm_mon@16, tm_year@20 (todos int).
        let mut tmp = [0u8; 64];
        let tm = localtime_r(&timev, tmp.as_mut_ptr() as *mut c_void);
        if tm.is_null() {
            strncpy(datestr, c"                 ".as_ptr(), n);
            return 0;
        }
        let mday = (tm as *const u8).add(12).cast::<i32>().read_unaligned();
        let mon = (tm as *const u8).add(16).cast::<i32>().read_unaligned() as usize;
        let year = (tm as *const u8).add(20).cast::<i32>().read_unaligned();
        let hour = (tm as *const u8).add(8).cast::<i32>().read_unaligned();
        let min = (tm as *const u8).add(4).cast::<i32>().read_unaligned();
        let mon_str = match port::MONSTR.get(mon) {
            Some(s) => *s,
            None => "?",
        };
        let full_year = 1900 + year;
        let text = format!("{:2}-{}-{:4} {:02}:{:02}", mday, mon_str, full_year, hour, min);
        let bytes = text.as_bytes();
        let mut i = 0usize;
        while i < n - 1 && i < bytes.len() {
            *datestr.add(i) = bytes[i] as c_char;
            i += 1;
        }
        *datestr.add(i.min(n - 1)) = 0;
        if full_year >= 2000 { 1 } else { 0 }
    }
}
unsafe fn cstr_bytes(p: *const c_char) -> Vec<u8> {
    // SAFETY: cadena C valida.
    unsafe {
        let mut n = 0usize;
        while *p.add(n) != 0 {
            n += 1;
        }
        std::slice::from_raw_parts(p as *const u8, n).to_vec()
    }
}
unsafe fn fi_entry(node: *const u8) -> *const u8 {
    // SAFETY: file_info_t.list es el primer campo (offset 0).
    node
}
unsafe fn dir_list_nodes(head_list: *const u8) -> Vec<*const u8> {
    // SAFETY: lista circular td_list_head en file_info_t@0.
    unsafe {
        let mut out = Vec::new();
        let mut cur = (head_list.add(FI_LIST) as *const usize).read_unaligned() as *const u8;
        let head = head_list.add(FI_LIST);
        while cur != head {
            out.push(fi_entry(cur));
            cur = (cur.add(FI_LIST) as *const usize).read_unaligned() as *const u8;
        }
        out
    }
}
/// `mode_string` (`src/dir.c`).
/// # Safety (C ABI): str valido con >=11 bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mode_string_impl(mode: c_uint, s: *mut c_char) {
    // SAFETY: contrato C.
    unsafe {
        let bytes = port::mode_string(mode);
        for i in 0..11 {
            *s.add(i) = bytes[i] as c_char;
        }
    }
}
/// `set_datestr` (`src/dir.c`).
/// # Safety (C ABI): datestr valido con n bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn set_datestr_impl_pub(datestr: *mut c_char, n: usize, timev: i64) -> c_int {
    // SAFETY: contrato C.
    unsafe { set_datestr_impl(datestr, n, timev) }
}
/// `dir_aff_log` (`src/dir.c`).
/// # Safety (C ABI): dir_data/dir_list validos (dir_data puede ser nulo).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dir_aff_log_impl(dir_data: *const DirData, dir_list: *const FileInfo) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let mut test_date = 0;
        if !dir_data.is_null() {
            let curdir = (dir_data as *const u8).add(DD_CURDIR) as *const c_char;
            log_info(8, c"Directory %s\n".as_ptr(), curdir);
        }
        let nodes = dir_list_nodes(dir_list as *const u8);
        for node in nodes {
            let mut datestr = [0u8; 80];
            let mut sbuf = [0u8; 11];
            test_date = set_datestr_impl(datestr.as_mut_ptr() as *mut c_char, 80, rd_u64(node, FI_MTIME) as i64);
            mode_string_impl(rd_u32(node, FI_MODE), sbuf.as_mut_ptr() as *mut c_char);
            let status = rd_u32(node, FI_STATUS);
            log_info(8, if status & FILE_STATUS_DELETED != 0 { c"X".as_ptr() } else { c" ".as_ptr() });
            let name_ptr = (node.add(FI_NAME) as *const *const c_char).read_unaligned();
            log_info(
                8,
                c"%7lu %s %5u  %5u %9llu %s ".as_ptr(),
                rd_u32(node, FI_INO) as u64,
                sbuf.as_ptr() as *const c_char,
                rd_u32(node, FI_UID),
                rd_u32(node, FI_GID),
                rd_u64(node, FI_SIZE),
                datestr.as_ptr() as *const c_char,
            );
            if !dir_data.is_null() {
                let param = rd_u32(dir_data as *const u8, DD_PARAM);
                if param & FLAG_LIST_PATHNAME != 0 {
                    let base = (dir_data as *const u8).add(DD_CURDIR);
                    let second = *base.add(1);
                    if second != 0 {
                        log_info(8, c"%s/".as_ptr(), base as *const c_char);
                    } else {
                        log_info(8, c"/".as_ptr());
                    }
                }
            }
            log_info(8, c"%s\n".as_ptr(), name_ptr);
        }
        test_date
    }
}
/// `log_list_file` (`src/dir.c`).
/// # Safety (C ABI): disk/partition/list validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn log_list_file_impl(
    disk: *const Disk,
    partition: *const Partition,
    dir_data: *const DirData,
    list: *const FileInfo,
) {
    // SAFETY: contrato C.
    unsafe {
        log_partition(disk, partition);
        if !dir_data.is_null() {
            let curdir = (dir_data as *const u8).add(DD_CURDIR) as *const c_char;
            log_info(8, c"Directory %s\n".as_ptr(), curdir);
        }
        let nodes = dir_list_nodes(list as *const u8);
        for node in nodes {
            let mut datestr = [0u8; 80];
            let mut sbuf = [0u8; 11];
            let status = rd_u32(node, FI_STATUS);
            log_info(8, if status & FILE_STATUS_DELETED != 0 { c"X".as_ptr() } else { c" ".as_ptr() });
            set_datestr_impl(datestr.as_mut_ptr() as *mut c_char, 80, rd_u64(node, FI_MTIME) as i64);
            mode_string_impl(rd_u32(node, FI_MODE), sbuf.as_mut_ptr() as *mut c_char);
            let name_ptr = (node.add(FI_NAME) as *const *const c_char).read_unaligned();
            log_info(8, c"%7lu ".as_ptr(), rd_u32(node, FI_INO) as u64);
            log_info(
                8,
                c"%s %5u %5u ".as_ptr(),
                sbuf.as_ptr() as *const c_char,
                rd_u32(node, FI_UID),
                rd_u32(node, FI_GID),
            );
            log_info(8, c"%9llu".as_ptr(), rd_u64(node, FI_SIZE));
            log_info(8, c" %s %s\n".as_ptr(), datestr.as_ptr() as *const c_char, name_ptr);
        }
    }
}
unsafe fn delete_list_file_impl(file_info: *mut FileInfo) -> c_uint {
    // SAFETY: contrato C (delete_list_file).
    unsafe {
        let mut nbr: c_uint = 0;
        let head = (file_info as *mut u8).add(FI_LIST);
        let mut cur = (head as *const usize).read_unaligned() as *mut u8;
        while cur != head {
            let next = (cur.add(FI_LIST) as *const usize).read_unaligned() as *mut u8;
            let name_ptr = (cur.add(FI_NAME) as *const *mut c_void).read_unaligned();
            libc_free(name_ptr);
            // td_list_del(cur)
            let prev = (cur.add(FI_LIST + 8) as *const usize).read_unaligned() as *mut u8;
            (prev.add(FI_LIST) as *mut usize).write_unaligned(next as usize);
            (next.add(FI_LIST + 8) as *mut usize).write_unaligned(prev as usize);
            libc_free(cur.cast::<c_void>());
            nbr += 1;
            cur = next;
        }
        nbr
    }
}
/// `delete_list_file` (`src/dir.c`).
/// # Safety (C ABI): file_info valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn delete_list_file_pub(file_info: *mut FileInfo) -> c_uint {
    // SAFETY: contrato C.
    unsafe { delete_list_file_impl(file_info) }
}
unsafe fn is_inode_valid_impl(node: *const u8, dir_nbr: u32) -> c_int {
    // SAFETY: contrato C (is_inode_valid estatica).
    unsafe {
        let new_inode = rd_u32(node, FI_INO) as u64;
        if new_inode < 2 {
            return 0;
        }
        let name_ptr = (node.add(FI_NAME) as *const *const c_char).read_unaligned();
        if strcmp(name_ptr, c"..".as_ptr()) == 0 {
            return 0;
        }
        for i in 0..dir_nbr as usize {
            if i < 256 && INODE_KNOWN[i] == new_inode {
                return 0;
            }
        }
        1
    }
}
unsafe fn dir_whole_partition_log_aux_impl(
    disk: *mut Disk,
    partition: *const Partition,
    dir_data: *mut DirData,
    inode: u64,
) -> c_int {
    // SAFETY: contrato C (recursiva, con estado estatico).
    unsafe {
        let curdir_ptr = (dir_data as *mut u8).add(DD_CURDIR);
        let current_directory_namelength = strlen(curdir_ptr as *const c_char);
        let mut dir_list = vec![0u8; 80];
        let head = dir_list.as_mut_ptr().add(FI_LIST);
        (head as *mut usize).write_unaligned(head as usize);
        (head.add(8) as *mut usize).write_unaligned(head as usize);
        if DIR_NBR == MAX_DIR_NBR {
            return 1;
        }
        let verbose = (dir_data as *const u8).add(DD_VERBOSE).cast::<i32>().read_unaligned();
        if verbose > 0 {
            log_info(8, c"\ndir_partition inode=%lu\n".as_ptr(), inode);
        }
        let get_dir_fp = (dir_data as *const u8).add(DD_GET_DIR).cast::<usize>().read_unaligned();
        if get_dir_fp != 0 {
            let f: GetDirFn = std::mem::transmute(get_dir_fp);
            f(disk, partition, dir_data, inode, dir_list.as_mut_ptr() as *mut FileInfo);
        }
        dir_aff_log_impl(dir_data, dir_list.as_ptr() as *const FileInfo);
        INODE_KNOWN[DIR_NBR as usize] = inode;
        DIR_NBR += 1;
        let nodes = dir_list_nodes(dir_list.as_ptr());
        for node in nodes {
            let mode = rd_u32(node, FI_MODE);
            let name_ptr = (node.add(FI_NAME) as *const *const c_char).read_unaligned();
            let name_len = strlen(name_ptr);
            if mode & 0o170000 == 0o040000
                && is_inode_valid_impl(node, DIR_NBR) > 0
                && strlen(curdir_ptr as *const c_char) + 1 + name_len < DD_CURDIR_LEN - 1
            {
                if strcmp(curdir_ptr as *const c_char, c"/".as_ptr()) != 0 {
                    strcat(curdir_ptr as *mut c_char, c"/".as_ptr());
                }
                strcat(curdir_ptr as *mut c_char, name_ptr);
                dir_whole_partition_log_aux_impl(disk, partition, dir_data, rd_u32(node, FI_INO) as u64);
                *curdir_ptr.add(current_directory_namelength) = 0;
            }
        }
        delete_list_file_impl(dir_list.as_mut_ptr() as *mut FileInfo);
        DIR_NBR -= 1;
        0
    }
}
/// `dir_whole_partition_log` (`src/dir.c`).
/// # Safety (C ABI): disk/partition/dir_data validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dir_whole_partition_log_impl(
    disk: *mut Disk,
    partition: *const Partition,
    dir_data: *mut DirData,
    inode: u64,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        log_partition(disk, partition);
        dir_whole_partition_log_aux_impl(disk, partition, dir_data, inode)
    }
}
unsafe fn dir_whole_partition_copy_aux_impl(
    disk: *mut Disk,
    partition: *const Partition,
    dir_data: *mut DirData,
    inode: u64,
    copy_ok: *mut c_uint,
    copy_bad: *mut c_uint,
) -> c_int {
    // SAFETY: contrato C (recursiva, estado estatico).
    unsafe {
        let curdir_ptr = (dir_data as *mut u8).add(DD_CURDIR);
        let current_directory_namelength = strlen(curdir_ptr as *const c_char);
        let mut dir_list = vec![0u8; 80];
        let head = dir_list.as_mut_ptr().add(FI_LIST);
        (head as *mut usize).write_unaligned(head as usize);
        (head.add(8) as *mut usize).write_unaligned(head as usize);
        if DIR_NBR == MAX_DIR_NBR {
            return 1;
        }
        let get_dir_fp = (dir_data as *const u8).add(DD_GET_DIR).cast::<usize>().read_unaligned();
        if get_dir_fp != 0 {
            let f: GetDirFn = std::mem::transmute(get_dir_fp);
            f(disk, partition, dir_data, inode, dir_list.as_mut_ptr() as *mut FileInfo);
        }
        INODE_KNOWN[DIR_NBR as usize] = inode;
        DIR_NBR += 1;
        let nodes = dir_list_nodes(dir_list.as_ptr());
        for node in nodes {
            let name_ptr = (node.add(FI_NAME) as *const *const c_char).read_unaligned();
            let mode = rd_u32(node, FI_MODE);
            if strlen(curdir_ptr as *const c_char) + 1 + strlen(name_ptr) < DD_CURDIR_LEN - 1 {
                if strcmp(curdir_ptr as *const c_char, c"/".as_ptr()) != 0 {
                    strcat(curdir_ptr as *mut c_char, c"/".as_ptr());
                }
                strcat(curdir_ptr as *mut c_char, name_ptr);
                if mode & 0o170000 == 0o040000 {
                    if is_inode_valid_impl(node, DIR_NBR) > 0 {
                        dir_whole_partition_copy_aux_impl(
                            disk,
                            partition,
                            dir_data,
                            rd_u32(node, FI_INO) as u64,
                            copy_ok,
                            copy_bad,
                        );
                    }
                } else if mode & 0o170000 == 0o100000 {
                    let copy_fp = (dir_data as *const u8).add(DD_COPY_FILE).cast::<usize>().read_unaligned();
                    let rc = if copy_fp != 0 {
                        let f: CopyFileFn = std::mem::transmute(copy_fp);
                        f(disk, partition, dir_data, node as *const FileInfo)
                    } else {
                        -1
                    };
                    if rc == 0 {
                        *copy_ok = (*copy_ok).wrapping_add(1);
                    } else {
                        *copy_bad = (*copy_bad).wrapping_add(1);
                    }
                }
            }
            *curdir_ptr.add(current_directory_namelength) = 0;
        }
        delete_list_file_impl(dir_list.as_mut_ptr() as *mut FileInfo);
        DIR_NBR -= 1;
        0
    }
}
/// `dir_whole_partition_copy` (`src/dir.c`).
/// # Safety (C ABI): disk/partition/dir_data validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dir_whole_partition_copy_impl(
    disk: *mut Disk,
    partition: *const Partition,
    dir_data: *mut DirData,
    inode: u64,
) {
    // SAFETY: contrato C.
    unsafe {
        let mut copy_ok: c_uint = 0;
        let mut copy_bad: c_uint = 0;
        let dst_directory = malloc(4096) as *mut c_char;
        if dst_directory.is_null() {
            return;
        }
        *dst_directory = b'.' as c_char;
        *dst_directory.add(1) = 0;
        if getcwd(dst_directory, 4096).is_null() {
            libc_free(dst_directory.cast::<c_void>());
            return;
        }
        (dir_data as *mut u8).add(DD_LOCAL_DIR).cast::<*mut c_void>().write_unaligned(dst_directory.cast::<c_void>());
        dir_whole_partition_copy_aux_impl(disk, partition, dir_data, inode, &mut copy_ok, &mut copy_bad);
        log_info(8, c"Copy done! %u ok, %u failed".as_ptr(), copy_ok, copy_bad);
    }
}
/// `filesort` (`src/dir.c`).
/// # Safety (C ABI): nodos file_info validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn filesort_impl(a: *const c_void, b: *const c_void) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let a_node = a as *const u8;
        let b_node = b as *const u8;
        let a_mode = rd_u32(a_node, FI_MODE);
        let b_mode = rd_u32(b_node, FI_MODE);
        let a_name = (a_node.add(FI_NAME) as *const *const c_char).read_unaligned();
        let b_name = (b_node.add(FI_NAME) as *const *const c_char).read_unaligned();
        let a_bytes = cstr_bytes(a_name);
        let b_bytes = cstr_bytes(b_name);
        port::filesort_cmp(a_mode, &a_bytes, b_mode, &b_bytes)
    }
}
unsafe fn mode_xlate_impl(lmode: u32) -> u32 {
    // SAFETY: tabla S_IRUSR..S_IXOTH de sys/stat.h (coincide en Linux).
    let pairs: [(u32, u32); 9] = [
        (0o400, 0o400),
        (0o200, 0o200),
        (0o100, 0o100),
        (0o040, 0o040),
        (0o020, 0o020),
        (0o010, 0o010),
        (0o004, 0o004),
        (0o002, 0o002),
        (0o001, 0o001),
    ];
    let mut mode = 0u32;
    for (lmask, mask) in pairs {
        if lmode & lmask != 0 {
            mode |= mask;
        }
    }
    mode
}
/// `set_mode` (`src/dir.c`).
/// # Safety (C ABI): pathname valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn set_mode_impl(pathname: *const c_char, mode: c_uint) -> c_int {
    // SAFETY: contrato C (HAVE_CHMOD=1 en Linux).
    unsafe { chmod(pathname, mode_xlate_impl(mode)) }
}
unsafe fn strip_fn_impl(fn_buf: *mut c_char) {
    // SAFETY: contrato C (strip_fn estatica).
    unsafe {
        let slice = std::slice::from_raw_parts_mut(fn_buf as *mut u8, {
            let mut n = 0usize;
            while *fn_buf.add(n) != 0 {
                n += 1;
            }
            n + 1
        });
        port::strip_fn(slice);
    }
}
unsafe fn filename_convert_impl(dst: *mut c_char, src: *const c_char, n: usize) -> usize {
    // SAFETY: contrato C (variante Linux: copia directa).
    unsafe {
        let src_len = strlen(src);
        let take = n.min(src_len);
        memcpy(dst.cast::<c_void>(), src.cast::<c_void>(), take);
        *dst.add(take) = 0;
        take
    }
}
/// `gen_local_filename` (`src/dir.c`).
/// # Safety (C ABI): filename valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen_local_filename_impl(filename: *const c_char) -> *mut c_char {
    // SAFETY: contrato C.
    unsafe {
        let l = strlen(filename);
        let dst = malloc(l + 1) as *mut c_char;
        if dst.is_null() {
            return std::ptr::null_mut();
        }
        filename_convert_impl(dst, filename, l);
        dst
    }
}
/// `mkdir_local` (`src/dir.c`).
/// # Safety (C ABI): pathname valido; localroot puede ser nulo.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mkdir_local_impl(localroot: *const c_char, pathname: *const c_char) -> *mut c_char {
    // SAFETY: contrato C.
    unsafe {
        let l1 = if localroot.is_null() { 0 } else { strlen(localroot) };
        let l2 = strlen(pathname);
        let localdir = malloc(l1 + l2 + 1) as *mut c_char;
        if localdir.is_null() {
            return std::ptr::null_mut();
        }
        if !localroot.is_null() {
            memcpy(localdir.cast::<c_void>(), localroot.cast::<c_void>(), l1);
        }
        memcpy(localdir.add(l1).cast::<c_void>(), pathname.cast::<c_void>(), l2 + 1);
        if mkdir(localdir, 0o775) >= 0 || errno_val() == 17 {
            return localdir;
        }
        if !localroot.is_null() {
            memcpy(localdir.cast::<c_void>(), localroot.cast::<c_void>(), l1);
        }
        *localdir.add(l1) = 0;
        let mut src = pathname;
        let mut dst = localdir.add(l1);
        while *src != 0 {
            let src_org = src;
            let dst_org = dst;
            let mut n = 0usize;
            while *src != 0 && (n == 0 || *src != b'/' as c_char) {
                *dst = *src;
                dst = dst.add(1);
                src = src.add(1);
                n += 1;
            }
            *dst = 0;
            if mkdir(localdir, 0o775) < 0 && errno_val() == 22 {
                let l = filename_convert_impl(dst_org, src_org, n);
                dst = dst_org.add(l);
                let _ = mkdir(localdir, 0o775);
            }
        }
        localdir
    }
}
/// `mkdir_local_for_file` (`src/dir.c`).
/// # Safety (C ABI): filename valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mkdir_local_for_file_impl(filename: *const c_char) {
    // SAFETY: contrato C.
    unsafe {
        let dir = strdup(filename);
        if dir.is_null() {
            return;
        }
        let sep = strrchr(dir, b'/' as c_int);
        if !sep.is_null() {
            *sep = 0;
            let made = mkdir_local_impl(std::ptr::null(), dir);
            libc_free(made.cast::<c_void>());
        }
        libc_free(dir.cast::<c_void>());
    }
}
/// `fopen_local` (`src/dir.c`).
/// # Safety (C ABI): localfilename/localroot/filename validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fopen_local_impl(
    localfilename: *mut *mut c_char,
    localroot: *const c_char,
    filename: *const c_char,
) -> *mut c_void {
    // SAFETY: contrato C.
    unsafe {
        let l1 = strlen(localroot);
        let l2 = strlen(filename);
        let dst = malloc(l1 + l2 + 1) as *mut c_char;
        if dst.is_null() {
            return std::ptr::null_mut();
        }
        memcpy(dst.cast::<c_void>(), localroot.cast::<c_void>(), l1);
        memcpy(dst.add(l1).cast::<c_void>(), filename.cast::<c_void>(), l2 + 1);
        *localfilename = dst;
        strip_fn_impl(dst);
        let f_out = fopen(dst, c"wb".as_ptr());
        if !f_out.is_null() {
            return f_out;
        }
        memcpy(dst.cast::<c_void>(), localroot.cast::<c_void>(), l1 + 1);
        let mut dst_ptr = dst.add(l1);
        let mut src = filename;
        let mut dst_org = dst_ptr;
        let mut src_org = src;
        while *src != 0 {
            src_org = src;
            dst_org = dst_ptr;
            let mut n = 0usize;
            while *src != 0 && (n == 0 || *src != b'/' as c_char) {
                *dst_ptr = *src;
                dst_ptr = dst_ptr.add(1);
                src = src.add(1);
                n += 1;
            }
            *dst_ptr = 0;
            if *src != 0 && mkdir_local_impl(std::ptr::null(), dst).is_null() {
                // (la C llama mkdir(*localfilename,0775) directamente)
            }
            if *src != 0 {
                // mkdir sobre la ruta parcial acumulada en dst:
                if mkdir(*localfilename, 0o775) < 0 && errno_val() == 22 {
                    let l = filename_convert_impl(dst_org, src_org, n);
                    dst_ptr = dst_org.add(l);
                    let _ = mkdir(*localfilename, 0o775);
                }
            }
        }
        let f2 = fopen(*localfilename, c"wb".as_ptr());
        if !f2.is_null() {
            return f2;
        }
        filename_convert_impl(dst_org, src_org, l2);
        fopen(*localfilename, c"wb".as_ptr())
    }
}

// Getters para el harness shadow.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_mode_string() -> unsafe extern "C" fn(c_uint, *mut c_char) {
    mode_string_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_set_datestr() -> unsafe extern "C" fn(*mut c_char, usize, i64) -> c_int {
    set_datestr_impl_pub
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_dir_aff_log() -> unsafe extern "C" fn(*const DirData, *const FileInfo) -> c_int {
    dir_aff_log_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_log_list_file() -> unsafe extern "C" fn(*const Disk, *const Partition, *const DirData, *const FileInfo) {
    log_list_file_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_delete_list_file() -> unsafe extern "C" fn(*mut FileInfo) -> c_uint {
    delete_list_file_pub
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_dir_whole_partition_log() -> unsafe extern "C" fn(*mut Disk, *const Partition, *mut DirData, u64) -> c_int {
    dir_whole_partition_log_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_dir_whole_partition_copy() -> unsafe extern "C" fn(*mut Disk, *const Partition, *mut DirData, u64) {
    dir_whole_partition_copy_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_filesort() -> unsafe extern "C" fn(*const c_void, *const c_void) -> c_int {
    filesort_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_set_mode() -> unsafe extern "C" fn(*const c_char, c_uint) -> c_int {
    set_mode_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_gen_local_filename() -> unsafe extern "C" fn(*const c_char) -> *mut c_char {
    gen_local_filename_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_mkdir_local() -> unsafe extern "C" fn(*const c_char, *const c_char) -> *mut c_char {
    mkdir_local_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_mkdir_local_for_file() -> unsafe extern "C" fn(*const c_char) {
    mkdir_local_for_file_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_fopen_local() -> unsafe extern "C" fn(*mut *mut c_char, *const c_char, *const c_char) -> *mut c_void {
    fopen_local_impl
}
