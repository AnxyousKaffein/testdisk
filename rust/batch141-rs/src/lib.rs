//! C ABI de `fidentify.c` (build sin FramaC), escrita
//! a mano (mismo patron que batches anteriores).
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type FileRecovery = c_void;

const FR_FILENAME: usize = 0;
const FR_FILE_STAT: usize = 2088;
const FR_HANDLE: usize = 2096;
const FR_TIME: usize = 2104;
const FR_FILE_SIZE: usize = 2112;
const FR_EXTENSION: usize = 2120;
const FR_MIN_FILESIZE: usize = 2128;
const FR_CALC_SIZE: usize = 2160;
const FR_DATA_CHECK: usize = 2168;
const FR_FILE_CHECK: usize = 2176;
const FR_BLOCKSIZE: usize = 2204;
const FS_HINT: usize = 8;
const FH_EXTENSION: usize = 0;
const FH_DESCRIPTION: usize = 8;
const FC_VALUE: usize = 16;
const FC_LENGTH: usize = 24;
const FC_OFFSET: usize = 28;
const FC_HEADER_CHECK: usize = 32;
const FC_FILE_STAT: usize = 40;
const FCL_FILE_CHECKS: usize = 0;
const FCL_LIST: usize = 12288;
const FCL_OFFSET_FIELD: usize = 12304;
const STAT_MODE: usize = 24;
const STAT_SIZE: usize = 48;
const FE_HINT: usize = 0;
const FE_ENABLE: usize = 8;
const TD_LOG_CREATE: c_int = 1;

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
    fn log_flush() -> c_int;
    fn log_close() -> c_int;
    fn log_open(logfile: *const c_char, create_log: c_int, log_errno: *mut c_int) -> c_int;
    fn log_set_levels(mask: c_uint);
    fn printf(fmt: *const c_char, ...) -> c_int;
    fn strcmp(a: *const c_char, b: *const c_char) -> c_int;
    fn strlen(s: *const c_char) -> usize;
    fn strcpy(dst: *mut c_char, src: *const c_char) -> *mut c_char;
    fn strcat(dst: *mut c_char, src: *const c_char) -> *mut c_char;
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn memset(s: *mut c_void, c: c_int, n: usize) -> *mut c_void;
    fn memcpy(dst: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> c_int;
    fn fopen(path: *const c_char, mode: *const c_char) -> *mut c_void;
    fn fclose(f: *mut c_void) -> c_int;
    fn fread(ptr: *mut c_void, size: usize, n: usize, f: *mut c_void) -> usize;
    fn my_fseek(f: *mut c_void, off: i64, whence: c_int) -> c_int;
    fn ftello(f: *mut c_void) -> i64;
    fn time(t: *mut i64) -> i64;
    fn ctime(timep: *const i64) -> *const c_char;
    fn strftime(s: *mut c_char, max: usize, fmt: *const c_char, tm: *const c_void) -> usize;
    fn localtime_r(timep: *const i64, result: *mut c_void) -> *mut c_void;
    fn opendir(name: *const c_char) -> *mut c_void;
    fn readdir(dir: *mut c_void) -> *mut c_void;
    fn closedir(dir: *mut c_void) -> c_int;
    fn lstat(path: *const c_char, buf: *mut u8) -> c_int;
    fn reset_file_recovery(fr: *mut FileRecovery);
    fn init_file_stats(list: *mut c_void) -> *mut c_void;
    fn free_header_check();
    fn get_os() -> *const c_char;
    fn get_compiler() -> *const c_char;
    fn td_jpeg_version() -> *const c_char;
    fn td_zlib_version() -> *const c_char;
    static array_file_enable: u8;
    static file_check_list: u8;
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
unsafe fn data_check_wrapper_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    fr: *mut FileRecovery,
) -> i32 {
    // SAFETY: contrato C (data_check_wrapper estatica).
    unsafe {
        let dc = rptr(fr as *const u8, FR_DATA_CHECK) as usize;
        let f: DataCheckFn = std::mem::transmute(dc as *const c_void);
        f(buffer, buffer_size, fr)
    }
}
unsafe fn data_check_aux_impl(fr: *mut FileRecovery, blocksize: c_uint, buffer_start: *mut c_char) -> i32 {
    // SAFETY: contrato C (data_check_aux estatica).
    unsafe {
        let fr_b = fr as *mut u8;
        loop {
            let buffer = buffer_start.add(blocksize as usize);
            memset(buffer.cast::<c_void>(), 0, port::READ_SIZE);
            let handle = rptr(fr_b, FR_HANDLE) as *mut c_void;
            let lu = fread(buffer.cast::<c_void>(), 1, port::READ_SIZE, handle);
            if lu == 0 {
                return port::DC_STOP;
            }
            let mut i: usize = 0;
            while i < lu {
                let res = data_check_wrapper_impl(
                    buffer_start.add(i) as *const u8,
                    2 * blocksize,
                    fr,
                );
                w64(fr_b, FR_FILE_SIZE, r64(fr_b, FR_FILE_SIZE) + blocksize as u64);
                if res != port::DC_CONTINUE || rptr(fr_b, FR_DATA_CHECK) == 0 {
                    return res;
                }
                if r64(fr_b, FR_CALC_SIZE) >= port::PHOTOREC_MAX_FILE_SIZE
                    || r64(fr_b, FR_FILE_SIZE) >= port::PHOTOREC_MAX_FILE_SIZE
                {
                    return port::DC_STOP;
                }
                i += blocksize as usize;
            }
            if lu != port::READ_SIZE {
                return port::DC_STOP;
            }
            memcpy(
                buffer_start.cast::<c_void>(),
                buffer_start.add(port::READ_SIZE).cast::<c_void>(),
                blocksize as usize,
            );
        }
    }
}
unsafe fn data_check_impl(fr: *mut FileRecovery, blocksize: c_uint) -> i32 {
    // SAFETY: contrato C (data_check estatica).
    unsafe {
        let fr_b = fr as *mut u8;
        if r64(fr_b, FR_CALC_SIZE) >= port::PHOTOREC_MAX_FILE_SIZE {
            return port::DC_STOP;
        }
        let handle = rptr(fr_b, FR_HANDLE) as *mut c_void;
        if my_fseek(handle, 0, 0) < 0 {
            return port::DC_STOP;
        }
        let buffer_start = malloc((blocksize as usize + port::READ_SIZE)) as *mut c_char;
        let res = data_check_aux_impl(fr, blocksize, buffer_start);
        libc_free(buffer_start.cast::<c_void>());
        res
    }
}
unsafe fn file_identify_impl(filename: *const c_char, options: c_uint) -> c_int {
    // SAFETY: contrato C (file_identify estatica).
    unsafe {
        let blocksize: c_uint = 65536;
        let buffer_start = malloc((blocksize as usize + port::READ_SIZE)) as *mut u8;
        let buffer = buffer_start.add(blocksize as usize);
        let file = fopen(filename, c"rb".as_ptr());
        if file.is_null() {
            libc_free(buffer_start.cast::<c_void>());
            return -1;
        }
        if fread(buffer.cast::<c_void>(), 1, port::READ_SIZE, file) > 0 {
            let mut fr_new = [0u8; 2216];
            let mut fr_old = [0u8; 2216];
            let fr_new_ptr = fr_new.as_mut_ptr() as *mut FileRecovery;
            let fr_old_ptr = fr_old.as_mut_ptr() as *mut FileRecovery;
            reset_file_recovery(fr_old_ptr);
            reset_file_recovery(fr_new_ptr);
            w32(fr_new.as_mut_ptr(), FR_BLOCKSIZE, blocksize);
            w32(fr_old.as_mut_ptr(), FR_BLOCKSIZE, blocksize);
            // bucle sobre file_check_list.list
            let fcl_head = std::ptr::addr_of!(file_check_list).add(FCL_LIST) as *const u8;
            let mut tmpl = (fcl_head as *const usize).read_unaligned();
            let mut found = false;
            while tmpl != fcl_head as usize && !found {
                let pos = tmpl;
                let pos_base = (pos - FCL_LIST) as *const u8;
                let pos_offset = r32(pos_base, FCL_OFFSET_FIELD) as usize;
                let first_byte = *buffer.add(pos_offset);
                let bucket = pos_base.add(FCL_FILE_CHECKS + first_byte as usize * 48);
                let mut tmp = (bucket as *const usize).read_unaligned();
                while tmp != bucket as usize {
                    let fc_b = tmp as *const u8;
                    let length = r32(fc_b, FC_LENGTH);
                    let value = rptr(fc_b, FC_VALUE) as *const c_void;
                    let mut ok = length == 0;
                    if !ok {
                        ok = memcmp(
                            buffer.add(r32(fc_b, FC_OFFSET) as usize).cast::<c_void>(),
                            value,
                            length as usize,
                        ) == 0;
                    }
                    let hc = rptr(fc_b, FC_HEADER_CHECK) as usize;
                    if ok && hc != 0 {
                        let hcf: HeaderCheckFn = std::mem::transmute(hc as *const c_void);
                        if hcf(buffer, blocksize, 0, fr_old_ptr, fr_new_ptr) != 0 {
                            wptr(fr_new.as_mut_ptr(), FR_FILE_STAT, rptr(fc_b, FC_FILE_STAT));
                            found = true;
                            break;
                        }
                    }
                    tmp = list_next(fc_b);
                }
                tmpl = list_next(pos as *const u8);
            }
            let mut file_size: i64 = 0;
            let new_fs = rptr(fr_new.as_ptr(), FR_FILE_STAT);
            let do_check = new_fs != 0
                && rptr(new_fs as *const u8, FS_HINT) != 0
                && (rptr(fr_new.as_ptr(), FR_FILE_CHECK) != 0
                    || rptr(fr_new.as_ptr(), FR_DATA_CHECK) != 0)
                && port::needs_check(
                    rptr(fr_new.as_ptr(), FR_FILE_CHECK) != 0,
                    rptr(fr_new.as_ptr(), FR_DATA_CHECK) != 0,
                    options,
                    r64(fr_new.as_ptr(), FR_TIME) as i64,
                );
            if do_check {
                wptr(fr_new.as_mut_ptr(), FR_HANDLE, file as usize);
                my_fseek(file, 0, 2);
                file_size = ftello(file);
                if file_size <= 0 {
                    file_size = 0;
                }
                if file_size > 0 && rptr(fr_new.as_ptr(), FR_DATA_CHECK) != 0 {
                    let st = data_check_impl(fr_new_ptr, blocksize);
                    if st == port::DC_ERROR {
                        w64(fr_new.as_mut_ptr(), FR_FILE_SIZE, 0);
                    }
                    if r64(fr_new.as_ptr(), FR_FILE_SIZE) > file_size as u64 {
                        w64(fr_new.as_mut_ptr(), FR_FILE_SIZE, file_size as u64);
                    }
                }
                if rptr(fr_new.as_ptr(), FR_DATA_CHECK) == 0 {
                    w64(fr_new.as_mut_ptr(), FR_FILE_SIZE, file_size as u64);
                    w64(fr_new.as_mut_ptr(), FR_CALC_SIZE, file_size as u64);
                }
                if r64(fr_new.as_ptr(), FR_FILE_SIZE) > 0
                    && rptr(fr_new.as_ptr(), FR_FILE_CHECK) != 0
                {
                    let fc = rptr(fr_new.as_ptr(), FR_FILE_CHECK) as usize;
                    let fcf: FileCheckFn = std::mem::transmute(fc as *const c_void);
                    fcf(fr_new_ptr);
                }
                if r64(fr_new.as_ptr(), FR_FILE_SIZE) < r64(fr_new.as_ptr(), FR_MIN_FILESIZE) {
                    w64(fr_new.as_mut_ptr(), FR_FILE_SIZE, 0);
                }
                if r64(fr_new.as_ptr(), FR_FILE_SIZE) == 0 {
                    wptr(fr_new.as_mut_ptr(), FR_FILE_STAT, 0);
                }
            }
            let out_fs = rptr(fr_new.as_ptr(), FR_FILE_STAT);
            if out_fs != 0 && rptr(out_fs as *const u8, FS_HINT) != 0 {
                let ext = rptr(fr_new.as_ptr(), FR_EXTENSION);
                let desc = if ext != 0 && *(ext as *const u8) != 0 {
                    ext as *const c_char
                } else {
                    let hint = rptr(out_fs as *const u8, FS_HINT);
                    rptr(hint as *const u8, FH_DESCRIPTION) as *const c_char
                };
                printf(c"%s: %s".as_ptr(), filename, desc);
                if (options & port::OPT_CHECK) != 0
                    && (rptr(fr_new.as_ptr(), FR_FILE_CHECK) != 0
                        || rptr(fr_new.as_ptr(), FR_DATA_CHECK) != 0)
                {
                    let fsz = r64(fr_new.as_ptr(), FR_FILE_SIZE);
                    if fsz == file_size as u64 {
                        printf(c" file_size=%llu".as_ptr(), fsz);
                    } else {
                        printf(c" file_size=%llu (FIXME: original=%llu)".as_ptr(), fsz, file_size as u64);
                    }
                }
                if (options & port::OPT_TIME) != 0 {
                    let t = r64(fr_new.as_ptr(), FR_TIME) as i64;
                    if t != 0 && t != -1 {
                        let mut outstr = [0u8; 200];
                        let mut tm = [0u8; 128];
                        let tmp = localtime_r(&t, tm.as_mut_ptr() as *mut c_void);
                        if !tmp.is_null()
                            && strftime(
                                outstr.as_mut_ptr() as *mut c_char,
                                200,
                                c"%Y-%m-%dT%H:%M:%S%z".as_ptr(),
                                tmp as *const c_void,
                            ) != 0
                        {
                            printf(c" time=%s".as_ptr(), outstr.as_ptr() as *const c_char);
                        }
                    }
                }
                printf(c"\n".as_ptr());
            } else {
                printf(c"%s: unknown\n".as_ptr(), filename);
            }
        }
        fclose(file);
        libc_free(buffer_start.cast::<c_void>());
        0
    }
}
unsafe fn file_identify_dir_impl(current_dir: *const c_char, options: c_uint) {
    // SAFETY: contrato C (file_identify_dir estatica, sin AFL/FramaC).
    unsafe {
        let dir = opendir(current_dir);
        if dir.is_null() {
            return;
        }
        loop {
            let entry = readdir(dir);
            if entry.is_null() {
                break;
            }
            // d_name en dirent: offset 19 en Linux glibc
            let dname = entry.add(19) as *const c_char;
            if strcmp(dname, c".".as_ptr()) != 0 && strcmp(dname, c"..".as_ptr()) != 0 {
                let mut stat_buf = [0u8; 144];
                let total = strlen(current_dir) + 1 + strlen(dname) + 1;
                let current_file = malloc(total) as *mut c_char;
                strcpy(current_file, current_dir);
                strcat(current_file, c"/".as_ptr());
                strcat(current_file, dname);
                if lstat(current_file, stat_buf.as_mut_ptr()) == 0 {
                    let mode = r32(stat_buf.as_ptr(), STAT_MODE);
                    const S_IFMT: u32 = 0o170000;
                    const S_IFDIR: u32 = 0o040000;
                    const S_IFREG: u32 = 0o100000;
                    if (mode & S_IFMT) == S_IFDIR {
                        file_identify_dir_impl(current_file, options);
                    } else if (mode & S_IFMT) == S_IFREG {
                        file_identify_impl(current_file, options);
                    }
                }
                libc_free(current_file.cast::<c_void>());
            }
        }
        closedir(dir);
    }
}
unsafe fn display_help_impl() {
    // SAFETY: contrato C (display_help estatica).
    unsafe {
        printf(c"\nUsage: fidentify [--check] [+file_format] [directory|file]\n       fidentify --version\n\nfidentify determines the file type, the 'extension', by using the same database as PhotoRec.\nBy default, all known file formats are searched unless one is specifically enabled.".as_ptr());
    }
}
unsafe fn display_version_impl() {
    // SAFETY: contrato C (display_version estatica).
    unsafe {
        printf(
            c"fidentify %s, Data Recovery Utility, %s\nChristophe GRENIER <grenier@cgsecurity.org>\nhttps://www.cgsecurity.org\n".as_ptr(),
            port::VERSION_C.as_ptr(),
            port::TESTDISKDATE_C.as_ptr(),
        );
        printf(c"\n".as_ptr());
        printf(c"Version: %s\n".as_ptr(), port::VERSION_C.as_ptr());
        printf(c"Compiler: %s\n".as_ptr(), get_compiler());
        printf(c"libjpeg: %s, zlib: %s\n".as_ptr(), td_jpeg_version(), td_zlib_version());
        printf(c"iconv support: yes\n".as_ptr());
        printf(c"OS: %s\n".as_ptr(), get_os());
    }
}
/// `main` de fidentify (build sin FramaC/AFL).
/// # Safety (C ABI): argc/argv validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fidentify_main_impl(argc: c_int, argv: *mut *mut c_char) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let mut options: c_uint = 0;
        let mut log_errno: c_int = 0;
        let mut enable_all_formats: c_int = 1;
        let mut scan_dir: c_int = 1;
        log_set_levels(0x3FF);
        for i in 1..argc {
            let arg = *argv.add(i as usize);
            if strcmp(arg, c"/check".as_ptr()) == 0
                || strcmp(arg, c"-check".as_ptr()) == 0
                || strcmp(arg, c"--check".as_ptr()) == 0
            {
                options |= port::OPT_CHECK;
            }
            if strcmp(arg, c"/time".as_ptr()) == 0
                || strcmp(arg, c"-time".as_ptr()) == 0
                || strcmp(arg, c"--time".as_ptr()) == 0
            {
                options |= port::OPT_TIME;
            } else if strcmp(arg, c"/help".as_ptr()) == 0
                || strcmp(arg, c"-help".as_ptr()) == 0
                || strcmp(arg, c"--help".as_ptr()) == 0
                || strcmp(arg, c"/h".as_ptr()) == 0
                || strcmp(arg, c"-h".as_ptr()) == 0
                || strcmp(arg, c"/?".as_ptr()) == 0
                || strcmp(arg, c"-?".as_ptr()) == 0
            {
                display_help_impl();
                return 0;
            } else if strcmp(arg, c"/version".as_ptr()) == 0
                || strcmp(arg, c"-version".as_ptr()) == 0
                || strcmp(arg, c"--version".as_ptr()) == 0
                || strcmp(arg, c"/v".as_ptr()) == 0
                || strcmp(arg, c"-v".as_ptr()) == 0
            {
                display_version_impl();
                return 0;
            }
        }
        log_open(c"fidentify.log".as_ptr(), TD_LOG_CREATE, &mut log_errno);
        {
            let mt = time(std::ptr::null_mut());
            log_info(8, c"\n\n%s".as_ptr(), ctime(&mt));
        }
        log_info(8, c"Command line: fidentify".as_ptr());
        for i in 1..argc {
            log_info(8, c" %s".as_ptr(), *argv.add(i as usize));
        }
        log_info(8, c"\n\n".as_ptr());
        log_info(
            8,
            c"fidentify %s, Data Recovery Utility, %s\nChristophe GRENIER <grenier@cgsecurity.org>\nhttps://www.cgsecurity.org\n".as_ptr(),
            port::VERSION_C.as_ptr(),
            port::TESTDISKDATE_C.as_ptr(),
        );
        log_flush();
        for i in 1..argc {
            let arg = *argv.add(i as usize);
            let mut fe = std::ptr::addr_of!(array_file_enable) as *const u8;
            while rptr(fe, FE_HINT) != 0 {
                let hint = rptr(fe, FE_HINT) as *const u8;
                let ext = rptr(hint, FH_EXTENSION);
                if *arg == b'+' as c_char && ext != 0 {
                    if strcmp(ext as *const c_char, arg.add(1)) == 0 {
                        w32(fe as *mut u8, FE_ENABLE, 1);
                        enable_all_formats = 0;
                    }
                }
                fe = fe.add(16);
            }
        }
        if enable_all_formats != 0 {
            let mut fe = std::ptr::addr_of!(array_file_enable) as *const u8;
            while rptr(fe, FE_HINT) != 0 {
                w32(fe as *mut u8, FE_ENABLE, 1);
                fe = fe.add(16);
            }
        }
        let file_stats = init_file_stats(std::ptr::addr_of!(array_file_enable) as *mut c_void);
        for i in 1..argc {
            let arg = *argv.add(i as usize);
            if strcmp(arg, c"/check".as_ptr()) == 0
                || strcmp(arg, c"-check".as_ptr()) == 0
                || strcmp(arg, c"--check".as_ptr()) == 0
                || strcmp(arg, c"/time".as_ptr()) == 0
                || strcmp(arg, c"-time".as_ptr()) == 0
                || strcmp(arg, c"--time".as_ptr()) == 0
                || *arg == b'+' as c_char
            {
                // opcion o selector de formato: nada
            } else {
                let mut stat_buf = [0u8; 144];
                scan_dir = 0;
                if lstat(arg, stat_buf.as_mut_ptr()) == 0 {
                    let mode = r32(stat_buf.as_ptr(), STAT_MODE);
                    const S_IFMT: u32 = 0o170000;
                    const S_IFDIR: u32 = 0o040000;
                    const S_IFREG: u32 = 0o100000;
                    if (mode & S_IFMT) == S_IFREG {
                        file_identify_impl(arg, options);
                    } else if (mode & S_IFMT) == S_IFDIR {
                        file_identify_dir_impl(arg, options);
                    }
                }
            }
        }
        if scan_dir != 0 {
            file_identify_dir_impl(c".".as_ptr(), options);
        }
        free_header_check();
        libc_free(file_stats);
        log_close();
        0
    }
}

/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_fidentify_main(
) -> unsafe extern "C" fn(c_int, *mut *mut c_char) -> c_int {
    fidentify_main_impl
}
