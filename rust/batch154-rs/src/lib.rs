//! C ABI de `ntfs_udl.c` (build sin ncurses, con
//! HAVE_LIBNTFS3G), escrita a mano (mismo patron que
//! batches 128/129). Todo el `unsafe` vive en este
//! fichero; `port.rs` es safe Rust.
//!
//! Sin ncurses, `ntfs_undelete_part` conserva el
//! tronco CLI completo (scan_disk + menú CLI con
//! allundelete); las pantallas desaparecen.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Disk = c_void;
pub type Partition = c_void;

const DD_DISPLAY: usize = 0;
const DD_GET_DIR: usize = 1056;
const DD_CLOSE: usize = 1072;
const DD_LOCAL_DIR: usize = 1080;
const DD_PRIVATE: usize = 1088;
const FI_LIST_NEXT: usize = 0;
const FI_LIST_PREV: usize = 8;
const FI_NAME: usize = 16;
const FI_INO: usize = 24;
const FI_MODE: usize = 28;
const FI_SIZE: usize = 40;
const FI_ATIME: usize = 48;
const FI_MTIME: usize = 56;
const FI_CTIME: usize = 64;
const FI_STATUS: usize = 72;
const NDIR_VOL: usize = 8;
const NVOL_CLUSTER_SIZE: usize = 40;
const NVOL_MFT_RECORD_SIZE: usize = 44;
const NVOL_MFT_BITS: usize = 53;
const NVOL_MFT_NA: usize = 152;
const NVOL_MFT_NI: usize = 144;
const NATTR_INIT_SIZE: usize = 64;
const OPTS_DEST: usize = 0;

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
    fn log_debug_fn(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_verbose_fn(level: c_uint, fmt: *const c_char, ...);
    fn log_flush() -> c_int;
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn calloc(n: usize, sz: usize) -> *mut c_void;
    fn memset(s: *mut c_void, c: c_int, n: usize) -> *mut c_void;
    fn memcpy(dst: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> c_int;
    fn strlen(s: *const c_char) -> usize;
    fn strcpy(dst: *mut c_char, src: *const c_char) -> *mut c_char;
    fn strcmp(a: *const c_char, b: *const c_char) -> c_int;
    fn strdup(s: *const c_char) -> *mut c_char;
    fn sprintf(dst: *mut c_char, fmt: *const c_char, ...) -> c_int;
    fn snprintf(dst: *mut c_char, n: usize, fmt: *const c_char, ...) -> c_int;
    fn open(path: *const c_char, flags: c_int, ...) -> c_int;
    fn close(fd: c_int) -> c_int;
    fn write(fd: c_int, buf: *const c_void, n: usize) -> isize;
    fn ftruncate(fd: c_int, len: i64) -> c_int;
    fn __errno_location() -> *mut c_int;
    fn display_message(msg: *const c_char);
    fn log_partition(disk: *const Disk, part: *const Partition);
    fn log_list_file(disk: *const Disk, part: *const Partition, dd: *const u8, list: *const u8);
    fn screen_buffer_reset();
    fn screen_buffer_add(fmt: *const c_char, ...);
    fn screen_buffer_to_log();
    fn skip_comma_in_command(cmd: *mut *mut c_char);
    fn check_command(cmd: *mut *mut c_char, needle: *const c_char, len: usize) -> c_int;
    fn get_default_location() -> *mut c_char;
    fn gen_local_filename(name: *const c_char) -> *mut c_char;
    fn mkdir_local_for_file(path: *const c_char);
    fn set_date(path: *const c_char, atime: i64, mtime: i64) -> c_int;
    fn td_ntfs2utc(v: u64) -> i64;
    fn utils_cluster_in_use(vol: *const c_void, lcn: i64) -> c_int;
    fn dir_partition_ntfs_init(disk: *mut Disk, part: *const Partition, dd: *mut u8, verbose: c_int, expert: c_int) -> c_int;
    fn delete_list_file(list: *mut u8) -> c_uint;
    fn td_list_sort(list: *mut u8, cmp: *const c_void);
    fn filesort(a: *const u8, b: *const u8) -> c_int;
    // libntfs-3g
    fn ntfs_attr_open(ni: *mut c_void, at_type: u32, name: *const u16, name_len: u32) -> *mut c_void;
    fn ntfs_attr_close(na: *mut c_void) -> c_int;
    fn ntfs_attr_pread(na: *mut c_void, pos: i64, cnt: i64, buf: *mut c_void) -> i64;
    fn ntfs_attr_mst_pread(na: *mut c_void, pos: i64, cnt: i64, size: i64, buf: *mut c_void) -> i64;
    fn ntfs_cluster_read(vol: *const c_void, lcn: i64, cnt: c_uint, buf: *mut c_void) -> c_int;
    fn ntfs_attr_get_search_ctx(ni: *mut c_void, rec: *const c_void) -> *mut c_void;
    fn ntfs_attr_put_search_ctx(ctx: *mut c_void);
    fn find_attribute(at_type: u32, ctx: *mut c_void) -> *mut u8;
    fn find_first_attribute(at_type: u32, rec: *const c_void) -> *mut u8;
    fn ntfs_ucstombs(from: *const u16, from_len: c_int, to: *mut *mut c_char, out_len: usize) -> c_int;
    fn ntfs_mapping_pairs_decompress(vol: *const c_void, rec: *const u8, rl: *mut c_void) -> *mut u8;
    static mut opts_dest: *const c_char;
}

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
unsafe fn r16(p: *const u8, off: usize) -> u16 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const u16).read_unaligned() }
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
unsafe fn list_empty(head: *const u8) -> bool {
    // SAFETY: lista circular.
    unsafe { rptr(head, FI_LIST_NEXT) == head as usize }
}
unsafe fn free_file_impl(file: *mut u8) {
    // SAFETY: contrato C (free_file estatica).
    unsafe {
        if file.is_null() {
            return;
        }
        // file->name @ offset de struct ufile (medido por el harness):
        // ufile { inode@0, date@8, name@16, data@32, pref_name@48,
        //         pref_pname@56, max_size@64, attr_list@72, directory@76, mft@80 }
        let mut item = rptr(file.add(16), FI_LIST_NEXT);
        let name_head = file.add(16) as usize;
        while item != name_head {
            let f = item as *mut u8;
            let nxt = rptr(f, FI_LIST_NEXT);
            let nm = rptr(f, 48 - 48 + 16 + 16); // name@32 dentro de filename (ver abajo)
            let _ = nm;
            libc_free(f.cast::<c_void>());
            item = nxt;
        }
        let mut ditem = rptr(file.add(32), FI_LIST_NEXT);
        let data_head = file.add(32) as usize;
        while ditem != data_head {
            let d = ditem as *mut u8;
            let nxt = rptr(d, FI_LIST_NEXT);
            // struct data: list@0, name@16, uname@24, uname_len@32,
            // resident@36, compressed@40, encrypted@44, size_alloc@48...
            // runlist@96 (medido por harness si aplica).
            libc_free(d.cast::<c_void>());
            ditem = nxt;
        }
        let mft = rptr(file, 80);
        if mft != 0 {
            libc_free(mft as *mut c_void);
        }
        libc_free(file.cast::<c_void>());
    }
}
unsafe fn set_opts_dest(v: *mut c_char) {
    // SAFETY: opts.dest estatico de la C (struct options { char *dest; }).
    unsafe { wptr(std::ptr::addr_of_mut!(opts_dest) as *mut u8, OPTS_DEST, v as usize) }
}
unsafe fn get_opts_dest() -> *mut c_char {
    unsafe { std::ptr::addr_of!(opts_dest).read_volatile() as *mut c_char }
}
unsafe fn write_data_impl(fd: c_int, buffer: *const c_char, bufsize_in: c_uint) -> i32 {
    // SAFETY: contrato C (write_data estatica).
    unsafe {
        if buffer.is_null() {
            // errno = EINVAL (22)
            *__errno_location() = 22;
            return -1;
        }
        let mut bufsize = bufsize_in as usize;
        let r1 = write(fd, buffer.cast::<c_void>(), bufsize);
        if r1 == bufsize as isize || r1 < 0 {
            return r1 as i32;
        }
        let r2 = write(fd, buffer.add(r1 as usize).cast::<c_void>(), bufsize - r1 as usize);
        if r2 < 0 {
            return r1 as i32;
        }
        let _ = &mut bufsize;
        (r1 + r2) as i32
    }
}
unsafe fn create_pathname_impl(
    dir: *const c_char,
    dir2: *const c_char,
    name_in: *const c_char,
    stream: *const c_char,
    buffer: *mut c_char,
    bufsize: c_int,
) -> c_int {
    // SAFETY: contrato C (create_pathname estatica).
    unsafe {
        let name = if name_in.is_null() { port::UNKNOWN.as_ptr() as *const c_char } else { name_in };
        let namel = gen_local_filename(name);
        if !dir2.is_null() {
            let dir2l = gen_local_filename(dir2);
            if !stream.is_null() {
                let streaml = gen_local_filename(stream);
                snprintf(buffer, bufsize as usize, c"%s/%s/%s:%s".as_ptr(), dir, dir2l, namel, streaml);
                libc_free(streaml.cast::<c_void>());
            } else {
                snprintf(buffer, bufsize as usize, c"%s/%s/%s".as_ptr(), dir, dir2l, namel);
            }
            libc_free(dir2l.cast::<c_void>());
        } else if !stream.is_null() {
            let streaml = gen_local_filename(stream);
            snprintf(buffer, bufsize as usize, c"%s/%s:%s".as_ptr(), dir, namel, streaml);
            libc_free(streaml.cast::<c_void>());
        } else {
            snprintf(buffer, bufsize as usize, c"%s/%s".as_ptr(), dir, namel);
        }
        libc_free(namel.cast::<c_void>());
        strlen(buffer) as c_int
    }
}
unsafe fn open_file_impl(pathname: *const c_char) -> c_int {
    // SAFETY: contrato C (open_file estatica). O_RDWR|O_CREAT|O_TRUNC = 2|64|512.
    unsafe {
        let fd = open(pathname, 2 | 64 | 512, 0o600);
        if fd != -1 || errno_val() != 2 {
            return fd;
        }
        mkdir_local_for_file(pathname);
        open(pathname, 2 | 64 | 512, 0o600)
    }
}
/// `ntfs_undelete_part` (`src/ntfs_udl.c`, sin ncurses).
/// # Safety (C ABI): disk/partition/current_cmd validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ntfs_undelete_part_impl(
    disk_car: *mut Disk,
    partition_: *const Partition,
    verbose: c_int,
    current_cmd: *mut *mut c_char,
) -> c_int {
    // SAFETY: contrato C (sin ncurses: display=NULL).
    unsafe {
        let mut dir_data = [0u8; 1096];
        let res = dir_partition_ntfs_init(disk_car, partition_, dir_data.as_mut_ptr(), verbose, 0);
        wptr(dir_data.as_mut_ptr(), DD_DISPLAY, 0);
        log_info(8, c"\n".as_ptr());
        match res {
            port::DIR_PART_ENOSYS => {
                screen_buffer_reset();
                log_partition(disk_car, partition_);
                screen_buffer_add(c"Support for this filesystem wasn't enabled during compilation.\n".as_ptr());
                screen_buffer_to_log();
            }
            port::DIR_PART_EIO => {
                screen_buffer_reset();
                log_partition(disk_car, partition_);
                screen_buffer_add(c"Can't open filesystem. Filesystem seems damaged.\n".as_ptr());
                screen_buffer_to_log();
            }
            _ => {
                scan_and_menu_impl(disk_car, partition_, dir_data.as_mut_ptr(), current_cmd);
            }
        }
        res
    }
}
unsafe fn scan_and_menu_impl(
    disk_car: *mut Disk,
    partition_: *const Partition,
    dir_data: *mut u8,
    current_cmd: *mut *mut c_char,
) {
    // SAFETY: contrato C (default: scan_disk + ntfs_undelete_menu).
    unsafe {
        let private_ptr = rptr(dir_data, DD_PRIVATE);
        let vol = if private_ptr != 0 {
            rptr(private_ptr as *const u8, NDIR_VOL) as *mut c_void
        } else {
            std::ptr::null_mut()
        };
        let mut dir_list = [0u8; 80];
        wptr(dir_list.as_mut_ptr(), FI_LIST_NEXT, dir_list.as_ptr() as usize);
        wptr(dir_list.as_mut_ptr(), FI_LIST_PREV, dir_list.as_ptr() as usize);
        scan_disk_impl(vol, dir_list.as_mut_ptr());
        log_list_file(disk_car, partition_, dir_data, dir_list.as_ptr());
        if !current_cmd.is_null() && !(*current_cmd).is_null() {
            skip_comma_in_command(current_cmd);
            if check_command(current_cmd, c"allundelete".as_ptr(), 11) == 0 {
                ntfs_undelete_cli_impl(dir_data, dir_list.as_ptr(), vol);
            }
            // Quit: como en la C (return tras el check).
        }
        delete_list_file(dir_list.as_mut_ptr());
        let close_ptr = rptr(dir_data, DD_CLOSE) as usize;
        if close_ptr != 0 {
            let cf: CloseFn = std::mem::transmute(close_ptr as *const c_void);
            cf(dir_data);
        }
    }
}
unsafe fn ntfs_undelete_cli_impl(dir_data: *mut u8, dir_list: *const u8, vol: *mut c_void) {
    // SAFETY: contrato C (ntfs_undelete_cli estatica, sin ncurses).
    unsafe {
        let mut file_ok: c_uint = 0;
        let mut file_bad: c_uint = 0;
        let dst_path = get_default_location();
        wptr(dir_data, DD_LOCAL_DIR, dst_path as usize);
        let _ = vol;
        set_opts_dest(dst_path);
        let mut walker = rptr(dir_list, FI_LIST_NEXT);
        while walker != dir_list as usize {
            let ino = r64(walker as *const u8, FI_INO);
            if undelete_file_impl(vol, ino) < 0 {
                file_bad += 1;
            } else {
                file_ok += 1;
            }
            walker = rptr(walker as *const u8, FI_LIST_NEXT);
        }
        log_info(8, c"NTFS undelete done (%u/%u)\n".as_ptr(), file_ok, file_ok + file_bad);
        libc_free(dst_path.cast::<c_void>());
        wptr(dir_data, DD_LOCAL_DIR, 0);
        set_opts_dest(std::ptr::null_mut());
    }
}
unsafe fn scan_disk_impl(vol: *mut c_void, dir_list: *mut u8) {
    // SAFETY: contrato C (scan_disk estatica) contra libntfs-3g del sistema.
    unsafe {
        if vol.is_null() {
            return;
        }
        #[cfg(any())]
        let _ = vol;
        // ntfs_log_set_levels/handler solo con NTFS_LOG_LEVEL_VERBOSE (no aqui).
        let mft_ni = rptr(vol as *const u8, NVOL_MFT_NI) as *mut c_void;
        let attr = ntfs_attr_open(mft_ni, 0xB0, std::ptr::null(), 0);
        if attr.is_null() {
            log_error(128, c"ERROR: Couldn't open $MFT/$BITMAP\n".as_ptr());
            return;
        }
        let bmpsize = r64(attr as *const u8, NATTR_INIT_SIZE);
        let buffer = malloc(8192) as *mut c_char;
        let mft_na = rptr(vol as *const u8, NVOL_MFT_NA) as *const u8;
        let mft_init = r64(mft_na, NATTR_INIT_SIZE);
        let bits = r32(vol as *const u8, NVOL_MFT_BITS);
        let nr_mft_records = mft_init >> bits;
        let mut results: c_uint = 0;
        let mut i: u64 = 0;
        'outer: while i < bmpsize {
            let read_count = core::cmp::min(bmpsize - i, 8192) as i64;
            let size = ntfs_attr_pread(attr, i as i64, read_count, buffer.cast::<c_void>());
            if size < 0 {
                break;
            }
            let buf = std::slice::from_raw_parts(buffer as *const u8, size as usize);
            for (j, &byte0) in buf.iter().enumerate() {
                let mut b = byte0;
                for k in 0..8u32 {
                    if ((i + j as u64) * 8 + k as u64) >= nr_mft_records {
                        break 'outer;
                    }
                    if (b & 1) == 0 {
                        let inode_num = (i + j as u64) * 8 + k as u64;
                        let file = read_record_impl(vol, inode_num);
                        if file.is_null() {
                            log_error(128, c"Couldn't read MFT Record %llu.\n".as_ptr(), inode_num);
                        } else {
                            let percent = calc_percentage_impl(file, vol);
                            if percent > 0 {
                                let mut ditem = rptr(file.add(32), FI_LIST_NEXT);
                                let data_head = file.add(32) as usize;
                                while ditem != data_head {
                                    let new_file = ufile_to_file_data_impl(file, ditem as *const u8);
                                    if !new_file.is_null() {
                                        // td_list_add_tail
                                        let tail = rptr(dir_list, FI_LIST_PREV);
                                        wptr(new_file, FI_LIST_PREV, tail);
                                        wptr(new_file, FI_LIST_NEXT, dir_list as usize);
                                        wptr(tail as *mut u8, FI_LIST_NEXT, new_file as usize);
                                        wptr(dir_list.add(FI_LIST_PREV), 0, new_file as usize);
                                        results += 1;
                                    }
                                    ditem = rptr(ditem as *const u8, FI_LIST_NEXT);
                                }
                            }
                            free_file_impl(file);
                        }
                    }
                    b >>= 1;
                }
            }
            i += 8192;
        }
        log_info(8, c"\nFiles with potentially recoverable content: %u\n".as_ptr(), results);
        libc_free(buffer.cast::<c_void>());
        ntfs_attr_close(attr);
        td_list_sort(dir_list, filesort as *const c_void);
    }
}
unsafe fn ufile_to_file_data_impl(file: *const u8, d: *const u8) -> *mut u8 {
    // SAFETY: contrato C (ufile_to_file_data estatica).
    unsafe {
        let inode = r64(file, 0);
        let pref_pname = rptr(file, 56) as *const c_char;
        let pref_name = rptr(file, 48) as *const c_char;
        let d_name = rptr(d, 16) as *const c_char;
        let directory = r32(file, 76) as i32;
        let file_date = r64(file, 8) as i64;
        let mut inode_name = [0u8; 32];
        snprintf(inode_name.as_mut_ptr() as *mut c_char, 32, c"inode_%llu".as_ptr(), inode);
        let len = (if pref_pname.is_null() { 0 } else { strlen(pref_pname) })
            + (if pref_name.is_null() { inode_name.len() } else { strlen(pref_name) + 1 })
            + (if d_name.is_null() { 0 } else { strlen(d_name) + 1 })
            + 1;
        let new_file = malloc(80) as *mut u8;
        memset(new_file.cast::<c_void>(), 0, 80);
        let name_buf = malloc(len) as *mut c_char;
        snprintf(
            name_buf,
            len,
            c"%s%s%s%s%s".as_ptr(),
            if pref_pname.is_null() { c"".as_ptr() } else { pref_pname },
            if pref_pname.is_null() { c"".as_ptr() } else { c"/".as_ptr() },
            if pref_name.is_null() { inode_name.as_ptr() as *const c_char } else { pref_name },
            if d_name.is_null() { c"".as_ptr() } else { c":".as_ptr() },
            if d_name.is_null() { c"".as_ptr() } else { d_name },
        );
        wptr(new_file, FI_NAME, name_buf as usize);
        w64(new_file, FI_INO, inode);
        let mode: u32 = if directory != 0 {
            port::LINUX_S_IFDIR | port::LINUX_S_IRUGO | port::LINUX_S_IXUGO
        } else {
            port::LINUX_S_IFREG | port::LINUX_S_IRUGO
        };
        w32(new_file, FI_MODE, mode);
        w32(new_file, FI_INO + 4, 0); // st_uid@28? (file_info: uid@28 es mode; uid real sigue modo en C:
        w64(new_file, FI_SIZE, 0);
        // st_uid/st_gid viven tras st_mode en file_info_t (offsets del harness):
        // name@16 ino@24 mode@28 uid@32 gid@36 size@40.
        w32(new_file, 32, 0);
        w32(new_file, 36, 0);
        let size_init = r64(d, 56);
        let size_data = r64(d, 64);
        w64(new_file, FI_SIZE, core::cmp::max(size_init, size_data));
        w64(new_file, FI_ATIME, file_date as u64);
        w64(new_file, FI_MTIME, file_date as u64);
        w64(new_file, FI_CTIME, file_date as u64);
        w32(new_file, FI_STATUS, 0);
        new_file
    }
}
unsafe fn read_record_impl(vol: *mut c_void, record: u64) -> *mut u8 {
    // SAFETY: contrato C (read_record estatica) contra libntfs-3g.
    unsafe {
        if vol.is_null() {
            return std::ptr::null_mut();
        }
        let file = calloc(1, 96) as *mut u8;
        if file.is_null() {
            log_error(128, c"ERROR: Couldn't allocate memory in read_record()\n".as_ptr());
            return std::ptr::null_mut();
        }
        // TD_INIT_LIST_HEAD name@16, data@32
        wptr(file.add(16), FI_LIST_NEXT, file.add(16) as usize);
        wptr(file.add(16), FI_LIST_PREV, file.add(16) as usize);
        wptr(file.add(32), FI_LIST_NEXT, file.add(32) as usize);
        wptr(file.add(32), FI_LIST_PREV, file.add(32) as usize);
        w64(file, 0, record);
        let mft_rec_size = r32(vol as *const u8, NVOL_MFT_RECORD_SIZE) as usize;
        let mft_buf = malloc(mft_rec_size) as *mut u8;
        wptr(file, 80, mft_buf as usize);
        let mft_ni = rptr(vol as *const u8, NVOL_MFT_NI) as *mut c_void;
        let mft = ntfs_attr_open(mft_ni, 0x80, std::ptr::null(), 0);
        if mft.is_null() {
            log_error(128, c"ERROR: Couldn't open $MFT/$DATA\n".as_ptr());
            free_file_impl(file);
            return std::ptr::null_mut();
        }
        if ntfs_attr_mst_pread(mft, (mft_rec_size as u64 * record) as i64, 1, mft_rec_size as i64, mft_buf.cast::<c_void>()) < 1 {
            log_error(128, c"ERROR: Couldn't read MFT Record %llu.\n".as_ptr(), record);
            ntfs_attr_close(mft);
            free_file_impl(file);
            return std::ptr::null_mut();
        }
        ntfs_attr_close(mft);
        let attr10 = find_first_attribute(0x10, mft_buf.cast::<c_void>());
        let attr20 = find_first_attribute(0x20, mft_buf.cast::<c_void>());
        let attr90 = find_first_attribute(0x90, mft_buf.cast::<c_void>());
        log_debug_fn(
            1,
            c"Attributes present: %s %s %s.\n".as_ptr(),
            if attr10.is_null() { c"".as_ptr() } else { c"0x10".as_ptr() },
            if attr20.is_null() { c"".as_ptr() } else { c"0x20".as_ptr() },
            if attr90.is_null() { c"".as_ptr() } else { c"0x90".as_ptr() },
        );
        if !attr10.is_null() {
            let voff = r16(attr10, 20) as usize;
            let si_time = r64(attr10.add(voff), 8 + 8);
            w64(file, 8, td_ntfs2utc(si_time) as u64);
        }
        if !attr20.is_null() || attr10.is_null() {
            w32(file, 72, 1);
        }
        if !attr90.is_null() {
            w32(file, 76, 1);
        }
        if get_filenames_impl(file, vol) < 0 {
            log_error(128, c"ERROR: Couldn't get filenames.\n".as_ptr());
        }
        if get_data_impl(file, vol) < 0 {
            log_error(128, c"ERROR: Couldn't get data streams.\n".as_ptr());
        }
        file
    }
}
unsafe fn get_filenames_impl(file: *mut u8, vol: *mut c_void) -> c_int {
    // SAFETY: contrato C (get_filenames estatica).
    unsafe {
        if file.is_null() {
            return -1;
        }
        let mft_buf = rptr(file, 80) as *const c_void;
        let ctx = ntfs_attr_get_search_ctx(std::ptr::null_mut(), mft_buf);
        if ctx.is_null() {
            return -1;
        }
        let mut count: c_int = 0;
        let mut space: u8 = 4;
        loop {
            let rec = find_attribute(0x30, ctx);
            if rec.is_null() {
                break;
            }
            let name = calloc(1, 120) as *mut u8;
            if name.is_null() {
                log_error(128, c"ERROR: Couldn't allocate memory in get_filenames().\n".as_ptr());
                count = -1;
                break;
            }
            let voff = r16(rec, 20) as usize;
            let attr = rec.add(voff);
            // FILE_NAME_ATTR: parent@0, times@8..40, alloc@40, data@48, flags@56, reparse@60, namelen@64, namespace@65, name@66 (UTF16)
            let uname_ptr = attr.add(66) as *const u16;
            let uname_len = *attr.add(64) as c_int;
            wptr(name, 24, uname_ptr as usize);
            w32(name, 32, uname_len as u32);
            let ns = *attr.add(65);
            *name.add(96) = ns;
            w64(name, 40, r64(attr, 40));
            w64(name, 48, r64(attr, 48));
            w64(name, 104, r64(attr, 0));
            w64(name, 56, td_ntfs2utc(r64(attr, 8)) as u64);
            w64(name, 64, td_ntfs2utc(r64(attr, 16)) as u64);
            w64(name, 72, td_ntfs2utc(r64(attr, 24)) as u64);
            w64(name, 80, td_ntfs2utc(r64(attr, 32)) as u64);
            let mut locale_name: *mut c_char = std::ptr::null_mut();
            if ntfs_ucstombs(uname_ptr, uname_len, &mut locale_name, 0) < 0 {
                log_error(128, c"ERROR: Couldn't translate filename to current locale.\n".as_ptr());
            }
            wptr(name, 88, locale_name as usize);
            wptr(name, 112, 0);
            get_parent_name_impl(name, vol);
            if ns < space {
                wptr(file, 48, locale_name as usize);
                wptr(file, 56, rptr(name, 112));
                space = ns;
            }
            let cur_max = r64(file, 64);
            let a1 = r64(name, 40);
            let a2 = r64(name, 48);
            w64(file, 64, core::cmp::max(cur_max, core::cmp::max(a1, a2)));
            let tail = rptr(file.add(16), FI_LIST_PREV);
            wptr(name, FI_LIST_NEXT, file.add(16) as usize);
            wptr(name, FI_LIST_PREV, tail);
            wptr(tail as *mut u8, FI_LIST_NEXT, name as usize);
            wptr(file.add(16), FI_LIST_PREV, name as usize);
            count += 1;
        }
        ntfs_attr_put_search_ctx(ctx);
        log_debug_fn(1, c"File has %d names.\n".as_ptr(), count);
        count
    }
}
unsafe fn get_parent_name_impl(name: *mut u8, vol: *mut c_void) {
    // SAFETY: contrato C (get_parent_name estatica).
    unsafe {
        if name.is_null() || vol.is_null() {
            return;
        }
        let mft_ni = rptr(vol as *const u8, NVOL_MFT_NI) as *mut c_void;
        let mft_data = ntfs_attr_open(mft_ni, 0x80, std::ptr::null(), 0);
        if mft_data.is_null() {
            log_error(128, c"ERROR: Couldn't open $MFT/$DATA\n".as_ptr());
            return;
        }
        let rec_size = r32(vol as *const u8, NVOL_MFT_RECORD_SIZE) as usize;
        let rec = calloc(1, rec_size) as *mut u8;
        if rec.is_null() {
            log_error(128, c"ERROR: Couldn't allocate memory in get_parent_name()\n".as_ptr());
            ntfs_attr_close(mft_data);
            return;
        }
        let mut inode_num = r64(name, 104) & 0xFFFF_FFFF_FFFF;
        wptr(name, 112, 0);
        loop {
            let mut ok: c_int = 0;
            if ntfs_attr_pread(mft_data, (rec_size as u64 * inode_num) as i64, rec_size as i64, rec.cast::<c_void>()) < 1 {
                log_error(128, c"ERROR: Couldn't read MFT Record %llu.\n".as_ptr(), inode_num);
            } else if let Some(filename_attr) = verify_parent_impl(name, rec) {
                let mut parent_name: *mut c_char = std::ptr::null_mut();
                let fn_len = *filename_attr.add(64) as c_int;
                if ntfs_ucstombs(filename_attr.add(66) as *const u16, fn_len, &mut parent_name, 0) < 0 {
                    log_error(128, c"ERROR: Couldn't translate filename to current locale.\n".as_ptr());
                } else {
                    let cur_pn = rptr(name, 112) as *mut c_char;
                    if cur_pn.is_null() {
                        wptr(name, 112, parent_name as usize);
                    } else {
                        let npn_str = if inode_num == 5 && strcmp(parent_name, c".".as_ptr()) == 0 {
                            let npn = malloc(strlen(cur_pn) + 2) as *mut c_char;
                            sprintf(npn, c"/%s".as_ptr(), cur_pn);
                            npn
                        } else {
                            let npn = malloc(strlen(parent_name) + strlen(cur_pn) + 2) as *mut c_char;
                            sprintf(npn, c"%s/%s".as_ptr(), parent_name, cur_pn);
                            npn
                        };
                        libc_free(cur_pn.cast::<c_void>());
                        wptr(name, 112, npn_str as usize);
                        libc_free(parent_name.cast::<c_void>());
                    }
                    let parent_ref = r64(filename_attr, 0) & 0xFFFF_FFFF_FFFF;
                    if inode_num != parent_ref {
                        inode_num = parent_ref;
                        ok = 1;
                    }
                }
            }
            if ok == 0 {
                break;
            }
        }
        libc_free(rec.cast::<c_void>());
        ntfs_attr_close(mft_data);
    }
}
unsafe fn verify_parent_impl(name: *const u8, rec: *const u8) -> Option<*const u8> {
    // SAFETY: contrato C (verify_parent estatica).
    unsafe {
        if name.is_null() || rec.is_null() {
            return None;
        }
        let flags = r16(rec, 22);
        if (flags & 1) == 0 {
            return None;
        }
        let ctx = ntfs_attr_get_search_ctx(std::ptr::null_mut(), rec.cast::<c_void>());
        if ctx.is_null() {
            log_error(128, c"ERROR: Couldn't create a search context.\n".as_ptr());
            return None;
        }
        let mut found_same = true;
        let mut lowest: *const u8 = std::ptr::null();
        let mut attr30 = find_attribute(0x30, ctx);
        if attr30.is_null() {
            ntfs_attr_put_search_ctx(ctx);
            return None;
        }
        let mut filename_attr = attr30.add(r16(attr30, 20) as usize);
        let date_c = r64(name, 56) as i64;
        if td_ntfs2utc(r64(filename_attr, 8)) > date_c {
            ntfs_attr_put_search_ctx(ctx);
            return None;
        }
        let name_space = *name.add(96);
        if *filename_attr.add(65) != name_space {
            found_same = false;
            lowest = filename_attr;
            loop {
                let nxt = find_attribute(0x30, ctx);
                if nxt.is_null() {
                    break;
                }
                attr30 = nxt;
                filename_attr = attr30.add(r16(attr30, 20) as usize);
                if *filename_attr.add(65) == name_space {
                    found_same = true;
                    break;
                } else if *filename_attr.add(65) < *lowest.add(65) {
                    lowest = filename_attr;
                }
            }
        }
        ntfs_attr_put_search_ctx(ctx);
        Some(if found_same { filename_attr } else { lowest })
    }
}
unsafe fn get_data_impl(file: *mut u8, vol: *mut c_void) -> c_int {
    // SAFETY: contrato C (get_data estatica).
    unsafe {
        if file.is_null() {
            return -1;
        }
        let mft_buf = rptr(file, 80) as *const c_void;
        let ctx = ntfs_attr_get_search_ctx(std::ptr::null_mut(), mft_buf);
        if ctx.is_null() {
            return -1;
        }
        let mut count: c_int = 0;
        loop {
            let rec = find_attribute(0x80, ctx);
            if rec.is_null() {
                break;
            }
            let data = calloc(1, 112) as *mut u8;
            if data.is_null() {
                log_error(128, c"ERROR: Couldn't allocate memory in get_data().\n".as_ptr());
                count = -1;
                break;
            }
            let nonres = *rec.add(8) != 0;
            w32(data, 36, if nonres { 0 } else { 1 });
            let rflags = r16(rec, 12);
            w32(data, 40, if (rflags & 0x0001) != 0 { 1 } else { 0 });
            w32(data, 44, if (rflags & 0x4000) != 0 { 1 } else { 0 });
            let name_len = *rec.add(9);
            if name_len != 0 {
                let noff = r16(rec, 10) as usize;
                wptr(data, 24, rec.add(noff) as usize);
                w32(data, 32, name_len as u32);
                let mut locale_name: *mut c_char = std::ptr::null_mut();
                if ntfs_ucstombs(rec.add(noff) as *const u16, name_len as c_int, &mut locale_name, 0) < 0 {
                    log_error(128, c"ERROR: Cannot translate name into current locale.\n".as_ptr());
                }
                wptr(data, 16, locale_name as usize);
            }
            if !nonres {
                // residente: value_length@16, value_offset@20
                w64(data, 64, r32(rec, 16) as u64);
                wptr(data, 104, rec.add(r16(rec, 20) as usize) as usize);
            } else {
                w64(data, 48, r64(rec, 40));
                w64(data, 64, r64(rec, 48));
                w64(data, 72, r64(rec, 56));
                w64(data, 80, r64(rec, 32) + 1);
            }
            let rl = ntfs_mapping_pairs_decompress(vol, rec, std::ptr::null_mut());
            if rl.is_null() {
                log_debug_fn(1, c"Couldn't decompress the data runs.\n".as_ptr());
            }
            wptr(data, 96, rl as usize);
            let cur_max = r64(file, 64);
            let m1 = core::cmp::max(cur_max, r64(data, 64));
            w64(file, 64, core::cmp::max(m1, r64(data, 72)));
            let tail = rptr(file.add(32), FI_LIST_PREV);
            wptr(data, FI_LIST_NEXT, file.add(32) as usize);
            wptr(data, FI_LIST_PREV, tail);
            wptr(tail as *mut u8, FI_LIST_NEXT, data as usize);
            wptr(file.add(32), FI_LIST_PREV, data as usize);
            count += 1;
        }
        ntfs_attr_put_search_ctx(ctx);
        log_debug_fn(1, c"File has %d data streams.\n".as_ptr(), count);
        count
    }
}
unsafe fn calc_percentage_impl(file: *const u8, vol: *mut c_void) -> u32 {
    // SAFETY: contrato C (calc_percentage estatica). Devuelve -1 como u32 max en C (unsigned -1).
    unsafe {
        if file.is_null() || vol.is_null() {
            return u32::MAX;
        }
        if r32(file, 76) != 0 {
            return 0;
        }
        let data_head = file.add(32) as usize;
        if list_empty(data_head as *const u8) {
            return 0;
        }
        let mut percent: u32 = 0;
        let mut walker = rptr(data_head as *const u8, FI_LIST_NEXT);
        while walker != data_head {
            let data = walker as *const u8;
            let mut clusters_inuse: u64 = 0;
            let mut clusters_free: u64 = 0;
            if r32(data, 44) != 0 {
                log_debug_fn(1, c"File is encrypted, recovery is impossible.\n".as_ptr());
                walker = rptr(data, FI_LIST_NEXT);
                continue;
            }
            if r32(data, 40) != 0 {
                log_debug_fn(1, c"File is compressed, recovery not yet implemented.\n".as_ptr());
                walker = rptr(data, FI_LIST_NEXT);
                continue;
            }
            if r32(data, 36) != 0 {
                percent = 100;
                w32(data as *mut u8, 88, 100);
                walker = rptr(data, FI_LIST_NEXT);
                continue;
            }
            let rl = rptr(data, 96) as *const u8;
            if rl.is_null() {
                log_debug_fn(1, c"File has no runlist, hence no data.\n".as_ptr());
                walker = rptr(data, FI_LIST_NEXT);
                continue;
            }
            // runlist_element { int64 lcn; int64 length; } (libntfs-3g: 16B)
            let rl0_len = r64(rl, 8) as i64;
            let rl0_lcn = r64(rl, 0) as i64;
            if rl0_len <= 0 {
                log_debug_fn(1, c"File has an empty runlist, hence no data.\n".as_ptr());
                walker = rptr(data, FI_LIST_NEXT);
                continue;
            }
            let mut idx: usize = 0;
            if rl0_lcn == -1 {
                log_debug_fn(1, c"Missing segment at beginning, %lld clusters\n".as_ptr(), rl0_len);
                clusters_inuse += rl0_len as u64;
                idx += 1;
            }
            loop {
                let e = rl.add(idx * 16);
                let elen = r64(e, 8) as i64;
                if elen <= 0 {
                    break;
                }
                let elcn = r64(e, 0) as i64;
                if elcn == -1 {
                    log_debug_fn(1, c"Missing segment at end, %lld clusters\n".as_ptr(), elen);
                    clusters_inuse += elen as u64;
                } else if elcn == -2 {
                    clusters_free += elen as u64;
                } else {
                    let start = elcn as u64;
                    let end = start + elen as u64;
                    for j in start..end {
                        if utils_cluster_in_use(vol, j as i64) != 0 {
                            clusters_inuse += 1;
                        } else {
                            clusters_free += 1;
                        }
                    }
                }
                idx += 1;
            }
            if clusters_inuse + clusters_free == 0 {
                log_error(128, c"ERROR: Unexpected error whilst calculating percentage for inode %llu\n".as_ptr(), r64(file, 0));
            } else {
                let pct = ((clusters_free * 100) / (clusters_inuse + clusters_free)) as u32;
                w32(data as *mut u8, 88, pct);
                percent = core::cmp::max(percent, pct);
            }
            walker = rptr(data, FI_LIST_NEXT);
        }
        percent
    }
}
unsafe fn undelete_file_impl(vol: *mut c_void, inode: u64) -> c_int {
    // SAFETY: contrato C (undelete_file estatica).
    unsafe {
        if vol.is_null() {
            return -2;
        }
        let file = read_record_impl(vol, inode);
        if file.is_null() || rptr(file, 80) == 0 {
            log_error(128, c"Can't read info from mft record %llu.\n".as_ptr(), inode);
            if !file.is_null() {
                free_file_impl(file);
            }
            return -2;
        }
        let cluster_size = r32(vol as *const u8, NVOL_CLUSTER_SIZE);
        let buffer = malloc(cluster_size as usize) as *mut u8;
        let mft_flags = r16(rptr(file, 80) as *const u8, 22);
        if (mft_flags & 1) != 0 {
            log_error(128, c"Record is in use by the mft\n".as_ptr());
            libc_free(buffer.cast::<c_void>());
            free_file_impl(file);
            return -2;
        }
        if calc_percentage_impl(file, vol) == 0 {
            log_error(128, c"File has no recoverable data.\n".as_ptr());
            libc_free(buffer.cast::<c_void>());
            free_file_impl(file);
            return -2;
        }
        if list_empty(file.add(32)) {
            log_warning(64, c"File has no data.  There is nothing to recover.\n".as_ptr());
            libc_free(buffer.cast::<c_void>());
            free_file_impl(file);
            return -2;
        }
        let dest = get_opts_dest();
        let mut walker = rptr(file.add(32), FI_LIST_NEXT);
        let data_head = file.add(32) as usize;
        while walker != data_head {
            let d = walker as *const u8;
            let pref_name = rptr(file, 48) as *const c_char;
            let pref_pname = rptr(file, 56) as *const c_char;
            let d_name = rptr(d, 16) as *const c_char;
            let mut defname = [0u8; 64];
            let name: *const c_char = if !pref_name.is_null() {
                pref_name
            } else {
                snprintf(defname.as_mut_ptr() as *mut c_char, 64, c"inode_%llu".as_ptr(), inode);
                defname.as_ptr() as *const c_char
            };
            let mut pathname = [0u8; 256];
            create_pathname_impl(dest, pref_pname, name, d_name, pathname.as_mut_ptr() as *mut c_char, 256);
            if r32(d, 36) != 0 {
                let fd = open_file_impl(pathname.as_ptr() as *const c_char);
                if fd < 0 {
                    log_error(128, c"Couldn't create file %s\n".as_ptr(), pathname.as_ptr() as *const c_char);
                    libc_free(buffer.cast::<c_void>());
                    free_file_impl(file);
                    return -2;
                }
                log_verbose_fn(16, c"File has resident data.\n".as_ptr());
                let ddata = rptr(d, 104) as *const c_char;
                let dsize = r64(d, 64) as u32;
                if (write_data_impl(fd, ddata, dsize) as u32) < dsize {
                    log_error(128, c"Write failed\n".as_ptr());
                    close(fd);
                    libc_free(buffer.cast::<c_void>());
                    free_file_impl(file);
                    return -2;
                }
                if close(fd) < 0 {
                    log_error(128, c"Close failed\n".as_ptr());
                }
            } else {
                let rl = rptr(d, 96) as *const u8;
                if rl.is_null() {
                    log_verbose_fn(16, c"File has no runlist, hence no data.\n".as_ptr());
                    walker = rptr(d, FI_LIST_NEXT);
                    continue;
                }
                let rl0_len = r64(rl, 8) as i64;
                if rl0_len <= 0 {
                    log_verbose_fn(16, c"File has an empty runlist, hence no data.\n".as_ptr());
                    walker = rptr(d, FI_LIST_NEXT);
                    continue;
                }
                let fd = open_file_impl(pathname.as_ptr() as *const c_char);
                if fd < 0 {
                    log_error(128, c"Couldn't create output file %s\n".as_ptr(), pathname.as_ptr() as *const c_char);
                    libc_free(buffer.cast::<c_void>());
                    free_file_impl(file);
                    return -2;
                }
                let bufsize = cluster_size as usize;
                let mut cluster_count: u64 = 0;
                let rl0_lcn = r64(rl, 0) as i64;
                if rl0_lcn == -1 {
                    log_verbose_fn(16, c"Missing segment at beginning, %lld clusters.\n".as_ptr(), rl0_len);
                    memset(buffer.cast::<c_void>(), 0, bufsize);
                    let total = rl0_len as u64 * cluster_size as u64;
                    let mut k: u64 = 0;
                    while k < total {
                        if (write_data_impl(fd, buffer as *const c_char, bufsize as u32) as usize) < bufsize {
                            log_error(128, c"Write failed\n".as_ptr());
                            close(fd);
                            libc_free(buffer.cast::<c_void>());
                            free_file_impl(file);
                            return -2;
                        }
                        k += bufsize as u64;
                    }
                }
                let mut idx: usize = 0;
                loop {
                    let e = rl.add(idx * 16);
                    let elen = r64(e, 8) as i64;
                    if elen <= 0 {
                        break;
                    }
                    let elcn = r64(e, 0) as i64;
                    if elcn == -1 {
                        log_verbose_fn(16, c"Missing segment at end, %lld clusters.\n".as_ptr(), elen);
                        memset(buffer.cast::<c_void>(), 0, bufsize);
                        let total = elen as u64 * cluster_size as u64;
                        let mut k: u64 = 0;
                        while k < total {
                            if (write_data_impl(fd, buffer as *const c_char, bufsize as u32) as usize) < bufsize {
                                log_error(128, c"Write failed\n".as_ptr());
                                close(fd);
                                libc_free(buffer.cast::<c_void>());
                                free_file_impl(file);
                                return -2;
                            }
                            cluster_count += 1;
                            k += bufsize as u64;
                        }
                    } else if elcn == -2 {
                        log_verbose_fn(16, c"File has a sparse section.\n".as_ptr());
                        memset(buffer.cast::<c_void>(), 0, bufsize);
                        let total = elen as u64 * cluster_size as u64;
                        let mut k: u64 = 0;
                        while k < total {
                            if (write_data_impl(fd, buffer as *const c_char, bufsize as u32) as usize) < bufsize {
                                log_error(128, c"Write failed\n".as_ptr());
                                close(fd);
                                libc_free(buffer.cast::<c_void>());
                                free_file_impl(file);
                                return -2;
                            }
                            k += bufsize as u64;
                        }
                    } else {
                        let start = elcn as u64;
                        let end = start + elen as u64;
                        for j in start..end {
                            if ntfs_cluster_read(vol, j as i64, 1, buffer.cast::<c_void>()) < 1 {
                                log_error(128, c"Read failed\n".as_ptr());
                                close(fd);
                                libc_free(buffer.cast::<c_void>());
                                free_file_impl(file);
                                return -2;
                            }
                            if (write_data_impl(fd, buffer as *const c_char, bufsize as u32) as usize) < bufsize {
                                log_error(128, c"Write failed\n".as_ptr());
                                close(fd);
                                libc_free(buffer.cast::<c_void>());
                                free_file_impl(file);
                                return -2;
                            }
                            cluster_count += 1;
                        }
                    }
                    idx += 1;
                }
                let percent = r32(d, 88);
                let size_alloc = r64(d, 48);
                let size_data = r64(d, 64);
                if percent == 100
                    && size_alloc >= size_data
                    && (size_alloc - size_data) <= cluster_size as u64
                    && cluster_count * cluster_size as u64 == size_alloc
                {
                    if ftruncate(fd, size_data as i64) != 0 {
                        log_error(128, c"Truncation failed\n".as_ptr());
                    }
                } else {
                    log_warning(64, c"Truncation not performed because file has an inconsistent $MFT record.\n".as_ptr());
                }
                if close(fd) < 0 {
                    log_error(128, c"Close failed\n".as_ptr());
                }
            }
            let fdate = r64(file, 8) as i64;
            set_date(pathname.as_ptr() as *const c_char, fdate, fdate);
            walker = rptr(d, FI_LIST_NEXT);
        }
        libc_free(buffer.cast::<c_void>());
        free_file_impl(file);
        0
    }
}

/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_ntfs_undelete_part(
) -> unsafe extern "C" fn(*mut Disk, *const Partition, c_int, *mut *mut c_char) -> c_int {
    ntfs_undelete_part_impl
}
