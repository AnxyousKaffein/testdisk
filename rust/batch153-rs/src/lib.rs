//! C ABI de `fat_adv.c` (build sin ncurses), escrita
//! a mano (mismo patron que batches anteriores).
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe Rust.
//!
//! Sin ncurses desaparecen las pantallas interactivas
//! y las confirmaciones: las escrituras solo ocurren
//! con `noconfirm` explicito, como en la C.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Disk = c_void;
pub type Partition = c_void;

const DISK_ARCH: usize = 368;
const DISK_DESC_FN: usize = 320;
const DISK_PREAD_FN: usize = 336;
const DISK_PWRITE_FN: usize = 344;
const DISK_SYNC_FN: usize = 352;
const DISK_GEOM_CYL: usize = 256;
const DISK_GEOM_HPC: usize = 264;
const DISK_GEOM_SPH: usize = 268;
const DISK_SECTOR_SIZE: usize = 472;
const PART_OFFSET: usize = 384;
const PART_SIZE: usize = 392;
const PART_SBOFF: usize = 408;
const PART_UPART: usize = 476;
const PART_STATUS: usize = 480;
const FB_SECTOR_SIZE: usize = 11;
const FB_SPC: usize = 13;
const FB_RESERVED: usize = 14;
const FB_FATS: usize = 16;
const FB_DIRENT: usize = 17;
const FB_SECTORS: usize = 19;
const FB_MEDIA: usize = 21;
const FB_FATLEN: usize = 22;
const FB_TRACK: usize = 24;
const FB_HEADS: usize = 26;
const FB_HIDDEN: usize = 28;
const FB_TOTAL: usize = 32;
const FB_FAT32LEN: usize = 36;
const FB_FLAGS: usize = 40;
const FB_VERSION: usize = 42;
const FB_ROOTCLUSTER: usize = 44;
const FB_INFOSEC: usize = 48;
const FB_BACKUPBOOT: usize = 50;
const FB_BPB_RESERVED: usize = 52;
const FB_DRVNUM: usize = 64;
const FB_RESERVED1: usize = 65;
const FB_BOOTSIG: usize = 66;
const FB_SYSID: usize = 3;
const FB_IGNORED: usize = 0;
const FB_MARKER: usize = 510;
const DE_Attr: usize = 11;
const FI_LIST_NEXT: usize = 0;
const FI_NAME: usize = 16;
const FI_INO: usize = 24;
const FI_MODE: usize = 28;
const FI_SIZE: usize = 40;
const FI_STATUS: usize = 72;
const DD_GET_DIR: usize = 1056;
const DD_CLOSE: usize = 1072;

