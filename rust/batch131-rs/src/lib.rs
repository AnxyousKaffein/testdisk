//! C ABI de `phmain.c` (build sin ncurses ni SUDO_BIN,
//! con ENABLE_DFXML), escrita a mano. Todo el `unsafe`
//! vive en este fichero; `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};
use std::sync::Mutex;

pub type Disk = c_void;
pub type ListDisk = c_void;
pub type Params = c_void;
pub type Options = c_void;

const PP_CMD_DEVICE: usize = 0;
const PP_CMD_RUN: usize = 8;
const PP_DISK: usize = 16;
const PP_CARVE_FREE: usize = 32;
const PP_BLOCKSIZE: usize = 36;
const PP_RECUP_DIR: usize = 56;
const PO_PARANOID: usize = 0;
const PO_KEEP_CORRUPTED: usize = 4;
const PO_MODE_EXT2: usize = 8;
const PO_VERBOSE: usize = 20;
const PO_LIST_FILE_FORMAT: usize = 24;
const LD_DISK: usize = 0;
const LD_NEXT: usize = 16;
const TESTDISK_O_RDONLY: i32 = 0;
const TESTDISK_O_READAHEAD_32K: i32 = 8;
const TESTDISK_O_ALL: i32 = 0x10;
const TESTDISK_O_DIRECT: i32 = 16384;
const TD_LOG_NONE: i32 = 0;
const TD_LOG_APPEND: i32 = 2;
const LC_ALL_C: c_int = 6;
const SIGINT_C: i32 = 2;
const SIGHUP_C: i32 = 1;
const SIGTERM_C: i32 = 15;

