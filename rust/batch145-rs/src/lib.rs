//! C ABI de `ntfs_adv.c` (build sin ncurses), escrita
//! a mano (mismo patron que `batch143-rs`).
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Disk = c_void;
pub type Partition = c_void;

const DISK_PREAD_FN: usize = 336;
const DISK_PWRITE_FN: usize = 344;
const DISK_SYNC_FN: usize = 352;
const DISK_GEOM_SPH: usize = 256 + 12;
const DISK_GEOM_HEADS: usize = 256 + 8;
const DISK_SECTOR_SIZE: usize = 472;
const PART_OFFSET: usize = 384;
const PART_SIZE: usize = 392;
const PART_SBOFF: usize = 408;
const NB_SYSID: usize = 3;
const NB_SECTOR_SIZE: usize = 11;
const NB_SPC: usize = 13;
const NB_RESERVED: usize = 14;
const NB_FATS: usize = 16;
const NB_DIRENT: usize = 17;
const NB_SECTORS: usize = 19;
const NB_MEDIA: usize = 21;
const NB_FATLEN: usize = 22;
const NB_TRACK: usize = 24;
const NB_HEADS: usize = 26;
const NB_HIDDEN: usize = 28;
const NB_TOTAL: usize = 32;
const NB_NBR: usize = 40;
const NB_MFTLCN: usize = 48;
const NB_MIRRLCN: usize = 56;
const NB_CPMFT: usize = 64;
const NB_CPINDEX: usize = 68;
const NB_R0: usize = 65;
const NB_R1: usize = 69;
const NB_CSUM: usize = 80;
const NB_MARKER: usize = 510;
const REC_ATTRS_OFF: usize = 20;
const REC_FLAGS: usize = 22;
const REC_BYTES_ALLOC: usize = 28;
const ATTR_BNONRES: usize = 8;
const FNAME_LEN: usize = 64 + 16;
const FNAME_DATA: usize = 64 + 24;

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_info(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_error(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_warning(level: c_uint, fmt: *const c_char, ...);
    fn log_flush() -> c_int;
    fn memset(s: *mut c_void, c: c_int, n: usize) -> *mut c_void;
    fn memcpy(dst: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> c_int;
    fn dump2_log(a: *const c_void, b: *const c_void, len: c_uint);
    fn display_message(msg: *const c_char);
    fn log_partition(disk: *const Disk, part: *const Partition);
    fn skip_comma_in_command(cmd: *mut *mut c_char);
    fn check_command(cmd: *mut *mut c_char, needle: *const c_char, len: usize) -> c_int;
    fn io_redir_add_redir(disk: *mut Disk, org: u64, size: c_uint, newoff: u64, mem: *const c_void) -> c_int;
    fn io_redir_del_redir(disk: *mut Disk, org: u64) -> c_int;
    fn dir_partition(disk: *mut Disk, part: *const Partition, verbose: c_int, expert: c_int, cmd: *mut *mut c_char) -> c_int;
    fn ntfs_findattribute(rec: *const c_void, attr_type: u32, end: *const c_char) -> *const u8;
    fn ntfs_get_first_rl_element(attr: *const u8, end: *const c_char) -> i64;
    fn ntfs_getattributedata(attr: *const u8, end: *const c_char) -> *const u8;
    fn log_ntfs_info(hdr: *const c_void) -> c_int;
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
unsafe fn r32(p: *const u8, off: usize) -> u32 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const u32).read_unaligned() }
}
unsafe fn w32(p: *mut u8, off: usize, v: u32) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut u32, v) }
}
unsafe fn r16(p: *const u8, off: usize) -> u16 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const u16).read_unaligned() }
}
unsafe fn w16(p: *mut u8, off: usize, v: u16) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut u16, v) }
}
unsafe fn le64_at(p: *const u8, off: usize) -> u64 {
    // SAFETY: little-endian del anfitrion (x86_64).
    unsafe { r64(p, off) }
}
unsafe fn ntfs_dump_impl(
    _disk: *const Disk,
    _part: *const Partition,
    orgboot: *const u8,
    newboot: *const u8,
    current_cmd: *mut *mut c_char,
) {
    // SAFETY: contrato C (ntfs_dump estatica, sin ncurses).
    unsafe {
        log_info(8, c"     Rebuild Boot sector           Boot sector\n".as_ptr());
        dump2_log(newboot.cast::<c_void>(), orgboot.cast::<c_void>(), port::NTFS_SECTOR_SIZE as c_uint);
        let _ = current_cmd;
    }
}
unsafe fn ntfs_write_boot_sector_impl(
    disk: *mut Disk,
    partition_: *mut Partition,
    newboot: *const u8,
) {
    // SAFETY: contrato C (ntfs_write_boot_sector estatica).
    unsafe {
        log_info(8, c"Write new boot!\n".as_ptr());
        w64(partition_ as *mut u8, PART_SBOFF, 0);
        let part_off = r64(partition_ as *const u8, PART_OFFSET);
        let part_size = r64(partition_ as *const u8, PART_SIZE);
        let sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
        if disk_pwrite(disk, newboot.cast::<c_void>(), port::NTFS_SECTOR_SIZE, part_off) != port::NTFS_SECTOR_SIZE {
            display_message(c"Write error: Can't write new NTFS boot sector\n".as_ptr());
        }
        if disk_pwrite(
            disk,
            newboot.cast::<c_void>(),
            port::NTFS_SECTOR_SIZE,
            part_off + part_size - sector,
        ) != port::NTFS_SECTOR_SIZE
        {
            display_message(c"Write error: Can't write new NTFS backup boot sector\n".as_ptr());
        }
        disk_sync(disk);
    }
}
unsafe fn ntfs_list_impl(
    disk: *mut Disk,
    partition_: *const Partition,
    newboot: *const u8,
    current_cmd: *mut *mut c_char,
    expert: c_int,
) {
    // SAFETY: contrato C (ntfs_list estatica).
    unsafe {
        let part_off = r64(partition_ as *const u8, PART_OFFSET);
        io_redir_add_redir(disk, part_off, port::NTFS_SECTOR_SIZE as c_uint, 0, newboot.cast::<c_void>());
        dir_partition(disk, partition_, 0, expert, current_cmd);
        io_redir_del_redir(disk, part_off);
    }
}
unsafe fn menu_write_cli_impl(
    disk_car: *mut Disk,
    partition_: *mut Partition,
    orgboot: *const u8,
    newboot: *const u8,
    current_cmd: *mut *mut c_char,
    expert: c_int,
) {
    // SAFETY: contrato C (menu_write_ntfs_boot_sector_cli estatica, sin ncurses).
    unsafe {
        let mut no_confirm: c_int = 0;
        loop {
            if memcmp(newboot.cast::<c_void>(), orgboot.cast::<c_void>(), port::NTFS_SECTOR_SIZE) != 0 {
                log_ntfs2_info_impl(newboot, orgboot);
            } else {
                log_ntfs_info(newboot.cast::<c_void>());
            }
            skip_comma_in_command(current_cmd);
            if !current_cmd.is_null() && !(*current_cmd).is_null() {
                let cmd = *current_cmd;
                if check_command(current_cmd, c"list".as_ptr(), 4) == 0 {
                    ntfs_list_impl(disk_car, partition_, newboot, current_cmd, expert);
                    continue;
                } else if check_command(current_cmd, c"dump".as_ptr(), 4) == 0 {
                    ntfs_dump_impl(disk_car, partition_, orgboot, newboot, current_cmd);
                    continue;
                } else if check_command(current_cmd, c"noconfirm,".as_ptr(), 10) == 0 {
                    no_confirm = 1;
                    continue;
                } else if check_command(current_cmd, c"write".as_ptr(), 5) == 0 {
                    if no_confirm != 0 {
                        ntfs_write_boot_sector_impl(disk_car, partition_, newboot);
                    }
                    return;
                }
                let _ = cmd;
            }
            log_info(8, c"Don't write new NTFS boot sector and backup boot sector!\n".as_ptr());
            return;
        }
    }
}
unsafe fn create_ntfs_boot_sector_impl(
    disk_car: *mut Disk,
    partition_: *mut Partition,
    cluster_size: c_uint,
    mft_lcn: u64,
    mftmirr_lcn: u64,
    mft_record_size: u32,
    index_block_size: u32,
    expert: c_int,
    current_cmd: *mut *mut c_char,
) {
    // SAFETY: contrato C (create_ntfs_boot_sector estatica).
    unsafe {
        let mut orgboot = [0u8; port::NTFS_SECTOR_SIZE];
        let mut newboot = [0u8; port::NTFS_SECTOR_SIZE];
        let part_off = r64(partition_ as *const u8, PART_OFFSET);
        let part_size = r64(partition_ as *const u8, PART_SIZE);
        let sector_size = r64(disk_car as *const u8, DISK_SECTOR_SIZE);
        let sph = r64(disk_car as *const u8, DISK_GEOM_SPH);
        let heads_pc = r64(disk_car as *const u8, DISK_GEOM_HEADS);
        if disk_pread(disk_car, orgboot.as_mut_ptr().cast::<c_void>(), port::NTFS_SECTOR_SIZE, part_off) != port::NTFS_SECTOR_SIZE {
            log_error(128, c"create_ntfs_boot_sector: Can't read boot sector.\n".as_ptr());
            memset(orgboot.as_mut_ptr().cast::<c_void>(), 0, port::NTFS_SECTOR_SIZE);
        }
        if cluster_size == 0 {
            display_message(c"NTFS Bad extrapolation.\n".as_ptr());
            return;
        }
        memcpy(newboot.as_mut_ptr().cast::<c_void>(), orgboot.as_ptr().cast::<c_void>(), port::NTFS_SECTOR_SIZE);
        let nb = newboot.as_mut_ptr();
        memcpy(nb.add(NB_SYSID).cast::<c_void>(), c"NTFS    ".as_ptr().cast::<c_void>(), 8);
        *nb.add(NB_SECTOR_SIZE) = (sector_size & 0xFF) as u8;
        *nb.add(NB_SECTOR_SIZE + 1) = (sector_size >> 8) as u8;
        *nb.add(NB_SPC) = (cluster_size as u64 / sector_size) as u8;
        w16(nb, NB_RESERVED, 0);
        *nb.add(NB_FATS) = 0;
        *nb.add(NB_DIRENT) = 0;
        *nb.add(NB_DIRENT + 1) = 0;
        *nb.add(NB_SECTORS) = 0;
        *nb.add(NB_SECTORS + 1) = 0;
        *nb.add(NB_MEDIA) = 0xF8;
        w16(nb, NB_FATLEN, 0);
        w16(nb, NB_TRACK, sph as u16);
        w16(nb, NB_HEADS, heads_pc as u16);
        w32(nb, NB_HIDDEN, (part_off / sector_size) as u32);
        w32(nb, NB_TOTAL, 0);
        w64(nb, NB_NBR, part_size / sector_size - 1);
        w64(nb, NB_MFTLCN, mft_lcn);
        w64(nb, NB_MIRRLCN, mftmirr_lcn);
        let cpm = port::clusters_per(mft_record_size, cluster_size);
        let cpi = port::clusters_per(index_block_size, cluster_size);
        *nb.add(NB_CPMFT) = cpm as u8;
        *nb.add(NB_CPINDEX) = cpi as u8;
        *nb.add(NB_R0) = 0;
        *nb.add(NB_R0 + 1) = 0;
        *nb.add(NB_R0 + 2) = 0;
        *nb.add(NB_R1) = 0;
        *nb.add(NB_R1 + 1) = 0;
        *nb.add(NB_R1 + 2) = 0;
        w32(nb, NB_CSUM, 0);
        w16(nb, NB_MARKER, 0xAA55);
        if memcmp(newboot.as_ptr().cast::<c_void>(), orgboot.as_ptr().cast::<c_void>(), port::NTFS_SECTOR_SIZE) != 0 {
            log_warning(64, c"             New / Current boot sector\n".as_ptr());
            log_ntfs2_info_impl(newboot.as_ptr(), orgboot.as_ptr());
            log_warning(64, c"Extrapolated boot sector and current boot sector are different.\n".as_ptr());
        } else {
            log_info(8, c"Extrapolated boot sector and current boot sector are identical.\n".as_ptr());
        }
        if !current_cmd.is_null() && !(*current_cmd).is_null() {
            menu_write_cli_impl(disk_car, partition_, orgboot.as_ptr(), newboot.as_ptr(), current_cmd, expert);
            return;
        }
        // Sin ncurses y sin comando: la C no hace nada mas.
    }
}
unsafe fn read_mft_info_impl(
    disk_car: *mut Disk,
    partition_: *const Partition,
    mft_sector: u64,
    verbose: c_int,
    sectors_per_cluster: *mut c_uint,
    mft_lcn: *mut u64,
    mftmirr_lcn: *mut u64,
    mft_record_size: *mut c_uint,
) -> c_int {
    // SAFETY: contrato C (read_mft_info estatica).
    unsafe {
        let mut buffer = [0u8; 8 * 512];
        let part_off = r64(partition_ as *const u8, PART_OFFSET);
        let sector_size = r64(disk_car as *const u8, DISK_SECTOR_SIZE);
        let buf_size = buffer.len();
        if disk_pread(disk_car, buffer.as_mut_ptr().cast::<c_void>(), buf_size, part_off + mft_sector * sector_size) != buf_size {
            display_message(c"NTFS: Can't read mft_sector\n".as_ptr());
            return 1;
        }
        let rec_size = r32(buffer.as_ptr(), REC_BYTES_ALLOC);
        *mft_record_size = rec_size;
        if rec_size < 42 {
            if verbose > 0 {
                log_warning(64, c"read_mft_info failed: mft_record_size < 42\n".as_ptr());
            }
            return 2;
        }
        let end = buffer.as_ptr().add(buf_size) as *const c_char;
        let attr80 = ntfs_findattribute(buffer.as_ptr().cast::<c_void>(), 0x80, end);
        if !attr80.is_null() && *attr80.add(ATTR_BNONRES) != 0 {
            *mft_lcn = ntfs_get_first_rl_element(attr80, end) as u64;
        }
        let rec2_off = rec_size as usize;
        let rec2 = buffer.as_ptr().add(rec2_off);
        let in_range = rec2 >= buffer.as_ptr() && (rec2 as usize) <= buffer.as_ptr().add(buf_size) as usize;
        if !in_range {
            if verbose < 0 {
                log_warning(64, c"read_mft_info failed: bad record.\n".as_ptr());
            }
            return 2;
        }
        let attr80b = ntfs_findattribute(rec2.cast::<c_void>(), 0x80, end);
        if !attr80b.is_null() && *attr80b.add(ATTR_BNONRES) != 0 {
            *mftmirr_lcn = ntfs_get_first_rl_element(attr80b, end) as u64;
        }
        let try_div = |lcn: u64| -> bool {
            lcn > 0 && mft_sector % lcn == 0 && matches!(mft_sector / lcn, 1 | 2 | 4 | 8 | 16 | 32 | 64 | 128)
        };
        if *mft_lcn < *mftmirr_lcn {
            if *mftmirr_lcn > 0 && mft_sector % *mftmirr_lcn == 0 {
                *sectors_per_cluster = (mft_sector / *mftmirr_lcn) as c_uint;
                if matches!(*sectors_per_cluster, 1 | 2 | 4 | 8 | 16 | 32 | 64 | 128) {
                    return 0;
                }
            }
            if try_div(*mft_lcn) {
                *sectors_per_cluster = (mft_sector / *mft_lcn) as c_uint;
                return 0;
            }
        } else {
            if try_div(*mft_lcn) {
                *sectors_per_cluster = (mft_sector / *mft_lcn) as c_uint;
                return 0;
            }
            if *mftmirr_lcn > 0 && mft_sector % *mftmirr_lcn == 0 {
                *sectors_per_cluster = (mft_sector / *mftmirr_lcn) as c_uint;
                if matches!(*sectors_per_cluster, 1 | 2 | 4 | 8 | 16 | 32 | 64 | 128) {
                    return 0;
                }
            }
        }
        if verbose > 0 {
            log_warning(64, c"read_mft_info failed\n".as_ptr());
            log_warning(64, c"ntfs_find_mft: sectors_per_cluster invalid\n".as_ptr());
            log_warning(64, c"ntfs_find_mft: mft_lcn             %llu\n".as_ptr(), *mft_lcn);
            log_warning(64, c"ntfs_find_mft: mftmirr_lcn         %llu\n".as_ptr(), *mftmirr_lcn);
            log_warning(64, c"ntfs_find_mft: mft_record_size     %u\n".as_ptr(), *mft_record_size);
            log_warning(64, c"\n".as_ptr());
        }
        *sectors_per_cluster = 0;
        3
    }
}
unsafe fn is_mft_record_impl(buffer: *const u8) -> bool {
    // SAFETY: contrato C (chequeo FILE en rebuild_NTFS_BS).
    unsafe {
        if memcmp(buffer.cast::<c_void>(), c"FILE".as_ptr().cast::<c_void>(), 4) != 0 {
            return false;
        }
        let attrs_off = r16(buffer, REC_ATTRS_OFF);
        let flags = r16(buffer, REC_FLAGS);
        if attrs_off % 8 != 0 || attrs_off < 42 || flags != 1 {
            return false;
        }
        let attr30 = ntfs_findattribute(buffer.cast::<c_void>(), 0x30, buffer.add(0x400) as *const c_char);
        if attr30.is_null() || *attr30.add(ATTR_BNONRES) != 0 {
            return false;
        }
        let data = ntfs_getattributedata(attr30, buffer.add(0x400) as *const c_char);
        if data.is_null() {
            return false;
        }
        let name_len = *data.add(FNAME_LEN);
        if name_len != 4 {
            return false;
        }
        let name_ptr = data.add(FNAME_DATA);
        if name_ptr.add(8) as usize > buffer.add(0x400) as usize {
            return false;
        }
        memcmp(name_ptr.cast::<c_void>(), "$\0M\0F\0T\0".as_ptr().cast::<c_void>(), 8) == 0
    }
}
/// `rebuild_NTFS_BS` (`src/ntfs_adv.c`, sin ncurses).
/// # Safety (C ABI): disk/partition/current_cmd validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rebuild_ntfs_bs_impl(
    disk_car: *mut Disk,
    partition_: *mut Partition,
    verbose: c_int,
    expert: c_uint,
    current_cmd: *mut *mut c_char,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let mut buffer = [0u8; 8 * 512];
        let mut ind_stop: c_int = 0;
        let mut sectors_per_cluster: c_uint = 0;
        let mut mft_lcn: u64 = 0;
        let mut mftmirr_lcn: u64 = 0;
        let mut mft_record_size: c_uint = 1024;
        let mut info_mft = [(0u64, 0u64, 0u64); port::MAX_INFO_MFT];
        let mut nbr_mft: usize = 0;
        log_info(8, c"rebuild_NTFS_BS\n".as_ptr());
        let part_off = r64(partition_ as *const u8, PART_OFFSET);
        let part_size = r64(partition_ as *const u8, PART_SIZE);
        let sector_size = r64(disk_car as *const u8, DISK_SECTOR_SIZE);
        let total_sectors = part_size / sector_size;
        let half = total_sectors / 2;
        let start0: u64 = if half > 20 { half - 20 } else { 1 };
        let mut sector = start0;
        while sector < total_sectors && sector <= half + 20 && ind_stop == 0 {
            if disk_pread(disk_car, buffer.as_mut_ptr().cast::<c_void>(), 0x400, part_off + sector * sector_size) == 0x400 {
                if is_mft_record_impl(buffer.as_ptr()) {
                    log_info(8, c"mft at %llu\n".as_ptr(), sector);
                    let tmp = read_mft_info_impl(
                        disk_car,
                        partition_,
                        sector,
                        verbose,
                        &mut sectors_per_cluster,
                        &mut mft_lcn,
                        &mut mftmirr_lcn,
                        &mut mft_record_size,
                    );
                    if tmp == 0 {
                        log_info(8, c"ntfs_find_mft: mft_lcn             %llu\n".as_ptr(), mft_lcn);
                        log_info(8, c"ntfs_find_mft: mftmirr_lcn         %llu\n".as_ptr(), mftmirr_lcn);
                        if expert == 0 {
                            ind_stop = 1;
                        }
                    } else if tmp == 3 && nbr_mft < port::MAX_INFO_MFT {
                        info_mft[nbr_mft] = (sector, mft_lcn, mftmirr_lcn);
                        nbr_mft += 1;
                    }
                }
            }
            sector += 1;
        }
        let mut sector2: u64 = 1;
        while sector2 < total_sectors && ind_stop == 0 {
            if disk_pread(disk_car, buffer.as_mut_ptr().cast::<c_void>(), 0x400, part_off + sector2 * sector_size) == 0x400 {
                if is_mft_record_impl(buffer.as_ptr()) {
                    log_info(8, c"mft at %llu\n".as_ptr(), sector2);
                    let tmp = read_mft_info_impl(
                        disk_car,
                        partition_,
                        sector2,
                        verbose,
                        &mut sectors_per_cluster,
                        &mut mft_lcn,
                        &mut mftmirr_lcn,
                        &mut mft_record_size,
                    );
                    if tmp == 0 {
                        log_info(8, c"ntfs_find_mft: mft_lcn             %llu\n".as_ptr(), mft_lcn);
                        log_info(8, c"ntfs_find_mft: mftmirr_lcn         %llu\n".as_ptr(), mftmirr_lcn);
                        if expert == 0 {
                            ind_stop = 1;
                        }
                    } else if tmp == 3 && nbr_mft < port::MAX_INFO_MFT {
                        info_mft[nbr_mft] = (sector2, mft_lcn, mftmirr_lcn);
                        nbr_mft += 1;
                    }
                }
            }
            sector2 += 1;
        }
        // Find partition location using MFT information
        let mut find_partition = false;
        for i in 0..nbr_mft {
            for j in (i + 1)..nbr_mft {
                let (si, li, mi) = info_mft[i];
                let (sj, lj, mj) = info_mft[j];
                if li == lj && mi == mj && li != mi {
                    let diff_mft = if li > mi { li - mi } else { mi - li };
                    if diff_mft == 0 {
                        continue;
                    }
                    let diff_sector = sj - si;
                    if diff_sector % diff_mft == 0 {
                        let sec_per_cluster = diff_sector / diff_mft;
                        let tmp_off = part_off;
                        let min_lcn = if li < mi { li } else { mi };
                        w64(partition_ as *mut u8, PART_OFFSET, tmp_off + (si - min_lcn * sec_per_cluster) * sector_size);
                        if !find_partition {
                            log_info(8, c"Potential partition:\n".as_ptr());
                        }
                        log_partition(disk_car, partition_);
                        find_partition = true;
                        w64(partition_ as *mut u8, PART_OFFSET, tmp_off);
                    }
                }
            }
        }
        let _ = find_partition;
        if sectors_per_cluster > 0 && mft_record_size >= 42 && (mft_record_size as usize) <= buffer.len() {
            let mut index_block_size: u32 = 4096;
            log_info(8, c"ntfs_find_mft: sectors_per_cluster %u\n".as_ptr(), sectors_per_cluster);
            log_info(8, c"ntfs_find_mft: mft_lcn             %llu\n".as_ptr(), mft_lcn);
            log_info(8, c"ntfs_find_mft: mftmirr_lcn         %llu\n".as_ptr(), mftmirr_lcn);
            log_info(8, c"ntfs_find_mft: mft_record_size     %u bytes\n".as_ptr(), mft_record_size);
            if disk_pread(
                disk_car,
                buffer.as_mut_ptr().cast::<c_void>(),
                mft_record_size as usize,
                part_off + mft_lcn * sectors_per_cluster as u64 * sector_size + 5 * mft_record_size as u64,
            ) != mft_record_size as usize
            {
                display_message(c"NTFS Can't read \"root directory\" in MFT\n".as_ptr());
                return 1;
            }
            let attr90 = ntfs_findattribute(
                buffer.as_ptr().cast::<c_void>(),
                0x90,
                buffer.as_ptr().add(mft_record_size as usize) as *const c_char,
            );
            if !attr90.is_null() && *attr90.add(ATTR_BNONRES) == 0 {
                let data = ntfs_getattributedata(attr90, buffer.as_ptr().add(mft_record_size as usize) as *const c_char);
                if !data.is_null() {
                    // TD_INDEX_ROOT.index_block_size @8
                    index_block_size = r32(data, 8);
                }
            }
            if index_block_size % 512 != 0 || index_block_size == 0 {
                index_block_size = 4096;
            }
            log_info(8, c"ntfs_find_mft: index_block_size    %u\n".as_ptr(), index_block_size);
            create_ntfs_boot_sector_impl(
                disk_car,
                partition_,
                sectors_per_cluster * sector_size as c_uint,
                mft_lcn,
                mftmirr_lcn,
                mft_record_size,
                index_block_size,
                expert as c_int,
                current_cmd,
            );
        } else {
            log_error(128, c"Failed to rebuild NTFS boot sector.\n".as_ptr());
        }
        0
    }
}