type PreadFn = unsafe extern "C" fn(*mut Disk, *mut c_void, c_uint, u64) -> c_int;
type PwriteFn = unsafe extern "C" fn(*mut Disk, *const c_void, c_uint, u64) -> c_int;
type SyncFn = unsafe extern "C" fn(*mut Disk) -> c_int;
type DescFn = unsafe extern "C" fn(*mut Disk) -> *const c_char;

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_info(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_error(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_warning(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_critical(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_trace_fn(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_verbose_fn(level: c_uint, fmt: *const c_char, ...);
    fn log_flush() -> c_int;
    fn log_close() -> c_int;
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn memset(s: *mut c_void, c: c_int, n: usize) -> *mut c_void;
    fn memcpy(dst: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> c_int;
    fn exit(code: c_int) -> !;
    fn display_message(msg: *const c_char);
    fn snprintf(dst: *mut c_char, n: usize, fmt: *const c_char, ...) -> c_int;
    fn dump_log(data: *const c_void, len: c_uint);
    fn dump2_log(a: *const c_void, b: *const c_void, len: c_uint);
    fn log_partition(disk: *const Disk, part: *const Partition);
    fn screen_buffer_reset();
    fn screen_buffer_add(fmt: *const c_char, ...);
    fn screen_buffer_to_log();
    fn skip_comma_in_command(cmd: *mut *mut c_char);
    fn check_command(cmd: *mut *mut c_char, needle: *const c_char, len: usize) -> c_int;
    fn strchr(s: *const c_char, c: c_int) -> *const c_char;
    fn offset2cylinder(disk: *const Disk, off: u64) -> c_uint;
    fn offset2head(disk: *const Disk, off: u64) -> c_uint;
    fn offset2sector(disk: *const Disk, off: u64) -> c_uint;
    fn is_fat_directory(buffer: *const u8) -> c_int;
    fn fat_get_cluster_from_entry(entry: *const u8) -> c_uint;
    fn dir_fat_aux(buffer: *const u8, size: c_uint, param: c_uint, list: *mut u8) -> c_int;
    fn dir_aff_log(dir_data: *const c_void, list: *const u8) -> c_int;
    fn delete_list_file(list: *mut u8) -> c_uint;
    fn get_dir_entries(hdr: *const c_void) -> c_uint;
    fn fat_sectors(hdr: *const c_void) -> c_uint;
    fn check_FAT(disk: *mut Disk, part: *mut Partition, verbose: c_int) -> c_int;
    fn check_VFAT_volume_name(name: *const c_char, max_size: c_uint) -> c_int;
    fn log_fat2_info(a: *const c_void, b: *const c_void, upart: c_int, ss: c_uint) -> c_int;
    fn comp_FAT(disk: *mut Disk, part: *const Partition, fat_size: u64, sect_res: u64) -> c_int;
    fn fat32_get_prev_cluster(disk: *mut Disk, part: *const Partition, fat_off: c_uint, cluster: c_uint, nocl: c_uint) -> c_uint;
    fn fat32_free_info(disk: *mut Disk, part: *const Partition, fat_off: c_uint, nocl: c_uint, next_free: *mut c_uint, free_count: *mut c_uint) -> c_int;
    fn find_sectors_per_cluster(disk: *mut Disk, part: *const Partition, verbose: c_int, dump: c_int, spc: *mut c_uint, off: *mut u64, upart: c_int) -> c_int;
    fn no_of_cluster2part_type(nocl: u64) -> c_int;
    fn io_redir_add_redir(disk: *mut Disk, org: u64, size: c_uint, newoff: u64, mem: *const c_void) -> c_int;
    fn io_redir_del_redir(disk: *mut Disk, org: u64) -> c_int;
    fn dir_partition(disk: *mut Disk, part: *const Partition, verbose: c_int, expert: c_int, cmd: *mut *mut c_char) -> c_int;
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
unsafe fn r32u(p: *const u8, off: usize) -> u64 {
    // SAFETY: campo u32 leido como u64.
    unsafe { r32(p, off) as u64 }
}
unsafe fn r16(p: *const u8, off: usize) -> u16 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const u16).read_unaligned() }
}
unsafe fn w16(p: *mut u8, off: usize, v: u16) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut u16, v) }
}
unsafe fn rptr(p: *const u8, off: usize) -> usize {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const usize).read_unaligned() }
}
unsafe fn wptr(p: *mut u8, off: usize, v: usize) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut usize, v) }
}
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
unsafe fn sector_size_of(disk: *const u8) -> u64 {
    unsafe { r32u(disk, DISK_SECTOR_SIZE) }
}
unsafe fn get_subdirectory_impl(disk_car: *mut Disk, hd_offset: u64, i: u64) -> u64 {
    // SAFETY: contrato C (get_subdirectory estatica).
    unsafe {
        let mut buffer = [0u8; 512];
        if disk_pread(disk_car, buffer.as_mut_ptr().cast::<c_void>(), 512, hd_offset) != 512 {
            log_error(128, c"fat_dir, get_subdirectory(), can't read directory\n".as_ptr());
            return 1;
        }
        if is_fat_directory(buffer.as_ptr()) == 0 {
            return 1;
        }
        if fat_get_cluster_from_entry(buffer.as_ptr()) as u64 != i {
            return 1;
        }
        fat_get_cluster_from_entry(buffer.as_ptr().add(0x20)) as u64
    }
}
unsafe fn is_root_cluster_candidat_impl(dir_list: *const u8) -> bool {
    // SAFETY: contrato C (is_root_cluster_candidat estatica).
    unsafe {
        let first = rptr(dir_list, FI_LIST_NEXT);
        if first == dir_list as usize {
            return false;
        }
        let second = rptr(first as *const u8, FI_LIST_NEXT);
        second == dir_list as usize
            || r32(first as *const u8, FI_INO) != r32(second as *const u8, FI_INO)
    }
}
unsafe fn fat32_find_root_cluster_impl(
    disk_car: *mut Disk,
    partition_: *const Partition,
    sectors_per_cluster: c_uint,
    no_of_cluster: u64,
    reserved: c_uint,
    fat_length: c_uint,
    verbose: c_int,
    expert: c_uint,
    first_free_cluster: c_uint,
    fats: c_uint,
) -> u64 {
    // SAFETY: contrato C (fat32_find_root_cluster estatica, sin ncurses).
    unsafe {
        let _ = expert;
        let mut root_cluster: u64 = 0;
        let start_data = reserved as u64 + fats as u64 * fat_length as u64;
        let sector = sector_size_of(disk_car as *const u8);
        let cluster_size = sectors_per_cluster as usize * sector as usize;
        if verbose > 0 {
            log_trace_fn(
                2,
                c"fat32_find_root_cluster(sectors_per_cluster=%u,no_of_cluster=%lu,reserved=%u,fat_length=%u,expert=%u,first_free_cluster=%u)\n".as_ptr(),
                sectors_per_cluster,
                no_of_cluster as usize,
                reserved,
                fat_length,
                expert,
                first_free_cluster,
            );
        }
        if sectors_per_cluster == 0 {
            return 0;
        }
        let mut dir_nbr: c_uint = 0;
        let mut ind_stop: c_int = 0;
        let mut rootdir_list = [0u8; 80];
        wptr(rootdir_list.as_mut_ptr(), 0, rootdir_list.as_ptr() as usize);
        wptr(rootdir_list.as_mut_ptr(), 8, rootdir_list.as_ptr() as usize);
        let buffer = malloc(cluster_size) as *mut u8;
        let part_off = r64(partition_ as *const u8, PART_OFFSET);
        root_cluster = 2;
        while root_cluster < 2 + no_of_cluster && ind_stop == 0 {
            let cluster_off = part_off + (start_data + (root_cluster - 2) * sectors_per_cluster as u64) * sector;
            if disk_pread(disk_car, buffer.cast::<c_void>(), cluster_size, cluster_off) == cluster_size {
                let buf_slice = std::slice::from_raw_parts(buffer, cluster_size);
                if verbose > 1 {
                    log_verbose_fn(16, c"fat32_find_root_cluster test cluster=%lu\n".as_ptr(), root_cluster as usize);
                }
                if buf_slice[0] == b'.' && is_fat_directory(buffer) != 0 {
                    let c2 = fat_get_cluster_from_entry(buffer.add(0x20));
                    if c2 == 0 && cluster_size > 0x40 && buf_slice[0x40] != 0 {
                        let mut dir_list = [0u8; 80];
                        wptr(dir_list.as_mut_ptr(), 0, dir_list.as_ptr() as usize);
                        wptr(dir_list.as_mut_ptr(), 8, dir_list.as_ptr() as usize);
                        log_info(8, c"First-level directory found at cluster %lu\n".as_ptr(), root_cluster as usize);
                        dir_fat_aux(buffer, cluster_size as c_uint, 0, dir_list.as_mut_ptr());
                        if verbose > 0 {
                            dir_aff_log(std::ptr::null(), dir_list.as_ptr());
                        }
                        let first_entry = rptr(dir_list.as_ptr(), FI_LIST_NEXT) as *const u8;
                        if first_entry as usize != dir_list.as_ptr() as usize {
                            let new_file = malloc(80) as *mut u8;
                            memcpy(new_file.cast::<c_void>(), first_entry.cast::<c_void>(), 80);
                            let name_ptr = malloc(32) as *mut c_char;
                            dir_nbr += 1;
                            snprintf(name_ptr, 32, c"DIR%05u".as_ptr(), dir_nbr);
                            wptr(new_file, FI_NAME, name_ptr as usize);
                            let tail = rptr(rootdir_list.as_ptr(), 8);
                            wptr(new_file, FI_LIST_NEXT, rootdir_list.as_ptr() as usize);
                            wptr(new_file, 8, tail);
                            wptr(tail as *mut u8, FI_LIST_NEXT, new_file as usize);
                            wptr(rootdir_list.as_mut_ptr(), 8, new_file as usize);
                        }
                        delete_list_file(dir_list.as_mut_ptr());
                    }
                } else if memcmp(buffer.cast::<c_void>(), buffer.add(0x20).cast::<c_void>(), 0x20) != 0 {
                    let mut found = true;
                    let mut etat: c_int = 0;
                    let mut nb_subdir: c_int = 0;
                    let mut nb_subdir_ok: c_int = 0;
                    let nentries = (cluster_size / 0x20) as u32;
                    for i in 0..nentries {
                        if !found {
                            break;
                        }
                        let entry = &buf_slice[(i as usize) * 0x20..(i as usize) * 0x20 + 32];
                        let res = port::check_fat_dir_entry(entry, i);
                        if verbose > 2 {
                            log_verbose_fn(
                                16,
                                c"fat32_find_root_cluster root_cluster=%lu i=%u etat=%d res=%d\n".as_ptr(),
                                root_cluster as usize,
                                i,
                                etat,
                                res,
                            );
                        }
                        match res {
                            0 => {
                                if etat == 0 {
                                    etat = 1;
                                }
                            }
                            1 => {
                                if etat == 1 {
                                    etat = 2;
                                    found = false;
                                }
                            }
                            _ => {
                                found = false;
                            }
                        }
                        if buf_slice[(i as usize) * 0x20] != port::DELETED_FLAG
                            && buf_slice[(i as usize) * 0x20 + 0xB] != port::ATTR_EXT
                            && (buf_slice[(i as usize) * 0x20 + 0xB] & port::ATTR_DIR) != 0
                        {
                            nb_subdir += 1;
                        }
                    }
                    for i in 0..nentries {
                        if !found {
                            break;
                        }
                        let eoff = (i as usize) * 0x20;
                        if buf_slice[eoff] != port::DELETED_FLAG
                            && buf_slice[eoff + 0xB] != port::ATTR_EXT
                            && (buf_slice[eoff + 0xB] & port::ATTR_DIR) != 0
                        {
                            let cluster = fat_get_cluster_from_entry(buffer.add(eoff)) as u64;
                            let need = if cluster > 2 + no_of_cluster {
                                true
                            } else {
                                get_subdirectory_impl(
                                    disk_car,
                                    part_off + (start_data + (cluster - 2) * sectors_per_cluster as u64) * sector,
                                    cluster,
                                ) != 0
                            };
                            if !need {
                                nb_subdir_ok += 1;
                            }
                        }
                    }
                    if found {
                        if (nb_subdir_ok as f64) > nb_subdir as f64 * 0.90 && nb_subdir >= 3 {
                            let mut tmp = root_cluster;
                            let mut new_root_cluster = root_cluster;
                            if verbose > 0 {
                                log_verbose_fn(
                                    16,
                                    c"cluster %lu, etat=%d, found=%u,nb_subdir=%d,nb_subdir_ok=%d\n".as_ptr(),
                                    root_cluster as usize,
                                    etat,
                                    found as c_uint,
                                    nb_subdir,
                                    nb_subdir_ok,
                                );
                            }
                            for _back in 0..10 {
                                new_root_cluster = tmp;
                                let prev = fat32_get_prev_cluster(
                                    disk_car,
                                    partition_,
                                    reserved,
                                    new_root_cluster as c_uint,
                                    no_of_cluster as c_uint,
                                ) as u64;
                                if verbose > 0 {
                                    log_verbose_fn(16, c"prev cluster(%lu)=>%lu\n".as_ptr(), new_root_cluster as usize, prev as usize);
                                }
                                tmp = prev;
                                if tmp == 0 {
                                    libc_free(buffer.cast::<c_void>());
                                    root_cluster = new_root_cluster;
                                    return root_cluster;
                                }
                                if tmp < 2 || tmp >= 2 + no_of_cluster {
                                    log_error(128, c"bad cluster number\n".as_ptr());
                                    libc_free(buffer.cast::<c_void>());
                                    return new_root_cluster;
                                }
                                let poff2 = part_off + (start_data + (tmp - 2) * sectors_per_cluster as u64) * sector;
                                if disk_pread(disk_car, buffer.cast::<c_void>(), cluster_size, poff2) != cluster_size {
                                    log_critical(512, c"cluster can't be read\n".as_ptr());
                                    libc_free(buffer.cast::<c_void>());
                                    return new_root_cluster;
                                }
                                let mut bad = false;
                                for ii in 0..(cluster_size / 32) {
                                    if port::check_fat_dir_entry(&buf_slice[ii * 32..ii * 32 + 32], ii as u32) != 1 {
                                        bad = true;
                                        break;
                                    }
                                }
                                if bad {
                                    log_error(128, c"cluster data is not a directory structure\n".as_ptr());
                                    libc_free(buffer.cast::<c_void>());
                                    return new_root_cluster;
                                }
                            }
                            libc_free(buffer.cast::<c_void>());
                            return new_root_cluster;
                        } else if verbose > 1 {
                            log_verbose_fn(
                                16,
                                c"cluster %lu, etat=%d, found=%u, nb_subdir=%d, nb_subdir_ok=%d\n".as_ptr(),
                                root_cluster as usize,
                                etat,
                                found as c_uint,
                                nb_subdir,
                                nb_subdir_ok,
                            );
                        }
                        let mut dir_list = [0u8; 80];
                        wptr(dir_list.as_mut_ptr(), 0, dir_list.as_ptr() as usize);
                        wptr(dir_list.as_mut_ptr(), 8, dir_list.as_ptr() as usize);
                        dir_fat_aux(buffer, cluster_size as c_uint, 0, dir_list.as_mut_ptr());
                        if is_root_cluster_candidat_impl(dir_list.as_ptr()) {
                            if verbose > 0 {
                                log_verbose_fn(16, c"Potential root_cluster %lu\n".as_ptr(), root_cluster as usize);
                                dir_aff_log(std::ptr::null(), dir_list.as_ptr());
                            }
                        }
                        delete_list_file(dir_list.as_mut_ptr());
                    }
                }
            }
            root_cluster += 1;
        }
        if ind_stop != 0 {
            log_info(8, c"Search root cluster stopped: %10lu (2..%lu)\n".as_ptr(), root_cluster as usize, (no_of_cluster + 1) as usize);
        } else {
            log_error(128, c"Search root cluster failed\n".as_ptr());
        }
        root_cluster = 0;
        let empty_root = rptr(rootdir_list.as_ptr(), FI_LIST_NEXT) == rootdir_list.as_ptr() as usize;
        if empty_root {
            log_warning(64, c"No first-level directory found.\n".as_ptr());
        } else {
            dir_aff_log(std::ptr::null(), rootdir_list.as_ptr());
            delete_list_file(rootdir_list.as_mut_ptr());
        }
        libc_free(buffer.cast::<c_void>());
        root_cluster
    }
}
unsafe fn find_dir_entries_impl(disk_car: *mut Disk, partition_: *const Partition, offset: c_uint, verbose: c_int) -> c_int {
    // SAFETY: contrato C (find_dir_entries estatica).
    unsafe {
        let sector = sector_size_of(disk_car as *const u8);
        let part_off = r64(partition_ as *const u8, PART_OFFSET);
        let mut dir_entry_found: c_int = 0;
        let buffer = malloc(sector as usize) as *mut u8;
        let mut i: u32 = 0;
        let mut hd_offset = part_off + offset as u64 * sector;
        while i < 200 && i < offset {
            if disk_pread(disk_car, buffer.cast::<c_void>(), sector as usize, hd_offset) != sector as usize {
                log_error(
                    128,
                    c"dir_entries: read error, dir_entries>=%u (%u sectors)\n".as_ptr(),
                    i * (sector as u32 / 32),
                    i,
                );
            } else {
                let buf_slice = std::slice::from_raw_parts(buffer, sector as usize);
                let mut j = (sector as usize / 32 - 1) as i64;
                while j > 0 {
                    if verbose > 1 {
                        log_verbose_fn(
                            16,
                            c"find_dir_entries sector=%u entry=%u dir_entry_found=%d\n".as_ptr(),
                            offset - i,
                            j as c_uint,
                            dir_entry_found,
                        );
                    }
                    let eoff = (j as usize) * 32;
                    let entry = &buf_slice[eoff..eoff + 32];
                    if dir_entry_found == 0 {
                        match port::check_fat_dir_entry(entry, j as u32) {
                            0 => {}
                            1 => dir_entry_found = 1,
                            _ => {
                                libc_free(buffer.cast::<c_void>());
                                return 0;
                            }
                        }
                    } else if port::check_fat_dir_entry(entry, j as u32) != 1 {
                        libc_free(buffer.cast::<c_void>());
                        return ((i as i64 - 1) * (sector as i64 / 32)) as c_int;
                    }
                    j -= 1;
                }
            }
            i += 1;
            hd_offset -= sector;
        }
        libc_free(buffer.cast::<c_void>());
        0
    }
}
unsafe fn analyse_dir_entries_impl(disk_car: *mut Disk, partition_: *const Partition, offset: c_uint, verbose: c_int) -> c_int {
    // SAFETY: contrato C (analyse_dir_entries estatica).
    unsafe {
        let sector = sector_size_of(disk_car as *const u8);
        let part_off = r64(partition_ as *const u8, PART_OFFSET);
        let mut etat: c_int = 0;
        let mut sector_etat1: u32 = 0;
        let buffer = malloc(sector as usize) as *mut u8;
        let mut hd_offset = part_off + offset as u64 * sector;
        for i in 0..200u32 {
            if disk_pread(disk_car, buffer.cast::<c_void>(), sector as usize, hd_offset) != sector as usize {
                log_error(
                    128,
                    c"dir_entries: read error, dir_entries>=%u (%u sectors)\n".as_ptr(),
                    i * (sector as u32 / 32),
                    i,
                );
            } else {
                let buf_slice = std::slice::from_raw_parts(buffer, sector as usize);
                for j in 0..(sector as usize / 32) as u32 {
                    let eoff = (j as usize) * 0x20;
                    if port::check_fat_dir_entry(&buf_slice[eoff..eoff + 32], j) == 0 {
                        if etat == 0 {
                            if i == 0 && j == 0 {
                                libc_free(buffer.cast::<c_void>());
                                return 0;
                            }
                            etat = 1;
                            sector_etat1 = i;
                            if verbose > 0 {
                                log_verbose_fn(16, c"dir_entries 0->1 %u\n".as_ptr(), i * (sector as u32 / 32) + j);
                            }
                        }
                    } else if etat == 1 {
                        libc_free(buffer.cast::<c_void>());
                        if i == sector_etat1 {
                            return 0;
                        }
                        if verbose > 0 {
                            log_verbose_fn(16, c"dir_entries 1->2 %u\n".as_ptr(), i * (sector as u32 / 32) + j);
                        }
                        return (i * (sector as u32 / 32) + j) as c_int;
                    }
                }
            }
            hd_offset += sector;
        }
        libc_free(buffer.cast::<c_void>());
        0
    }
}
unsafe fn analyse_dir_entries2_impl(
    disk_car: *mut Disk,
    partition_: *const Partition,
    reserved: c_uint,
    fat_length: c_uint,
    verbose: c_int,
    root_size_max0: c_uint,
    upart_type: c_int,
    fats: c_uint,
) -> c_int {
    // SAFETY: contrato C (analyse_dir_entries2 estatica).
    unsafe {
        let sector = sector_size_of(disk_car as *const u8);
        let part_off = r64(partition_ as *const u8, PART_OFFSET);
        let part_size = r64(partition_ as *const u8, PART_SIZE);
        let mut root_size_max = root_size_max0;
        if root_size_max == 0 {
            root_size_max = 4096;
        }
        let root_dir_size = ((root_size_max as usize * 32 + sector as usize - 1) / sector as usize) * sector as usize;
        let buffer_dir = malloc(root_dir_size) as *mut u8;
        let data_off = part_off + (reserved as u64 + fats as u64 * fat_length as u64) * sector;
        if disk_pread(disk_car, buffer_dir.cast::<c_void>(), root_dir_size, data_off) != root_dir_size {
            log_error(128, c"FAT 1x can't read root directory\n".as_ptr());
            libc_free(buffer_dir.cast::<c_void>());
            return 0;
        }
        let mut dir_list = [0u8; 80];
        wptr(dir_list.as_mut_ptr(), 0, dir_list.as_ptr() as usize);
        wptr(dir_list.as_mut_ptr(), 8, dir_list.as_ptr() as usize);
        let upart = r32(partition_ as *const u8, PART_UPART) as i32;
        let flag = if upart == port::UP_FAT12 { port::FLAG_LIST_MASK12 } else { port::FLAG_LIST_MASK16 };
        dir_fat_aux(buffer_dir, root_dir_size as c_uint, flag, dir_list.as_mut_ptr());
        if verbose > 1 {
            dir_aff_log(std::ptr::null(), dir_list.as_ptr());
        }
        let mut walker = rptr(dir_list.as_ptr(), FI_LIST_NEXT);
        while walker != dir_list.as_ptr() as usize {
            let cur = walker as *const u8;
            let mode = r32(cur, FI_MODE);
            let fstatus = r32(cur, FI_STATUS);
            let is_dir = (mode & 0o170000) == 0o040000;
            if is_dir && (fstatus & port::FILE_STATUS_DELETED) == 0 {
                let new_inode = r32(cur, FI_INO) as u64;
                let name = rptr(cur, FI_NAME) as *const c_char;
                if verbose > 1 {
                    log_verbose_fn(16, c"Directory %s used inode=%lu\n".as_ptr(), name, new_inode as usize);
                }
                let mut dir_entries = (sector as usize / 32) as u32;
                while dir_entries <= root_size_max {
                    let start_data = reserved as u64 + fats as u64 * fat_length as u64
                        + ((dir_entries as u64 + (sector as u64 / 32) - 1) / (sector as u64 / 32));
                    let spc = port::calcul_sectors_per_cluster(
                        upart_type,
                        (part_size / sector) - start_data,
                        fat_length,
                        sector as u32,
                    ) as u64;
                    if verbose > 1 {
                        log_verbose_fn(16, c"dir_entries %u, sectors_per_cluster %u\n".as_ptr(), dir_entries, spc as c_uint);
                    }
                    let coff = part_off + (start_data + (new_inode - 2) * spc) * sector;
                    if disk_pread(disk_car, buffer_dir.cast::<c_void>(), sector as usize, coff) == sector as usize {
                        if *buffer_dir == b'.' && is_fat_directory(buffer_dir) != 0 {
                            let cluster = fat_get_cluster_from_entry(buffer_dir) as u64;
                            let cluster_prev = fat_get_cluster_from_entry(buffer_dir.add(0x20)) as u64;
                            if verbose > 1 {
                                log_verbose_fn(16, c"Cluster %lu, directory .. found link to %lu\n".as_ptr(), cluster as usize, cluster_prev as usize);
                            }
                            if cluster_prev == 0 && cluster == new_inode {
                                libc_free(buffer_dir.cast::<c_void>());
                                delete_list_file(dir_list.as_mut_ptr());
                                return (((dir_entries + (sector as u32 / 32) - 1) / (sector as u32 / 32)) * (sector as u32 / 32)) as c_int;
                            }
                        }
                    }
                    dir_entries += (sector as u32 / 32);
                }
            }
            walker = rptr(cur, FI_LIST_NEXT);
        }
        log_warning(64, c"No directory found\n".as_ptr());
        libc_free(buffer_dir.cast::<c_void>());
        delete_list_file(dir_list.as_mut_ptr());
        root_size_max as c_int
    }
}
unsafe fn fat32_dump_impl(upart_type: c_int, orgboot: *const u8, newboot: *const u8, current_cmd: *mut *mut c_char, sector: u64) {
    // SAFETY: contrato C (fat32_dump estatica, sin ncurses).
    unsafe {
        log_info(8, c"     Rebuild Boot sector           Boot sector\n".as_ptr());
        let len = if upart_type == port::UP_FAT32 { (3 * sector) as c_uint } else { 512 };
        dump2_log(newboot.cast::<c_void>(), orgboot.cast::<c_void>(), len);
        let _ = current_cmd;
        // *current_cmd==NULL sin ncurses: nada mas.
    }
}
unsafe fn menu_write_impl(
    disk_car: *mut Disk,
    partition_: *mut Partition,
    verbose: c_int,
    upart_type: c_int,
    orgboot: *const u8,
    newboot: *const u8,
    error: c_int,
    current_cmd: *mut *mut c_char,
) {
    // SAFETY: contrato C (menu_write_fat_boot_sector estatica, sin ncurses).
    unsafe {
        let sector = sector_size_of(disk_car as *const u8);
        let mut options: &'static str = "DLQ";
        let mut do_write: c_int = 0;
        let mut do_exit: c_int = 0;
        let mut no_confirm: c_int = 0;
        loop {
            do_exit = 0;
            if memcmp(newboot.cast::<c_void>(), orgboot.cast::<c_void>(), 512) != 0 {
                if error != 0 {
                    log_error(128, c"Warning: Extrapolated boot sector have incorrect values.\n".as_ptr());
                }
                options = "DLWQ";
            }
            let mut command: c_int;
            if !current_cmd.is_null() && !(*current_cmd).is_null() {
                command = b'Q' as c_int;
                skip_comma_in_command(current_cmd);
                if check_command(current_cmd, c"list".as_ptr(), 4) == 0 {
                    command = b'L' as c_int;
                } else if check_command(current_cmd, c"dump".as_ptr(), 4) == 0 {
                    command = b'D' as c_int;
                } else if check_command(current_cmd, c"noconfirm".as_ptr(), 9) == 0 {
                    command = 0;
                    no_confirm = 1;
                } else if check_command(current_cmd, c"write".as_ptr(), 5) == 0 {
                    command = b'W' as c_int;
                }
            } else {
                command = 0;
            }
            match command as u8 {
                b'w' | b'W' => {
                    if options.as_bytes().contains(&b'W') {
                        do_write = 1;
                    }
                }
                b'd' | b'D' => {
                    if options.as_bytes().contains(&b'D') {
                        fat32_dump_impl(upart_type, orgboot, newboot, current_cmd, sector);
                    }
                }
                b'l' | b'L' => {
                    let old_upart = r32(partition_ as *const u8, PART_UPART) as i32;
                    w32(partition_ as *mut u8, PART_UPART, upart_type as u32);
                    let poff = r64(partition_ as *const u8, PART_OFFSET);
                    io_redir_add_redir(disk_car, poff, (3 * sector) as c_uint, 0, newboot.cast::<c_void>());
                    dir_partition(disk_car, partition_, verbose, 0, current_cmd);
                    io_redir_del_redir(disk_car, poff);
                    w32(partition_ as *mut u8, PART_UPART, old_upart as u32);
                }
                b'q' | b'Q' => {
                    do_exit = 1;
                }
                _ => {}
            }
            if do_write != 0 || do_exit != 0 {
                break;
            }
        }
        if do_write != 0 && no_confirm != 0 {
            let mut err: c_int = 0;
            log_info(8, c"Write new boot!\n".as_ptr());
            w64(partition_ as *mut u8, PART_SBOFF, 0);
            let poff = r64(partition_ as *const u8, PART_OFFSET);
            if upart_type == port::UP_FAT32 {
                let backup_boot = r16(newboot, FB_BACKUPBOOT) as u64;
                if disk_pwrite(disk_car, newboot.cast::<c_void>(), (3 * sector) as usize, poff) != (3 * sector) as usize
                    || disk_pwrite(disk_car, newboot.cast::<c_void>(), (3 * sector) as usize, poff + backup_boot * sector) != (3 * sector) as usize
                {
                    err = 1;
                }
            } else if disk_pwrite(disk_car, newboot.cast::<c_void>(), 512, poff) != 512 {
                err = 1;
            }
            disk_sync(disk_car);
            if err == 1 {
                display_message(c"Write error: Can't write new FAT boot sector\n".as_ptr());
            }
        } else {
            log_info(8, c"Don't write new boot!\n".as_ptr());
        }
    }
}
unsafe fn create_fat_boot_sector_impl(
    disk_car: *mut Disk,
    partition_: *mut Partition,
    reserved: c_uint,
    verbose: c_int,
    dir_entries: c_uint,
    root_cluster: u64,
    sectors_per_cluster: c_uint,
    fat_length: c_uint,
    upart_type: c_int,
    fats: c_uint,
    current_cmd: *mut *mut c_char,
) {
    // SAFETY: contrato C (create_fat_boot_sector estatica).
    unsafe {
        let sector = sector_size_of(disk_car as *const u8);
        let sph = r32u(disk_car as *const u8, DISK_GEOM_SPH);
        let hpc = r32u(disk_car as *const u8, DISK_GEOM_HPC);
        let orgboot = malloc((3 * sector) as usize) as *mut u8;
        let newboot = malloc((3 * sector) as usize) as *mut u8;
        let part_off = r64(partition_ as *const u8, PART_OFFSET);
        if disk_pread(disk_car, orgboot.cast::<c_void>(), (3 * sector) as usize, part_off) != (3 * sector) as usize {
            log_error(128, c"create_fat_boot_sector: Can't read old boot sector\n".as_ptr());
            memset(orgboot.cast::<c_void>(), 0, (3 * sector) as usize);
        }
        memcpy(newboot.cast::<c_void>(), orgboot.cast::<c_void>(), (3 * sector) as usize);
        let needs_code = (3 * sector) >= 512
            && (r16(newboot, FB_MARKER) != 0xAA55
                || !((*newboot == 0xEB && *newboot.add(2) == 0x90) || *newboot == 0xE9));
        if needs_code {
            write_boot_code_aux(newboot);
        }
        *newboot.add(FB_SECTOR_SIZE) = (sector & 0xFF) as u8;
        *newboot.add(FB_SECTOR_SIZE + 1) = ((sector >> 8) & 0xFF) as u8;
        *newboot.add(FB_FATS) = fats as u8;
        w16(newboot, FB_TRACK, sph as u16);
        w16(newboot, FB_HEADS, hpc as u16);
        w16(newboot, FB_MARKER, 0xAA55);
        if !((*newboot == 0xEB && *newboot.add(2) == 0x90) || *newboot == 0xE9) {
            *newboot = 0xEB;
            *newboot.add(2) = 0x90;
        }
        let sysid = newboot.add(FB_SYSID);
        if memcmp(sysid.cast::<c_void>(), c"MSDOS5.0".as_ptr().cast::<c_void>(), 8) != 0
            && memcmp(sysid.cast::<c_void>(), c"MSWIN4.0".as_ptr().cast::<c_void>(), 8) != 0
            && memcmp(sysid.cast::<c_void>(), c"MSWIN4.1".as_ptr().cast::<c_void>(), 8) != 0
        {
            memcpy(sysid.cast::<c_void>(), c"MSWIN4.1".as_ptr().cast::<c_void>(), 8);
        }
        w32(newboot, FB_HIDDEN, (r64(partition_ as *const u8, PART_OFFSET) / sector) as u32);
        *newboot.add(FB_SPC) = sectors_per_cluster as u8;
        w16(newboot, FB_RESERVED, reserved as u16);
        let part_sectors = r64(partition_ as *const u8, PART_SIZE) / sector;
        let mut error: c_int = 0;
        let mut part_size_calc: u64 = 0;
        let res16 = r16(newboot, FB_RESERVED) as u64;
        match upart_type {
            port::UP_FAT12 => {
                part_size_calc = res16 + fats as u64 * fat_length as u64 + dir_entries as u64 * 32 / sector
                    + sectors_per_cluster as u64 * (fat_length as u64 * sector * 2 / 3 - 2);
            }
            port::UP_FAT16 => {
                part_size_calc = res16 + fats as u64 * fat_length as u64 + dir_entries as u64 * 32 / sector
                    + sectors_per_cluster as u64 * (fat_length as u64 * (sector / 2) - 2);
            }
            port::UP_FAT32 => {
                part_size_calc = res16 + fats as u64 * fat_length as u64
                    + sectors_per_cluster as u64 * (fat_length as u64 * (sector / 4) - 2);
            }
            _ => {
                log_critical(512, c"create_fat_boot_sector: severe error\n".as_ptr());
                log_close();
                exit(1);
            }
        }
        if part_size_calc > part_sectors {
            part_size_calc = part_sectors;
        }
        if part_size_calc > 0xFFFF {
            w16(newboot, FB_SECTORS, 0);
            w16(newboot, FB_SECTORS + 1, 0);
            w32(newboot, FB_TOTAL, part_size_calc as u32);
        } else {
            *newboot.add(FB_SECTORS + 1) = (part_size_calc >> 8) as u8;
            *newboot.add(FB_SECTORS) = part_size_calc as u8;
            w32(newboot, FB_TOTAL, 0);
        }
        match upart_type {
            port::UP_FAT12 => {
                *newboot.add(FB_MEDIA) = 0xF0;
                if fat_length == 0 || dir_entries == 0 {
                    error = 1;
                }
                let drv = *newboot.add(36);
                if drv < 0x80 || drv > 0x88 {
                    *newboot.add(36) = 0x80;
                    *newboot.add(37) = 0;
                    *newboot.add(38) = 0x29;
                }
                if memcmp(newboot.add(port::FAT_NAME2).cast::<c_void>(), c"FAT32".as_ptr().cast::<c_void>(), 5) == 0 {
                    memcpy(newboot.add(port::FAT_NAME2).cast::<c_void>(), c"        ".as_ptr().cast::<c_void>(), 8);
                }
                memcpy(newboot.add(port::FAT_NAME1).cast::<c_void>(), c"FAT12   ".as_ptr().cast::<c_void>(), 8);
                w16(newboot, FB_FATLEN, fat_length as u16);
                *newboot.add(FB_DIRENT + 1) = (dir_entries >> 8) as u8;
                *newboot.add(FB_DIRENT) = dir_entries as u8;
                if check_VFAT_volume_name(newboot.add(port::FAT1X_PART_NAME) as *const c_char, 11) != 0 {
                    *newboot.add(port::FAT1X_PART_NAME) = 0;
                }
            }
            port::UP_FAT16 => {
                *newboot.add(FB_MEDIA) = 0xF8;
                if fat_length == 0 || dir_entries == 0 {
                    error = 1;
                }
                let drv = *newboot.add(36);
                if drv < 0x80 || drv > 0x88 {
                    *newboot.add(36) = 0x80;
                    *newboot.add(37) = 0;
                    *newboot.add(38) = 0x29;
                }
                if memcmp(newboot.add(port::FAT_NAME2).cast::<c_void>(), c"FAT32".as_ptr().cast::<c_void>(), 5) == 0 {
                    memcpy(newboot.add(port::FAT_NAME2).cast::<c_void>(), c"        ".as_ptr().cast::<c_void>(), 8);
                }
                memcpy(newboot.add(port::FAT_NAME1).cast::<c_void>(), c"FAT16   ".as_ptr().cast::<c_void>(), 8);
                w16(newboot, FB_FATLEN, fat_length as u16);
                *newboot.add(FB_DIRENT + 1) = (dir_entries >> 8) as u8;
                *newboot.add(FB_DIRENT) = dir_entries as u8;
                if check_VFAT_volume_name(newboot.add(port::FAT1X_PART_NAME) as *const c_char, 11) != 0 {
                    *newboot.add(port::FAT1X_PART_NAME) = 0;
                }
            }
            port::UP_FAT32 => {
                *newboot.add(FB_MEDIA) = 0xF8;
                if fat_length == 0 || root_cluster == 0 {
                    error = 1;
                }
                w16(newboot, FB_FATLEN, 0);
                *newboot.add(FB_DIRENT) = 0;
                *newboot.add(FB_DIRENT + 1) = 0;
                w32(newboot, FB_FAT32LEN, fat_length);
                w16(newboot, FB_FLAGS, 0);
                *newboot.add(FB_VERSION) = 0;
                *newboot.add(FB_VERSION + 1) = 0;
                w32(newboot, FB_ROOTCLUSTER, root_cluster as u32);
                w16(newboot, FB_INFOSEC, 1);
                w16(newboot, FB_BACKUPBOOT, 6);
                memset(newboot.add(FB_BPB_RESERVED).cast::<c_void>(), 0, 12);
                let drv = *newboot.add(FB_DRVNUM);
                if drv < 0x80 || drv > 0x87 {
                    *newboot.add(FB_DRVNUM) = 0x80;
                }
                *newboot.add(FB_RESERVED1) = 0;
                *newboot.add(FB_BOOTSIG) = 0x29;
                if memcmp(newboot.add(port::FAT_NAME1).cast::<c_void>(), c"FAT12".as_ptr().cast::<c_void>(), 5) == 0
                    || memcmp(newboot.add(port::FAT_NAME1).cast::<c_void>(), c"FAT16".as_ptr().cast::<c_void>(), 5) == 0
                {
                    memcpy(newboot.add(port::FAT_NAME1).cast::<c_void>(), c"        ".as_ptr().cast::<c_void>(), 8);
                }
                memcpy(newboot.add(82).cast::<c_void>(), c"FAT32   ".as_ptr().cast::<c_void>(), 8);
                *newboot.add(0x1FC) = 0;
                *newboot.add(0x1FD) = 0;
                memset(newboot.add(sector as usize).cast::<c_void>(), 0, (2 * sector) as usize);
                *newboot.add(sector as usize) = b'R';
                *newboot.add(sector as usize + 1) = b'R';
                *newboot.add(sector as usize + 2) = b'a';
                *newboot.add(sector as usize + 3) = b'A';
                *newboot.add(sector as usize + 0x1E4) = b'r';
                *newboot.add(sector as usize + 0x1E5) = b'r';
                *newboot.add(sector as usize + 0x1E6) = b'A';
                *newboot.add(sector as usize + 0x1E7) = b'a';
                for k in 0..8 {
                    *newboot.add(sector as usize + 0x1E8 + k) = 0xFF;
                }
                *newboot.add(sector as usize + 0x1FC) = 0;
                *newboot.add(sector as usize + 0x1FD) = 0;
                *newboot.add(sector as usize + 0x1FE) = 0x55;
                *newboot.add(sector as usize + 0x1FF) = 0xAA;
                *newboot.add(2 * sector as usize + 0x1FC) = 0;
                *newboot.add(2 * sector as usize + 0x1FD) = 0;
                *newboot.add(2 * sector as usize + 0x1FE) = 0x55;
                *newboot.add(2 * sector as usize + 0x1FF) = 0xAA;
                if check_VFAT_volume_name(newboot.add(port::FAT32_PART_NAME) as *const c_char, 11) != 0 {
                    *newboot.add(port::FAT32_PART_NAME) = 0;
                }
            }
            _ => {
                log_critical(512, c"create_fat_boot_sector: severe error\n".as_ptr());
                log_close();
                exit(1);
            }
        }
        if memcmp(newboot.cast::<c_void>(), orgboot.cast::<c_void>(), 512) != 0 {
            log_warning(64, c"             New / Current boot sector".as_ptr());
            log_fat2_info(newboot.cast::<c_void>(), orgboot.cast::<c_void>(), upart_type, sector as c_uint);
            log_warning(64, c"Extrapolated boot sector and current boot sector are different.\n".as_ptr());
        } else {
            log_info(8, c"Extrapolated boot sector and current boot sector are identical.\n".as_ptr());
        }
        menu_write_impl(disk_car, partition_, verbose, upart_type, orgboot, newboot, error, current_cmd);
        libc_free(orgboot.cast::<c_void>());
        libc_free(newboot.cast::<c_void>());
    }
}
unsafe fn fat_find_fat_start_impl(
    buffer: *const u8,
    p_fat12: c_int,
    p_fat16: c_int,
    p_fat32: c_int,
    fat_offset: *mut u64,
    sector_size: u32,
) -> c_uint {
    // SAFETY: contrato C (fat_find_fat_start estatica).
    unsafe {
        // info_offset_t { unsigned long offset; unsigned int nbr; unsigned int fat_type; }
        let info = malloc(sector_size as usize * 24) as *mut u8;
        let mut nbr_offset: u32 = 0;
        let mut have_sig: c_int = 0;
        let ss = sector_size as u64;
        let get_off = |inf: *const u8, idx: usize| -> u64 { r64(inf.add(idx * 24), 0) };
        let get_nbr = |inf: *const u8, idx: usize| -> u32 { r32(inf.add(idx * 24), 8) };
        let get_typ = |inf: *const u8, idx: usize| -> u32 { r32(inf.add(idx * 24), 12) };
        let bump = |inf: *mut u8, idx: usize, off: u64, typ: u32, nbr_offset: &mut u32| {
            for j in 0..*nbr_offset as usize {
                if get_off(inf, j) == off && get_typ(inf, j) == typ {
                    let cur = get_nbr(inf, j) + 1;
                    w32(inf.add(j * 24), 8, cur);
                    return;
                }
            }
            w64(inf.add((*nbr_offset as usize) * 24), 0, off);
            w32(inf.add((*nbr_offset as usize) * 24), 8, 1);
            w32(inf.add((*nbr_offset as usize) * 24), 12, typ);
            *nbr_offset += 1;
        };
        if p_fat12 != 0 {
            for &phase in &[0usize, 1usize, 2usize] {
                let (mut high, mut low, mut i): (usize, usize, usize) = match phase {
                    0 => (0, 0, 0),
                    1 => (1, 0, 1),
                    _ => (0, 1, 1),
                };
                while high < (sector_size as usize - 1) {
                    let cluster: u64 = if low == 0 {
                        (((*buffer.add(high + 1) & 0x0F) as u64) << 8) | *buffer.add(high) as u64
                    } else {
                        ((*buffer.add(high + 1) as u64) << 4) | (((*buffer.add(high) & 0xF0) as u64) >> 4)
                    };
                    let rem = match phase {
                        0 => (((cluster as i64 - i as i64 - 1) * 3) % (2 * ss as i64)) as i64,
                        1 => (((cluster as i64 - i as i64 - 1) * 3 + 1) % (2 * ss as i64)) as i64,
                        _ => (((cluster as i64 - i as i64 - 1) * 3 + 2) % (2 * ss as i64)) as i64,
                    };
                    if cluster != 0 && (cluster & 0x0FF8) != 0x0FF8 && rem == 0 {
                        let offv = match phase {
                            0 => (((cluster as i64 - i as i64 - 1) * 3) / (2 * ss as i64)) as u64,
                            1 => ((((cluster as i64 - i as i64 - 1) * 3) + 1) / (2 * ss as i64)) as u64,
                            _ => ((((cluster as i64 - i as i64 - 1) * 3) + 2) / (2 * ss as i64)) as u64,
                        };
                        bump(info, 0, offv, 12, &mut nbr_offset);
                    }
                    if low == 0 {
                        low = 1;
                    } else {
                        high += 1;
                        low = 0;
                    }
                    high += 1;
                    i += 1;
                }
            }
            if (*buffer == 0xF0 || *buffer >= 0xF8) && *buffer.add(1) == 0xFF {
                bump(info, 0, 0, 12, &mut nbr_offset);
                have_sig = 1;
            }
        }
        if p_fat16 != 0 {
            let mut err = false;
            for i in 0..(sector_size as usize / 2) {
                let cluster = r16(buffer, i * 2) as u64;
                if cluster == 1 {
                    err = true;
                }
                if !err && cluster != 0 && (cluster & 0x0FFF8) != 0x0FFF8 {
                    for j in (i + 1)..(sector_size as usize / 2) {
                        if cluster == r16(buffer, j * 2) as u64 {
                            err = true;
                            break;
                        }
                    }
                }
                if err {
                    break;
                }
            }
            if !err {
                for i in 0..(sector_size as usize / 2) {
                    let cluster = r16(buffer, i * 2) as u64;
                    if cluster != 0
                        && (cluster & 0x0FFF8) != 0x0FFF8
                        && ((cluster as i64 - i as i64 - 1) % (ss as i64 / 2)) == 0
                    {
                        let offv = ((cluster as i64 - i as i64 - 1) / (ss as i64 / 2)) as u64;
                        bump(info, 0, offv, 16, &mut nbr_offset);
                    }
                }
            }
            if (*buffer == 0xF0 || *buffer >= 0xF8)
                && *buffer.add(1) == 0xFF
                && *buffer.add(2) == 0xFF
                && (*buffer.add(3) & 0xF7) == 0xF7
            {
                bump(info, 0, 0, 16, &mut nbr_offset);
                have_sig = 1;
            }
        }
        if p_fat32 != 0 {
            let mut err = false;
            for i in 0..(sector_size as usize / 4) {
                let cluster = (r32(buffer, i * 4) & 0x0FFF_FFFF) as u64;
                if cluster == 1 {
                    err = true;
                }
                if !err && cluster != 0 && (cluster & 0x0FFF_FFF8) != 0x0FFF_FFF8 {
                    for j in (i + 1)..(sector_size as usize / 4) {
                        if cluster == (r32(buffer, j * 4) & 0x0FFF_FFFF) as u64 {
                            err = true;
                            break;
                        }
                    }
                }
                if err {
                    break;
                }
            }
            if !err {
                for i in 0..(sector_size as usize / 4) {
                    let cluster = (r32(buffer, i * 4) & 0x0FFF_FFFF) as u64;
                    if cluster != 0
                        && (cluster & 0x0FFF_FFF8) != 0x0FFF_FFF8
                        && ((cluster as i64 - i as i64 - 1) % (ss as i64 / 4)) == 0
                    {
                        let offv = ((cluster as i64 - i as i64 - 1) / (ss as i64 / 4)) as u64;
                        bump(info, 0, offv, 32, &mut nbr_offset);
                    }
                }
            }
            if (*buffer == 0xF0 || *buffer >= 0xF8)
                && *buffer.add(1) == 0xFF
                && *buffer.add(2) == 0xFF
                && (*buffer.add(3) == 0x0F || *buffer.add(3) == 0xFF)
                && *buffer.add(4) == 0xFF
                && *buffer.add(5) == 0xFF
                && *buffer.add(6) == 0xFF
            {
                bump(info, 0, 0, 32, &mut nbr_offset);
                have_sig = 1;
            }
        }
        unsafe {
            if nbr_offset > 0 {
                let mut best_j: usize = 0;
                for j in 1..nbr_offset as usize {
                    if get_nbr(info, j) > get_nbr(info, best_j) {
                        best_j = j;
                    }
                }
                if get_nbr(info, best_j) > 10 || have_sig > 0 {
                    *fat_offset = get_off(info, best_j);
                    let res = get_typ(info, best_j);
                    libc_free(info.cast::<c_void>());
                    return res;
                }
            }
            libc_free(info.cast::<c_void>());
        }
        0
    }
}
unsafe fn fat_find_type_impl(
    disk_car: *mut Disk,
    partition_: *const Partition,
    max_offset: u64,
    p_fat12: c_int,
    p_fat16: c_int,
    p_fat32: c_int,
    verbose: c_int,
    _dump_ind: c_int,
    nbr_offset: *mut c_uint,
    info_offset: *mut u8,
    max_nbr_offset: c_uint,
) -> c_int {
    // SAFETY: contrato C (fat_find_type estatica, sin ncurses).
    unsafe {
        let sector = sector_size_of(disk_car as *const u8);
        let part_off = r64(partition_ as *const u8, PART_OFFSET);
        let buffer = malloc(sector as usize) as *mut u8;
        if verbose > 0 {
            log_trace_fn(
                2,
                c"fat_find_type(max_offset=%lu, p_fat12=%d, p_fat16=%d, p_fat32=%d, debug=%d, dump_ind=%d)\n".as_ptr(),
                (max_offset / sector) as usize,
                p_fat12,
                p_fat16,
                p_fat32,
                verbose,
                _dump_ind,
            );
        }
        let mut offset = sector;
        while offset < max_offset {
            if disk_pread(disk_car, buffer.cast::<c_void>(), sector as usize, part_off + offset) == sector as usize {
                let mut fat_offset: u64 = 0;
                let fat_type = fat_find_fat_start_impl(buffer, p_fat12, p_fat16, p_fat32, &mut fat_offset, sector as u32);
                let cur_sector = offset / sector;
                if fat_type != 0 && fat_offset <= cur_sector {
                    let want_off = cur_sector - fat_offset;
                    let mut j: usize = 0;
                    while j < *nbr_offset as usize {
                        let e = info_offset.add(j * 24);
                        if r64(e, 0) == want_off && r32(e, 12) == fat_type {
                            break;
                        }
                        j += 1;
                    }
                    if j < *nbr_offset as usize {
                        let cur = r32(info_offset.add(j * 24), 8) + 1;
                        w32(info_offset.add(j * 24), 8, cur);
                    } else {
                        let mut new_info: usize = 0;
                        if *nbr_offset < max_nbr_offset {
                            new_info = *nbr_offset as usize;
                            *nbr_offset += 1;
                        } else {
                            for jj in 0..max_nbr_offset as usize {
                                if r32(info_offset.add(jj * 24), 8) <= r32(info_offset.add(new_info * 24), 8) {
                                    new_info = jj;
                                }
                            }
                        }
                        w64(info_offset.add(new_info * 24), 0, want_off);
                        w32(info_offset.add(new_info * 24), 8, 1);
                        w32(info_offset.add(new_info * 24), 12, fat_type);
                    }
                    if verbose > 1 {
                        log_info(
                            8,
                            c"fat_find_fat_start FAT%u at %lu:%lu\n".as_ptr(),
                            fat_type,
                            (cur_sector - fat_offset) as usize,
                            cur_sector as usize,
                        );
                    }
                }
            }
            offset += sector;
        }
        libc_free(buffer.cast::<c_void>());
        0
    }
}
#[allow(clippy::too_many_arguments)]
unsafe fn fat_find_info_impl(
    disk_car: *mut Disk,
    reserved: *mut c_uint,
    fat_length_out: *mut c_uint,
    partition_: *const Partition,
    max_offset: u64,
    p_fat12: c_int,
    p_fat16: c_int,
    p_fat32: c_int,
    verbose: c_int,
    dump_ind: c_int,
    expert: c_uint,
    fats: *mut c_uint,
) -> c_int {
    // SAFETY: contrato C (fat_find_info estatica, sin ncurses).
    unsafe {
        let sector = sector_size_of(disk_car as *const u8);
        let part_off = r64(partition_ as *const u8, PART_OFFSET);
        let mut info_offset = [0u8; 0x400 * 24];
        let mut nbr_offset: c_uint = 0;
        fat_find_type_impl(
            disk_car,
            partition_,
            max_offset,
            p_fat12,
            p_fat16,
            p_fat32,
            verbose,
            dump_ind,
            &mut nbr_offset,
            info_offset.as_mut_ptr(),
            0x400,
        );
        for i in 0..nbr_offset as usize {
            let e = info_offset.as_ptr().add(i * 24);
            let offv = r64(e, 0);
            let end = part_off + offv * sector;
            log_info(
                8,
                c"FAT%u at %lu(%u/%u/%u), nbr=%u\n".as_ptr(),
                r32(e, 12),
                offv as usize,
                offset2cylinder(disk_car, end),
                offset2head(disk_car, end),
                offset2sector(disk_car, end),
                r32(e, 8),
            );
        }
        let mut upart_type: c_int = port::UP_UNK;
        if nbr_offset == 0 {
            *fat_length_out = 0;
        } else {
            let mut offset_for_max_nbr: usize = 0;
            let mut fat_found: c_uint = 0;
            let mut first_fat: usize = 0;
            let mut second_fat: usize = 0;
            for i in 0..nbr_offset as usize {
                let e = info_offset.as_ptr().add(i * 24);
                if i < 3 || r64(e, 0) <= 33 {
                    if r32(e, 8) > r32(info_offset.as_ptr().add(offset_for_max_nbr * 24), 8) {
                        offset_for_max_nbr = i;
                    }
                }
            }
            let best_type = r32(info_offset.as_ptr().add(offset_for_max_nbr * 24), 12) as i32;
            upart_type = match best_type {
                12 => port::UP_FAT12,
                16 => port::UP_FAT16,
                32 => port::UP_FAT32,
                _ => port::UP_UNK,
            };
            let best_nbr = r32(info_offset.as_ptr().add(offset_for_max_nbr * 24), 8);
            for i in 0..nbr_offset as usize {
                let e = info_offset.as_ptr().add(i * 24);
                if r32(e, 12) as i32 == best_type {
                    if fat_found == 0 && r32(e, 8) >= (best_nbr + 2 - 1) / 2 {
                        first_fat = i;
                        fat_found += 1;
                    } else if fat_found == 1 {
                        let fnbr = r32(info_offset.as_ptr().add(first_fat * 24), 8);
                        if r32(e, 8) >= (fnbr + 2 - 1) / 2 {
                            second_fat = i;
                            fat_found += 1;
                        }
                    }
                }
            }
            if fat_found == 1 {
                for i in (first_fat + 1)..nbr_offset as usize {
                    let e = info_offset.as_ptr().add(i * 24);
                    if r32(e, 12) as i32 == best_type {
                        second_fat = i;
                        fat_found += 1;
                        break;
                    }
                }
            }
            if fat_found == 1 {
                match upart_type {
                    port::UP_FAT12 | port::UP_FAT16 => {
                        *reserved = 1;
                        let foff = r64(info_offset.as_ptr().add(first_fat * 24), 0);
                        if foff > *reserved as u64 {
                            *fat_length_out = (foff - *reserved as u64) as c_uint;
                        } else {
                            *fat_length_out = 0;
                        }
                    }
                    port::UP_FAT32 => {
                        let foff = r64(info_offset.as_ptr().add(first_fat * 24), 0);
                        if foff == 32 || foff == 33 {
                            *reserved = foff as c_uint;
                        }
                        *fat_length_out = 0;
                    }
                    _ => {
                        log_critical(512, c"fat_find_info: severe error\n".as_ptr());
                        return port::UP_UNK;
                    }
                }
            } else {
                match upart_type {
                    port::UP_FAT12 | port::UP_FAT16 => {
                        *reserved = r64(info_offset.as_ptr().add(first_fat * 24), 0) as c_uint;
                        *fat_length_out = (r64(info_offset.as_ptr().add(second_fat * 24), 0) - *reserved as u64) as c_uint;
                    }
                    port::UP_FAT32 => {
                        *reserved = r64(info_offset.as_ptr().add(first_fat * 24), 0) as c_uint;
                        *fat_length_out = (r64(info_offset.as_ptr().add(second_fat * 24), 0) - *reserved as u64) as c_uint;
                        if !(*reserved == 32 || *reserved == 33 || comp_FAT(disk_car, partition_, *fat_length_out as u64, *reserved as u64) == 0) {
                            *reserved = 0;
                            *fat_length_out = 0;
                        }
                    }
                    _ => {
                        log_critical(512, c"fat_find_info: severe error\n".as_ptr());
                        return port::UP_UNK;
                    }
                }
            }
            if verbose > 0 {
                log_info(
                    8,
                    c"first_fat %lu, second_fat %lu\n".as_ptr(),
                    r64(info_offset.as_ptr().add(first_fat * 24), 0) as usize,
                    r64(info_offset.as_ptr().add(second_fat * 24), 0) as usize,
                );
            }
        }
        // Sin ncurses el experto no interfiere (select_fat_info es ncurses).
        let _ = expert;
        let _ = fats;
        upart_type
    }
}
/// `rebuild_FAT_BS` (`src/fat_adv.c`, sin ncurses).
/// # Safety (C ABI): disk/partition/current_cmd validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rebuild_fat_bs_impl(
    disk_car: *mut Disk,
    partition_: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
    expert: c_uint,
    current_cmd: *mut *mut c_char,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let sector = sector_size_of(disk_car as *const u8);
        let part_size = r64(partition_ as *const u8, PART_SIZE);
        let mut fat_length: c_uint = 0;
        let mut sectors_per_cluster: c_uint = 0;
        let mut reserved: c_uint = 0;
        let mut dir_entries: c_uint = 0;
        let mut fats: c_uint = 2;
        let (p_fat12, p_fat16, p_fat32): (c_int, c_int, c_int);
        if part_size > (2u64 * 1024 + 1) * 1024 * 1024 {
            p_fat32 = 1;
            p_fat16 = 0;
            p_fat12 = 0;
        } else if part_size >= (1u64 + 2 * 13 + 32768 + 63) * 512 {
            p_fat32 = 1;
            p_fat16 = 1;
            p_fat12 = 0;
        } else {
            p_fat32 = 0;
            p_fat16 = 1;
            p_fat12 = 1;
        }
        if verbose != 0 {
            log_info(8, c"\n".as_ptr());
            log_partition(disk_car, partition_);
            log_info(8, c"rebuild_FAT_BS p_fat12 %d, p_fat16 %d, p_fat32 %d\n".as_ptr(), p_fat12, p_fat16, p_fat32);
        }
        let max_offset: u64;
        {
            let mut sectors_per_cluster_min = sector;
            let fat_length_max_raw: u64;
            if p_fat32 != 0 {
                fat_length_max_raw = part_size / sectors_per_cluster_min * 4;
            } else if p_fat16 != 0 {
                while part_size / sectors_per_cluster_min > (1 << 16) {
                    sectors_per_cluster_min *= 2;
                }
                fat_length_max_raw = part_size / sectors_per_cluster_min * 2;
            } else {
                while part_size / sectors_per_cluster_min > (1 << 12) {
                    sectors_per_cluster_min *= 2;
                }
                fat_length_max_raw = part_size / sectors_per_cluster_min * 3 / 2;
            }
            let fat_length_max = fat_length_max_raw / sector * sector;
            if verbose > 1 {
                log_verbose_fn(16, c"sectors_per_cluster_min %u sectors\n".as_ptr(), (sectors_per_cluster_min / sector) as c_uint);
                log_verbose_fn(16, c"fat_length_max %lu sectors\n".as_ptr(), (fat_length_max / sector) as usize);
            }
            max_offset = fat_length_max + 64 * sector;
        }
        let mut upart_type = fat_find_info_impl(
            disk_car, &mut reserved, &mut fat_length, partition_, max_offset,
            p_fat12, p_fat16, p_fat32, verbose, dump_ind, expert, &mut fats,
        );
        if verbose > 0 {
            match upart_type {
                port::UP_FAT12 => { log_info(8, c"FAT : 12".as_ptr()); }
                port::UP_FAT16 => { log_info(8, c"FAT : 16".as_ptr()); }
                port::UP_FAT32 => { log_info(8, c"FAT : 32".as_ptr()); }
                _ => { log_info(8, c"No FAT found".as_ptr()); }
            }
            log_info(8, c", reserved=%u, fat_length=%u\n".as_ptr(), reserved, fat_length);
        }
        if (upart_type != port::UP_FAT12 && upart_type != port::UP_FAT16 && upart_type != port::UP_FAT32)
            || fat_length == 0 || reserved == 0
        {
            let mut start_data: u64 = 0;
            if find_sectors_per_cluster(disk_car, partition_, verbose, dump_ind, &mut sectors_per_cluster, &mut start_data, upart_type) == 0 {
                display_message(c"Can't find cluster size\n".as_ptr());
                return 0;
            }
            if sectors_per_cluster == 0 || part_size / sector <= start_data {
                display_message(c"Can't find cluster size\n".as_ptr());
                return 0;
            }
            upart_type = no_of_cluster2part_type((part_size / sector - start_data) / sectors_per_cluster as u64);
            match upart_type {
                port::UP_FAT12 => { log_info(8, c"FAT : 12\n".as_ptr()); }
                port::UP_FAT16 => { log_info(8, c"FAT : 16\n".as_ptr()); }
                port::UP_FAT32 => { log_info(8, c"FAT : 32\n".as_ptr()); }
                _ => {}
            }
            match upart_type {
                port::UP_FAT12 | port::UP_FAT16 => {
                    reserved = 1;
                    dir_entries = find_dir_entries_impl(disk_car, partition_, (start_data - 1) as c_uint, verbose) as c_uint;
                    match dir_entries {
                        0 => {
                            log_warning(64, c"dir_entries not found, should be 512\n".as_ptr());
                            dir_entries = 512;
                        }
                        512 => {
                            if verbose != 0 {
                                log_info(8, c"dir_entries: %u\n".as_ptr(), dir_entries);
                            }
                        }
                        _ => {
                            log_warning(64, c"dir_entries: %u (unusual value)\n".as_ptr(), dir_entries);
                        }
                    }
                    fat_length = ((start_data - reserved as u64 - ((dir_entries as u64 - 1) / 16 + 1)) / fats as u64) as c_uint;
                }
                port::UP_FAT32 => {
                    if reserved == 0 {
                        reserved = 32;
                        if (start_data & 1) != 0 {
                            reserved += 1;
                        }
                    }
                    fat_length = ((start_data - reserved as u64) / fats as u64) as c_uint;
                }
                _ => {}
            }
            if verbose > 0 {
                log_info(8, c"fat_length %u\n".as_ptr(), fat_length);
            }
        }
        if upart_type != 0 && fat_length > 1 {
            let mut free_cluster_count: c_uint = 0;
            let mut first_free_cluster: c_uint = 0;
            let mut root_cluster: u64 = 0;
            let mut start_data = reserved as u64 + fats as u64 * fat_length as u64;
            if upart_type == port::UP_FAT12 || upart_type == port::UP_FAT16 {
                let old_dir_entries = dir_entries;
                dir_entries = analyse_dir_entries_impl(disk_car, partition_, start_data as c_uint, verbose) as c_uint;
                log_info(8, c"dir_entries %u\n".as_ptr(), dir_entries);
                dir_entries = analyse_dir_entries2_impl(disk_car, partition_, reserved, fat_length, verbose, dir_entries, upart_type, fats) as c_uint;
                log_info(8, c"dir_entries %u\n".as_ptr(), dir_entries);
                if dir_entries == 0 && old_dir_entries > 0 {
                    fat_length = 0;
                }
                start_data += (dir_entries as u64 + (sector as u64 / 32) - 1) / (sector as u64 / 32);
            }
            if part_size / sector <= start_data {
                log_error(128, c"Error part_size=%lu <= start_data=%lu\n".as_ptr(),
                    (part_size / sector) as usize, start_data as usize);
                return 0;
            }
            let data_size = part_size / sector - start_data;
            {
                let old_spc = sectors_per_cluster;
                sectors_per_cluster = port::calcul_sectors_per_cluster(upart_type, data_size, fat_length, sector as u32) as c_uint;
                if verbose > 0 {
                    log_info(8, c"sectors_per_cluster %u\n".as_ptr(), sectors_per_cluster);
                }
                if sectors_per_cluster == 0 || sectors_per_cluster > 128 {
                    if old_spc > 0 {
                        sectors_per_cluster = old_spc;
                        log_info(8, c"Assumes previous cluster size was good\n".as_ptr());
                    } else {
                        sectors_per_cluster = 0;
                    }
                }
                if expert > 0 {
                    // Sin ncurses no hay ask_number; validacion posterio como en la C.
                    if !matches!(sectors_per_cluster, 1 | 2 | 4 | 8 | 16 | 32 | 64 | 128) {
                        sectors_per_cluster = 0;
                    }
                }
                if sectors_per_cluster == 0 {
                    display_message(c"Can't get cluster size\n".as_ptr());
                    return 0;
                }
            }
            if upart_type == port::UP_FAT32 {
                fat32_free_info(
                    disk_car, partition_, reserved,
                    (data_size / sectors_per_cluster as u64) as c_uint,
                    &mut first_free_cluster, &mut free_cluster_count,
                );
                root_cluster = fat32_find_root_cluster_impl(
                    disk_car, partition_, sectors_per_cluster,
                    data_size / sectors_per_cluster as u64,
                    reserved, fat_length, verbose, expert, first_free_cluster, fats,
                );
                if expert > 0 && verbose > 1 {
                    log_verbose_fn(16, c"root_cluster=%lu (new)\n".as_ptr(), root_cluster as usize);
                }
            }
            create_fat_boot_sector_impl(
                disk_car, partition_, reserved, verbose, dir_entries, root_cluster,
                sectors_per_cluster, fat_length, upart_type, fats, current_cmd,
            );
            if verbose != 0 {
                log_info(8, c"\n".as_ptr());
                log_partition(disk_car, partition_);
            }
        }
        0
    }
}
/// `FAT_init_rootdir` (`src/fat_adv.c`, sin ncurses).
/// # Safety (C ABI): disk/partition/current_cmd validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fat_init_rootdir_impl(
    disk_car: *mut Disk,
    partition_: *mut Partition,
    verbose: c_int,
    current_cmd: *mut *mut c_char,
) -> c_int {
    // SAFETY: contrato C (sin ncurses nunca escribe).
    unsafe {
        let sector = sector_size_of(disk_car as *const u8);
        let upart = r32(partition_ as *const u8, PART_UPART) as i32;
        if upart != port::UP_FAT12 && upart != port::UP_FAT16 {
            return 1;
        }
        if check_FAT(disk_car, partition_, verbose) != 0 {
            display_message(c"Boot sector not valid, can't check FAT.\n".as_ptr());
            return 1;
        }
        let buffer = malloc(sector as usize) as *mut u8;
        let part_off = r64(partition_ as *const u8, PART_OFFSET);
        if disk_pread(disk_car, buffer.cast::<c_void>(), sector as usize, part_off) != sector as usize {
            display_message(c"FAT_init_rootdir: Can't read boot sector\n".as_ptr());
            libc_free(buffer.cast::<c_void>());
            return 1;
        }
        let fat_length16 = r16(buffer, FB_FATLEN) as u64;
        let fat_length = if fat_length16 > 0 { fat_length16 } else { r32(buffer, FB_FAT32LEN) as u64 };
        let fats_n = *buffer.add(FB_FATS) as u64;
        let start_rootdir = r16(buffer, FB_RESERVED) as u64 + fats_n * fat_length;
        let dir_entries_n = get_dir_entries(buffer.cast::<c_void>()) as u64;
        let start_data = start_rootdir + (dir_entries_n * 32 + sector - 1) / sector;
        let mut error: c_int = 0;
        let mut sector_n = start_rootdir;
        while error == 0 && sector_n < start_data {
            if disk_pread(disk_car, buffer.cast::<c_void>(), sector as usize, part_off + sector_n * sector) != sector as usize {
                log_error(128, c"FAT_init_rootdir: read error at sector %lu\n".as_ptr(), sector_n as usize);
            } else {
                let buf = std::slice::from_raw_parts(buffer, sector as usize);
                for i in 0..(sector as usize / 0x20) {
                    if error != 0 {
                        break;
                    }
                    if port::check_fat_dir_entry(&buf[i * 0x20..i * 0x20 + 32], i as u32) == 2 {
                        error = 1;
                    }
                }
            }
            sector_n += 1;
        }
        if error == 0 {
            if !current_cmd.is_null() && !(*current_cmd).is_null() {
                log_info(8, c"TestDisk doesn't seem needed to reset the root directory.\n".as_ptr());
            } else {
                display_message(c"TestDisk doesn't seem needed to reset the root directory.\n".as_ptr());
            }
            libc_free(buffer.cast::<c_void>());
            return 0;
        }
        // Sin ncurses la C no escribe (confirmacion ausente).
        libc_free(buffer.cast::<c_void>());
        0
    }
}
/// `repair_FAT_table` (`src/fat_adv.c`, sin ncurses).
/// # Safety (C ABI): disk/partition/current_cmd validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn repair_fat_table_impl(
    disk_car: *mut Disk,
    partition_: *mut Partition,
    verbose: c_int,
    current_cmd: *mut *mut c_char,
) -> c_int {
    // SAFETY: contrato C (sin ncurses nunca escribe: allow queda NO).
    unsafe {
        if check_FAT(disk_car, partition_, verbose) != 0 {
            display_message(c"Boot sector not valid, can't check FAT.\n".as_ptr());
            return 1;
        }
        let sector = sector_size_of(disk_car as *const u8);
        let part_off = r64(partition_ as *const u8, PART_OFFSET);
        let buffer = malloc(sector as usize) as *mut u8;
        if disk_pread(disk_car, buffer.cast::<c_void>(), sector as usize, part_off) != sector as usize {
            display_message(c"repair_FAT_table: Can't read boot sector\n".as_ptr());
            libc_free(buffer.cast::<c_void>());
            return 1;
        }
        let fat_length16 = r16(buffer, FB_FATLEN) as u64;
        let fat_length = if fat_length16 > 0 { fat_length16 } else { r32(buffer, FB_FAT32LEN) as u64 };
        // La C evalua fat_sectors() dos veces en el ternario (observable).
        let part_size_sectors = if fat_sectors(buffer.cast::<c_void>()) > 0 {
            fat_sectors(buffer.cast::<c_void>()) as u64
        } else {
            r32(buffer, FB_TOTAL) as u64
        };
        let start_fat1 = r16(buffer, FB_RESERVED) as u64;
        let fats = *buffer.add(FB_FATS) as u32;
        let spc = *buffer.add(FB_SPC) as u64;
        if spc == 0 {
            libc_free(buffer.cast::<c_void>());
            return 1;
        }
        let dir_entries_n = get_dir_entries(buffer.cast::<c_void>()) as u64;
        let start_data = start_fat1 + fats as u64 * fat_length + (dir_entries_n * 32 + sector - 1) / sector;
        let no_of_cluster = (part_size_sectors - start_data) / spc;
        let fat32_root = r32(buffer, FB_ROOTCLUSTER);
        log_info(8, c"repair_FAT_table cluster=2..%lu\n".as_ptr(), (no_of_cluster + 1) as usize);
        libc_free(buffer.cast::<c_void>());
        if fats == 0 || fats > 2 {
            return 1;
        }
        let upart = r32(partition_ as *const u8, PART_UPART) as i32;
        let buffer_size = if upart == port::UP_FAT12 { (2 * sector) as usize } else { sector as usize };
        let mut fat_history = [[0u32; 3]; 2];
        let mut allow_write = [0i32; 2]; // 0 ASK, 1 YES, 2 NO
        let mut fat_status = [0i32; 2]; // 0 UNREADABLE, 1 CORRUPTED, 2 OK
        for f in 0..2 {
            fat_status[f] = 2;
            allow_write[f] = 0;
        }
        let mut buffer_fat: [*mut u8; 2] = [std::ptr::null_mut(), std::ptr::null_mut()];
        for f in 0..fats as usize {
            buffer_fat[f] = malloc(buffer_size) as *mut u8;
        }
        let mut rw_size = buffer_size as u32;
        let mut old_offset_s: u32 = 1234;
        let mut fat_mismatch: u32 = 0;
        let mut fat_damaged: c_int = 0;
        let mut cluster: u64 = 2;
        while cluster <= no_of_cluster + 1 {
            let (offset_s, offset_o): (u32, u32);
            if upart == port::UP_FAT32 {
                offset_s = (cluster / (sector / 4)) as u32;
                offset_o = (cluster % (sector / 4)) as u32;
            } else if upart == port::UP_FAT16 {
                offset_s = (cluster / (sector / 2)) as u32;
                offset_o = (cluster % (sector / 2)) as u32;
            } else {
                offset_s = ((cluster + cluster / 2) / sector) as u32;
                offset_o = ((cluster + cluster / 2) % sector) as u32;
                if offset_s as u64 == fat_length - 1 {
                    rw_size = sector as u32;
                }
            }
            if offset_s != old_offset_s {
                // stats + posible reparacion (sin ncurses: allow->NO)
                let mut nbr_unreadable = 0u32;
                let mut nbr_corrupted = 0u32;
                let mut nbr_ok = 0u32;
                let mut good_fat_nbr = 0u32;
                for fat_nbr in 0..fats as usize {
                    match fat_status[fat_nbr] {
                        0 => { nbr_unreadable += 1; fat_history[fat_nbr][0] += 1; }
                        1 => { nbr_corrupted += 1; fat_history[fat_nbr][1] += 1; }
                        _ => { nbr_ok += 1; good_fat_nbr = fat_nbr as u32; fat_history[fat_nbr][2] += 1; }
                    }
                }
                if fat_mismatch != 0 && nbr_ok > 1 {
                    good_fat_nbr = 0;
                    for fat_nbr in 1..fats as usize {
                        if fat_history[fat_nbr][2] > fat_history[good_fat_nbr as usize][2] {
                            good_fat_nbr = fat_nbr as u32;
                        } else if fat_history[fat_nbr][2] == fat_history[good_fat_nbr as usize][2] {
                            let mut fo: u64 = 0;
                            if fat_find_fat_start_impl(
                                buffer_fat[fat_nbr],
                                (upart == port::UP_FAT12) as c_int,
                                (upart == port::UP_FAT16) as c_int,
                                (upart == port::UP_FAT32) as c_int,
                                &mut fo,
                                sector as u32,
                            ) != 0
                            {
                                good_fat_nbr = fat_nbr as u32;
                            }
                        }
                    }
                }
                if verbose > 1 || nbr_ok != fats || fat_mismatch > 0 {
                    log_verbose_fn(
                        16,
                        c"nbr_fat_unreadable %u, nbr_fat_corrupted %u, nbr_fat_ok %u, good_fat_nbr %u, fat_mismatch %u\n".as_ptr(),
                        nbr_unreadable, nbr_corrupted, nbr_ok, good_fat_nbr, fat_mismatch,
                    );
                }
                if fat_mismatch != 0 {
                    fat_damaged = 1;
                    // Sin ncurses: allow_write queda NO (log "doesn't correct").
                    if nbr_ok >= 1 {
                        for fat_nbr in 0..fats as usize {
                            if fat_nbr as u32 != good_fat_nbr && allow_write[fat_nbr] == 0 {
                                if verbose > 2 {
                                    dump_log(buffer_fat[fat_nbr].cast::<c_void>(), rw_size);
                                }
                                allow_write[fat_nbr] = 2;
                                log_info(
                                    8,
                                    c"repair_FAT_table: doesn't correct FAT%u (sector %lu) using FAT%u\n".as_ptr(),
                                    (fat_nbr + 1) as c_uint,
                                    (start_fat1 + fat_length * fat_nbr as u64 + old_offset_s as u64) as usize,
                                    (good_fat_nbr + 1) as c_uint,
                                );
                            }
                        }
                    } else {
                        for fat_nbr in 0..fats as usize {
                            if allow_write[fat_nbr] == 0 {
                                allow_write[fat_nbr] = 2;
                                log_info(
                                    8,
                                    c"repair_FAT_table: doesn't correct FAT%u (sector %lu)\n".as_ptr(),
                                    (fat_nbr + 1) as c_uint,
                                    (start_fat1 + fat_length * fat_nbr as u64 + old_offset_s as u64) as usize,
                                );
                            }
                        }
                    }
                } else if nbr_ok == 0 {
                    fat_damaged = 1;
                    for fat_nbr in 0..fats as usize {
                        if verbose > 2 {
                            dump_log(buffer_fat[fat_nbr].cast::<c_void>(), rw_size);
                        }
                        if allow_write[fat_nbr] == 0 {
                            allow_write[fat_nbr] = 2;
                            log_info(
                                8,
                                c"repair_FAT_table: doesn't correct FAT%u (sector %lu)\n".as_ptr(),
                                (fat_nbr + 1) as c_uint,
                                (start_fat1 + fat_length * fat_nbr as u64 + old_offset_s as u64) as usize,
                            );
                        }
                    }
                }
                // Leer FATs de este sector
                for fat_nbr in 0..fats as usize {
                    fat_status[fat_nbr] = 2;
                    if verbose > 1 {
                        log_info(
                            8,
                            c"repair_FAT_table: read sector %lu (FAT%u)\n".as_ptr(),
                            (start_fat1 + fat_length * fat_nbr as u64 + offset_s as u64) as usize,
                            (fat_nbr + 1) as c_uint,
                        );
                    }
                    let roff = part_off + (start_fat1 + fat_length * fat_nbr as u64 + offset_s as u64) * sector;
                    if disk_pread(disk_car, buffer_fat[fat_nbr].cast::<c_void>(), rw_size as usize, roff) != rw_size as usize {
                        log_error(128, c"repair_FAT_table: read error sector %lu\n".as_ptr(),
                            (start_fat1 + fat_length * fat_nbr as u64 + offset_s as u64) as usize);
                        memset(buffer_fat[fat_nbr].cast::<c_void>(), 0, rw_size as usize);
                        fat_status[fat_nbr] = 0;
                    }
                    if verbose > 1 {
                        dump_log(buffer_fat[fat_nbr].cast::<c_void>(), rw_size);
                    }
                }
                fat_mismatch = 0;
                for fat_nbr in 1..fats as usize {
                    if fat_mismatch == 0
                        && memcmp(buffer_fat[0].cast::<c_void>(), buffer_fat[fat_nbr].cast::<c_void>(), rw_size as usize) != 0
                    {
                        fat_mismatch = 1;
                    }
                }
            }
            // Reparar entradas de este cluster en memoria
            for fat_nbr in 0..fats as usize {
                let buf = buffer_fat[fat_nbr];
                if upart == port::UP_FAT32 {
                    let mut next_cluster = (r32(buf, offset_o as usize * 4) & 0x0FFF_FFFF) as u64;
                    if (next_cluster < 0x0FFF_FFF7 && (next_cluster == 1 || next_cluster > no_of_cluster + 1))
                        || (cluster as u32 == fat32_root && next_cluster == 0)
                    {
                        w32(buf, offset_o as usize * 4, port::FAT32_EOC);
                        fat_status[fat_nbr] = 1;
                    }
                    next_cluster = next_cluster;
                } else if upart == port::UP_FAT16 {
                    let next_cluster = r16(buf, offset_o as usize * 2) as u64;
                    if next_cluster < 0xFFF7 && (next_cluster == 1 || next_cluster > no_of_cluster + 1) {
                        w16(buf, offset_o as usize * 2, port::FAT16_EOC);
                        fat_status[fat_nbr] = 1;
                    }
                } else {
                    let word = r16(buf, offset_o as usize);
                    let next_cluster: u64 = if (cluster & 1) != 0 {
                        (word >> 4) as u64
                    } else {
                        (word & 0x0FFF) as u64
                    };
                    if next_cluster < 0x0FF7 && (next_cluster == 1 || next_cluster > no_of_cluster + 1) {
                        let fixed: u16 = if (cluster & 1) != 0 {
                            ((port::FAT12_EOC as u16) << 4) | (word & 0x0F)
                        } else {
                            port::FAT12_EOC | (word & 0xF000)
                        };
                        w16(buf, offset_o as usize, fixed);
                        fat_status[fat_nbr] = 1;
                    }
                }
            }
            old_offset_s = offset_s;
            cluster += 1;
        }
        // Ultimo cluster: stats + reparacion (sin ncurses: NO escribe)
        {
            let mut nbr_unreadable = 0u32;
            let mut nbr_corrupted = 0u32;
            let mut nbr_ok = 0u32;
            let mut good_fat_nbr = 0u32;
            for fat_nbr in 0..fats as usize {
                match fat_status[fat_nbr] {
                    0 => { nbr_unreadable += 1; fat_history[fat_nbr][0] += 1; }
                    1 => { nbr_corrupted += 1; fat_history[fat_nbr][1] += 1; }
                    _ => { nbr_ok += 1; good_fat_nbr = fat_nbr as u32; fat_history[fat_nbr][2] += 1; }
                }
            }
            if fat_mismatch != 0 && nbr_ok > 1 {
                for fat_nbr in 0..fats as usize {
                    if fat_nbr as u32 != good_fat_nbr {
                        if fat_history[fat_nbr][2] > fat_history[good_fat_nbr as usize][2] {
                            good_fat_nbr = fat_nbr as u32;
                        } else if fat_history[fat_nbr][2] == fat_history[good_fat_nbr as usize][2] {
                            let mut fo: u64 = 0;
                            if fat_find_fat_start_impl(
                                buffer_fat[fat_nbr],
                                (upart == port::UP_FAT12) as c_int,
                                (upart == port::UP_FAT16) as c_int,
                                (upart == port::UP_FAT32) as c_int,
                                &mut fo,
                                sector as u32,
                            ) != 0
                            {
                                good_fat_nbr = fat_nbr as u32;
                            }
                        }
                    }
                }
            }
            if verbose > 1 || nbr_ok != fats || fat_mismatch > 0 {
                log_info(
                    8,
                    c"nbr_fat_unreadable %u, nbr_fat_corrupted %u, nbr_fat_ok %u, good_fat_nbr %u, fat_mismatch %u\n".as_ptr(),
                    nbr_unreadable, nbr_corrupted, nbr_ok, good_fat_nbr, fat_mismatch,
                );
            }
            if fat_mismatch != 0 {
                fat_damaged = 1;
                if nbr_ok >= 1 {
                    for fat_nbr in 0..fats as usize {
                        if fat_nbr as u32 != good_fat_nbr && allow_write[fat_nbr] == 0 {
                            if verbose > 2 {
                                dump_log(buffer_fat[fat_nbr].cast::<c_void>(), rw_size);
                            }
                            allow_write[fat_nbr] = 2;
                            log_info(
                                8,
                                c"repair_FAT_table: doesn't correct FAT%u (sector %lu) using FAT%u\n".as_ptr(),
                                (fat_nbr + 1) as c_uint,
                                (start_fat1 + fat_length * fat_nbr as u64 + old_offset_s as u64) as usize,
                                (good_fat_nbr + 1) as c_uint,
                            );
                        }
                    }
                } else {
                    for fat_nbr in 0..fats as usize {
                        if allow_write[fat_nbr] == 0 {
                            allow_write[fat_nbr] = 2;
                            log_info(
                                8,
                                c"repair_FAT_table: doesn't correct FAT%u (sector %lu)\n".as_ptr(),
                                (fat_nbr + 1) as c_uint,
                                (start_fat1 + fat_length * fat_nbr as u64 + old_offset_s as u64) as usize,
                            );
                        }
                    }
                }
            } else if nbr_ok == 0 {
                fat_damaged = 1;
                for fat_nbr in 0..fats as usize {
                    if verbose > 2 {
                        dump_log(buffer_fat[fat_nbr].cast::<c_void>(), rw_size);
                    }
                    if allow_write[fat_nbr] == 0 {
                        allow_write[fat_nbr] = 2;
                        log_info(
                            8,
                            c"repair_FAT_table: doesn't correct FAT%u (sector %lu)\n".as_ptr(),
                            (fat_nbr + 1) as c_uint,
                            (start_fat1 + fat_length * fat_nbr as u64 + old_offset_s as u64) as usize,
                        );
                    }
                }
            }
        }
        for f in 0..fats as usize {
            libc_free(buffer_fat[f].cast::<c_void>());
        }
        if fat_damaged == 0 {
            if !current_cmd.is_null() {
                log_info(8, c"FATs seems Ok, nothing to do.\n".as_ptr());
            } else {
                display_message(c"FATs seems Ok, nothing to do.\n".as_ptr());
            }
        } else {
            disk_sync(disk_car);
        }
        0
    }
}
unsafe fn write_boot_code_aux(buffer: *mut u8) {
    // SAFETY: contrato C (write_FAT_boot_code_aux estatica).
    unsafe {
        // Tabla boot_code de 512B (fat_adv.c:2856): se copia tal cual.
        const BOOT_CODE: [u8; 512] = [
            0xeb, 0x3c, 0x90, 0x6d, 0x6b, 0x64, 0x6f, 0x73, 0x66, 0x73, 0x00, 0x00, 0x02, 0x08, 0x01, 0x00,
            0x02, 0x00, 0x02, 0x00, 0x00, 0xf8, 0xcc, 0x00, 0x3f, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x29, 0xf8, 0x3f, 0x7c, 0x3e, b'T', b'E', b'S', b'T', b'D',
            b'I', b'S', b'K', 0x20, 0x20, 0x20, 0x46, 0x41, 0x54, 0x31, 0x36, 0x20, 0x20, 0x20, 0x0e, 0x1f,
            0xbe, 0x5b, 0x7c, 0xac, 0x22, 0xc0, 0x74, 0x0b, 0x56, 0xb4, 0x0e, 0xbb, 0x07, 0x00, 0xcd, 0x10,
            0x5e, 0xeb, 0xf0, 0x32, 0xe4, 0xcd, 0x16, 0xcd, 0x19, 0xeb, 0xfe, b'T', b'h', b'i', b's', b' ',
            b'i', b's', b' ', b'n', b'o', b't', b' ', b'a', b' ', b'b', b'o', b'o', b't', b'a', b'b', b'l',
            b'e', b' ', b'd', b'i', b's', b'k', b'.', b' ', b' ', b'P', b'l', b'e', b'a', b's', b'e', b' ',
            b'i', b'n', b's', b'e', b'r', b't', b' ', b'a', b' ', b'b', b'o', b'o', b't', b'a', b'b', b'l',
            b'e', b' ', b'f', b'l', b'o', b'p', b'p', b'y', b' ', b'a', b'n', b'd', 0x0d, 0x0a, b'p', b'r',
            b'e', b's', b's', b' ', b'a', b'n', b'y', b' ', b'k', b'e', b'y', b' ', b't', b'o', b' ', b't',
            b'r', b'y', b' ', b'a', b'g', b'a', b'i', b'n', b' ', b'.', b'.', b'.', b' ', 0x0d, 0x0a, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x55, 0xaa,
        ];
        // Los ultimos dos bytes (0x55,0xaa) ocupan 510/511; el relleno
        // de ceros intermedio sale de la tabla literal de la C.
        memcpy(buffer.cast::<c_void>(), BOOT_CODE.as_ptr().cast::<c_void>(), 512);
        // Si la tabla quedo corta por el literal, el resto ya es 0
        // hasta 508; se fuerza la firma final como en la C.
        *buffer.add(510) = 0x55;
        *buffer.add(511) = 0xAA;
    }
}

/// Getters harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_rebuild_fat_bs(
) -> unsafe extern "C" fn(*mut Disk, *mut Partition, c_int, c_int, c_uint, *mut *mut c_char) -> c_int {
    rebuild_fat_bs_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_fat_init_rootdir(
) -> unsafe extern "C" fn(*mut Disk, *mut Partition, c_int, *mut *mut c_char) -> c_int {
    fat_init_rootdir_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_repair_fat_table(
) -> unsafe extern "C" fn(*mut Disk, *mut Partition, c_int, *mut *mut c_char) -> c_int {
    repair_fat_table_impl
}
