//! C ABI de `fat_unformat.c` (build sin ncurses, con
//! HAVE_MKDIR), escrita a mano (mismo patron que
//! `batch134-rs`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.
//!
//! Divergencias documentadas (mismas que en lotes
//! anteriores): `need_to_stop` se lee del simbolo
//! exportado del arbol (batch130/131); donde la C
//! desreferenciara punteros nulos validos segun el
//! contrato, el puerto devuelve 0 sin tocar nada.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Disk = c_void;
pub type Partition = c_void;
pub type Params = c_void;
pub type Options = c_void;
pub type AllocData = c_void;
pub type FileInfo = c_void;

const DISK_PREAD_FN: usize = 336;
const DISK_SECTOR_SIZE: usize = 472;
const PART_OFFSET: usize = 384;
const PART_SIZE: usize = 392;
const PP_DISK: usize = 16;
const PP_PARTITION: usize = 24;
const PP_BLOCKSIZE: usize = 36;
const PP_REAL_START: usize = 48;
const PP_RECUP_DIR: usize = 56;
const PP_DIR_NUM: usize = 64;
const PP_FILE_NBR: usize = 68;
const PP_OFFSET: usize = 80;
const PO_VERBOSE: usize = 20;
const AD_LIST_NEXT: usize = 0;
const AD_LIST_PREV: usize = 8;
const AD_START: usize = 16;
const AD_END: usize = 24;
const FI_NAME: usize = 16;
const FI_INO: usize = 24;
const FI_MODE: usize = 28;
const FI_SIZE: usize = 40;
const FI_ATIME: usize = 48;
const FI_MTIME: usize = 56;
const SC_SECTOR: usize = 0;
const SC_CLUSTER: usize = 4;
const LINUX_S_IFMT: u32 = 0o170000;
const LINUX_S_IFDIR: u32 = 0o040000;
const LINUX_S_IFREG: u32 = 0o100000;
const UP_UNK: i32 = 0;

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
    fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> c_int;
    fn strlen(s: *const c_char) -> usize;
    fn strcmp(a: *const c_char, b: *const c_char) -> c_int;
    fn snprintf(dst: *mut c_char, n: usize, fmt: *const c_char, ...) -> c_int;
    fn fopen(path: *const c_char, mode: *const c_char) -> *mut c_void;
    fn fclose(f: *mut c_void) -> c_int;
    fn fwrite(ptr: *const c_void, size: usize, n: usize, f: *mut c_void) -> usize;
    fn mkdir(path: *const c_char, mode: u32) -> c_int;
    fn time(t: *mut i64) -> i64;
    fn posix_memalign(memptr: *mut *mut c_void, align: usize, size: usize) -> c_int;
    fn set_date(pathname: *const c_char, actime: i64, modtime: i64) -> c_int;
    fn display_message(msg: *const c_char);
    fn info_list_search_space(
        l: *const AllocData,
        cur: *const AllocData,
        ss: c_uint,
        kcf: c_int,
        verbose: c_int,
    );
    fn update_blocksize(bs: c_uint, l: *mut AllocData, offset: u64);
    fn del_search_space(l: *mut AllocData, start: u64, end: u64);
    fn set_search_start(
        params: *mut Params,
        cur: *mut *mut AllocData,
        l: *mut AllocData,
    ) -> u64;
    fn is_fat_directory(buffer: *const u8) -> c_int;
    fn fat_get_cluster_from_entry(entry: *const u8) -> c_uint;
    fn find_sectors_per_cluster_aux(
        sc: *const u8,
        n: c_uint,
        spc: *mut c_uint,
        off: *mut u64,
        verbose: c_int,
        part_size_sectors: usize,
        upart: c_int,
    ) -> c_int;
    fn dir_fat_aux(buffer: *const u8, size: c_uint, param: c_uint, list: *mut FileInfo) -> c_int;
    fn dir_aff_log(dir_data: *const c_void, list: *const FileInfo) -> c_int;
    fn delete_list_file(list: *mut FileInfo) -> c_uint;
    static need_to_stop: c_int;
}

