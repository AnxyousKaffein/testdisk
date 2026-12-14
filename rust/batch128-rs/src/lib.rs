//! C ABI de `ntfs_dir.c` (build HAVE_LIBNTFS3G=1,
//! HAVE_ICONV=1), escrita a mano contra la API de
//! libntfs-3g del sistema. Todo el `unsafe` vive en
//! este fichero; `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Disk = c_void;
pub type Partition = c_void;
pub type DirData = c_void;
pub type FileInfo = c_void;

const DD_CURDIR: usize = 8;
const DD_INODE: usize = 1032;
const DD_VERBOSE: usize = 1040;
const DD_PARAM: usize = 1044;
const DD_CAPA: usize = 1048;
const DD_GET_DIR: usize = 1056;
const DD_COPY_FILE: usize = 1064;
const DD_CLOSE: usize = 1072;
const DD_LOCAL_DIR: usize = 1080;
const DD_PRIVATE: usize = 1088;
const FI_NAME: usize = 16;
const FI_INO: usize = 24;
const FI_MODE: usize = 28;
const FI_UID: usize = 32;
const FI_GID: usize = 36;
const FI_SIZE: usize = 40;
const FI_ATIME: usize = 48;
const FI_MTIME: usize = 56;
const FI_CTIME: usize = 64;
const FI_STATUS: usize = 72;
const LS_DIR_LIST: usize = 0;
const LS_VOL: usize = 8;
const LS_MY_DATA: usize = 16;
const LS_DIR_DATA: usize = 24;
const LS_CD: usize = 40;
const NI_MFT_NO: usize = 0;
const NI_MREC: usize = 8;
const VOL_FLAGS: usize = 34;
const VOL_MRS: usize = 44;
const ATTR_TYPE: usize = 16;
const CTX_ATTR: usize = 8;
const AR_NAME_LEN: usize = 9;
const AR_NAME_OFF: usize = 10;
const AR_VALUE_OFF: usize = 20;
const SI_CREATION: usize = 0;
const SI_LAST_DATA: usize = 8;
const SI_LAST_ACCESS: usize = 24;
const IR_BLOCK_SIZE: usize = 8;
const MAX_PATH: usize = 1024;
const FLAG_LIST_ADS: u32 = 16;
const FLAG_LIST_SYSTEM: u32 = 32;
const CAPA_LIST_ADS: u32 = 2;
const FILE_STATUS_ADS: u32 = 4;
const CP_OK: i32 = 0;
const CP_STAT_FAILED: i32 = -1;
const CP_OPEN_FAILED: i32 = -2;
const CP_READ_FAILED: i32 = -3;
const CP_NOSPACE: i32 = -5;
const CP_CREATE_FAILED: i32 = -4;
const CP_NOMEM: i32 = -7;
const AT_STANDARD_INFORMATION: u32 = 0x10;
const AT_DATA: u32 = 0x80;
const AT_INDEX_ROOT: u32 = 0x90;
const AT_INDEX_ALLOCATION: u32 = 0xA0;
const CASE_SENSITIVE: i32 = 1;
const VOLUME_IS_DIRTY_U16: u16 = 0x0001;
const MFT_RECORD_IS_DIRECTORY: u16 = 0x0002;
const FILE_ROOT: u64 = 5;

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_info(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_error(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_critical(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_warning(level: c_uint, fmt: *const c_char, ...);
    fn log_flush();
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn calloc(nmemb: usize, size: usize) -> *mut c_void;
    fn memcpy(dst: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    fn memset(s: *mut c_void, c: c_int, n: usize) -> *mut c_void;
    fn strlen(s: *const c_char) -> usize;
    fn strcpy(dst: *mut c_char, src: *const c_char) -> *mut c_char;
    fn strdup(s: *const c_char) -> *mut c_char;
    fn strncpy(dst: *mut c_char, src: *const c_char, n: usize) -> *mut c_void;
    fn strrchr(s: *const c_char, c: c_int) -> *mut c_char;
    fn snprintf(dst: *mut c_char, n: usize, fmt: *const c_char, ...) -> c_int;
    fn fwrite(ptr: *const c_void, size: usize, nmemb: usize, stream: *mut c_void) -> usize;
    fn fclose(stream: *mut c_void) -> c_int;
    fn strerror(errnum: c_int) -> *mut c_char;
    fn __errno_location() -> *mut c_int;
    fn iconv_open(tocode: *const c_char, fromcode: *const c_char) -> *mut c_void;
    fn iconv(cd: *mut c_void, inbuf: *mut *const c_char, inbytesleft: *mut usize, outbuf: *mut *mut c_char, outbytesleft: *mut usize) -> usize;
    fn iconv_close(cd: *mut c_void) -> c_int;
    fn td_ntfs2utc(ntfstime: i64) -> i64;
    fn set_date(pathname: *const c_char, actime: i64, modtime: i64) -> c_int;
    fn set_mode(pathname: *const c_char, mode: c_uint) -> c_int;
    fn fopen_local(localfilename: *mut *mut c_char, localroot: *const c_char, filename: *const c_char) -> *mut c_void;
    fn td_list_sort(head: *mut c_void, compar: unsafe extern "C" fn(*const c_void, *const c_void) -> c_int);
    fn filesort(a: *const c_void, b: *const c_void) -> c_int;
    fn find_attribute(attr_type: u32, ctx: *mut c_void) -> *mut c_void;
    fn find_first_attribute(attr_type: u32, mrec: *mut c_void) -> *mut c_void;
    fn ntfs_ucstombs(ins: *const u16, ins_len: c_int, outs: *mut *mut c_char, outs_len: c_int) -> c_int;
    fn ntfs_mbstoucs(ins: *const c_char, outs: *mut *mut u16) -> c_int;
    fn ntfs_device_alloc(name: *const c_char, flags: c_int, ops: *const c_void, d_private: *mut c_void) -> *mut c_void;
    fn ntfs_device_free(dev: *mut c_void) -> c_int;
    fn ntfs_device_mount(dev: *mut c_void, flags: c_uint) -> *mut c_void;
    fn ntfs_volume_startup(dev: *mut c_void, flags: c_uint) -> *mut c_void;
    fn ntfs_umount(vol: *mut c_void, flags: c_int) -> c_int;
    fn ntfs_inode_open(vol: *mut c_void, mft_no: u64) -> *mut c_void;
    fn ntfs_inode_close(ni: *mut c_void) -> c_int;
    fn ntfs_readdir(ni: *mut c_void, pos: *mut i64, dirent: *mut c_void, filldir: unsafe extern "C" fn(*mut c_void, *const u16, c_int, c_int, i64, u64, c_uint) -> c_int) -> c_int;
    fn ntfs_attr_get_search_ctx(ni: *mut c_void, mrec: *mut c_void) -> *mut c_void;
    fn ntfs_attr_put_search_ctx(ctx: *mut c_void);
    fn ntfs_attr_lookup(attr_type: u32, name: *const u16, name_len: u32, flags: c_int, instance: u16, attr: *mut c_void, attr_len: u32, ctx: *mut c_void) -> c_int;
    fn ntfs_attr_open(ni: *mut c_void, attr_type: u32, name: *const u16, name_len: u32) -> *mut c_void;
    fn ntfs_attr_close(attr: *mut c_void) -> c_int;
    fn ntfs_attr_pread(attr: *mut c_void, pos: i64, count: i64, buffer: *mut c_void) -> i64;
    fn ntfs_attr_mst_pread(attr: *mut c_void, pos: i64, count: i64, block_size: u32, buffer: *mut c_void) -> i64;
    fn ntfs_get_attribute_value_length(attr: *const c_void) -> i64;
    fn ntfs_device_testdisk_io_ops_placeholder();
    static ntfs_device_testdisk_io_ops: u8;
}

type FilldirFn = unsafe extern "C" fn(*mut c_void, *const u16, c_int, c_int, i64, u64, c_uint) -> c_int;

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
unsafe fn rd_u32(p: *const u8, off: usize) -> u32 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const u32).read_unaligned() }
}
unsafe fn rd_i64(p: *const u8, off: usize) -> i64 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const i64).read_unaligned() }
}
unsafe fn set_ptr(p: *mut u8, off: usize, v: usize) {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *mut usize).write_unaligned(v) }
}
unsafe fn get_ptr(p: *const u8, off: usize) -> usize {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const usize).read_unaligned() }
}
unsafe fn ntfs_ucstoutf8_impl(
    cd: *mut c_void,
    ins: *const u8,
    ins_len: c_int,
    outs: *mut *mut c_char,
    outs_len: c_int,
) -> c_int {
    // SAFETY: contrato C (ntfs_ucstoutf8 estatica).
    unsafe {
        if cd as isize == -1 {
            return -1;
        }
        let mut outp = *outs;
        *outp = 0;
        let mut inp = ins as *const c_char;
        let mut inb_left = (ins_len << 1) as usize;
        let mut outb_left = (outs_len - 1) as usize;
        if iconv(cd, &mut inp, &mut inb_left, &mut outp, &mut outb_left) == usize::MAX {
            log_error(128, c"ntfs_ucstoutf8: iconv failed\n".as_ptr());
            return -1;
        }
        *outp = 0;
        0
    }
}
unsafe fn index_get_size_impl(inode: *mut c_void) -> c_int {
    // SAFETY: contrato C (index_get_size estatica).
    unsafe {
        let mrec = get_ptr(inode as *const u8, NI_MREC) as *mut c_void;
        let attr90 = find_first_attribute(AT_INDEX_ROOT, mrec);
        if attr90.is_null() {
            return 0;
        }
        let voff = (attr90 as *const u8).add(AR_VALUE_OFF).cast::<u16>().read_unaligned() as usize;
        let iroot = (attr90 as *const u8).add(voff);
        (iroot.add(IR_BLOCK_SIZE) as *const u32).read_unaligned() as c_int
    }
}
unsafe fn ntfs_td_list_entry_impl(
    ls: *mut c_void,
    name: *const u16,
    name_len: c_int,
    name_type: c_int,
    _pos: i64,
    mref: u64,
    dt_type: c_uint,
) -> c_int {
    // SAFETY: contrato C (ntfs_td_list_entry estatico, callback de readdir).
    unsafe {
        let lsbase = ls as *mut u8;
        if name_type & port::FILE_NAME_WIN32_AND_DOS == port::FILE_NAME_DOS {
            return 0;
        }
        let filename = calloc(1, MAX_PATH) as *mut c_char;
        if filename.is_null() {
            log_critical(512, c"ntfs_td_list_entry calloc failed\n".as_ptr());
            return -1;
        }
        let cd = get_ptr(lsbase, LS_CD) as *mut c_void;
        let mut fname_ptr = filename;
        if ntfs_ucstoutf8_impl(cd, name as *const u8, name_len, &mut fname_ptr, MAX_PATH as c_int) < 0
            && ntfs_ucstombs(name, name_len, &mut fname_ptr, MAX_PATH as c_int) < 0
        {
            log_error(128, c"Cannot represent filename in current locale.\n".as_ptr());
            libc_free(filename.cast::<c_void>());
            return -1;
        }
        let dir_data = get_ptr(lsbase, LS_DIR_DATA) as *const u8;
        let param = (dir_data.add(DD_PARAM) as *const u32).read_unaligned();
        if param & FLAG_LIST_SYSTEM != FLAG_LIST_SYSTEM
            && port::mref(mref) < port::FILE_FIRST_USER
            && *filename == b'$' as c_char
        {
            libc_free(filename.cast::<c_void>());
            return 0;
        }
        let vol = get_ptr(lsbase, LS_VOL) as *mut c_void;
        let ni = ntfs_inode_open(vol, mref);
        if ni.is_null() {
            libc_free(filename.cast::<c_void>());
            return -1;
        }
        let new_file = malloc(80) as *mut u8;
        if new_file.is_null() {
            ntfs_inode_close(ni);
            libc_free(filename.cast::<c_void>());
            return -1;
        }
        std::ptr::write_bytes(new_file, 0, 80);
        wi32(new_file, FI_STATUS, 0);
        wu32(new_file, FI_INO, port::mref(mref) as u32);
        wu32(new_file, FI_UID, 0);
        wu32(new_file, FI_GID, 0);
        let mrec = get_ptr(ni as *const u8, NI_MREC) as *mut c_void;
        let ctx_si = ntfs_attr_get_search_ctx(ni, mrec);
        if !ctx_si.is_null() {
            if ntfs_attr_lookup(AT_STANDARD_INFORMATION, std::ptr::null(), 0, CASE_SENSITIVE, 0, std::ptr::null_mut(), 0, ctx_si) == 0 {
                let attr = get_ptr(ctx_si as *const u8, CTX_ATTR) as *const u8;
                if !attr.is_null() {
                    let voff = (attr.add(AR_VALUE_OFF) as *const u16).read_unaligned() as usize;
                    let si = attr.add(voff);
                    w64(new_file, FI_ATIME, td_ntfs2utc(rd_i64(si, SI_LAST_ACCESS)) as u64);
                    w64(new_file, FI_MTIME, td_ntfs2utc(rd_i64(si, SI_LAST_DATA)) as u64);
                    w64(new_file, FI_CTIME, td_ntfs2utc(rd_i64(si, SI_CREATION)) as u64);
                }
            }
            ntfs_attr_put_search_ctx(ctx_si);
        }
        let mut first = true;
        let mut cur_file = new_file;
        if dt_type == port::NTFS_DT_DIR {
            set_ptr(cur_file, FI_NAME, strdup(filename) as usize);
            wu32(cur_file, FI_MODE, 0o040000 | 0o444 | 0o111);
            w64(cur_file, FI_SIZE, 0);
            let head = (get_ptr(lsbase, LS_DIR_LIST) as *mut u8).add(0);
            let prev = (head.add(8) as *const usize).read_unaligned() as *mut u8;
            (cur_file.add(0) as *mut usize).write_unaligned(head as usize);
            (cur_file.add(8) as *mut usize).write_unaligned(prev as usize);
            (head.add(8) as *mut usize).write_unaligned(cur_file as usize);
            (prev.add(0) as *mut usize).write_unaligned(cur_file as usize);
            first = false;
        }
        let ctx = ntfs_attr_get_search_ctx(ni, mrec);
        if !ctx.is_null() {
            loop {
                let rec = find_attribute(AT_DATA, ctx);
                if rec.is_null() {
                    break;
                }
                let recb = rec as *const u8;
                let name_length = *recb.add(AR_NAME_LEN) as u32;
                let filesize = ntfs_get_attribute_value_length(rec as *const c_void);
                if name_length != 0 && param & FLAG_LIST_ADS != FLAG_LIST_ADS {
                    continue;
                }
                if !first {
                    let copy = malloc(80) as *mut u8;
                    if copy.is_null() {
                        break;
                    }
                    memcpy(copy.cast::<c_void>(), cur_file.cast::<c_void>(), 80);
                    cur_file = copy;
                }
                wu32(cur_file, FI_MODE, 0o100000 | 0o444);
                w64(cur_file, FI_SIZE, filesize as u64);
                if name_length != 0 {
                    wi32(cur_file, FI_STATUS, FILE_STATUS_ADS as i32);
                    let name_buf = malloc(MAX_PATH) as *mut c_char;
                    if name_buf.is_null() {
                        break;
                    }
                    let name_off = (recb.add(AR_NAME_OFF) as *const u16).read_unaligned() as usize;
                    let mut stream_name: *mut c_char = std::ptr::null_mut();
                    if ntfs_ucstombs((recb.add(name_off) as *const u16), name_length as c_int, &mut stream_name, 0) < 0 {
                        log_error(128, c"ERROR: Cannot translate name into current locale.\n".as_ptr());
                        snprintf(name_buf, MAX_PATH, c"%s:???".as_ptr(), filename);
                    } else {
                        snprintf(name_buf, MAX_PATH, c"%s:%s".as_ptr(), filename, stream_name);
                    }
                    if !stream_name.is_null() {
                        libc_free(stream_name.cast::<c_void>());
                    }
                    set_ptr(cur_file, FI_NAME, name_buf as usize);
                } else {
                    set_ptr(cur_file, FI_NAME, strdup(filename) as usize);
                }
                let head = (get_ptr(lsbase, LS_DIR_LIST) as *mut u8).add(0);
                let prev = (head.add(8) as *const usize).read_unaligned() as *mut u8;
                (cur_file.add(0) as *mut usize).write_unaligned(head as usize);
                (cur_file.add(8) as *mut usize).write_unaligned(prev as usize);
                (head.add(8) as *mut usize).write_unaligned(cur_file as usize);
                (prev.add(0) as *mut usize).write_unaligned(cur_file as usize);
                first = false;
            }
            ntfs_attr_put_search_ctx(ctx);
        }
        if first {
            libc_free(cur_file.cast::<c_void>());
        }
        ntfs_inode_close(ni);
        libc_free(filename.cast::<c_void>());
        0
    }
}
/// Wrapper C-ABI para el callback de readdir.
/// # Safety (C ABI): contrato libntfs-3g.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ntfs_td_list_entry_wrap(
    ls: *mut c_void,
    name: *const u16,
    name_len: c_int,
    name_type: c_int,
    pos: i64,
    mref: u64,
    dt_type: c_uint,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { ntfs_td_list_entry_impl(ls, name, name_len, name_type, pos, mref, dt_type) }
}
unsafe fn ntfs_dir_impl(
    _disk: *mut Disk,
    _partition: *const Partition,
    dir_data: *mut DirData,
    cluster: u64,
    dir_list: *mut FileInfo,
) -> c_int {
    // SAFETY: contrato C (ntfs_dir estatica).
    unsafe {
        let ls = get_ptr(dir_data as *const u8, DD_PRIVATE) as *mut u8;
        set_ptr(ls, LS_DIR_LIST, dir_list as usize);
        let vol = get_ptr(ls, LS_VOL) as *mut c_void;
        let inode = ntfs_inode_open(vol, cluster);
        if inode.is_null() {
            log_error(128, c"ntfs_dir: ntfs_inode_open failed\n".as_ptr());
            return -1;
        }
        let mut pos: i64 = 0;
        let mrec = get_ptr(inode as *const u8, NI_MREC) as *const u8;
        let mflags = (mrec.add(22) as *const u16).read_unaligned();
        if mflags & MFT_RECORD_IS_DIRECTORY != 0 {
            if ntfs_readdir(inode, &mut pos, ls.cast::<c_void>(), ntfs_td_list_entry_wrap) < 0 {
                log_error(
                    128,
                    c"ntfs_readdir failed for cluster %lu: %s\n".as_ptr(),
                    cluster,
                    strerror(errno_val()),
                );
            }
        } else {
            log_critical(512, c"ntfs_readdir BUG not MFT_RECORD_IS_DIRECTORY\n".as_ptr());
        }
        ntfs_inode_close(inode);
        td_list_sort((dir_list as *mut u8).add(0) as *mut c_void, filesort);
        0
    }
}
/// Wrapper C-ABI para ntfs_dir (campo get_dir).
/// # Safety (C ABI): contrato C.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ntfs_dir_wrap(
    disk: *mut Disk,
    partition: *const Partition,
    dir_data: *mut DirData,
    cluster: u64,
    dir_list: *mut FileInfo,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { ntfs_dir_impl(disk, partition, dir_data, cluster, dir_list) }
}
unsafe fn ntfs_copy_impl(
    _disk: *mut Disk,
    _partition: *const Partition,
    dir_data: *mut DirData,
    file: *const FileInfo,
) -> c_int {
    // SAFETY: contrato C (ntfs_copy estatica).
    unsafe {
        let first_inode = rd_u32(file as *const u8, FI_INO) as u64;
        let ls = get_ptr(dir_data as *const u8, DD_PRIVATE) as *const u8;
        let vol = get_ptr(ls, LS_VOL) as *mut c_void;
        let inode = ntfs_inode_open(vol, first_inode);
        if inode.is_null() {
            log_error(
                128,
                c"ntfs_copy: ntfs_inode_open failed for %s\n".as_ptr(),
                (dir_data as *const u8).add(DD_CURDIR) as *const c_char,
            );
            return CP_STAT_FAILED;
        }
        let buffer = malloc(4096) as *mut u8;
        if buffer.is_null() {
            ntfs_inode_close(inode);
            return CP_NOMEM;
        }
        let cur_dir = (dir_data as *const u8).add(DD_CURDIR) as *const c_char;
        let mut stream_name = strrchr(cur_dir, b':' as c_int);
        if !stream_name.is_null() {
            stream_name = stream_name.add(1);
        }
        let mut attr: *mut c_void = std::ptr::null_mut();
        if !stream_name.is_null() {
            let mut ucs: *mut u16 = std::ptr::null_mut();
            let len = ntfs_mbstoucs(stream_name, &mut ucs);
            if len < 0 {
                log_error(128, c"ntfs_mbstoucs failed\n".as_ptr());
            } else {
                attr = ntfs_attr_open(inode, AT_DATA, ucs, len as u32);
            }
            if !ucs.is_null() {
                libc_free(ucs.cast::<c_void>());
            }
        } else {
            attr = ntfs_attr_open(inode, AT_DATA, std::ptr::null(), 0);
        }
        if attr.is_null() {
            log_error(128, c"Cannot find attribute type 0x%lx.\n".as_ptr(), AT_DATA as u64);
            libc_free(buffer.cast::<c_void>());
            ntfs_inode_close(inode);
            return CP_STAT_FAILED;
        }
        let inum = r64(inode as *const u8, NI_MFT_NO);
        let atype = (attr as *const u8).add(ATTR_TYPE).cast::<u32>().read_unaligned();
        let block_size: u32 = if inum < 2 && atype == AT_DATA {
            (get_ptr(vol as *const u8, VOL_MRS) as *const u8)
                .cast::<u32>()
                .read_unaligned()
        } else if atype == AT_INDEX_ALLOCATION {
            index_get_size_impl(inode) as u32
        } else {
            0
        };
        let local_dir = get_ptr(dir_data as *const u8, DD_LOCAL_DIR) as *const c_char;
        let mut new_file: *mut c_char = std::ptr::null_mut();
        let f_out = fopen_local(&mut new_file, local_dir, cur_dir);
        if f_out.is_null() {
            log_critical(512, c"Can't create file %s: %s\n".as_ptr(), new_file, strerror(errno_val()));
            libc_free(new_file.cast::<c_void>());
            ntfs_attr_close(attr);
            libc_free(buffer.cast::<c_void>());
            ntfs_inode_close(inode);
            return CP_CREATE_FAILED;
        }
        let mut res = CP_OK;
        let mut offset: i64 = 0;
        loop {
            let bytes_read: i64 = if block_size > 0 {
                ntfs_attr_mst_pread(attr, offset, 1, block_size, buffer.cast::<c_void>()) * block_size as i64
            } else {
                ntfs_attr_pread(attr, offset, 4096, buffer.cast::<c_void>())
            };
            if bytes_read < 0 {
                log_error(128, c"ERROR: Couldn't read file".as_ptr());
                res = CP_READ_FAILED;
                break;
            }
            if bytes_read == 0 {
                break;
            }
            if fwrite(buffer as *const c_void, 1, bytes_read as usize, f_out) != bytes_read as usize {
                log_error(128, c"ERROR: Couldn't output all data!".as_ptr());
                res = CP_NOSPACE;
                break;
            }
            offset += bytes_read;
        }
        fclose(f_out);
        set_date(new_file, r64(file as *const u8, FI_ATIME) as i64, r64(file as *const u8, FI_MTIME) as i64);
        libc_free(new_file.cast::<c_void>());
        ntfs_attr_close(attr);
        libc_free(buffer.cast::<c_void>());
        ntfs_inode_close(inode);
        res
    }
}
/// Wrapper C-ABI para ntfs_copy (campo copy_file).
/// # Safety (C ABI): contrato C.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ntfs_copy_wrap(
    disk: *mut Disk,
    partition: *const Partition,
    dir_data: *mut DirData,
    file: *const FileInfo,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { ntfs_copy_impl(disk, partition, dir_data, file) }
}
unsafe fn dir_partition_ntfs_close_impl(dir_data: *mut DirData) {
    // SAFETY: contrato C (dir_partition_ntfs_close estatica).
    unsafe {
        let ls = get_ptr(dir_data as *const u8, DD_PRIVATE) as *mut u8;
        if ls.is_null() {
            return;
        }
        let vol = get_ptr(ls, LS_VOL) as *mut c_void;
        ntfs_umount(vol, 0);
        let my_data = get_ptr(ls, LS_MY_DATA);
        if my_data != 0 {
            libc_free(my_data as *mut c_void);
        }
        let cd = get_ptr(ls, LS_CD);
        if cd as isize != -1 && cd != 0 {
            iconv_close(cd as *mut c_void);
        }
        libc_free(ls.cast::<c_void>());
    }
}
/// Wrapper C-ABI para dir_partition_ntfs_close (campo close).
/// # Safety (C ABI): contrato C.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dir_partition_ntfs_close_wrap(dir_data: *mut DirData) {
    // SAFETY: contrato C.
    unsafe { dir_partition_ntfs_close_impl(dir_data) }
}
/// `dir_partition_ntfs_init` (`src/ntfs_dir.c`, build libntfs-3g).
/// # Safety (C ABI): disk/partition/dir_data validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dir_partition_ntfs_init_impl(
    disk: *mut Disk,
    partition: *const Partition,
    dir_data: *mut DirData,
    verbose: c_int,
    expert: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let ops_ptr = std::ptr::addr_of!(ntfs_device_testdisk_io_ops) as *const c_void;
        let mut my_data: *mut u8 = malloc(24) as *mut u8;
        if !my_data.is_null() {
            // my_data_t: disk_car@0, partition@8, offset@16 (common.h)
            set_ptr(my_data, 0, disk as usize);
            set_ptr(my_data, 8, partition as usize);
            w64(my_data, 16, 0);
        }
        let dev = ntfs_device_alloc(c"/".as_ptr(), 0, ops_ptr, my_data as *mut c_void);
        let mut vol: *mut c_void = std::ptr::null_mut();
        if !dev.is_null() {
            vol = ntfs_device_mount(dev, 1); // MS_RDONLY
            if vol.is_null() {
                vol = ntfs_volume_startup(dev, 1);
                if !vol.is_null() {
                    log_warning(64, c"NTFS filesystem needs to be repaired.\n".as_ptr());
                }
            }
        }
        if vol.is_null() {
            if !my_data.is_null() {
                libc_free(my_data.cast::<c_void>());
            }
            if !dev.is_null() {
                ntfs_device_free(dev);
            }
            return -1; // DIR_PART_EIO
        }
        let vflags = (vol as *const u8).add(VOL_FLAGS).cast::<u16>().read_unaligned();
        if vflags & VOLUME_IS_DIRTY_U16 != 0 {
            log_warning(64, c"NTFS Volume is dirty.\n".as_ptr());
        }
        let ls = malloc(48) as *mut u8;
        if ls.is_null() {
            ntfs_umount(vol, 0);
            return -1;
        }
        std::ptr::write_bytes(ls, 0, 48);
        set_ptr(ls, LS_VOL, vol as usize);
        set_ptr(ls, LS_MY_DATA, my_data as usize);
        set_ptr(ls, LS_DIR_DATA, dir_data as usize);
        let cd = iconv_open(c"UTF-8".as_ptr(), c"UTF-16LE".as_ptr());
        if cd as isize == -1 {
            log_error(128, c"ntfs_ucstoutf8: iconv_open failed\n".as_ptr());
        }
        set_ptr(ls, LS_CD, cd as usize);
        let dd = dir_data as *mut u8;
        strncpy(dd.add(DD_CURDIR) as *mut c_char, c"/".as_ptr(), 1024);
        w64(dd, DD_INODE, FILE_ROOT);
        let mut param: u32 = FLAG_LIST_ADS;
        if expert != 0 {
            param |= FLAG_LIST_SYSTEM;
        }
        wu32(dd, DD_PARAM, param);
        wi32(dd, DD_VERBOSE, verbose);
        wu32(dd, DD_CAPA, CAPA_LIST_ADS);
        set_ptr(dd, DD_GET_DIR, ntfs_dir_wrap as usize);
        set_ptr(dd, DD_COPY_FILE, ntfs_copy_wrap as usize);
        set_ptr(dd, DD_CLOSE, dir_partition_ntfs_close_wrap as usize);
        set_ptr(dd, DD_LOCAL_DIR, 0);
        set_ptr(dd, DD_PRIVATE, ls as usize);
        0
    }
}
const NTFS_DEV_D_PRIVATE_OFF: usize = 24;
/// `td_ntfs_version` (`src/ntfs_dir.c`, build libntfs-3g).
/// # Safety (C ABI): puro.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn td_ntfs_version_impl() -> *const c_char {
    c"libntfs-3g".as_ptr()
}

// Getters para el harness shadow.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_dir_partition_ntfs_init() -> unsafe extern "C" fn(*mut Disk, *const Partition, *mut DirData, c_int, c_int) -> c_int {
    dir_partition_ntfs_init_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_td_ntfs_version() -> unsafe extern "C" fn() -> *const c_char {
    td_ntfs_version_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_dir_exfat_aux_placeholder() {}