#[unsafe(no_mangle)]
pub static mut need_to_stop: c_int = 0;
static GPFH_NBR: Mutex<u64> = Mutex::new(0);
static GPLS_NBR: Mutex<u64> = Mutex::new(0);
static mut ACTION_HOLDER: [u8; 160] = [0; 160];

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_info(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_error(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_warning(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_critical(level: c_uint, fmt: *const c_char, ...);
    fn log_flush();
    fn log_close() -> c_int;
    fn log_open(logfile: *const c_char, create_log: c_int, log_errno: *mut c_int) -> c_int;
    fn log_open_default(logfile: *const c_char, create_log: c_int, log_errno: *mut c_int) -> c_int;
    fn printf(fmt: *const c_char, ...) -> c_int;
    fn strcmp(a: *const c_char, b: *const c_char) -> c_int;
    fn strlen(s: *const c_char) -> usize;
    fn strcpy(dst: *mut c_char, src: *const c_char) -> *mut c_char;
    fn strcat(dst: *mut c_char, src: *const c_char) -> *mut c_char;
    fn strdup(s: *const c_char) -> *mut c_char;
    fn strerror(errnum: c_int) -> *mut c_char;
    fn __errno_location() -> *mut c_int;
    fn srand(seed: c_uint);
    fn time(t: *mut i64) -> i64;
    fn ctime(timep: *const i64) -> *const c_char;
    fn sigaction(sig: c_int, act: *const c_void, oact: *mut c_void) -> c_int;
    fn sigemptyset(set: *mut c_void) -> c_int;
    fn sigaddset(set: *mut c_void, signo: c_int) -> c_int;
    fn kill(pid: i32, sig: c_int) -> c_int;
    fn geteuid() -> c_uint;
    fn setlocale(category: c_int, locale: *const c_char) -> *const c_char;
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn hd_parse(list: *mut ListDisk, verbose: c_int, testdisk_mode: c_int) -> *mut ListDisk;
    fn hd_update_all_geometry(list: *const ListDisk, verbose: c_int);
    fn new_diskcache(disk: *mut Disk, mode: c_uint) -> *mut Disk;
    fn delete_list_disk(list: *mut ListDisk) -> c_int;
    fn insert_new_disk(list: *mut ListDisk, disk: *mut Disk) -> *mut ListDisk;
    fn file_test_availability(device: *const c_char, verbose: c_int, testdisk_mode: c_int) -> *mut Disk;
    fn log_disk_list(list: *const ListDisk);
    fn screen_buffer_reset();
    fn reset_array_file_enable(list: *mut c_void);
    fn file_options_load(list: *mut c_void);
    fn do_curses_photorec(params: *mut Params, options: *mut Options, list: *mut ListDisk);
    fn xml_set_command_line(argc: c_int, argv: *mut *mut c_char);
    fn xml_clear_command_line();
    fn json_log_open(filename: *const c_char) -> c_int;
    fn json_log_handler(level: c_uint, format: *const c_char, ap: *const c_void);
    fn json_log_cli_params(params: *const Params, argv: *mut *mut c_char, argc: c_int);
    fn json_log_cleanup(params: *const Params);
    fn log_set_json_handler(handler: *const c_void, verbose: c_int);
    fn get_os() -> *const c_char;
    fn get_compiler() -> *const c_char;
    fn td_ext2fs_version() -> *const c_char;
    fn td_ntfs_version() -> *const c_char;
    fn td_reiserfs_version() -> *const c_char;
    fn td_ewf_version() -> *const c_char;
    fn td_jpeg_version() -> *const c_char;
    fn td_curses_version() -> *const c_char;
    fn td_zlib_version() -> *const c_char;
    static array_file_enable: u8;
}

unsafe fn errno_val() -> c_int {
    // SAFETY: errno TLS.
    unsafe { *__errno_location() }
}
unsafe fn get_ptr(p: *const u8, off: usize) -> usize {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const usize).read_unaligned() }
}
unsafe fn sighup_hdlr_impl(sig: c_int) {
    // SAFETY: contrato C (sighup_hdlr estatica de phmain.c).
    unsafe {
        if sig == SIGINT_C {
            log_critical(512, c"SIGINT detected! PhotoRec has been killed.\n".as_ptr());
        } else if sig == SIGHUP_C {
            log_critical(512, c"SIGHUP detected! PhotoRec has been killed.\n".as_ptr());
        } else {
            log_critical(512, c"SIGTERM detected! PhotoRec has been killed.\n".as_ptr());
        }
        log_flush();
        if need_to_stop == 1 {
            let action_ptr = std::ptr::addr_of_mut!(ACTION_HOLDER) as *mut u8;
            (action_ptr.add(0) as *mut usize).write_unaligned(0);
            sigaction(sig, action_ptr as *const c_void, std::ptr::null_mut());
            kill(0, sig);
            return;
        }
        need_to_stop = 1;
    }
}
/// Wrapper C-ABI para el manejador de señales.
/// # Safety (C ABI): registro de señales.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sighup_hdlr_wrap(sig: c_int) {
    // SAFETY: contrato C.
    unsafe { sighup_hdlr_impl(sig) }
}
unsafe fn display_help_impl() {
    // SAFETY: contrato C (display_help estatica de phmain.c).
    unsafe {
        printf(c"\nUsage: photorec [/log] [/logjson log.jsonl] [/debug] [/d recup_dir] [file.dd|file.e01|device]\n       photorec /version\n\n/log            : create a photorec.log file\n/logjson <file> : create a log in JSON format\n/debug          : add debug information\n\nPhotoRec searches for various file formats (JPEG, Office...). It stores files\nin the recup_dir directory.\n".as_ptr());
    }
}
unsafe fn display_version_impl() {
    // SAFETY: contrato C (display_version estatica de phmain.c).
    unsafe {
        printf(c"\n".as_ptr());
        printf(c"Version: %s\n".as_ptr(), port::VERSION_C.as_ptr());
        printf(c"Compiler: %s\n".as_ptr(), get_compiler());
        printf(
            c"ext2fs lib: %s, ntfs lib: %s, ewf lib: %s, libjpeg: %s, curses lib: %s, zlib: %s\n".as_ptr(),
            td_ext2fs_version(),
            td_ntfs_version(),
            td_ewf_version(),
            td_jpeg_version(),
            td_curses_version(),
            td_zlib_version(),
        );
        printf(c"iconv support: yes\n".as_ptr());
        printf(c"OS: %s\n".as_ptr(), get_os());
    }
}
/// `main` de PhotoRec (variante sin ncurses ni sudo).
/// # Safety (C ABI): argc/argv validos como en C.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn photorec_main_impl(argc: c_int, argv: *mut *mut c_char) -> c_int {
    // SAFETY: contrato C (main de phmain.c).
    unsafe {
        let mut list_disk: *mut ListDisk = std::ptr::null_mut();
        let mut create_log: c_int = TD_LOG_NONE;
        let mut run_setlocale: c_int = 1;
        let mut testdisk_mode: c_int = TESTDISK_O_RDONLY | TESTDISK_O_READAHEAD_32K;
        let logfile: *const c_char = c"photorec.log".as_ptr();
        let logfile_ptr: *mut c_char = logfile as *mut c_char;
        let mut logfile_json: *const c_char = std::ptr::null();
        let mut log_opened: c_int = 0;
        let mut log_errno: c_int = 0;
        // struct ph_options inicializado como en la C
        let mut options_bytes = [0u8; 32];
        (options_bytes.as_mut_ptr().add(PO_PARANOID) as *mut i32).write_unaligned(1);
        let options_ptr = options_bytes.as_mut_ptr() as *mut Options;
        set_ptr(options_bytes.as_mut_ptr(), PO_LIST_FILE_FORMAT, std::ptr::addr_of!(array_file_enable) as usize);
        let mut params_bytes = [0u8; 88];
        let params_ptr = params_bytes.as_mut_ptr() as *mut Params;
        if argc <= 0 {
            return 1;
        }
        set_ptr(params_bytes.as_mut_ptr(), PP_RECUP_DIR, 0);
        set_ptr(params_bytes.as_mut_ptr(), PP_CMD_DEVICE, 0);
        set_ptr(params_bytes.as_mut_ptr(), PP_CMD_RUN, 0);
        (params_bytes.as_mut_ptr().add(PP_CARVE_FREE) as *mut u32).write_unaligned(0);
        set_ptr(params_bytes.as_mut_ptr(), PP_DISK, 0);
        srand((time(std::ptr::null_mut()) & 0xffff_ffff) as c_uint);
        {
            let action_ptr = std::ptr::addr_of_mut!(ACTION_HOLDER) as *mut u8;
            sigemptyset(action_ptr.add(8) as *mut c_void);
            sigaddset(action_ptr.add(8) as *mut c_void, SIGINT_C);
            sigaddset(action_ptr.add(8) as *mut c_void, SIGHUP_C);
            sigaddset(action_ptr.add(8) as *mut c_void, SIGTERM_C);
            (action_ptr.add(0) as *mut usize).write_unaligned(sighup_hdlr_wrap as usize);
            (action_ptr.add(136) as *mut c_int).write_unaligned(0);
            if sigaction(SIGINT_C, action_ptr as *const c_void, std::ptr::null_mut()) == -1
                || sigaction(SIGHUP_C, action_ptr as *const c_void, std::ptr::null_mut()) == -1
                || sigaction(SIGTERM_C, action_ptr as *const c_void, std::ptr::null_mut()) == -1
            {
                printf(c"Error on SIGACTION call\n".as_ptr());
                return -1;
            }
        }
        printf(
            c"PhotoRec %s, Data Recovery Utility, %s\nChristophe GRENIER <grenier@cgsecurity.org>\nhttps://www.cgsecurity.org\n".as_ptr(),
            port::VERSION_C.as_ptr(),
            port::TESTDISKDATE_C.as_ptr(),
        );
        let mut logfile_cur = logfile_ptr;
        let mut i: c_int = 1;
        while i < argc {
            let arg = *argv.add(i as usize);
            let eq = |s: &std::ffi::CStr| strcmp(arg, s.as_ptr()) == 0;
            let verbose_now = (options_bytes.as_ptr().add(PO_VERBOSE) as *const i32).read_unaligned();
            if eq(c"/logname") || eq(c"-logname") {
                if i + 1 >= argc {
                    display_help_impl();
                    let rd = get_ptr(params_bytes.as_ptr(), PP_RECUP_DIR);
                    if rd != 0 {
                        libc_free(rd as *mut c_void);
                    }
                    return 1;
                }
                i += 1;
                logfile_cur = *argv.add(i as usize);
            } else if eq(c"/nolog") || eq(c"-nolog") {
                create_log = TD_LOG_NONE;
            } else if eq(c"/log") || eq(c"-log") {
                if create_log == TD_LOG_NONE {
                    create_log = TD_LOG_APPEND;
                }
            } else if eq(c"/debug") || eq(c"-debug") {
                (options_bytes.as_mut_ptr().add(PO_VERBOSE) as *mut i32).write_unaligned(verbose_now + 1);
                if create_log == TD_LOG_NONE {
                    create_log = TD_LOG_APPEND;
                }
            } else if i + 1 < argc && (eq(c"/logjson") || eq(c"-logjson")) {
                logfile_json = *argv.add((i + 1) as usize);
                i += 1;
            } else if i + 1 < argc && (eq(c"/d") || eq(c"-d")) {
                let nxt = *argv.add((i + 1) as usize);
                let len = strlen(nxt);
                let last = if len > 0 { *nxt.add(len - 1) as u8 } else { 0 };
                if last == b'\\' || last == b'/' {
                    let total = len + port::DEFAULT_RECUP_DIR.len() + 1;
                    let rd = malloc(total) as *mut c_char;
                    if !rd.is_null() {
                        strcpy(rd, nxt);
                        strcat(rd, port::DEFAULT_RECUP_DIR.as_ptr() as *const c_char);
                        set_ptr(params_bytes.as_mut_ptr(), PP_RECUP_DIR, rd as usize);
                    }
                } else {
                    let rd = strdup(nxt);
                    set_ptr(params_bytes.as_mut_ptr(), PP_RECUP_DIR, rd as usize);
                }
                i += 1;
            } else if eq(c"/all") || eq(c"-all") {
                testdisk_mode |= TESTDISK_O_ALL;
            } else if eq(c"/direct") || eq(c"-direct") {
                testdisk_mode |= TESTDISK_O_DIRECT;
            } else if eq(c"/help")
                || eq(c"-help")
                || eq(c"--help")
                || eq(c"/h")
                || eq(c"-h")
                || eq(c"/?")
                || eq(c"-?")
            {
                display_help_impl();
                let rd = get_ptr(params_bytes.as_ptr(), PP_RECUP_DIR);
                if rd != 0 {
                    libc_free(rd as *mut c_void);
                }
                return 0;
            } else if eq(c"/version")
                || eq(c"-version")
                || eq(c"--version")
                || eq(c"/v")
                || eq(c"-v")
            {
                display_version_impl();
                let rd = get_ptr(params_bytes.as_ptr(), PP_RECUP_DIR);
                if rd != 0 {
                    libc_free(rd as *mut c_void);
                }
                return 0;
            } else if eq(c"/nosetlocale") || eq(c"-nosetlocale") {
                run_setlocale = 0;
            } else if strcmp(arg, c"/cmd".as_ptr()) == 0 {
                if i + 2 >= argc {
                    display_help_impl();
                    let rd = get_ptr(params_bytes.as_ptr(), PP_RECUP_DIR);
                    if rd != 0 {
                        libc_free(rd as *mut c_void);
                    }
                    return 1;
                }
                i += 1;
                let cmd_dev = *argv.add(i as usize);
                set_ptr(params_bytes.as_mut_ptr(), PP_CMD_DEVICE, cmd_dev as usize);
                i += 1;
                let cmd_run_v = *argv.add(i as usize);
                set_ptr(params_bytes.as_mut_ptr(), PP_CMD_RUN, cmd_run_v as usize);
                let disk_car = file_test_availability(cmd_dev, verbose_now, testdisk_mode);
                if disk_car.is_null() {
                    printf(c"\nUnable to open file or device %s: %s\n".as_ptr(), cmd_dev, strerror(errno_val()));
                    let rd = get_ptr(params_bytes.as_ptr(), PP_RECUP_DIR);
                    if rd != 0 {
                        libc_free(rd as *mut c_void);
                    }
                    return 1;
                }
                list_disk = insert_new_disk(list_disk, disk_car);
            } else {
                let disk_car = file_test_availability(arg, verbose_now, testdisk_mode);
                if disk_car.is_null() {
                    printf(c"\nUnable to open file or device %s: %s\n".as_ptr(), arg, strerror(errno_val()));
                    let rd = get_ptr(params_bytes.as_ptr(), PP_RECUP_DIR);
                    if rd != 0 {
                        libc_free(rd as *mut c_void);
                    }
                    return 1;
                }
                list_disk = insert_new_disk(list_disk, disk_car);
            }
            i += 1;
        }
        xml_set_command_line(argc, argv);
        if create_log != TD_LOG_NONE {
            log_opened = log_open(logfile_cur, create_log, &mut log_errno);
        }
        if run_setlocale > 0 {
            let mut locale = setlocale(LC_ALL_C, c"".as_ptr());
            if locale.is_null() {
                locale = setlocale(LC_ALL_C, std::ptr::null());
                log_error(128, c"Failed to set locale, using default '%s'.\n".as_ptr(), locale);
            } else {
                log_info(8, c"Using locale '%s'.\n".as_ptr(), locale);
            }
        }
        if create_log != TD_LOG_NONE && log_opened == 0 {
            log_opened = log_open_default(logfile_cur, create_log, &mut log_errno);
        }
        {
            let my_time = time(std::ptr::null_mut());
            log_info(8, c"\n\n%s".as_ptr(), ctime(&my_time));
        }
        log_info(8, c"Command line: PhotoRec".as_ptr());
        for j in 1..argc {
            log_info(8, c" %s".as_ptr(), *argv.add(j as usize));
        }
        log_info(8, c"\n\n".as_ptr());
        log_info(
            8,
            c"PhotoRec %s, Data Recovery Utility, %s\nChristophe GRENIER <grenier@cgsecurity.org>\nhttps://www.cgsecurity.org\n".as_ptr(),
            port::VERSION_C.as_ptr(),
            port::TESTDISKDATE_C.as_ptr(),
        );
        log_info(8, c"OS: %s\n".as_ptr(), get_os());
        log_info(8, c"Compiler: %s\n".as_ptr(), get_compiler());
        log_info(
            8,
            c"ext2fs lib: %s, ntfs lib: %s, ewf lib: %s, libjpeg: %s, curses lib: %s\n".as_ptr(),
            td_ext2fs_version(),
            td_ntfs_version(),
            td_ewf_version(),
            td_jpeg_version(),
            td_curses_version(),
        );
        if geteuid() != 0 {
            log_warning(64, c"User is not root!\n".as_ptr());
        }
        log_flush();
        screen_buffer_reset();
        if list_disk.is_null() {
            let v = (options_bytes.as_ptr().add(PO_VERBOSE) as *const i32).read_unaligned();
            list_disk = hd_parse(list_disk, v, testdisk_mode);
        }
        {
            let v = (options_bytes.as_ptr().add(PO_VERBOSE) as *const i32).read_unaligned();
            hd_update_all_geometry(list_disk, v);
        }
        {
            let mut el = list_disk;
            while !el.is_null() {
                let disk_ptr = (el as *const usize).read_unaligned() as *mut Disk;
                let cached = new_diskcache(disk_ptr, testdisk_mode as c_uint);
                (el as *mut usize).write_unaligned(cached as usize);
                el = (el as *const u8).add(LD_NEXT).cast::<*mut ListDisk>().read_unaligned();
            }
        }
        log_disk_list(list_disk);
        reset_array_file_enable(get_ptr(options_bytes.as_ptr(), PO_LIST_FILE_FORMAT) as *mut c_void);
        file_options_load(get_ptr(options_bytes.as_ptr(), PO_LIST_FILE_FORMAT) as *mut c_void);
        if !logfile_json.is_null() {
            json_log_open(logfile_json);
            let v = (options_bytes.as_ptr().add(PO_VERBOSE) as *const i32).read_unaligned();
            log_set_json_handler(json_log_handler as *const c_void, if v > 0 { 1 } else { 0 });
            json_log_cli_params(params_ptr, argv, argc);
        }
        do_curses_photorec(params_ptr, options_ptr, list_disk);
        let v = (options_bytes.as_ptr().add(PO_VERBOSE) as *const i32).read_unaligned();
        if v > 0 {
            log_info(
                8,
                c"perf: get_prev_file_header: %lu, get_prev_location_smart: %lu\n".as_ptr(),
                *GPFH_NBR.lock().unwrap(),
                *GPLS_NBR.lock().unwrap(),
            );
        }
        log_info(8, c"PhotoRec exited normally.\n".as_ptr());
        if log_close() != 0 {
            printf(c"PhotoRec: Log file corrupted!\n".as_ptr());
        } else {
            let cr = get_ptr(params_bytes.as_ptr(), PP_CMD_RUN) as *const c_char;
            if !cr.is_null() && *cr != 0 {
                printf(c"PhotoRec syntax error: %s\n".as_ptr(), cr);
            }
        }
        delete_list_disk(list_disk);
        json_log_cleanup(params_ptr);
        let rd = get_ptr(params_bytes.as_ptr(), PP_RECUP_DIR);
        if rd != 0 {
            libc_free(rd as *mut c_void);
        }
        xml_clear_command_line();
        0
    }
}
unsafe fn set_ptr(p: *mut u8, off: usize, v: usize) {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *mut usize).write_unaligned(v) }
}

/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_photorec_main() -> unsafe extern "C" fn(c_int, *mut *mut c_char) -> c_int {
    photorec_main_impl
}
