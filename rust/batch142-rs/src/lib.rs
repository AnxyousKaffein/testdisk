//! C ABI de `texfat.c` (build sin ncurses), con
//! `phnc.c` vacio en este arbol (todo bajo
//! HAVE_NCURSES). Todo el `unsafe` vive en este
//! fichero; `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Disk = c_void;
pub type Partition = c_void;

const DISK_PREAD_FN: usize = 336;
const DISK_PWRITE_FN: usize = 344;
const DISK_SYNC_FN: usize = 352;
const DISK_SECTOR_SIZE: usize = 472;
const PART_OFFSET: usize = 384;
const PART_SBOFF: usize = 408;

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_info(level: c_uint, fmt: *const c_char, ...);
    fn log_flush() -> c_int;
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn memset(s: *mut c_void, c: c_int, n: usize) -> *mut c_void;
    fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> c_int;
    fn strchr(s: *const c_char, c: c_int) -> *const c_char;
    fn dump2_log(a: *const c_void, b: *const c_void, len: c_uint);
    fn log_partition(disk: *const Disk, part: *const Partition);
    fn display_message(msg: *const c_char);
    fn screen_buffer_reset();
    fn screen_buffer_add(fmt: *const c_char, ...);
    fn screen_buffer_to_log();
    fn skip_comma_in_command(cmd: *mut *mut c_char);
    fn check_command(cmd: *mut *mut c_char, needle: *const c_char, len: usize) -> c_int;
    fn test_exFAT(hdr: *const c_void) -> c_int;
}

type PreadFn = unsafe extern "C" fn(*mut Disk, *mut c_void, c_uint, u64) -> c_int;
type PwriteFn = unsafe extern "C" fn(*mut Disk, *const c_void, c_uint, u64) -> c_int;
type SyncFn = unsafe extern "C" fn(*mut Disk) -> c_int;

