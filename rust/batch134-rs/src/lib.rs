//! C ABI de `fat32.c` (build sin ncurses), escrita a mano
//! (mismo patron que `batch133-rs`). Todo el `unsafe`
//! vive en este fichero; `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Disk = c_void;
pub type Partition = c_void;

const PART_UPART: usize = 476;
const PART_OFFSET: usize = 384;
const PART_SBOFF: usize = 408;
const DISK_PREAD_FN: usize = 336;
const DISK_PWRITE_FN: usize = 344;
const DISK_SYNC_FN: usize = 352;
const DISK_SECTOR_SIZE: usize = 472;

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_info(level: c_uint, fmt: *const c_char, ...);
    fn log_flush();
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn memset(s: *mut c_void, c: c_int, n: usize) -> *mut c_void;
    fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> c_int;
    fn strchr(s: *const c_char, c: c_int) -> *const c_char;
    fn dump2_log(a: *const c_void, b: *const c_void, len: c_uint);
    fn log_fat2_info(fh1: *const c_void, fh2: *const c_void, upart_type: c_int, sector_size: c_uint) -> c_int;
    fn log_partition(disk: *const Disk, partition: *const Partition);
    fn screen_buffer_reset();
    fn screen_buffer_add(fmt: *const c_char, ...);
    fn screen_buffer_to_log();
    fn skip_comma_in_command(cmd: *mut *mut c_char);
    fn check_command(cmd: *mut *mut c_char, needle: *const c_char, len: usize) -> c_int;
    fn test_FAT(disk: *mut Disk, boot: *const c_void, partition: *const Partition, verbose: c_int, dump_ind: c_int) -> c_int;
    fn rebuild_FAT_BS(disk: *mut Disk, partition: *mut Partition, verbose: c_int, dump_ind: c_int, expert: c_uint, cmd: *mut *mut c_char) -> c_int;
    fn repair_FAT_table(disk: *mut Disk, partition: *mut Partition, verbose: c_int, cmd: *mut *mut c_char) -> c_int;
    fn dir_partition(disk: *mut Disk, partition: *const Partition, verbose: c_int, expert: c_int, cmd: *mut *mut c_char) -> c_int;
    fn io_redir_add_redir(disk: *mut Disk, offset: u64, size: u64, shift: i64, buffer: *const c_void);
    fn io_redir_del_redir(disk: *mut Disk, offset: u64);
}