type PreadFn = unsafe extern "C" fn(*mut Disk, *mut c_void, c_uint, u64) -> c_int;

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
unsafe fn strip_fn_impl(fn_ptr: *mut c_char) {
    // SAFETY: contrato C (strip_fn estatica).
    unsafe {
        let bytes = fn_ptr as *mut u8;
        let nul = strlen(fn_ptr);
        let mut i = port::strip_len(std::slice::from_raw_parts(bytes, nul + 1), nul);
        if i == 0 && nul > 0 && (*bytes == b' ' || *bytes == b'.') {
            *bytes.add(i) = b'_';
            i += 1;
        }
        *bytes.add(i) = 0;
    }
}
unsafe fn fat_copy_file_impl(
    disk: *mut Disk,
    partition_: *const Partition,
    cluster_size: c_uint,
    start_data: u64,
    recup_dir: *const c_char,
    dir_num: c_uint,
    inode_num: c_uint,
    file_ptr: *const FileInfo,
) -> i32 {
    // SAFETY: contrato C (fat_copy_file estatica).
    unsafe {
        let sector_size = r64(disk as *const u8, DISK_SECTOR_SIZE) as u64;
        let part_size = r64(partition_ as *const u8, PART_SIZE);
        let part_off = r64(partition_ as *const u8, PART_OFFSET);
        let file_size0 = r64(file_ptr as *const u8, FI_SIZE) as u32;
        let mut file_size = file_size0;
        let no_of_cluster = (part_size - start_data) / cluster_size as u64;
        let buffer_file = malloc(cluster_size as usize) as *mut u8;
        let mut cluster = r32(file_ptr as *const u8, FI_INO);
        let new_file = malloc(1024) as *mut c_char;
        // HAVE_MKDIR
        snprintf(
            new_file,
            1024,
            c"%s.%u/inode_%u".as_ptr(),
            recup_dir,
            dir_num,
            inode_num,
        );
        mkdir(new_file, 0o775);
        let name = rptr(file_ptr as *const u8, FI_NAME) as *const c_char;
        snprintf(
            new_file,
            1024,
            c"%s.%u/inode_%u/%s".as_ptr(),
            recup_dir,
            dir_num,
            inode_num,
            name,
        );
        strip_fn_impl(new_file);
        let mut f_out = fopen(new_file, c"rb".as_ptr());
        let mut new_file_cur = new_file;
        if !f_out.is_null() {
            fclose(f_out);
            let base = start_data - part_off + (cluster as u64 - 2) * cluster_size as u64;
            snprintf(
                new_file_cur,
                1024,
                c"%s.%u/inode_%u/f%07u-%s".as_ptr(),
                recup_dir,
                dir_num,
                inode_num,
                (base / sector_size) as c_uint,
                name,
            );
            strip_fn_impl(new_file_cur);
        }
        log_info(8, c"fat_copy_file %s\n".as_ptr(), new_file_cur);
        f_out = fopen(new_file_cur, c"wb".as_ptr());
        if f_out.is_null() {
            log_critical(512, c"Can't create file %s: \n".as_ptr(), new_file_cur);
            libc_free(new_file_cur.cast::<c_void>());
            libc_free(buffer_file.cast::<c_void>());
            return port::CP_CREATE_FAILED;
        }
        while cluster >= 2 && (cluster as u64) <= no_of_cluster + 2 && file_size > 0 {
            let start = start_data + (cluster as u64 - 2) * cluster_size as u64;
            let mut toread = cluster_size;
            if toread > file_size {
                toread = file_size;
            }
            if disk_pread(disk, buffer_file.cast::<c_void>(), toread as usize, start) != toread as usize {
                log_error(128, c"fat_copy_file: Can't read cluster %u.\n".as_ptr(), cluster);
            }
            if fwrite(buffer_file.cast::<c_void>(), 1, toread as usize, f_out as *mut c_void) != toread as usize {
                log_error(128, c"fat_copy_file: no space left on destination.\n".as_ptr());
                fclose(f_out);
                let at = r64(file_ptr as *const u8, FI_ATIME) as i64;
                let mt = r64(file_ptr as *const u8, FI_MTIME) as i64;
                set_date(new_file_cur, at, mt);
                libc_free(new_file_cur.cast::<c_void>());
                libc_free(buffer_file.cast::<c_void>());
                return port::CP_NOSPACE;
            }
            file_size -= toread;
            cluster += 1;
        }
        fclose(f_out);
        let at = r64(file_ptr as *const u8, FI_ATIME) as i64;
        let mt = r64(file_ptr as *const u8, FI_MTIME) as i64;
        set_date(new_file_cur, at, mt);
        libc_free(new_file_cur.cast::<c_void>());
        libc_free(buffer_file.cast::<c_void>());
        port::CP_OK
    }
}
unsafe fn pfind_sectors_per_cluster_impl(
    disk: *mut Disk,
    partition_: *const Partition,
    verbose: c_int,
    sectors_per_cluster: *mut c_uint,
    offset_org: *mut u64,
    list_search_space: *mut AllocData,
) -> c_int {
    // SAFETY: contrato C (pfind_sectors_per_cluster estatica).
    unsafe {
        let sector_size = r64(disk as *const u8, DISK_SECTOR_SIZE);
        let part_off = r64(partition_ as *const u8, PART_OFFSET);
        let part_size = r64(partition_ as *const u8, PART_SIZE);
        let mut offset: u64 = 0;
        let mut nbr_subdir: c_uint = 0;
        let mut sector_cluster = [0u8; 10 * 8];
        let head = list_search_space as *const u8;
        let mut current_search_space = td_first_entry(head) as *mut AllocData;
        if current_search_space as usize != head as usize {
            offset = r64(current_search_space as *const u8, AD_START);
        }
        if verbose > 0 {
            info_list_search_space(
                list_search_space,
                current_search_space,
                sector_size as c_uint,
                0,
                verbose,
            );
        }
        let mut buffer_start: *mut u8 = std::ptr::null_mut();
        posix_memalign(
            &mut buffer_start as *mut *mut u8 as *mut *mut c_void,
            4096,
            port::READ_SIZE,
        );
        if buffer_start.is_null() {
            buffer_start = malloc(port::READ_SIZE) as *mut u8;
        }
        let mut buf_off: usize = 0;
        disk_pread(disk, buffer_start.cast::<c_void>(), port::READ_SIZE, offset);
        while current_search_space as usize != head as usize && nbr_subdir < 10 {
            let old_offset = offset;
            let buffer = buffer_start.add(buf_off);
            if *buffer == b'.' && is_fat_directory(buffer) != 0 {
                let cluster = fat_get_cluster_from_entry(buffer);
                log_info(
                    8,
                    c"sector %lu, cluster %lu\n".as_ptr(),
                    (offset / sector_size) as usize,
                    cluster as usize,
                );
                let sc = sector_cluster.as_mut_ptr().add(nbr_subdir as usize * 8);
                (sc.add(SC_CLUSTER) as *mut u32).write_unaligned(cluster);
                (sc.add(SC_SECTOR) as *mut u32).write_unaligned((offset / sector_size) as u32);
                log_flush();
                nbr_subdir += 1;
            }
            get_next_sector_impl(
                list_search_space,
                &mut current_search_space,
                &mut offset,
                512,
            );
            buf_off += 512;
            if old_offset + 512 != offset || buf_off + 512 > port::READ_SIZE {
                buf_off = 0;
                if verbose > 1 {
                    log_verbose(
                        16,
                        c"Reading sector %10llu/%llu\n".as_ptr(),
                        (offset - part_off) / sector_size,
                        (part_size - 1) / sector_size,
                    );
                }
                disk_pread(disk, buffer_start.cast::<c_void>(), port::READ_SIZE, offset);
            }
        }
        libc_free(buffer_start.cast::<c_void>());
        find_sectors_per_cluster_aux(
            sector_cluster.as_ptr(),
            nbr_subdir,
            sectors_per_cluster,
            offset_org,
            verbose,
            (part_size / sector_size) as usize,
            UP_UNK,
        )
    }
}
unsafe fn fat_unformat_aux_impl(
    params: *mut Params,
    options: *const Options,
    start_data: u64,
    list_search_space: *mut AllocData,
) -> i32 {
    // SAFETY: contrato C (fat_unformat_aux estatica).
    unsafe {
        let mut ind_stop: i32 = port::PSTATUS_OK;
        let params_b = params as *mut u8;
        let disk = rptr(params_b, PP_DISK) as *mut Disk;
        let partition_ = rptr(params_b, PP_PARTITION) as *mut Partition;
        let sector_size = r64(disk as *const u8, DISK_SECTOR_SIZE);
        let part_off = r64(partition_ as *const u8, PART_OFFSET);
        let part_size = r64(partition_ as *const u8, PART_SIZE);
        let cluster_size = r32(params_b, PP_BLOCKSIZE);
        let read_size = if cluster_size > 65536 { cluster_size } else { 65536 };
        let no_of_cluster = (part_size - start_data) / cluster_size as u64;
        log_info(8, c"fat_unformat_aux: no_of_cluster=%lu\n".as_ptr(), no_of_cluster as usize);
        let head = list_search_space as *const u8;
        let mut current_search_space = td_last_entry(head) as *mut AllocData;
        if current_search_space as usize == head as usize {
            return port::PSTATUS_OK;
        }
        let offset_end = r64(current_search_space as *const u8, AD_END);
        current_search_space = td_first_entry(head) as *mut AllocData;
        let mut offset = set_search_start(params, &mut current_search_space, list_search_space);
        let overbose = (options as *const u8).add(PO_VERBOSE).cast::<i32>().read_unaligned();
        if overbose > 0 {
            info_list_search_space(
                list_search_space,
                current_search_space,
                sector_size as c_uint,
                0,
                overbose,
            );
        }
        let mut buffer_start: *mut u8 = std::ptr::null_mut();
        posix_memalign(
            &mut buffer_start as *mut *mut u8 as *mut *mut c_void,
            4096,
            port::READ_SIZE,
        );
        if buffer_start.is_null() {
            buffer_start = malloc(port::READ_SIZE) as *mut u8;
        }
        let mut buf_off: usize = 0;
        disk_pread(disk, buffer_start.cast::<c_void>(), port::READ_SIZE, offset);
        while offset < offset_end {
            let buffer = buffer_start.add(buf_off);
            if *buffer == b'.' && is_fat_directory(buffer) != 0 {
                let mut dir_list = [0u8; 80];
                wptr(dir_list.as_mut_ptr(), 0, dir_list.as_ptr() as usize);
                wptr(dir_list.as_mut_ptr(), 8, dir_list.as_ptr() as usize);
                dir_fat_aux(buffer, read_size, 0, dir_list.as_mut_ptr() as *mut FileInfo);
                let fl_next = (dir_list.as_ptr() as *const usize).read_unaligned();
                if fl_next != dir_list.as_ptr() as usize {
                    let mut dir_inode: c_uint = 0;
                    let mut nbr: c_uint = 0;
                    let mut stop: c_int = 0;
                    log_info(8, c"Sector %llu\n".as_ptr(), (offset / sector_size) as u64);
                    dir_aff_log(std::ptr::null(), dir_list.as_ptr() as *const FileInfo);
                    del_search_space(list_search_space, offset, offset + cluster_size as u64 - 1);
                    let mut walker = fl_next;
                    while stop == 0 && walker != dir_list.as_ptr() as usize {
                        let cur = walker as *const u8;
                        let st_ino = r32(cur, FI_INO);
                        let st_mode = r32(cur, FI_MODE);
                        let name = rptr(cur, FI_NAME) as *const c_char;
                        if st_ino == 1 || (st_ino as u64) >= no_of_cluster + 2 {
                            stop = 1;
                        } else if (st_mode & LINUX_S_IFMT) == LINUX_S_IFDIR {
                            if strcmp(name, c"..".as_ptr()) == 0 {
                                if nbr != 1 {
                                    stop = 1;
                                }
                            } else if st_ino == 0 {
                                stop = 1;
                            } else if strcmp(name, c".".as_ptr()) == 0 {
                                if nbr == 0 {
                                    dir_inode = st_ino;
                                } else {
                                    stop = 1;
                                }
                            } else {
                                // HAVE_MKDIR
                                let new_file = malloc(1024) as *mut c_char;
                                let recup = rptr(params_b, PP_RECUP_DIR) as *const c_char;
                                let dirnum = r32(params_b, PP_DIR_NUM);
                                snprintf(
                                    new_file,
                                    1024,
                                    c"%s.%u/inode_%u/inode_%u_%s".as_ptr(),
                                    recup,
                                    dirnum,
                                    dir_inode,
                                    st_ino,
                                    name,
                                );
                                mkdir(new_file, 0o775);
                                libc_free(new_file.cast::<c_void>());
                            }
                        } else if (st_mode & LINUX_S_IFMT) == LINUX_S_IFREG {
                            let file_start = start_data + (st_ino as u64 - 2) * cluster_size as u64;
                            let fsize = r64(cur, FI_SIZE);
                            let rounded = (fsize + cluster_size as u64 - 1) / cluster_size as u64 * cluster_size as u64;
                            let file_end = file_start + rounded - 1;
                            if file_end < part_off + part_size && st_ino > 0 {
                                let recup = rptr(params_b, PP_RECUP_DIR) as *const c_char;
                                let dirnum = r32(params_b, PP_DIR_NUM);
                                if fat_copy_file_impl(
                                    disk,
                                    partition_,
                                    cluster_size,
                                    start_data,
                                    recup,
                                    dirnum,
                                    dir_inode,
                                    cur as *const FileInfo,
                                ) == port::CP_OK
                                {
                                    let fnbr = r32(params_b, PP_FILE_NBR) + 1;
                                    w32(params_b, PP_FILE_NBR, fnbr);
                                    del_search_space(list_search_space, file_start, file_end);
                                }
                            } else {
                                stop = 1;
                            }
                        }
                        walker = list_next(cur);
                        nbr += 1;
                    }
                    delete_list_file(dir_list.as_mut_ptr() as *mut FileInfo);
                }
            }
            buf_off += cluster_size as usize;
            offset += cluster_size as u64;
            if buf_off + read_size as usize > port::READ_SIZE {
                buf_off = 0;
                if overbose > 1 {
                    log_verbose(
                        16,
                        c"Reading sector %10llu/%llu\n".as_ptr(),
                        (offset - part_off) / sector_size,
                        (part_size - 1) / sector_size,
                    );
                }
                disk_pread(disk, buffer_start.cast::<c_void>(), port::READ_SIZE, offset);
                if need_to_stop != 0 {
                    log_info(8, c"PhotoRec has been stopped\n".as_ptr());
                    w64(params_b, PP_OFFSET, offset);
                    offset = offset_end;
                    ind_stop = port::PSTATUS_STOP;
                }
            }
        }
        libc_free(buffer_start.cast::<c_void>());
        ind_stop
    }
}
/// `fat_unformat` (`src/fat_unformat.c`, sin ncurses).
/// # Safety (C ABI): params/options/list validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fat_unformat_impl(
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
        let mut sectors_per_cluster: u32 = 0;
        let mut start_data: u64 = 0;
        w32(params_b, PP_BLOCKSIZE, 0);
        let overbose = (options as *const u8).add(PO_VERBOSE).cast::<i32>().read_unaligned();
        if pfind_sectors_per_cluster_impl(
            disk,
            partition_,
            overbose,
            &mut sectors_per_cluster,
            &mut start_data,
            list_search_space,
        ) == 0
        {
            display_message(c"Can't find FAT cluster size\n".as_ptr());
            return port::PSTATUS_OK;
        }
        if start_data <= part_off {
            display_message(c"FAT filesystem was beginning before the actual partition.".as_ptr());
            return port::PSTATUS_OK;
        }
        start_data *= sector_size as u64;
        del_search_space(list_search_space, part_off, start_data - 1);
        let offset = start_data;
        let blocksize = sectors_per_cluster * sector_size as u32;
        w32(params_b, PP_BLOCKSIZE, blocksize);
        update_blocksize(blocksize, list_search_space, offset);
        fat_unformat_aux_impl(params, options, start_data, list_search_space)
    }
}

/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_fat_unformat(
) -> unsafe extern "C" fn(*mut Params, *const Options, *mut AllocData) -> i32 {
    fat_unformat_impl
}
