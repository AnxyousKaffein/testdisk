//! C ABI de `testdisk.c` (build sin ncurses ni SUDO_BIN:
//! HAVE_SIGACTION=1, HAVE_SETLOCALE=1), escrita a mano.
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Disk = c_void;
pub type ListDisk = c_void;

const D_DEVICE: usize = 288;
const D_MODEL: usize = 296;
const D_SERIAL: usize = 304;
const D_FW: usize = 312;
const D_DESCRIPTION: usize = 320;
const D_DISK_REAL: usize = 392;
const D_UNIT: usize = 468;
const D_SECTOR_SIZE: usize = 472;
const D_ACCESS_MODE: usize = 464;
const LD_DISK: usize = 0;
const LD_NEXT: usize = 16;
const UNIT_DEFAULT: u32 = 0;
const UNIT_SECTOR_V: u32 = 1;
const TESTDISK_O_RDWR: i32 = 2;
const TESTDISK_O_READAHEAD_8K: i32 = 4;
const TESTDISK_O_ALL: i32 = 0x10;
const TESTDISK_O_DIRECT: i32 = 16384;
const SIGINT_C: i32 = 2;
const SIGHUP_C: i32 = 1;
const SIGTERM_C: i32 = 15;
const SIG_DFL_HANDLER: usize = 0;

#[unsafe(no_mangle)]
pub static mut need_to_stop: c_int = 0;
static mut ACTION_MASK_HOLDER: [u8; 128] = [0; 128];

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
    fn hd_parse(list: *mut ListDisk, verbose: c_int, testdisk_mode: c_int) -> *mut ListDisk;
    fn new_diskcache(disk: *mut Disk, mode: c_uint) -> *mut Disk;
    fn hd_update_all_geometry(list: *const ListDisk, verbose: c_int);
    fn delete_list_disk(list: *mut ListDisk) -> c_int;
    fn insert_new_disk(list: *mut ListDisk, disk: *mut Disk) -> *mut ListDisk;
    fn file_test_availability(device: *const c_char, verbose: c_int, testdisk_mode: c_int) -> *mut Disk;
    fn is_hpa_or_dco(disk: *const Disk) -> c_int;
    fn autodetect_arch(disk: *mut Disk, part: *const c_void);
    fn autoset_unit(disk: *mut Disk);
    fn interface_list(disk: *mut Disk, verbose: c_int, saveheader: c_int, backup: c_int);
    fn do_curses_testdisk(verbose: c_int, dump_ind: c_int, list: *mut ListDisk, saveheader: c_int, cmd_device: *const c_char, cmd_run: *mut *mut c_char);
    fn screen_buffer_reset();
    fn skip_comma_in_command(cmd: *mut *mut c_char);
    fn check_command(cmd: *mut *mut c_char, needle: *const c_char, len: usize) -> c_int;
    fn log_disk_list(list: *const ListDisk);
    fn get_os() -> *const c_char;
    fn get_compiler() -> *const c_char;
    fn td_ext2fs_version() -> *const c_char;
    fn td_ntfs_version() -> *const c_char;
    fn td_reiserfs_version() -> *const c_char;
    fn td_ewf_version() -> *const c_char;
    fn td_curses_version() -> *const c_char;
}

type DescFn = unsafe extern "C" fn(*mut Disk) -> *const c_char;

