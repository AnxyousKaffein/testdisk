//! C ABI de `fat1x.c` (build sin ncurses), escrita a mano
//! (mismo patron que `batch132-rs`). Todo el `unsafe`
//! vive en este fichero; `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Disk = c_void;
pub type Partition = c_void;

const PART_OFFSET: usize = 384;
const DISK_PREAD_FN: usize = 336;

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_info(level: c_uint, fmt: *const c_char, ...);
    fn log_flush();
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn memset(s: *mut c_void, c: c_int, n: usize) -> *mut c_void;
    fn strchr(s: *const c_char, c: c_int) -> *const c_char;
    fn dump_log(data: *const c_void, len: c_uint);
    fn log_partition(disk: *const Disk, partition: *const Partition);
    fn screen_buffer_reset();
    fn screen_buffer_add(fmt: *const c_char, ...);
    fn screen_buffer_to_log();
    fn skip_comma_in_command(cmd: *mut *mut c_char);
    fn check_command(cmd: *mut *mut c_char, needle: *const c_char, len: usize) -> c_int;
    fn test_FAT(disk: *const Disk, boot: *const c_void, partition: *const Partition, verbose: c_int, dump_ind: c_int) -> c_int;
    fn rebuild_FAT_BS(disk: *mut Disk, partition: *mut Partition, verbose: c_int, dump_ind: c_int, expert: c_uint, cmd: *mut *mut c_char) -> c_int;
    fn repair_FAT_table(disk: *mut Disk, partition: *mut Partition, verbose: c_int, cmd: *mut *mut c_char) -> c_int;
    fn FAT_init_rootdir(disk: *mut Disk, partition: *mut Partition, verbose: c_int, cmd: *mut *mut c_char) -> c_int;
    fn dir_partition(disk: *mut Disk, partition: *const Partition, verbose: c_int, expert: c_int, cmd: *mut *mut c_char) -> c_int;
}

type PreadFn = unsafe extern "C" fn(*mut Disk, *mut c_void, c_uint, u64) -> c_int;

// SAFETY: contrato C.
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
unsafe fn dump_fat1x_impl(
    _disk: *const Disk,
    _partition: *const Partition,
    buffer_bs: *const u8,
    _current_cmd: *mut *mut c_char,
) {
    // SAFETY: contrato C (dump_fat1x estatica, sin ncurses).
    unsafe {
        log_info(8, c"Boot sector\n".as_ptr());
        dump_log(buffer_bs.cast::<c_void>(), port::FAT1X_BOOT_SECTOR_SIZE as c_uint);
    }
}
/// `fat1x_boot_sector` (`src/fat1x.c`, sin ncurses).
/// # Safety (C ABI): disk/partition/current_cmd validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fat1x_boot_sector_impl(
    disk: *mut Disk,
    partition: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
    expert: c_uint,
    current_cmd: *mut *mut c_char,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let buffer_bs = malloc(port::FAT1X_BOOT_SECTOR_SIZE) as *mut u8;
        if buffer_bs.is_null() {
            return 0;
        }
        loop {
            screen_buffer_reset();
            log_info(8, c"\nfat1x_boot_sector\n".as_ptr());
            log_partition(disk, partition);
            screen_buffer_add(c"Boot sector\n".as_ptr());
            let part_off = r64(partition as *const u8, PART_OFFSET);
            if disk_pread(disk, buffer_bs.cast::<c_void>(), port::FAT1X_BOOT_SECTOR_SIZE, part_off) != port::FAT1X_BOOT_SECTOR_SIZE {
                screen_buffer_add(c"fat1x_boot_sector: Can't read boot sector.\n".as_ptr());
                memset(buffer_bs.cast::<c_void>(), 0, port::FAT1X_BOOT_SECTOR_SIZE);
            }
            let test_ok = test_FAT(disk, buffer_bs.cast::<c_void>(), partition, verbose, 0) == 0;
            let options_str: &'static str = port::options_for(test_ok, expert != 0);
            if test_ok {
                screen_buffer_add(c"OK\n".as_ptr());
            } else {
                screen_buffer_add(c"Bad\n".as_ptr());
            }
            screen_buffer_add(c"\n".as_ptr());
            screen_buffer_add(c"A valid FAT Boot sector must be present in order to access\n".as_ptr());
            screen_buffer_add(c"any data; even if the partition is not bootable.\n".as_ptr());
            screen_buffer_to_log();
            let mut command: i32 = 0;
            if !current_cmd.is_null() && !(*current_cmd).is_null() {
                let ocmd = std::ffi::CString::new(options_str).unwrap();
                let has = |ch: u8| !strchr(ocmd.as_ptr(), ch as c_int).is_null();
                skip_comma_in_command(current_cmd);
                if check_command(current_cmd, c"rebuildbs".as_ptr(), 9) == 0 {
                    command = b'R' as c_int;
                } else if check_command(current_cmd, c"dump".as_ptr(), 4) == 0 {
                    command = b'D' as c_int;
                } else if check_command(current_cmd, c"list".as_ptr(), 4) == 0 {
                    if has(b'L') {
                        command = b'L' as c_int;
                    }
                } else if check_command(current_cmd, c"repairfat".as_ptr(), 9) == 0 {
                    if has(b'C') {
                        command = b'C' as c_int;
                    }
                } else if check_command(current_cmd, c"initroot".as_ptr(), 8) == 0 {
                    if has(b'I') {
                        command = b'I' as c_int;
                    }
                }
            } else {
                log_flush();
                command = 0;
            }
            match command as u8 {
                0 => {
                    libc_free(buffer_bs.cast::<c_void>());
                    return 0;
                }
                b'R' => {
                    rebuild_FAT_BS(disk, partition, verbose, dump_ind, expert, current_cmd);
                }
                b'D' => {
                    dump_fat1x_impl(disk, partition, buffer_bs, current_cmd);
                }
                b'C' => {
                    repair_FAT_table(disk, partition, verbose, current_cmd);
                }
                b'I' => {
                    FAT_init_rootdir(disk, partition, verbose, current_cmd);
                }
                b'L' => {
                    dir_partition(disk, partition, 0, 0, current_cmd);
                }
                _ => {}
            }
        }
    }
}

/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_fat1x_boot_sector() -> unsafe extern "C" fn(*mut Disk, *mut Partition, c_int, c_int, c_uint, *mut *mut c_char) -> c_int {
    fat1x_boot_sector_impl
}
