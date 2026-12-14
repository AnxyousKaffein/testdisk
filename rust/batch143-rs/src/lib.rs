//! C ABI de `tntfs.c` y `thfs.c` (build sin ncurses),
//! escrita a mano (mismo patron que `batch142-rs`).
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Disk = c_void;
pub type Partition = c_void;

const DISK_PREAD_FN: usize = 336;
const DISK_PWRITE_FN: usize = 344;
const DISK_SYNC_FN: usize = 352;
const DISK_SECTOR_SIZE: usize = 472;
const PART_OFFSET: usize = 384;
const PART_SIZE: usize = 392;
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
    fn test_NTFS(disk: *mut Disk, hdr: *const c_void, part: *const Partition, verbose: c_int, dump: c_int) -> c_int;
    fn log_ntfs_info(hdr: *const c_void) -> c_int;
    fn log_ntfs2_info(a: *const c_void, b: *const c_void) -> c_int;
    fn io_redir_add_redir(disk: *mut Disk, org: u64, size: c_uint, newoff: u64, mem: *const c_void) -> c_int;
    fn io_redir_del_redir(disk: *mut Disk, org: u64) -> c_int;
    fn dir_partition(disk: *mut Disk, part: *const Partition, verbose: c_int, expert: c_int, cmd: *mut *mut c_char) -> c_int;
    fn repair_MFT(disk: *mut Disk, part: *mut Partition, verbose: c_int, expert: c_uint, cmd: *mut *mut c_char) -> c_int;
    fn rebuild_NTFS_BS(disk: *mut Disk, part: *mut Partition, verbose: c_int, expert: c_uint, cmd: *mut *mut c_char) -> c_int;
    fn test_HFSP(disk: *mut Disk, vh: *const c_void, part: *const Partition, verbose: c_int, dump: c_int) -> c_int;
    fn test_HFS(disk: *mut Disk, mdb: *const c_void, part: *const Partition, verbose: c_int, dump: c_int) -> c_int;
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
unsafe fn dump_ntfs_impl(_disk: *const Disk, _part: *const Partition, bs: *const u8, bbs: *const u8) {
    // SAFETY: contrato C (dump_NTFS estatica, sin ncurses).
    unsafe {
        log_info(8, c"Boot sector                        Backup boot sector\n".as_ptr());
        dump2_log(bs.cast::<c_void>(), bbs.cast::<c_void>(), port::NTFS_BOOT_SECTOR_SIZE as c_uint);
    }
}
unsafe fn dump_hfs_impl(
    _disk: *const Disk,
    _part: *const Partition,
    bs: *const u8,
    bbs: *const u8,
    current_cmd: *mut *mut c_char,
) {
    // SAFETY: contrato C (hfs_dump estatica, sin ncurses).
    unsafe {
        log_info(8, c"Superblock                        Backup superblock\n".as_ptr());
        dump2_log(bs.cast::<c_void>(), bbs.cast::<c_void>(), port::HFSP_BOOT_SECTOR_SIZE as c_uint);
        let _ = current_cmd;
    }
}
unsafe fn ntfs_command_impl(current_cmd: *mut *mut c_char, options: *const c_char) -> c_int {
    // SAFETY: contrato C (ntfs_boot_sector_command estatica).
    unsafe {
        skip_comma_in_command(current_cmd);
        if check_command(current_cmd, c"rebuildbs".as_ptr(), 9) == 0 {
            return b'R' as c_int;
        } else if check_command(current_cmd, c"dump".as_ptr(), 4) == 0 {
            return b'D' as c_int;
        } else if check_command(current_cmd, c"list".as_ptr(), 4) == 0 {
            return b'L' as c_int;
        } else if check_command(current_cmd, c"originalntfs".as_ptr(), 12) == 0 {
            if !strchr(options, b'O' as c_int).is_null() {
                return b'O' as c_int;
            }
        } else if check_command(current_cmd, c"backupntfs".as_ptr(), 10) == 0 {
            if !strchr(options, b'B' as c_int).is_null() {
                return b'B' as c_int;
            }
        } else if check_command(current_cmd, c"repairmft".as_ptr(), 9) == 0 {
            if !strchr(options, b'M' as c_int).is_null() {
                return b'M' as c_int;
            }
        }
        0
    }
}
unsafe fn is_no_confirm_impl(current_cmd: *mut *mut c_char) -> c_int {
    // SAFETY: contrato C (is_no_confirm_command estatica).
    unsafe {
        skip_comma_in_command(current_cmd);
        if check_command(current_cmd, c"noconfirm".as_ptr(), 9) == 0 {
            return 1;
        }
        0
    }
}
unsafe fn ntfs_scan_impl(
    disk: *mut Disk,
    partition_: *const Partition,
    buffer_bs: *mut u8,
    buffer_backup_bs: *mut u8,
    menu: *mut c_uint,
    verbose: c_int,
    expert: c_uint,
) -> &'static str {
    // SAFETY: contrato C (ntfs_boot_sector_scan estatica).
    unsafe {
        let size = port::NTFS_BOOT_SECTOR_SIZE;
        let mut opt_b = false;
        let mut opt_o = false;
        log_info(8, c"\nntfs_boot_sector\n".as_ptr());
        log_partition(disk, partition_);
        screen_buffer_add(c"Boot sector\n".as_ptr());
        let part_off = r64(partition_ as *const u8, PART_OFFSET);
        let part_size = r64(partition_ as *const u8, PART_SIZE);
        let sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
        if disk_pread(disk, buffer_bs.cast::<c_void>(), size, part_off) != size {
            screen_buffer_add(c"ntfs_boot_sector: Can't read boot sector.\n".as_ptr());
            memset(buffer_bs.cast::<c_void>(), 0, size);
        }
        if test_NTFS(disk, buffer_bs.cast::<c_void>(), partition_, verbose, 0) == 0 {
            screen_buffer_add(c"Status: OK\n".as_ptr());
            opt_o = true;
        } else {
            screen_buffer_add(c"Status: Bad\n".as_ptr());
        }
        screen_buffer_add(c"\nBackup boot sector\n".as_ptr());
        if disk_pread(disk, buffer_backup_bs.cast::<c_void>(), size, part_off + part_size - sector) != size {
            screen_buffer_add(c"ntfs_boot_sector: Can't read backup boot sector.\n".as_ptr());
            memset(buffer_backup_bs.cast::<c_void>(), 0, size);
        }
        if test_NTFS(disk, buffer_backup_bs.cast::<c_void>(), partition_, verbose, 0) == 0 {
            screen_buffer_add(c"Status: OK\n".as_ptr());
            opt_b = true;
        } else {
            screen_buffer_add(c"Status: Bad\n".as_ptr());
        }
        screen_buffer_add(c"\n".as_ptr());
        let identical = memcmp(
            buffer_bs.cast::<c_void>(),
            buffer_backup_bs.cast::<c_void>(),
            size,
        ) == 0;
        if identical {
            log_ntfs_info(buffer_bs.cast::<c_void>());
            screen_buffer_add(c"Sectors are identical.\n".as_ptr());
        } else {
            log_ntfs2_info(buffer_bs.cast::<c_void>(), buffer_backup_bs.cast::<c_void>());
            screen_buffer_add(c"Sectors are not identical.\n".as_ptr());
        }
        screen_buffer_add(c"\n".as_ptr());
        screen_buffer_add(c"A valid NTFS Boot sector must be present in order to access\n".as_ptr());
        screen_buffer_add(c"any data; even if the partition is not bootable.\n".as_ptr());
        if opt_b && opt_o {
            return port::ntfs_options(true, true, identical, false);
        } else if opt_b {
            *menu = 5;
            return port::ntfs_options(false, true, false, expert != 0);
        } else if opt_o {
            *menu = 4;
            return port::ntfs_options(true, false, false, false);
        }
        "DR"
    }
}
/// `ntfs_boot_sector` (`src/tntfs.c`, sin ncurses).
/// # Safety (C ABI): disk/partition/current_cmd validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ntfs_boot_sector_impl(
    disk: *mut Disk,
    partition_: *mut Partition,
    verbose: c_int,
    expert: c_uint,
    current_cmd: *mut *mut c_char,
) -> c_int {
    // SAFETY: contrato C. Divergencia: *current_cmd NULL tratado
    // como fin de comandos (la C desreferencia sin comprobar).
    unsafe {
        let size = port::NTFS_BOOT_SECTOR_SIZE;
        let buffer_bs = malloc(size) as *mut u8;
        let buffer_backup_bs = malloc(size) as *mut u8;
        loop {
            let mut menu: c_uint = 0;
            screen_buffer_reset();
            let options = ntfs_scan_impl(disk, partition_, buffer_bs, buffer_backup_bs, &mut menu, verbose, expert);
            screen_buffer_to_log();
            let mut command: c_int = 0;
            let has_cmd = !current_cmd.is_null() && !(*current_cmd).is_null();
            if has_cmd {
                let _no_confirm = is_no_confirm_impl(current_cmd);
                let ocmd = std::ffi::CString::new(options).unwrap();
                command = ntfs_command_impl(current_cmd, ocmd.as_ptr());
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
                    // Sin ncurses la C no pide confirmacion.
                    log_info(8, c"copy original boot sector over backup boot\n".as_ptr());
                    let part_off = r64(partition_ as *const u8, PART_OFFSET);
                    let part_size = r64(partition_ as *const u8, PART_SIZE);
                    let sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
                    if disk_pwrite(disk, buffer_bs.cast::<c_void>(), size, part_off + part_size - sector) != size {
                        display_message(c"Write error: Can't overwrite NTFS backup boot sector\n".as_ptr());
                    }
                    disk_sync(disk);
                }
                b'B' => {
                    log_info(8, c"copy backup boot sector over boot sector\n".as_ptr());
                    w64(partition_ as *mut u8, PART_SBOFF, 0);
                    let part_off = r64(partition_ as *const u8, PART_OFFSET);
                    if disk_pwrite(disk, buffer_backup_bs.cast::<c_void>(), size, part_off) != size {
                        display_message(c"Write error: Can't overwrite NTFS boot sector\n".as_ptr());
                    }
                    disk_sync(disk);
                }
                b'L' => {
                    let ocmd = std::ffi::CString::new(options).unwrap();
                    let has_o = !strchr(ocmd.as_ptr(), b'O' as c_int).is_null();
                    let has_b = !strchr(ocmd.as_ptr(), b'B' as c_int).is_null();
                    let part_off = r64(partition_ as *const u8, PART_OFFSET);
                    if !has_o && has_b {
                        io_redir_add_redir(disk, part_off, size as c_uint, 0, buffer_backup_bs.cast::<c_void>());
                        dir_partition(disk, partition_, 0, expert as c_int, current_cmd);
                        io_redir_del_redir(disk, part_off);
                    } else {
                        dir_partition(disk, partition_, 0, expert as c_int, current_cmd);
                    }
                }
                b'M' => {
                    repair_MFT(disk, partition_, verbose, expert, current_cmd);
                }
                b'R' => {
                    rebuild_NTFS_BS(disk, partition_, verbose, expert, current_cmd);
                }
                b'D' => {
                    dump_ntfs_impl(disk, partition_, buffer_bs, buffer_backup_bs);
                }
                _ => {}
            }
        }
    }
}
unsafe fn hfs_command_impl(current_cmd: *mut *mut c_char, options: *const c_char) -> c_int {
    // SAFETY: contrato C (HFS_HFSP_boot_sector_command estatica).
    unsafe {
        skip_comma_in_command(current_cmd);
        if check_command(current_cmd, c"dump".as_ptr(), 4) == 0 {
            return b'D' as c_int;
        } else if check_command(current_cmd, c"originalhfsp".as_ptr(), 11) == 0 {
            if !strchr(options, b'O' as c_int).is_null() {
                return b'O' as c_int;
            }
        } else if check_command(current_cmd, c"backuphfsp".as_ptr(), 9) == 0 {
            if !strchr(options, b'B' as c_int).is_null() {
                return b'B' as c_int;
            }
        }
        0
    }
}
unsafe fn hfs_rescan_impl(
    disk: *mut Disk,
    partition_: *const Partition,
    buffer_bs: *mut u8,
    buffer_backup_bs: *mut u8,
    verbose: c_int,
) -> &'static str {
    // SAFETY: contrato C (HFS_HFSP_boot_sector_rescan estatica).
    unsafe {
        let size = port::HFSP_BOOT_SECTOR_SIZE;
        let mut opt_b = false;
        let mut opt_o = false;
        log_info(8, c"\nHFS_HFSP_boot_sector\n".as_ptr());
        log_partition(disk, partition_);
        screen_buffer_add(c"Volume header\n".as_ptr());
        let part_off = r64(partition_ as *const u8, PART_OFFSET);
        let part_size = r64(partition_ as *const u8, PART_SIZE);
        if disk_pread(disk, buffer_bs.cast::<c_void>(), size, part_off + 0x400) != size {
            screen_buffer_add(c"Bad: can't read HFS/HFS+ volume header.\n".as_ptr());
            memset(buffer_bs.cast::<c_void>(), 0, size);
        } else if test_HFSP(disk, buffer_bs.cast::<c_void>(), partition_, verbose, 0) == 0 {
            screen_buffer_add(c"HFS+ OK\n".as_ptr());
            opt_o = true;
        } else if test_HFS(disk, buffer_bs.cast::<c_void>(), partition_, verbose, 0) == 0 {
            screen_buffer_add(c"HFS Ok\n".as_ptr());
            opt_o = true;
        } else {
            screen_buffer_add(c"Bad\n".as_ptr());
        }
        screen_buffer_add(c"\nBackup volume header\n".as_ptr());
        if disk_pread(disk, buffer_backup_bs.cast::<c_void>(), size, part_off + part_size - 0x400) != size {
            screen_buffer_add(c"Bad: can't read HFS/HFS+ backup volume header.\n".as_ptr());
            memset(buffer_backup_bs.cast::<c_void>(), 0, size);
        } else if test_HFSP(disk, buffer_backup_bs.cast::<c_void>(), partition_, verbose, 0) == 0 {
            screen_buffer_add(c"HFS+ OK\n".as_ptr());
            opt_b = true;
        } else if test_HFS(disk, buffer_backup_bs.cast::<c_void>(), partition_, verbose, 0) == 0 {
            screen_buffer_add(c"HFS Ok\n".as_ptr());
            opt_b = true;
        } else {
            screen_buffer_add(c"Bad\n".as_ptr());
        }
        screen_buffer_add(c"\n".as_ptr());
        if memcmp(buffer_bs.cast::<c_void>(), buffer_backup_bs.cast::<c_void>(), size) == 0 {
            screen_buffer_add(c"Sectors are identical.\n".as_ptr());
            return "D";
        }
        screen_buffer_add(c"Sectors are not identical.\n".as_ptr());
        port::hfs_options(opt_o, opt_b)
    }
}
/// `HFS_HFSP_boot_sector` (`src/thfs.c`, sin ncurses).
/// # Safety (C ABI): disk/partition/current_cmd validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hfs_boot_sector_impl(
    disk: *mut Disk,
    partition_: *mut Partition,
    verbose: c_int,
    current_cmd: *mut *mut c_char,
) -> c_int {
    // SAFETY: contrato C. Divergencia: *current_cmd NULL tratado
    // como fin de comandos (la C desreferencia sin comprobar).
    unsafe {
        let size = port::HFSP_BOOT_SECTOR_SIZE;
        let buffer_bs = malloc(size) as *mut u8;
        let buffer_backup_bs = malloc(size) as *mut u8;
        let mut rescan = true;
        let mut options: &'static str = "D";
        loop {
            screen_buffer_reset();
            if rescan {
                options = hfs_rescan_impl(disk, partition_, buffer_bs, buffer_backup_bs, verbose);
                rescan = false;
            }
            screen_buffer_to_log();
            let mut command: c_int = 0;
            let has_cmd = !current_cmd.is_null() && !(*current_cmd).is_null();
            if has_cmd {
                let ocmd = std::ffi::CString::new(options).unwrap();
                command = hfs_command_impl(current_cmd, ocmd.as_ptr());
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
                    log_info(8, c"copy original superblock over backup boot\n".as_ptr());
                    let part_off = r64(partition_ as *const u8, PART_OFFSET);
                    let part_size = r64(partition_ as *const u8, PART_SIZE);
                    if disk_pwrite(disk, buffer_bs.cast::<c_void>(), size, part_off + part_size - 0x400) != size {
                        display_message(c"Write error: Can't overwrite HFS/HFS+ backup volume header\n".as_ptr());
                    }
                    disk_sync(disk);
                    rescan = true;
                }
                b'B' => {
                    log_info(8, c"copy backup superblock over main volume header\n".as_ptr());
                    w64(partition_ as *mut u8, PART_SBOFF, 0);
                    let part_off = r64(partition_ as *const u8, PART_OFFSET);
                    if disk_pwrite(disk, buffer_backup_bs.cast::<c_void>(), size, part_off + 0x400) != size {
                        display_message(c"Write error: Can't overwrite HFS/HFS+ main volume header\n".as_ptr());
                    }
                    disk_sync(disk);
                    rescan = true;
                }
                b'D' => {
                    dump_hfs_impl(disk, partition_, buffer_bs, buffer_backup_bs, current_cmd);
                }
                _ => {}
            }
        }
    }
}

/// Getters harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_ntfs_boot_sector(
) -> unsafe extern "C" fn(*mut Disk, *mut Partition, c_int, c_uint, *mut *mut c_char) -> c_int {
    ntfs_boot_sector_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_hfs_boot_sector(
) -> unsafe extern "C" fn(*mut Disk, *mut Partition, c_int, *mut *mut c_char) -> c_int {
    hfs_boot_sector_impl
}