unsafe fn errno_val() -> c_int {
    // SAFETY: errno TLS.
    unsafe { *__errno_location() }
}
unsafe fn get_ptr(p: *const u8, off: usize) -> usize {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const usize).read_unaligned() }
}
unsafe fn sighup_hdlr_impl(sig: c_int) {
    // SAFETY: contrato C (sighup_hdlr estatica).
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
            // action.sa_handler=SIG_DFL; sigaction(sig,&action,NULL); kill(0,sig);
            let action_ptr = std::ptr::addr_of_mut!(ACTION_MASK_HOLDER) as *mut u8;
            (action_ptr.add(0) as *mut usize).write_unaligned(SIG_DFL_HANDLER);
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
    // SAFETY: contrato C (display_help estatica): literal completo con NUL.
    // Ojo: en Rust `\`+newline tambien recorta el whitespace inicial de la
    // siguiente linea; por eso las lineas con sangria se escriben con \n
    // explicito al inicio del segmento.
    unsafe {
        printf(c"\nUsage: testdisk [/log] [/debug] [file.dd|file.e01|device]\n       testdisk /list  [/log]   [file.dd|file.e01|device]\n       testdisk /version\n\n/log          : create a testdisk.log file\n/debug        : add debug information\n/list         : display current partitions\n\nTestDisk checks and recovers lost partitions\nIt works with :\n- BeFS (BeOS)                           - BSD disklabel (Free/Open/Net BSD)\n- CramFS, Compressed File System        - DOS/Windows FAT12, FAT16 and FAT32\n- XBox FATX                             - Windows exFAT\n- HFS, HFS+, Hierarchical File System   - JFS, IBM's Journaled File System\n- Linux btrfs                           - Linux ext2, ext3 and ext4\n- Linux GFS2                            - Linux LUKS\n- Linux Raid                            - Linux Swap\n- LVM, LVM2, Logical Volume Manager     - Netware NSS\n- Windows NTFS                          - ReiserFS 3.5, 3.6 and 4\n- Sun Solaris i386 disklabel            - UFS and UFS2 (Sun/BSD/...)\n- XFS, SGI's Journaled File System      - Wii WBFS\n- Sun ZFS\n".as_ptr());
    }
}
unsafe fn display_version_impl() {
    // SAFETY: contrato C (display_version estatica).
    unsafe {
        printf(c"\n".as_ptr());
        printf(c"Version: %s\n".as_ptr(), port::VERSION_C.as_ptr());
        printf(c"Compiler: %s\n".as_ptr(), get_compiler());
        printf(
            c"ext2fs lib: %s, ntfs lib: %s, reiserfs lib: %s, ewf lib: %s, curses lib: %s\n".as_ptr(),
            td_ext2fs_version(),
            td_ntfs_version(),
            td_reiserfs_version(),
            td_ewf_version(),
            td_curses_version(),
        );
        printf(c"iconv support: yes\n".as_ptr());
        printf(c"OS: %s\n".as_ptr(), get_os());
    }
}
unsafe fn display_disk_list_impl(
    mut list_disk: *mut ListDisk,
    testdisk_mode: c_int,
    create_backup: c_int,
    safe: c_int,
    saveheader: c_int,
    unit: u32,
    verbose: c_int,
) -> c_int {
    // SAFETY: contrato C (display_disk_list estatica).
    unsafe {
        printf(c"Please wait...\n".as_ptr());
        if list_disk.is_null() {
            list_disk = hd_parse(list_disk, verbose, testdisk_mode);
        }
        if list_disk.is_null() {
            printf(c"No disk detected.\n".as_ptr());
            if geteuid() != 0 {
                printf(c"You need to be root to use TestDisk.\n".as_ptr());
            }
            return 1;
        }
        let mut el = list_disk;
        while !el.is_null() {
            let disk_ptr = (el as *const usize).read_unaligned() as *mut Disk;
            let cached = new_diskcache(disk_ptr, testdisk_mode as c_uint);
            (el as *mut usize).write_unaligned(cached as usize);
            el = (el as *const u8).add(LD_NEXT).cast::<*mut ListDisk>().read_unaligned();
        }
        if safe == 0 {
            hd_update_all_geometry(list_disk, verbose);
        }
        let mut el = list_disk;
        while !el.is_null() {
            let disk = (el as *const usize).read_unaligned() as *mut Disk;
            let dbase = disk as *const u8;
            let hpa_dco = is_hpa_or_dco(disk);
            let desc_fp = get_ptr(dbase, D_DESCRIPTION);
            if desc_fp != 0 {
                let f: DescFn = std::mem::transmute(desc_fp);
                printf(c"%s\n".as_ptr(), f(disk));
            }
            let sector = (dbase.add(D_SECTOR_SIZE) as *const u32).read_unaligned();
            printf(c"Sector size:%u\n".as_ptr(), sector);
            let model = get_ptr(dbase, D_MODEL);
            if model != 0 {
                printf(c"Model: %s".as_ptr(), model as *const c_char);
            }
            let serial = get_ptr(dbase, D_SERIAL);
            if serial != 0 {
                printf(c", S/N:%s".as_ptr(), serial as *const c_char);
            }
            let fw = get_ptr(dbase, D_FW);
            if fw != 0 {
                printf(c", FW:%s".as_ptr(), fw as *const c_char);
            }
            printf(c"\n".as_ptr());
            let real = (dbase.add(D_DISK_REAL) as *const u64).read_unaligned();
            let user_max = (dbase.add(400) as *const u64).read_unaligned();
            let native_max = (dbase.add(408) as *const u64).read_unaligned();
            let dco = (dbase.add(416) as *const u64).read_unaligned();
            if hpa_dco != 0 {
                if sector != 0 {
                    printf(c"size       %llu sectors\n".as_ptr(), real / sector as u64);
                }
                if user_max != 0 {
                    printf(c"user_max   %llu sectors\n".as_ptr(), user_max);
                }
                if native_max != 0 {
                    printf(c"native_max %llu sectors\n".as_ptr(), native_max + 1);
                }
                if dco != 0 {
                    printf(c"dco        %llu sectors\n".as_ptr(), dco + 1);
                }
                if hpa_dco & 1 != 0 {
                    printf(c"Host Protected Area (HPA) present.\n".as_ptr());
                }
                if hpa_dco & 2 != 0 {
                    printf(c"Device Configuration Overlay (DCO) present.\n".as_ptr());
                }
            }
            printf(c"\n".as_ptr());
            el = (el as *const u8).add(LD_NEXT).cast::<*mut ListDisk>().read_unaligned();
        }
        let mut el = list_disk;
        while !el.is_null() {
            let disk = (el as *const usize).read_unaligned() as *mut Disk;
            autodetect_arch(disk, std::ptr::null());
            if unit == UNIT_DEFAULT {
                autoset_unit(disk);
            } else {
                (disk as *mut u8).add(D_UNIT).cast::<u32>().write_unaligned(unit);
            }
            interface_list(disk, verbose, saveheader, create_backup);
            printf(c"\n".as_ptr());
            el = (el as *const u8).add(LD_NEXT).cast::<*mut ListDisk>().read_unaligned();
        }
        delete_list_disk(list_disk);
        0
    }
}
/// `main` de TestDisk (variante sin ncurses ni sudo).
/// # Safety (C ABI): argc/argv validos como en C.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn testdisk_main_impl(argc: c_int, argv: *mut *mut c_char) -> c_int {
    // SAFETY: contrato C (main de testdisk.c).
    unsafe {
        let mut verbose: c_int = 0;
        let mut dump_ind: c_int = 0;
        let mut create_log: c_int = port::TD_LOG_NONE;
        let mut do_list: c_int = 0;
        let mut unit: u32 = UNIT_DEFAULT;
        let mut saveheader: c_int = 0;
        let mut create_backup: c_int = 0;
        let mut run_setlocale: c_int = 1;
        let mut done: c_int = 0;
        let mut safe: c_int = 0;
        let mut testdisk_mode: c_int = TESTDISK_O_RDWR | TESTDISK_O_READAHEAD_8K;
        let mut list_disk: *mut ListDisk = std::ptr::null_mut();
        let mut cmd_device: *const c_char = std::ptr::null();
        let mut cmd_run: *mut c_char = std::ptr::null_mut();
        let mut logfile: *const c_char = c"testdisk.log".as_ptr();
        let mut log_opened: c_int = 0;
        let mut log_errno: c_int = 0;
        if argc <= 0 {
            return 1;
        }
        srand(time(std::ptr::null_mut()) as c_uint);
        {
            let action_ptr = std::ptr::addr_of_mut!(ACTION_MASK_HOLDER) as *mut u8;
            // struct sigaction: sa_handler@0 (ptr), sa_mask@8 (128 bytes), sa_flags@136, sa_restorer@144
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
            c"TestDisk %s, Data Recovery Utility, %s\nChristophe GRENIER <grenier@cgsecurity.org>\nhttps://www.cgsecurity.org\n".as_ptr(),
            port::VERSION_C.as_ptr(),
            port::TESTDISKDATE_C.as_ptr(),
        );
        let mut i: c_int = 1;
        while i < argc {
            let arg = *argv.add(i as usize);
            let eq = |s: &std::ffi::CStr| strcmp(arg, s.as_ptr()) == 0;
            if eq(c"/dump") || eq(c"-dump") {
                dump_ind = 1;
            } else if eq(c"/logname") || eq(c"-logname") {
                if i + 2 >= argc {
                    display_help_impl();
                    log_close();
                    return 1;
                }
                i += 1;
                logfile = *argv.add(i as usize);
            } else if eq(c"/nolog") || eq(c"-nolog") {
                create_log = port::TD_LOG_NONE;
            } else if eq(c"/log") || eq(c"-log") {
                if create_log == port::TD_LOG_NONE {
                    create_log = port::TD_LOG_APPEND;
                }
                if log_opened == 0 {
                    log_opened = log_open(logfile, create_log, &mut log_errno);
                }
            } else if eq(c"/debug") || eq(c"-debug") {
                verbose += 1;
                if create_log == port::TD_LOG_NONE {
                    create_log = port::TD_LOG_APPEND;
                }
                if log_opened == 0 {
                    log_opened = log_open(logfile, create_log, &mut log_errno);
                }
            } else if eq(c"/all") || eq(c"-all") {
                testdisk_mode |= TESTDISK_O_ALL;
            } else if eq(c"/backup") || eq(c"-backup") {
                create_backup = 1;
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
                log_close();
                return 0;
            } else if eq(c"/version")
                || eq(c"-version")
                || eq(c"--version")
                || eq(c"/v")
                || eq(c"-v")
            {
                display_version_impl();
                log_close();
                return 0;
            } else if eq(c"/list") || eq(c"-list") || eq(c"-l") {
                do_list = 1;
            } else if eq(c"-lu") {
                do_list = 1;
                unit = UNIT_SECTOR_V;
            } else if eq(c"/nosetlocale") || eq(c"-nosetlocale") {
                run_setlocale = 0;
            } else if eq(c"/safe") || eq(c"-safe") {
                safe = 1;
            } else if eq(c"/saveheader") || eq(c"-saveheader") {
                saveheader = 1;
            } else if strcmp(arg, c"/cmd".as_ptr()) == 0 {
                if i + 2 >= argc {
                    display_help_impl();
                    log_close();
                    return 1;
                }
                i += 1;
                cmd_device = *argv.add(i as usize);
                i += 1;
                cmd_run = *argv.add(i as usize);
                let disk_car = file_test_availability(cmd_device, verbose, testdisk_mode);
                if disk_car.is_null() {
                    printf(c"\nUnable to open file or device %s: %s\n".as_ptr(), cmd_device, strerror(errno_val()));
                    log_close();
                    return 1;
                }
                list_disk = insert_new_disk(list_disk, disk_car);
            } else {
                let disk_car = file_test_availability(arg, verbose, testdisk_mode);
                if disk_car.is_null() {
                    printf(c"\nUnable to open file or device %s: %s\n".as_ptr(), arg, strerror(errno_val()));
                    log_close();
                    return 1;
                }
                list_disk = insert_new_disk(list_disk, disk_car);
            }
            i += 1;
        }
        screen_buffer_reset();
        if do_list != 0 {
            let res = display_disk_list_impl(list_disk, testdisk_mode, create_backup, safe, saveheader, unit, verbose);
            log_close();
            return res;
        }
        if run_setlocale > 0 {
            let mut locale = setlocale(6 /* LC_ALL */, c"".as_ptr());
            if locale.is_null() {
                locale = setlocale(6, std::ptr::null());
                log_error(128, c"Failed to set locale, using default '%s'.\n".as_ptr(), locale);
            } else {
                log_info(8, c"Using locale '%s'.\n".as_ptr(), locale);
            }
        }
        if create_log != port::TD_LOG_NONE && log_opened == 0 {
            log_opened = log_open_default(logfile, create_log, &mut log_errno);
        }
        {
            let my_time = time(std::ptr::null_mut());
            log_info(8, c"\n\n%s".as_ptr(), ctime(&my_time));
        }
        log_info(8, c"Command line: TestDisk".as_ptr());
        for j in 1..argc {
            log_info(8, c" %s".as_ptr(), *argv.add(j as usize));
        }
        log_info(8, c"\n\n".as_ptr());
        log_info(
            8,
            c"TestDisk %s, Data Recovery Utility, %s\nChristophe GRENIER <grenier@cgsecurity.org>\nhttps://www.cgsecurity.org\n".as_ptr(),
            port::VERSION_C.as_ptr(),
            port::TESTDISKDATE_C.as_ptr(),
        );
        log_info(8, c"OS: %s\n".as_ptr(), get_os());
        log_info(8, c"Compiler: %s\n".as_ptr(), get_compiler());
        log_info(
            8,
            c"ext2fs lib: %s, ntfs lib: %s, reiserfs lib: %s, ewf lib: %s, curses lib: %s\n".as_ptr(),
            td_ext2fs_version(),
            td_ntfs_version(),
            td_reiserfs_version(),
            td_ewf_version(),
            td_curses_version(),
        );
        if geteuid() != 0 {
            log_warning(64, c"User is not root!\n".as_ptr());
        }
        log_flush();
        if list_disk.is_null() {
            list_disk = hd_parse(list_disk, verbose, testdisk_mode);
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
        if safe == 0 {
            hd_update_all_geometry(list_disk, verbose);
        }
        log_disk_list(list_disk);
        do_curses_testdisk(verbose, dump_ind, list_disk, saveheader, cmd_device, &mut cmd_run);
        log_info(8, c"\n".as_ptr());
        while done == 0 {
            let mut command: u8 = b'Q';
            if !cmd_run.is_null() {
                skip_comma_in_command(&mut cmd_run);
                if check_command(&mut cmd_run, c"list".as_ptr(), 4) == 0 {
                    command = b'L';
                } else if *cmd_run != 0 {
                    log_critical(512, c"Syntax error in command line: %s\n".as_ptr(), cmd_run);
                    printf(c"Syntax error in command line: %s\n".as_ptr(), cmd_run);
                }
            }
            match command {
                b'L' => {
                    let mut el = list_disk;
                    while !el.is_null() {
                        let disk = (el as *const usize).read_unaligned() as *mut Disk;
                        interface_list(disk, verbose, saveheader, create_backup);
                        el = (el as *const u8).add(LD_NEXT).cast::<*mut ListDisk>().read_unaligned();
                    }
                }
                b'q' | b'Q' => {
                    done = 1;
                }
                _ => {
                    done = 1;
                }
            }
        }
        let write_used = delete_list_disk(list_disk);
        log_info(8, c"TestDisk exited normally.\n".as_ptr());
        if log_close() != 0 {
            printf(c"TestDisk: Log file corrupted!\n".as_ptr());
        }
        if write_used != 0 {
            printf(c"You have to reboot for the change to take effect.\n".as_ptr());
        }
        0
    }
}

/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_testdisk_main() -> unsafe extern "C" fn(c_int, *mut *mut c_char) -> c_int {
    testdisk_main_impl
}