/// `log_ntfs2_info` (`src/ntfs_adv.c`).
/// # Safety (C ABI): nh1/nh2 validos (512B).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn log_ntfs2_info_impl(nh1: *const u8, nh2: *const u8) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        log_info(
            8,
            c"filesystem size           %llu %llu\n".as_ptr(),
            le64_at(nh1, NB_NBR) + 1,
            le64_at(nh2, NB_NBR) + 1,
        );
        log_info(
            8,
            c"sectors_per_cluster       %u %u\n".as_ptr(),
            *nh1.add(NB_SPC) as c_uint,
            *nh2.add(NB_SPC) as c_uint,
        );
        log_info(
            8,
            c"mft_lcn                   %llu %llu\n".as_ptr(),
            le64_at(nh1, NB_MFTLCN),
            le64_at(nh2, NB_MFTLCN),
        );
        log_info(
            8,
            c"mftmirr_lcn               %llu %llu\n".as_ptr(),
            le64_at(nh1, NB_MIRRLCN),
            le64_at(nh2, NB_MIRRLCN),
        );
        log_info(
            8,
            c"clusters_per_mft_record   %d %d\n".as_ptr(),
            (*nh1.add(NB_CPMFT) as i8) as c_int,
            (*nh2.add(NB_CPMFT) as i8) as c_int,
        );
        log_info(
            8,
            c"clusters_per_index_record %d %d\n".as_ptr(),
            (*nh1.add(NB_CPINDEX) as i8) as c_int,
            (*nh2.add(NB_CPINDEX) as i8) as c_int,
        );
        0
    }
}

/// Getters harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_rebuild_ntfs_bs(
) -> unsafe extern "C" fn(*mut Disk, *mut Partition, c_int, c_uint, *mut *mut c_char) -> c_int {
    rebuild_ntfs_bs_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_log_ntfs2_info() -> unsafe extern "C" fn(*const u8, *const u8) -> c_int {
    log_ntfs2_info_impl
}