unsafe fn disk_pread(disk: *mut Disk, buf: *mut c_void, size: usize, off: u64) -> usize {
    // SAFETY: contrato C.
    unsafe {
        let base = disk as *const u8;
        let fp = (base.add(DISK_PREAD_FN) as *const PreadFn).read_unaligned();
        let r = fp(disk, buf, size as c_uint, off);
        if r < 0 { 0 } else { r as usize }
    }
}
unsafe fn disk_pwrite(disk: *mut Disk, buf: *const c_void, size: usize, off: u64) -> usize {
    // SAFETY: contrato C.
    unsafe {
        let base = disk as *const u8;
        let fp = (base.add(DISK_PWRITE_FN) as *const PwriteFn).read_unaligned();
        let r = fp(disk, buf, size as c_uint, off);
        if r < 0 { 0 } else { r as usize }
    }
}
unsafe fn disk_sync(disk: *mut Disk) {
    // SAFETY: contrato C.
    unsafe {
        let base = disk as *const u8;
        let fp = (base.add(DISK_SYNC_FN) as *const SyncFn).read_unaligned();
        let _ = fp(disk);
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
unsafe fn exfat_dump_impl(
    _disk: *const Disk,
    _partition: *const Partition,
    buffer_bs: *const u8,
    buffer_backup_bs: *const u8,
    current_cmd: *mut *mut c_char,
) {
    // SAFETY: contrato C (exFAT_dump estatica, sin ncurses).
    unsafe {
        let sector = r64(_disk as *const u8, DISK_SECTOR_SIZE);
        log_info(8, c"Superblock                        Backup superblock\n".as_ptr());
        dump2_log(
            buffer_bs.cast::<c_void>(),
            buffer_backup_bs.cast::<c_void>(),
            (12 * sector) as c_uint,
        );
        let _ = current_cmd;
        // Sin ncurses, *current_cmd==NULL no muestra ventana.
    }
}
unsafe fn exfat_command_impl(current_cmd: *mut *mut c_char, options: *const c_char) -> c_int {
    // SAFETY: contrato C (exFAT_boot_sector_command estatica).
    unsafe {
        skip_comma_in_command(current_cmd);
        if check_command(current_cmd, c"dump".as_ptr(), 4) == 0 {
            return b'D' as c_int;
        } else if check_command(current_cmd, c"originalexFAT".as_ptr(), 13) == 0 {
            if !strchr(options, b'O' as c_int).is_null() {
                return b'O' as c_int;
            }
        } else if check_command(current_cmd, c"backupexFAT".as_ptr(), 11) == 0 {
            if !strchr(options, b'B' as c_int).is_null() {
                return b'B' as c_int;
            }
        }
        0
    }
}
unsafe fn exfat_rescan_impl(
    disk: *mut Disk,
    partition_: *const Partition,
    buffer_bs: *mut u8,
    buffer_backup_bs: *mut u8,
) -> &'static str {
    // SAFETY: contrato C (exFAT_boot_sector_rescan estatica).
    unsafe {
        let sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
        let size_bs = (12 * sector) as usize;
        let mut opt_b = false;
        let mut opt_o = false;
        log_info(8, c"\nexFAT_boot_sector\n".as_ptr());
        log_partition(disk, partition_);
        screen_buffer_add(c"Boot sector\n".as_ptr());
        let part_off = r64(partition_ as *const u8, PART_OFFSET);
        if disk_pread(disk, buffer_bs.cast::<c_void>(), size_bs, part_off) != size_bs {
            screen_buffer_add(c"Bad: can't read exFAT boot record.\n".as_ptr());
            memset(buffer_bs.cast::<c_void>(), 0, size_bs);
        } else if test_exFAT(buffer_bs.cast::<c_void>()) == 0 {
            screen_buffer_add(c"exFAT OK\n".as_ptr());
            opt_o = true;
        } else {
            screen_buffer_add(c"Bad\n".as_ptr());
        }
        screen_buffer_add(c"\nBackup boot record\n".as_ptr());
        if disk_pread(disk, buffer_backup_bs.cast::<c_void>(), size_bs, part_off + size_bs as u64) != size_bs {
            screen_buffer_add(c"Bad: can't read exFAT backup boot record.\n".as_ptr());
            memset(buffer_backup_bs.cast::<c_void>(), 0, size_bs);
        } else if test_exFAT(buffer_backup_bs.cast::<c_void>()) == 0 {
            screen_buffer_add(c"exFAT OK\n".as_ptr());
            opt_b = true;
        } else {
            screen_buffer_add(c"Bad\n".as_ptr());
        }
        screen_buffer_add(c"\n".as_ptr());
        if memcmp(
            buffer_bs.cast::<c_void>(),
            buffer_backup_bs.cast::<c_void>(),
            size_bs,
        ) == 0
        {
            screen_buffer_add(c"Sectors are identical.\n".as_ptr());
            return "D";
        }
        screen_buffer_add(c"Sectors are not identical.\n".as_ptr());
        port::options_for(opt_o, opt_b)
    }
}
/// `exFAT_boot_sector` (`src/texfat.c`, sin ncurses).
/// # Safety (C ABI): disk/partition/current_cmd validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn exfat_boot_sector_impl(
    disk: *mut Disk,
    partition_: *mut Partition,
    current_cmd: *mut *mut c_char,
) -> c_int {
    // SAFETY: contrato C.
    // Divergencia documentada: la C desreferencia
    // *current_cmd sin comprobar current_cmd!=NULL
    // (UB si es NULL). El puerto lo trata como fin
    // de comandos (devuelve 0 tras el rescan).
    unsafe {
        let sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
        let size_bs = (12 * sector) as usize;
        let buffer_bs = malloc(size_bs) as *mut u8;
        let buffer_backup_bs = malloc(size_bs) as *mut u8;
        let mut rescan = true;
        let mut options: &'static str = "D";
        loop {
            screen_buffer_reset();
            if rescan {
                options = exfat_rescan_impl(disk, partition_, buffer_bs, buffer_backup_bs);
                rescan = false;
            }
            screen_buffer_to_log();
            let mut command: c_int = 0;
            let has_cmd = !current_cmd.is_null() && !(*current_cmd).is_null();
            if has_cmd {
                let ocmd = std::ffi::CString::new(options).unwrap();
                command = exfat_command_impl(current_cmd, ocmd.as_ptr());
            } else {
                log_flush();
                command = 0;
            }
            match command as u8 {
                0 => {
                    libc_free(buffer_bs.cast::<c_void>());
                    libc_free(buffer_backup_bs.cast::<c_void>());
                    return 0;
                }
                b'O' => {
                    // Sin ncurses la C no pide confirmacion: copia siempre.
                    log_info(8, c"copy original superblock over backup boot\n".as_ptr());
                    let part_off = r64(partition_ as *const u8, PART_OFFSET);
                    if disk_pwrite(disk, buffer_bs.cast::<c_void>(), size_bs, part_off + size_bs as u64) != size_bs {
                        display_message(c"Write error: Can't overwrite exFAT backup boot record\n".as_ptr());
                    }
                    disk_sync(disk);
                    rescan = true;
                }
                b'B' => {
                    log_info(8, c"copy backup superblock over main superblock\n".as_ptr());
                    w64(partition_ as *mut u8, PART_SBOFF, 0);
                    let part_off = r64(partition_ as *const u8, PART_OFFSET);
                    if disk_pwrite(disk, buffer_backup_bs.cast::<c_void>(), size_bs, part_off) != size_bs {
                        display_message(c"Write error: Can't overwrite exFAT main boot record\n".as_ptr());
                    }
                    disk_sync(disk);
                    rescan = true;
                }
                b'D' => {
                    exfat_dump_impl(disk, partition_, buffer_bs, buffer_backup_bs, current_cmd);
                }
                _ => {}
            }
        }
    }
}

/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_exfat_boot_sector(
) -> unsafe extern "C" fn(*mut Disk, *mut Partition, *mut *mut c_char) -> c_int {
    exfat_boot_sector_impl
}