type PreadFn = unsafe extern "C" fn(*mut Disk, *mut c_void, c_uint, u64) -> c_int;
type PwriteFn = unsafe extern "C" fn(*mut Disk, *const c_void, c_uint, u64) -> c_int;
type SyncFn = unsafe extern "C" fn(*mut Disk);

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
        fp(disk);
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
unsafe fn dump_fat32_impl(
    disk: *const Disk,
    buffer_bs: *const u8,
    buffer_backup_bs: *const u8,
    _current_cmd: *mut *mut c_char,
) {
    // SAFETY: contrato C (dump_fat32 estatica, sin ncurses).
    unsafe {
        let sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
        log_info(8, c"Boot sector                        Backup boot sector\n".as_ptr());
        dump2_log(buffer_bs.cast::<c_void>(), buffer_backup_bs.cast::<c_void>(), (3 * sector) as c_uint);
        log_fat2_info(buffer_bs.cast::<c_void>(), buffer_backup_bs.cast::<c_void>(), port::UP_FAT32, sector as c_uint);
    }
}
/// `fat32_boot_sector` (`src/fat32.c`, sin ncurses).
/// # Safety (C ABI): disk/partition/current_cmd validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fat32_boot_sector_impl(
    disk: *mut Disk,
    partition: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
    expert: c_uint,
    current_cmd: *mut *mut c_char,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
        let buf_size = (3 * sector) as usize;
        let buffer_bs = malloc(buf_size) as *mut u8;
        let buffer_backup_bs = malloc(buf_size) as *mut u8;
        if buffer_bs.is_null() || buffer_backup_bs.is_null() {
            if !buffer_bs.is_null() {
                libc_free(buffer_bs.cast::<c_void>());
            }
            if !buffer_backup_bs.is_null() {
                libc_free(buffer_backup_bs.cast::<c_void>());
            }
            return 0;
        }
        loop {
            screen_buffer_reset();
            let mut opt_over = false;
            let mut opt_b = false;
            let mut opt_o = false;
            log_info(8, c"\nfat32_boot_sector\n".as_ptr());
            log_partition(disk, partition);
            screen_buffer_add(c"Boot sector\n".as_ptr());
            let part_off = r64(partition as *const u8, PART_OFFSET);
            if disk_pread(disk, buffer_bs.cast::<c_void>(), buf_size, part_off) != buf_size {
                screen_buffer_add(c"fat32_boot_sector: Can't read boot sector.\n".as_ptr());
                memset(buffer_bs.cast::<c_void>(), 0, buf_size);
            }
            let upart = (partition as *const u8).add(PART_UPART).cast::<i32>().read_unaligned();
            if test_FAT(disk, buffer_bs.cast::<c_void>(), partition, verbose, 0) == 0 {
                screen_buffer_add(c"OK\n".as_ptr());
                if upart == port::UP_FAT32 {
                    opt_o = true;
                    opt_over = true;
                } else {
                    screen_buffer_add(c"Warning: valid FAT bootsector but not a FAT32 one!".as_ptr());
                }
            } else {
                screen_buffer_add(c"Bad\n".as_ptr());
            }
            screen_buffer_add(c"\nBackup boot sector\n".as_ptr());
            if disk_pread(disk, buffer_backup_bs.cast::<c_void>(), buf_size, part_off + 6 * sector) != buf_size {
                screen_buffer_add(c"fat32_boot_sector: Can't read backup boot sector.\n".as_ptr());
                memset(buffer_backup_bs.cast::<c_void>(), 0, buf_size);
            }
            if test_FAT(disk, buffer_backup_bs.cast::<c_void>(), partition, verbose, 0) == 0 {
                screen_buffer_add(c"OK\n".as_ptr());
                if upart == port::UP_FAT32 {
                    opt_b = true;
                    opt_over = true;
                } else {
                    screen_buffer_add(c"Warning: valid FAT backup bootsector but not a FAT32 one!".as_ptr());
                }
            } else {
                screen_buffer_add(c"Bad\n".as_ptr());
            }
            screen_buffer_add(c"\n".as_ptr());
            let identical = memcmp(buffer_bs.cast::<c_void>(), buffer_backup_bs.cast::<c_void>(), 0x3E8) == 0
                && memcmp(
                    buffer_bs.add(0x3F0).cast::<c_void>(),
                    buffer_backup_bs.add(0x3F0).cast::<c_void>(),
                    0x600 - 0x3F0,
                ) == 0;
            if identical {
                screen_buffer_add(c"Sectors are identical.\n".as_ptr());
                opt_over = false;
            } else {
                if memcmp(buffer_bs.cast::<c_void>(), buffer_backup_bs.cast::<c_void>(), 0x200) != 0 {
                    screen_buffer_add(c"First sectors (boot code and partition information) are not identical.\n".as_ptr());
                }
                if memcmp(
                        buffer_bs.add(sector as usize).cast::<c_void>(),
                        buffer_backup_bs.add(sector as usize).cast::<c_void>(),
                        0x1E8,
                    ) != 0
                    || memcmp(
                        buffer_bs.add(sector as usize + 0x1F0).cast::<c_void>(),
                        buffer_backup_bs.add(sector as usize + 0x1F0).cast::<c_void>(),
                        0x200 - 0x1F0,
                    ) != 0
                {
                    screen_buffer_add(c"Second sectors (cluster information) are not identical.\n".as_ptr());
                }
                if memcmp(
                        buffer_bs.add(2 * sector as usize).cast::<c_void>(),
                        buffer_backup_bs.add(2 * sector as usize).cast::<c_void>(),
                        0x200,
                    ) != 0
                {
                    screen_buffer_add(c"Third sectors (second part of boot code) are not identical.\n".as_ptr());
                }
            }
            screen_buffer_add(c"\n".as_ptr());
            screen_buffer_add(c"A valid FAT Boot sector must be present in order to access\n".as_ptr());
            screen_buffer_add(c"any data; even if the partition is not bootable.\n".as_ptr());
            if opt_over {
                if opt_b {
                    if !opt_o {
                        w64(partition as *mut u8, PART_SBOFF, 6 * sector);
                    }
                }
            }
            let options_str = port::options_for(opt_over, opt_b, opt_o);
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
                } else if check_command(current_cmd, c"originalfat".as_ptr(), 11) == 0 {
                    if has(b'O') {
                        command = b'O' as c_int;
                    }
                } else if check_command(current_cmd, c"backupfat".as_ptr(), 9) == 0 {
                    if has(b'B') {
                        command = b'B' as c_int;
                    }
                }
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
                    // Sin ncurses la C no hace nada (confirmacion ausente).
                }
                b'B' => {
                    w64(partition as *mut u8, PART_SBOFF, 0);
                }
                b'C' => {
                    repair_FAT_table(disk, partition, verbose, current_cmd);
                }
                b'D' => {
                    dump_fat32_impl(disk, buffer_bs, buffer_backup_bs, current_cmd);
                }
                b'L' => {
                    let ocmd = std::ffi::CString::new(options_str).unwrap();
                    let has_o = !strchr(ocmd.as_ptr(), b'O' as c_int).is_null();
                    let has_b = !strchr(ocmd.as_ptr(), b'B' as c_int).is_null();
                    if !has_o && has_b {
                        io_redir_add_redir(disk, part_off, 3 * sector, 0, buffer_backup_bs.cast::<c_void>());
                        dir_partition(disk, partition, 0, 0, current_cmd);
                        io_redir_del_redir(disk, part_off);
                    } else {
                        dir_partition(disk, partition, 0, 0, current_cmd);
                    }
                }
                b'R' => {
                    rebuild_FAT_BS(disk, partition, verbose, dump_ind, expert, current_cmd);
                }
                _ => {}
            }
        }
    }
}

/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_fat32_boot_sector() -> unsafe extern "C" fn(*mut Disk, *mut Partition, c_int, c_int, c_uint, *mut *mut c_char) -> c_int {
    fat32_boot_sector_impl
}
