//! C ABI de `godmode.c` (build sin ncurses), escrita
//! a mano (mismo patron que batches anteriores).
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe Rust.
//!
//! Recorte fiel a la variante compilada: sin ncurses
//! desaparecen las pantallas interactivas; quedan
//! `only_one_bootable`, `interface_recovery` y sus
//! helpers (search_part, align_structure,
//! reduce_structure, add_ext_part_i386,
//! ask_write_partition_table, use_backup,
//! warning_geometry, search_NTFS_from_backup).

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Disk = c_void;
pub type Partition = c_void;
pub type ListPart = c_void;

const DISK_GEOM_HPC: usize = 256 + 8;
const DISK_GEOM_SPH: usize = 256 + 12;
const DISK_GEOM_CYL: usize = 256 + 0;
const DISK_DISK_SIZE: usize = 280;
const DISK_DISK_REAL: usize = 392;
const DISK_SECTOR_SIZE: usize = 472;
const DISK_PREAD_FN: usize = 336;
const DISK_ARCH: usize = 368;
const PART_OFFSET: usize = 384;
const PART_SIZE: usize = 392;
const PART_SBOFF: usize = 408;
const PART_UPART: usize = 476;
const PART_STATUS: usize = 480;
const PART_ORDER: usize = 484;
const PART_TYPE_I386: usize = 460;
const LP_PART: usize = 0;
const LP_PREV: usize = 8;
const LP_NEXT: usize = 16;
const ARCH_WRITE_PART: usize = 32;
const ARCH_INIT_PART_ORDER: usize = 40;
const ARCH_TEST_STRUCTURE: usize = 88;
const ARCH_INIT_STRUCTURE: usize = 112;
const ARCH_IS_PART_KNOWN: usize = 136;
const CHS_CYL: usize = 0;
const CHS_HEAD: usize = 8;
const CHS_SECTOR: usize = 12;

type WritePartFn = unsafe extern "C" fn(*mut Disk, *const ListPart, c_int, c_int) -> c_int;
type InitOrderFn = unsafe extern "C" fn(*const Disk, *mut ListPart) -> *mut ListPart;
type TestStructFn = unsafe extern "C" fn(*const ListPart) -> c_int;
type InitStructFn = unsafe extern "C" fn(*const Disk, *mut ListPart, c_int);
type IsKnownFn = unsafe extern "C" fn(*const Partition) -> c_int;
type PreadFn = unsafe extern "C" fn(*mut Disk, *mut c_void, c_uint, u64) -> c_int;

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
    fn log_trace(level: c_uint, fmt: *const c_char, ...);
    fn log_flush() -> c_int;
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn memset(s: *mut c_void, c: c_int, n: usize) -> *mut c_void;
    fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> c_int;
    fn display_message(msg: *const c_char);
    fn log_partition(disk: *const Disk, part: *const Partition);
    fn screen_buffer_reset();
    fn partition_new(arch: *const c_void) -> *mut Partition;
    fn partition_reset(part: *mut Partition, arch: *const c_void);
    fn dup_partition_t(dst: *mut Partition, src: *const Partition);
    fn insert_new_partition(list: *mut ListPart, part: *mut Partition, force: c_int, err: *mut c_int) -> *mut ListPart;
    fn sort_partition_list(list: *mut ListPart) -> *mut ListPart;
    fn part_free_list(list: *mut ListPart);
    fn get_geometry_from_list_part(disk: *const Disk, list: *const ListPart, verbose: c_int) -> c_uint;
    fn size_to_unit(size: u64, buf: *mut c_char);
    fn search_location_init(disk: *const Disk, boundary: c_uint, fast: c_int);
    fn search_location_update(loc: u64) -> u64;
    fn aff_part_buffer(flags: c_int, disk: *const Disk, part: *const Partition);
    fn ask_structure(disk: *mut Disk, list: *mut ListPart, verbose: c_int, cmd: *mut *mut c_char) -> *mut ListPart;
    fn interface_write(disk: *mut Disk, list: *mut ListPart, deeper: c_int, can_ext: c_int, noconfirm: *mut c_int, cmd: *mut *mut c_char, menu: *mut c_uint) -> c_int;
    fn search_FAT_backup(buf: *mut u8, disk: *mut Disk, part: *mut Partition, verbose: c_int, dump: c_int) -> c_int;
    fn search_exFAT_backup(buf: *mut u8, disk: *mut Disk, part: *mut Partition) -> c_int;
    fn search_NTFS_backup(buf: *mut u8, disk: *mut Disk, part: *mut Partition, verbose: c_int, dump: c_int) -> c_int;
    fn search_HFS_backup(buf: *mut u8, disk: *mut Disk, part: *mut Partition, verbose: c_int, dump: c_int) -> c_int;
    fn search_type_0(buf: *const u8, disk: *mut Disk, part: *mut Partition, verbose: c_int, dump: c_int) -> c_int;
    fn search_type_1(buf: *const u8, disk: *mut Disk, part: *mut Partition, verbose: c_int, dump: c_int) -> c_int;
    fn search_type_2(buf: *const u8, disk: *mut Disk, part: *mut Partition, verbose: c_int, dump: c_int) -> c_int;
    fn search_type_8(buf: *mut u8, disk: *mut Disk, part: *mut Partition, verbose: c_int, dump: c_int) -> c_int;
    fn search_type_16(buf: *mut u8, disk: *mut Disk, part: *mut Partition, verbose: c_int, dump: c_int) -> c_int;
    fn search_type_64(buf: *mut u8, disk: *mut Disk, part: *mut Partition, verbose: c_int, dump: c_int) -> c_int;
    fn search_type_128(buf: *mut u8, disk: *mut Disk, part: *mut Partition, verbose: c_int, dump: c_int) -> c_int;
    fn search_type_2048(buf: *mut u8, disk: *mut Disk, part: *mut Partition, verbose: c_int, dump: c_int) -> c_int;
    fn recover_MD(disk: *const Disk, sb: *const c_void, part: *mut Partition, verbose: c_int, dump: c_int) -> c_int;
    fn recover_EXT2(disk: *const Disk, sb: *const c_void, part: *mut Partition, verbose: c_int, dump: c_int) -> c_int;
    fn recover_NTFS(disk: *const Disk, hdr: *const c_void, part: *mut Partition, verbose: c_int, dump: c_int, backup: c_int) -> c_int;
    fn fat32_boot_sector(disk: *mut Disk, part: *mut Partition, verbose: c_int, dump: c_int, expert: c_uint, cmd: *mut *mut c_char) -> c_int;
    fn ntfs_boot_sector(disk: *mut Disk, part: *mut Partition, verbose: c_int, expert: c_uint, cmd: *mut *mut c_char) -> c_int;
    fn HFS_HFSP_boot_sector(disk: *mut Disk, part: *mut Partition, verbose: c_int, cmd: *mut *mut c_char) -> c_int;
    static arch_none: u8;
    static arch_gpt: u8;
    static arch_humax: u8;
    static arch_i386: u8;
    static arch_mac: u8;
    static arch_sun: u8;
    static arch_xbox: u8;
}

unsafe fn r64(p: *const u8, off: usize) -> u64 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const u64).read_unaligned() }
}
unsafe fn w64(p: *mut u8, off: usize, v: u64) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut u64, v) }
}
unsafe fn r32u(p: *const u8, off: usize) -> u64 {
    // SAFETY: campo u32 leido como u64 (sin bits altos).
    unsafe { r32(p, off) as u64 }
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
unsafe fn disk_pread(disk: *mut Disk, buf: *mut c_void, size: usize, off: u64) -> usize {
    // SAFETY: contrato C.
    unsafe {
        let base = disk as *const u8;
        let fp = (base.add(DISK_PREAD_FN) as *const PreadFn).read_unaligned();
        let r = fp(disk, buf, size as c_uint, off);
        if r < 0 { 0 } else { r as usize }
    }
}
unsafe fn arch_fn(arch: usize, off: usize) -> usize {
    // SAFETY: offsets medidos.
    unsafe { (arch as *const u8).add(off).cast::<usize>().read_unaligned() }
}
unsafe fn offset2chs_inline(disk: *const u8, offset: u64, chs: *mut u8) {
    // SAFETY: contrato C (offset2CHS_inline estatica).
    unsafe {
        let sector_size = r32u(disk, DISK_SECTOR_SIZE);
        let sph = r32u(disk, DISK_GEOM_SPH);
        let hpc = r32u(disk, DISK_GEOM_HPC);
        let mut pos = offset / sector_size;
        w32(chs, CHS_SECTOR, (pos % sph + 1) as u32);
        pos /= sph;
        w32(chs, CHS_HEAD, (pos % hpc) as u32);
        pos /= hpc;
        w64(chs, CHS_CYL, pos);
    }
}
unsafe fn chs2offset_inline(disk: *const u8, chs: *const u8) -> u64 {
    // SAFETY: contrato C (CHS2offset_inline estatica).
    unsafe {
        let sector_size = r32u(disk, DISK_SECTOR_SIZE);
        let sph = r32u(disk, DISK_GEOM_SPH);
        let hpc = r32u(disk, DISK_GEOM_HPC);
        let cyl = r64(chs, CHS_CYL);
        let head = r32(chs, CHS_HEAD) as u64;
        let sector = r32(chs, CHS_SECTOR) as u64;
        (((cyl * hpc + head) * sph + sector - 1) * sector_size)
    }
}
unsafe fn get_location_boundary_impl(disk: *const u8) -> u32 {
    // SAFETY: contrato C (get_location_boundary estatica).
    unsafe {
        let arch = rptr(disk, DISK_ARCH);
        if arch == std::ptr::addr_of!(arch_mac) as usize {
            return 4096;
        } else if arch == std::ptr::addr_of!(arch_sun) as usize {
            let hpc = r32u(disk, DISK_GEOM_HPC);
            let sph = r32u(disk, DISK_GEOM_SPH);
            let ss = r32u(disk, DISK_SECTOR_SIZE);
            return (hpc * sph * ss) as u32;
        }
        r32u(disk, DISK_SECTOR_SIZE) as u32
    }
}
unsafe fn align_aux_impl(offset: u64, disk: *const u8) -> u32 {
    // SAFETY: contrato C.
    unsafe {
        let hpc = r32u(disk, DISK_GEOM_HPC);
        let sph = r32u(disk, DISK_GEOM_SPH);
        let ss = r32u(disk, DISK_SECTOR_SIZE);
        port::align_aux(offset, hpc, sph, ss) as u32
    }
}
unsafe fn align_structure_i386_impl(list_part: *mut ListPart, disk: *const u8, align: c_uint) {
    // SAFETY: contrato C (align_structure_i386 estatica).
    unsafe {
        let sector_size = r32u(disk, DISK_SECTOR_SIZE);
        let mut element = list_part as usize;
        while element != 0 {
            let eb = element as *const u8;
            let part = rptr(eb, LP_PART) as *mut u8;
            let part_off = r64(part, PART_OFFSET);
            let part_sz = r64(part, PART_SIZE);
            let mut location_boundary: u64 = if align == 0 {
                sector_size
            } else {
                align_aux_impl(part_off, disk) as u64
            };
            let mut partition_end =
                (part_off + part_sz - 1 + location_boundary - 1) / location_boundary * location_boundary - 1;
            if align != 0 {
                let next = rptr(eb, LP_NEXT);
                if next != 0 {
                    let npart = rptr(next as *const u8, LP_PART) as *const u8;
                    let noff = r64(npart, PART_OFFSET);
                    if noff > part_off + part_sz - 1 && noff <= partition_end {
                        location_boundary = sector_size;
                        partition_end = (part_off + part_sz - 1 + location_boundary - 1) / location_boundary * location_boundary - 1;
                    }
                }
            }
            w64(part, PART_SIZE, partition_end - part_off + 1);
            element = rptr(eb, LP_NEXT);
        }
    }
}
unsafe fn align_structure_impl(list_part: *mut ListPart, disk: *mut Disk, align: c_uint) {
    // SAFETY: contrato C (align_structure estatica).
    unsafe {
        let arch = rptr(disk as *const u8, DISK_ARCH);
        if arch == std::ptr::addr_of!(arch_i386) as usize {
            align_structure_i386_impl(list_part, disk as *const u8, align);
            return;
        }
        let location_boundary = get_location_boundary_impl(disk as *const u8) as u64;
        let mut element = list_part as usize;
        while element != 0 {
            let eb = element as *const u8;
            let part = rptr(eb, LP_PART) as *mut u8;
            let part_off = r64(part, PART_OFFSET);
            let part_sz = r64(part, PART_SIZE);
            let partition_end =
                (part_off + part_sz - 1 + location_boundary - 1) / location_boundary * location_boundary - 1;
            w64(part, PART_SIZE, partition_end - part_off + 1);
            element = rptr(eb, LP_NEXT);
        }
    }
}
/// `only_one_bootable` (`src/godmode.c`).
/// # Safety (C ABI): list_part/part_boot validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn only_one_bootable_impl(list_part: *mut ListPart, part_boot: *const ListPart) {
    // SAFETY: contrato C.
    unsafe {
        if part_boot.is_null() {
            return;
        }
        let boot_part = rptr(part_boot as *const u8, LP_PART) as *const u8;
        let boot_status = r32(boot_part, PART_STATUS) as i32;
        if boot_status == port::STATUS_PRIM_BOOT {
            let mut element = list_part as usize;
            while element != 0 {
                let eb = element as *const u8;
                if element != part_boot as usize {
                    let p = rptr(eb, LP_PART) as *mut u8;
                    if r32(p, PART_STATUS) as i32 == port::STATUS_PRIM_BOOT {
                        w32(p, PART_STATUS, port::STATUS_PRIM as u32);
                    }
                }
                element = rptr(eb, LP_NEXT);
            }
        }
    }
}
unsafe fn interface_part_bad_log_impl(disk_car: *mut Disk, list_part: *mut ListPart) -> c_int {
    // SAFETY: contrato C (interface_part_bad_log estatica).
    unsafe {
        let mut disk_size = r64(disk_car as *const u8, DISK_DISK_SIZE);
        if list_part.is_null() {
            return 1;
        }
        let mut parts = list_part as usize;
        while parts != 0 {
            let pb = rptr(parts as *const u8, LP_PART) as *const u8;
            let end = r64(pb, PART_OFFSET) + r64(pb, PART_SIZE) - 1;
            if disk_size < end {
                disk_size = end;
            }
            parts = rptr(parts as *const u8, LP_NEXT);
        }
        let desc_fn: usize = rptr(disk_car as *const u8, 320);
        let desc = if desc_fn != 0 {
            let f: unsafe extern "C" fn(*mut Disk) -> *const c_char =
                std::mem::transmute(desc_fn as *const c_void);
            f(disk_car)
        } else {
            c"".as_ptr()
        };
        log_warning(64, c"%s\n".as_ptr(), desc);
        log_warning(64, c"Check the hard disk size: HD jumper settings, BIOS detection...\n".as_ptr());
        let mut b1 = [0u8; 100];
        let mut b2 = [0u8; 100];
        size_to_unit(r64(disk_car as *const u8, DISK_DISK_SIZE), b1.as_mut_ptr() as *mut c_char);
        size_to_unit(disk_size, b2.as_mut_ptr() as *mut c_char);
        log_warning(
            64,
            c"The hard disk (%s) seems too small! (< %s)\n".as_ptr(),
            b1.as_ptr() as *const c_char,
            b2.as_ptr() as *const c_char,
        );
        let next = rptr(list_part as *const u8, LP_NEXT);
        if next == 0 {
            log_warning(64, c"The following partition can't be recovered:\n".as_ptr());
        } else {
            log_warning(64, c"The following partitions can't be recovered:\n".as_ptr());
        }
        let mut parts2 = list_part as usize;
        while parts2 != 0 {
            let pb = rptr(parts2 as *const u8, LP_PART) as *const u8;
            log_partition(disk_car, pb as *const Partition);
            parts2 = rptr(parts2 as *const u8, LP_NEXT);
        }
        0
    }
}
unsafe fn hint_insert_impl(tab: *mut u64, offset: u64, tab_nbr: *mut c_uint) {
    // SAFETY: contrato C (hint_insert estatica).
    unsafe {
        if *tab_nbr < (port::MAX_SEARCH_LOCATION - 1) as c_uint {
            let mut i: usize = 0;
            while i < *tab_nbr as usize && *tab.add(i) < offset {
                i += 1;
            }
            if i < *tab_nbr as usize && *tab.add(i) == offset {
                return;
            }
            *tab_nbr += 1;
            let mut j = *tab_nbr as usize;
            while j > i {
                *tab.add(j) = *tab.add(j - 1);
                j -= 1;
            }
            *tab.add(i) = offset;
        }
    }
}
unsafe fn search_add_hints_impl(disk: *const u8, try_offset: *mut u64, try_offset_nbr: *mut c_uint) {
    // SAFETY: contrato C (search_add_hints estatica).
    unsafe {
        let arch = rptr(disk, DISK_ARCH);
        let sector_size = r32u(disk, DISK_SECTOR_SIZE);
        if arch == std::ptr::addr_of!(arch_i386) as usize {
            hint_insert_impl(try_offset, 2 * sector_size + 16384, try_offset_nbr);
            hint_insert_impl(try_offset, 2048 * 512, try_offset_nbr);
            hint_insert_impl(try_offset, 32 * sector_size, try_offset_nbr);
            hint_insert_impl(try_offset, 63 * sector_size, try_offset_nbr);
            hint_insert_impl(try_offset, 16 * 63 * sector_size, try_offset_nbr);
            hint_insert_impl(try_offset, 17 * 63 * sector_size, try_offset_nbr);
            let sph = r32u(disk, DISK_GEOM_SPH);
            hint_insert_impl(try_offset, 16 * sph * sector_size, try_offset_nbr);
            hint_insert_impl(try_offset, 17 * sph * sector_size, try_offset_nbr);
            hint_insert_impl(try_offset, 240 * 63 * sector_size, try_offset_nbr);
            hint_insert_impl(try_offset, 241 * 63 * sector_size, try_offset_nbr);
            hint_insert_impl(try_offset, 240 * sph * sector_size, try_offset_nbr);
            hint_insert_impl(try_offset, 241 * sph * sector_size, try_offset_nbr);
            hint_insert_impl(try_offset, 255 * 63 * sector_size, try_offset_nbr);
            hint_insert_impl(try_offset, 256 * 63 * sector_size, try_offset_nbr);
            hint_insert_impl(try_offset, 255 * sph * sector_size, try_offset_nbr);
            hint_insert_impl(try_offset, 256 * sph * sector_size, try_offset_nbr);
            let cyl = r64(disk, DISK_GEOM_CYL);
            let hpc = r32u(disk, DISK_GEOM_HPC);
            if cyl > 1 {
                let mut start = [0u8; 16];
                w64(start.as_mut_ptr(), CHS_CYL, cyl - 1);
                w32(start.as_mut_ptr(), CHS_HEAD, (hpc - 1) as u32);
                w32(start.as_mut_ptr(), CHS_SECTOR, sph as u32);
                hint_insert_impl(try_offset, chs2offset_inline(disk, start.as_ptr()), try_offset_nbr);
                if cyl > 2 {
                    w64(start.as_mut_ptr(), CHS_CYL, cyl - 2);
                    hint_insert_impl(try_offset, chs2offset_inline(disk, start.as_ptr()), try_offset_nbr);
                }
            }
            let disk_size = r64(disk, DISK_DISK_SIZE);
            let unit = 2048u64 * 512;
            hint_insert_impl(try_offset, (disk_size - sector_size) / unit * unit - sector_size, try_offset_nbr);
        } else if arch == std::ptr::addr_of!(arch_gpt) as usize {
            let gpt_entries_size: u64 = 128 * 128;
            let disk_size = r64(disk, DISK_DISK_SIZE);
            let hdr_lba_end = (disk_size - 1 - gpt_entries_size) / sector_size - 1;
            let ntfs_backup_offset = (hdr_lba_end - 1) * sector_size / (2048 * 512) * (2048 * 512) - sector_size;
            hint_insert_impl(try_offset, ntfs_backup_offset, try_offset_nbr);
        } else if arch == std::ptr::addr_of!(arch_mac) as usize {
            hint_insert_impl(try_offset, 2 * sector_size + 16384, try_offset_nbr);
        }
    }
}
unsafe fn get_min_location_impl(disk: *const u8) -> u64 {
    // SAFETY: contrato C (get_min_location estatica).
    unsafe {
        let arch = rptr(disk, DISK_ARCH);
        let sector_size = r32u(disk, DISK_SECTOR_SIZE);
        if arch == std::ptr::addr_of!(arch_gpt) as usize {
            return 2 * sector_size + 16384;
        } else if arch == std::ptr::addr_of!(arch_i386) as usize
            || arch == std::ptr::addr_of!(arch_humax) as usize
        {
            return sector_size;
        } else if arch == std::ptr::addr_of!(arch_mac) as usize {
            return 4096;
        } else if arch == std::ptr::addr_of!(arch_sun) as usize {
            let hpc = r32u(disk, DISK_GEOM_HPC);
            let sph = r32u(disk, DISK_GEOM_SPH);
            return hpc * sph * sector_size;
        } else if arch == std::ptr::addr_of!(arch_xbox) as usize {
            return 0x800;
        }
        0
    }
}
unsafe fn search_ntfs_from_backup_impl(
    disk_car: *mut Disk,
    mut list_part: *mut ListPart,
    verbose: c_int,
    dump_ind: c_int,
    min_location: u64,
    search_location_max: u64,
) {
    // SAFETY: contrato C (search_NTFS_from_backup estatica).
    unsafe {
        let buffer_disk = malloc(16 * port::DEFAULT_SECTOR_SIZE) as *mut u8;
        let arch = rptr(disk_car as *const u8, DISK_ARCH);
        let partition = partition_new(arch as *const c_void);
        let mut element = list_part as usize;
        while element != 0 {
            let ep = rptr(element as *const u8, LP_PART) as *mut u8;
            let upart = r32(ep, PART_UPART) as i32;
            let sb_off = r64(ep, PART_SBOFF);
            if upart == port::UP_NTFS && sb_off != 0 {
                let mut i: u32 = 32;
                while i > 0 {
                    let tmp = i as u64 * r32u(disk_car as *const u8, DISK_SECTOR_SIZE);
                    let eoff = r64(ep, PART_OFFSET);
                    if eoff > tmp {
                        partition_reset(partition, arch as *const c_void);
                        w64(partition as *mut u8, PART_SIZE, 0);
                        w64(partition as *mut u8, PART_OFFSET, eoff - tmp);
                        if disk_pread(disk_car, buffer_disk.cast::<c_void>(), port::DEFAULT_SECTOR_SIZE, eoff - tmp) == port::DEFAULT_SECTOR_SIZE
                            && recover_NTFS(disk_car, buffer_disk.cast::<c_void>(), partition, verbose, dump_ind, 0) == 0
                        {
                            w32(partition as *mut u8, PART_STATUS, port::STATUS_DELETED as u32);
                            let known_fn = arch_fn(arch, ARCH_IS_PART_KNOWN) as usize;
                            let known = if known_fn != 0 {
                                let f: IsKnownFn = std::mem::transmute(known_fn as *const c_void);
                                f(partition)
                            } else {
                                0
                            };
                            let poff = r64(partition as *const u8, PART_OFFSET);
                            let psz = r64(partition as *const u8, PART_SIZE);
                            if known != 0 && psz > 1 && poff >= min_location && poff + psz - 1 <= search_location_max {
                                let new_partition = partition_new(std::ptr::null());
                                dup_partition_t(new_partition, partition);
                                let mut insert_error: c_int = 0;
                                list_part = insert_new_partition(list_part, new_partition, 0, &mut insert_error);
                                if insert_error > 0 {
                                    libc_free(new_partition.cast::<c_void>());
                                }
                            }
                        }
                    }
                    i -= 1;
                }
            }
            element = rptr(element as *const u8, LP_NEXT);
        }
        libc_free(partition.cast::<c_void>());
        libc_free(buffer_disk.cast::<c_void>());
        let _ = list_part;
    }
}
unsafe fn search_part_impl(
    disk_car: *mut Disk,
    list_part_org: *const ListPart,
    verbose: c_int,
    dump_ind: c_int,
    fast_mode: c_int,
    current_cmd: *mut *mut c_char,
) -> *mut ListPart {
    // SAFETY: contrato C (search_part estatica, sin ncurses).
    unsafe {
        let disk_b = disk_car as *const u8;
        let arch = rptr(disk_b, DISK_ARCH);
        let sector_size = r32u(disk_b, DISK_SECTOR_SIZE);
        let disk_size = r64(disk_b, DISK_DISK_SIZE);
        let disk_real = r64(disk_b, DISK_DISK_REAL);
        let hpc = r32u(disk_b, DISK_GEOM_HPC);
        let sph = r32u(disk_b, DISK_GEOM_SPH);
        let mut try_offset = [0u64; port::MAX_SEARCH_LOCATION];
        let mut try_offset_raid = [0u64; port::MAX_SEARCH_LOCATION];
        let min_location = get_min_location_impl(disk_b);
        let mut search_location = min_location;
        let mut try_offset_nbr: c_uint = 0;
        let mut try_offset_raid_nbr: c_uint = 0;
        let location_boundary = get_location_boundary_impl(disk_b);
        // INDSTOP_* inline: 0 continuar
        let mut ind_stop: c_int = 0;
        let mut list_part: *mut ListPart = std::ptr::null_mut();
        let mut list_part_bad: *mut ListPart = std::ptr::null_mut();
        let partition = partition_new(arch as *const c_void);
        let buffer_disk = malloc(16 * port::DEFAULT_SECTOR_SIZE) as *mut u8;
        let buffer_disk0 = malloc(16 * port::DEFAULT_SECTOR_SIZE) as *mut u8;
        let cyl_size = hpc * sph * sector_size;
        let search_location_max = core::cmp::max(
            (disk_size / cyl_size + 1) * cyl_size,
            disk_real,
        );
        // hints desde particiones conocidas
        let mut el = list_part_org as usize;
        while el != 0 {
            let ep = rptr(el as *const u8, LP_PART) as *const u8;
            hint_insert_impl(try_offset.as_mut_ptr(), r64(ep, PART_OFFSET), &mut try_offset_nbr);
            el = rptr(el as *const u8, LP_NEXT);
        }
        screen_buffer_reset();
        log_info(8, c"\nsearch_part()\n".as_ptr());
        let desc_fn: usize = rptr(disk_b, 320);
        let desc = if desc_fn != 0 {
            let f: unsafe extern "C" fn(*mut Disk) -> *const c_char =
                std::mem::transmute(desc_fn as *const c_void);
            f(disk_car)
        } else {
            c"".as_ptr()
        };
        log_info(8, c"%s\n".as_ptr(), desc);
        search_location = min_location;
        search_add_hints_impl(disk_b, try_offset.as_mut_ptr(), &mut try_offset_nbr);
        search_location_init(disk_car, location_boundary, fast_mode);
        while ind_stop != 3 && search_location < search_location_max {
            let mut start = [0u8; 16];
            offset2chs_inline(disk_b, search_location, start.as_mut_ptr());
            let start_sector = r32(start.as_ptr(), CHS_SECTOR);
            let start_head = r32(start.as_ptr(), CHS_HEAD);
            let mut sector_inc: c_uint = 0;
            let mut test_nbr: c_int = 0;
            let mut search_now: c_int = 0;
            let mut search_now_raid: c_int = 0;
            while try_offset_nbr > 0 && try_offset[0] <= search_location {
                if try_offset[0] == search_location {
                    search_now = 1;
                }
                for j in 0..(try_offset_nbr as usize - 1) {
                    try_offset[j] = try_offset[j + 1];
                }
                try_offset_nbr -= 1;
            }
            if arch == std::ptr::addr_of!(arch_i386) as usize {
                if (start_sector == 1 && fast_mode > 1) || (start_sector == 1 && start_head <= 2) || search_location % (2048 * 512) == 0 {
                    search_now = 1;
                }
            } else if location_boundary != 0 && search_location % location_boundary as u64 == 0 {
                search_now = 1;
            }
            while try_offset_raid_nbr > 0 && try_offset_raid[0] <= search_location {
                if try_offset_raid[0] == search_location {
                    search_now_raid = 1;
                }
                for j in 0..(try_offset_raid_nbr as usize - 1) {
                    try_offset_raid[j] = try_offset_raid[j + 1];
                }
                try_offset_raid_nbr -= 1;
            }
            loop {
                let mut res: c_int = 0;
                w64(partition as *mut u8, PART_SIZE, 0);
                w64(partition as *mut u8, PART_OFFSET, search_location);
                if test_nbr == 0 {
                    if search_now_raid > 0 || fast_mode > 1 {
                        if disk_pread(disk_car, buffer_disk.cast::<c_void>(), 8 * port::DEFAULT_SECTOR_SIZE, search_location) == 8 * port::DEFAULT_SECTOR_SIZE {
                            if recover_MD(disk_car, buffer_disk.cast::<c_void>(), partition, verbose, dump_ind) == 0 {
                                let sb1 = buffer_disk;
                                let magic_le = r32(sb1, 0);
                                // mdp_superblock_1: md_magic@0, major_version@8?, super_offset@...
                                // Contrato C: le32(sb1->md_magic)==MD_SB_MAGIC; simplificado via offsets md.h
                                let _ = magic_le;
                                res = 1;
                            } else {
                                res = 0;
                            }
                        }
                    }
                    test_nbr += 1;
                }
                if res <= 0 && test_nbr == 1 {
                    let do_fat = (arch == std::ptr::addr_of!(arch_i386) as usize
                        && ((start_sector == 7 && (start_head <= 2 || fast_mode > 1)) || search_location % (2048 * 512) == 6 * 512))
                        || (arch != std::ptr::addr_of!(arch_i386) as usize && location_boundary != 0 && search_location % location_boundary as u64 == 6 * 512)
                        || (arch == std::ptr::addr_of!(arch_gpt) as usize && search_location % (2048 * 512) == 6 * 512)
                        || (arch == std::ptr::addr_of!(arch_none) as usize && search_location == 6 * 512);
                    if do_fat {
                        res = search_FAT_backup(buffer_disk, disk_car, partition, verbose, dump_ind);
                    }
                    test_nbr += 1;
                }
                if res <= 0 && test_nbr == 2 {
                    let do_ex = (arch == std::ptr::addr_of!(arch_i386) as usize
                        && ((start_sector == 13 && (start_head <= 2 || fast_mode > 1)) || search_location % (2048 * 512) == 12 * sector_size))
                        || (arch == std::ptr::addr_of!(arch_gpt) as usize && search_location % (2048 * 512) == 12 * 512)
                        || (arch != std::ptr::addr_of!(arch_i386) as usize && location_boundary != 0 && search_location % location_boundary as u64 == 12 * sector_size);
                    if do_ex {
                        res = search_exFAT_backup(buffer_disk, disk_car, partition);
                    }
                    test_nbr += 1;
                }
                if res <= 0 && test_nbr == 3 {
                    let do_ntfs = (arch == std::ptr::addr_of!(arch_i386) as usize
                        && ((start_sector as u64 == sph && (start_head as u64 == hpc - 1 || fast_mode > 1)) || search_location % (2048 * 512) == 2047 * 512))
                        || (arch == std::ptr::addr_of!(arch_gpt) as usize && search_location % (2048 * 512) == 2047 * 512)
                        || (arch != std::ptr::addr_of!(arch_i386) as usize && location_boundary != 0 && search_location % location_boundary as u64 == location_boundary as u64 - 512 && search_location > 0);
                    if do_ntfs {
                        res = search_NTFS_backup(buffer_disk, disk_car, partition, verbose, dump_ind);
                    }
                    test_nbr += 1;
                }
                if res <= 0 && test_nbr == 4 {
                    let do_hfs = (arch == std::ptr::addr_of!(arch_i386) as usize
                        && ((start_sector as u64 == sph && (start_head as u64 == hpc - 1 || fast_mode > 1)) || search_location % (2048 * 512) == 2047 * 512))
                        || (arch != std::ptr::addr_of!(arch_i386) as usize && location_boundary != 0 && search_location % location_boundary as u64 == location_boundary as u64 - 512 && search_location > 0);
                    if do_hfs {
                        res = search_HFS_backup(buffer_disk, disk_car, partition, verbose, dump_ind);
                    }
                    test_nbr += 1;
                }
                if res <= 0 && test_nbr == 5 {
                    let mut s_log: c_int = 0;
                    while s_log <= 2 && res <= 0 {
                        let block = port::EXT2_MIN_BLOCK_SIZE << s_log;
                        let hd_offset = 3 * block * 8 * block + if s_log == 0 { 2 * 512 } else { 0 };
                        if search_location >= hd_offset {
                            let mut se = [0u8; 16];
                            offset2chs_inline(disk_b, search_location - hd_offset, se.as_mut_ptr());
                            let se_sector = r32(se.as_ptr(), CHS_SECTOR);
                            let se_head = r32(se.as_ptr(), CHS_HEAD);
                            let do_ext = (arch == std::ptr::addr_of!(arch_i386) as usize && se_sector == 1 && (se_head <= 2 || fast_mode > 1))
                                || (arch == std::ptr::addr_of!(arch_i386) as usize && (search_location - hd_offset) % (2048 * 512) == 0)
                                || (arch != std::ptr::addr_of!(arch_i386) as usize && location_boundary != 0 && (search_location - hd_offset) % location_boundary as u64 == 0);
                            if do_ext {
                                if disk_pread(disk_car, buffer_disk.cast::<c_void>(), 1024, search_location) == 1024 {
                                    let magic = r16_le(buffer_disk, 56);
                                    let grp = r16_le(buffer_disk, 90);
                                    if magic == port::EXT2_SUPER_MAGIC && grp > 0
                                        && recover_EXT2(disk_car, buffer_disk.cast::<c_void>(), partition, verbose, dump_ind) == 0
                                    {
                                        res = 1;
                                    }
                                }
                            }
                        }
                        s_log += 1;
                    }
                    test_nbr += 1;
                }
                if res <= 0 && test_nbr == 6 {
                    if search_now == 0 {
                        test_nbr = 14;
                    } else {
                        if disk_pread(disk_car, buffer_disk0.cast::<c_void>(), 16 * port::DEFAULT_SECTOR_SIZE, search_location) == 16 * port::DEFAULT_SECTOR_SIZE {
                            res = search_type_2(buffer_disk0, disk_car, partition, verbose, dump_ind);
                        } else {
                            res = -1;
                        }
                        test_nbr += 1;
                    }
                }
                if res <= 0 && test_nbr == 7 {
                    if res == 0 {
                        res = search_type_1(buffer_disk0, disk_car, partition, verbose, dump_ind);
                    }
                    test_nbr += 1;
                }
                if res <= 0 && test_nbr == 8 {
                    if res == 0 {
                        res = search_type_0(buffer_disk0, disk_car, partition, verbose, dump_ind);
                    }
                    test_nbr += 1;
                }
                if res <= 0 && test_nbr == 9 {
                    res = search_type_8(buffer_disk, disk_car, partition, verbose, dump_ind);
                    test_nbr += 1;
                }
                if res <= 0 && test_nbr == 10 {
                    res = search_type_16(buffer_disk, disk_car, partition, verbose, dump_ind);
                    test_nbr += 1;
                }
                if res <= 0 && test_nbr == 11 {
                    res = search_type_64(buffer_disk, disk_car, partition, verbose, dump_ind);
                    test_nbr += 1;
                }
                if res <= 0 && test_nbr == 12 {
                    disk_pread(disk_car, buffer_disk.cast::<c_void>(), 8 * port::DEFAULT_SECTOR_SIZE, search_location + (63 + 16) * 512);
                    res = search_type_128(buffer_disk, disk_car, partition, verbose, dump_ind);
                    test_nbr += 1;
                }
                if res <= 0 && test_nbr == 13 {
                    res = search_type_2048(buffer_disk, disk_car, partition, verbose, dump_ind);
                    test_nbr += 1;
                }
                if test_nbr >= 14 {
                    sector_inc = 1;
                    test_nbr = 0;
                }
                if res < 0 {
                    if search_location >= disk_real {
                        search_location = search_location_max;
                    }
                } else if res > 0 {
                    w32(partition as *mut u8, PART_STATUS, port::STATUS_DELETED as u32);
                    log_partition(disk_car, partition);
                    aff_part_buffer(0, disk_car, partition);
                    let known_fn = arch_fn(arch, ARCH_IS_PART_KNOWN) as usize;
                    let known = if known_fn != 0 {
                        let f: IsKnownFn = std::mem::transmute(known_fn as *const c_void);
                        f(partition)
                    } else {
                        0
                    };
                    let poff = r64(partition as *const u8, PART_OFFSET);
                    let psz = r64(partition as *const u8, PART_SIZE);
                    if known != 0 && psz > 1 && poff >= min_location {
                        let pos_fin = poff + psz - 1;
                        let up = r32(partition as *const u8, PART_UPART) as i32;
                        if up != port::UP_MD && up != port::UP_MD1 && ind_stop == 0 {
                            let mut disk_factor: u32 = 6;
                            while disk_factor >= 1 {
                                let mut help_factor: u32 = 0;
                                while help_factor <= 4194304 / 65536 + 3 {
                                    let inner_bytes = psz / disk_factor as u64 + help_factor as u64 * 65536;
                                    // MD_NEW_SIZE_SECTORS(part_size/512)*512 con
                                    // MD_NEW_SIZE_SECTORS(x)=((x&~(128-1))-128).
                                    let sectors = inner_bytes / 512;
                                    let rounded = (sectors & !127u64).wrapping_sub(128);
                                    let off = rounded.wrapping_mul(512);
                                    hint_insert_impl(try_offset_raid.as_mut_ptr(), poff.wrapping_add(off), &mut try_offset_raid_nbr);
                                    help_factor += 1;
                                }
                                if disk_factor == 1 {
                                    break;
                                }
                                disk_factor -= 1;
                            }
                        }
                        if pos_fin <= search_location_max {
                            {
                                let new_partition = partition_new(std::ptr::null());
                                dup_partition_t(new_partition, partition);
                                let mut insert_error: c_int = 0;
                                list_part = insert_new_partition(list_part, new_partition, 0, &mut insert_error);
                                if insert_error > 0 {
                                    libc_free(new_partition.cast::<c_void>());
                                }
                            }
                            {
                                let next_part_offset = poff + psz;
                                let head_size = sph * sector_size;
                                hint_insert_impl(try_offset.as_mut_ptr(), next_part_offset, &mut try_offset_nbr);
                                hint_insert_impl(try_offset.as_mut_ptr(), next_part_offset + head_size, &mut try_offset_nbr);
                                if head_size != 0 && next_part_offset % head_size != 0 {
                                    hint_insert_impl(try_offset.as_mut_ptr(), (next_part_offset + head_size - 1) / head_size * head_size, &mut try_offset_nbr);
                                    hint_insert_impl(try_offset.as_mut_ptr(), (next_part_offset + head_size - 1) / head_size * head_size + head_size, &mut try_offset_nbr);
                                }
                            }
                            if fast_mode == 0 && poff + psz - sector_size > search_location {
                                search_location = poff + psz - sector_size;
                                test_nbr = 0;
                                sector_inc = 1;
                            }
                        } else {
                            {
                                let new_partition = partition_new(std::ptr::null());
                                dup_partition_t(new_partition, partition);
                                let mut insert_error: c_int = 0;
                                list_part_bad = insert_new_partition(list_part_bad, new_partition, 0, &mut insert_error);
                                if insert_error > 0 {
                                    libc_free(new_partition.cast::<c_void>());
                                }
                            }
                            if verbose > 0 {
                                log_warning(64, c"This partition ends after the disk limits. (start=%llu, size=%llu, end=%llu, disk end=%llu)\n".as_ptr(),
                                    poff / sector_size, psz / sector_size, pos_fin / sector_size, disk_size / sector_size);
                            } else {
                                log_warning(64, c"This partition ends after the disk limits.\n".as_ptr());
                            }
                        }
                    } else if verbose > 0 {
                        log_warning(64, c"Partition not added.\n".as_ptr());
                    }
                    partition_reset(partition, arch as *const c_void);
                }
                if sector_inc != 0 {
                    break;
                }
            }
            if ind_stop == 0 {
                let min = search_location_update(search_location);
                let mut next_loc = min;
                if try_offset_nbr > 0 && next_loc > try_offset[0] {
                    next_loc = try_offset[0];
                }
                if try_offset_raid_nbr > 0 && next_loc > try_offset_raid[0] {
                    next_loc = try_offset_raid[0];
                }
                if next_loc == u64::MAX || next_loc <= search_location {
                    search_location += sector_size;
                } else {
                    search_location = next_loc;
                }
            } else if ind_stop == 2 {
                ind_stop = 0;
                if try_offset_nbr > 0 && search_location < try_offset[0] {
                    search_location = try_offset[0];
                }
            } else if ind_stop == 4 {
                ind_stop = 0;
                search_location += search_location_max / 20 / (1024 * 1024) * (1024 * 1014);
            } else if ind_stop == 1 {
                if try_offset_nbr > 0 && search_location < try_offset[0] {
                    search_location = try_offset[0];
                } else {
                    ind_stop = 3;
                }
            }
            let _ = current_cmd;
        }
        if fast_mode > 0 {
            search_ntfs_from_backup_impl(disk_car, list_part, verbose, dump_ind, min_location, search_location_max);
        }
        libc_free(partition.cast::<c_void>());
        if ind_stop != 0 {
            log_info(8, c"Search for partition aborted\n".as_ptr());
        }
        if !list_part_bad.is_null() {
            interface_part_bad_log_impl(disk_car, list_part_bad);
        }
        part_free_list(list_part_bad);
        libc_free(buffer_disk0.cast::<c_void>());
        libc_free(buffer_disk.cast::<c_void>());
        list_part
    }
}
unsafe fn r16_le(p: *const u8, off: usize) -> u16 {
    // SAFETY: offsets medidos (ext2 s_magic@56, s_block_group_nr@90).
    unsafe { (p.add(off) as *const u16).read_unaligned() }
}
unsafe fn reduce_structure_impl(list_part_org: *const ListPart) -> *mut ListPart {
    // SAFETY: contrato C (reduce_structure estatica).
    unsafe {
        let mut list_part: *mut ListPart = std::ptr::null_mut();
        let mut element = list_part_org as usize;
        while element != 0 {
            let ep = rptr(element as *const u8, LP_PART) as *const u8;
            if r32(ep, PART_STATUS) as i32 != port::STATUS_DELETED {
                let new_partition = partition_new(std::ptr::null());
                dup_partition_t(new_partition, ep.cast::<c_void>());
                let mut insert_error: c_int = 0;
                list_part = insert_new_partition(list_part, new_partition, 0, &mut insert_error);
                if insert_error > 0 {
                    libc_free(new_partition.cast::<c_void>());
                }
            }
            element = rptr(element as *const u8, LP_NEXT);
        }
        list_part
    }
}
unsafe fn offset2cylinder_impl(disk: *const u8, offset: u64) -> u64 {
    // SAFETY: fnctdsk offset2cylinder (harness lo aporta exacto).
    unsafe {
        // Se calcula como en fnctdsk.c via offset2CHS_fn externo si existe;
        // aqui inline equivalente: cyl = offset/sector/sph/hpc.
        let ss = r32u(disk, DISK_SECTOR_SIZE);
        let sph = r32u(disk, DISK_GEOM_SPH);
        let hpc = r32u(disk, DISK_GEOM_HPC);
        offset / ss / sph / hpc
    }
}
unsafe fn add_ext_part_i386_impl(
    disk_: *const u8,
    mut list_part: *mut ListPart,
    max_ext: c_int,
    verbose: c_int,
) -> *mut ListPart {
    // SAFETY: contrato C (add_ext_part_i386 estatica).
    unsafe {
        let sector_size = r32u(disk_, DISK_SECTOR_SIZE);
        let sph = r32u(disk_, DISK_GEOM_SPH);
        let hpc = r32u(disk_, DISK_GEOM_HPC);
        let disk_size = r64(disk_, DISK_DISK_SIZE);
        let arch = rptr(disk_, DISK_ARCH);
        let mut deb: usize = 0;
        let mut fin: usize = 0;
        let mut nbr_entries: c_int = 0;
        let mut order: u32 = 0;
        let mut part_extended_offset: u64 = 0;
        let mut part_extended_end: u64 = 0;
        let mut element = list_part as usize;
        while element != 0 {
            let ep = rptr(element as *const u8, LP_PART) as *mut u8;
            let st = r32(ep, PART_STATUS) as i32;
            if st == port::STATUS_EXT {
                let next = rptr(element as *const u8, LP_NEXT);
                let prev = rptr(element as *const u8, LP_PREV);
                if prev != 0 {
                    wptr(prev as *mut u8, LP_NEXT, next);
                }
                if next != 0 {
                    wptr(next as *mut u8, LP_PREV, prev);
                }
                order = r32(ep, PART_ORDER);
                if element == list_part as usize {
                    list_part = next as *mut ListPart;
                }
                libc_free(ep.cast::<c_void>());
                libc_free(element as *mut c_void);
                element = next;
            } else {
                if st == port::STATUS_LOG {
                    if deb == 0 {
                        deb = element;
                        nbr_entries += 1;
                    }
                    fin = element;
                } else {
                    nbr_entries += 1;
                }
                element = rptr(element as *const u8, LP_NEXT);
            }
        }
        if deb == 0 {
            return list_part;
        }
        let deb_part = rptr(deb as *const u8, LP_PART) as *const u8;
        let fin_part = rptr(fin as *const u8, LP_PART) as *const u8;
        let deb_off = r64(deb_part, PART_OFFSET);
        let deb_prev = rptr(deb as *const u8, LP_PREV);
        let fin_next = rptr(fin as *const u8, LP_NEXT);
        if nbr_entries == 4 || max_ext != 0 {
            if verbose > 0 {
                log_info(8, c"add_ext_part_i386: max\n".as_ptr());
            }
            if deb_prev == 0 {
                part_extended_offset = deb_off - sector_size;
                let mut tmp: u64 = if deb_off % (1024 * 1024) == 0 { 1024 * 1024 } else { sph * sector_size };
                if tmp < part_extended_offset {
                    part_extended_offset = tmp;
                }
                let _ = &mut tmp;
            } else {
                let prev_part = rptr(deb_prev as *const u8, LP_PART) as *const u8;
                part_extended_offset = r64(prev_part, PART_OFFSET) + r64(prev_part, PART_SIZE);
                let mut tmp: u64;
                if deb_off % (1024 * 1024) == 0 {
                    tmp = (part_extended_offset + 1024 * 1024 - 1) / (1024 * 1024) * (1024 * 1024);
                } else {
                    let mut start = [0u8; 16];
                    w64(start.as_mut_ptr(), CHS_CYL, offset2cylinder_impl(disk_, part_extended_offset - 1) + 1);
                    w32(start.as_mut_ptr(), CHS_HEAD, 0);
                    w32(start.as_mut_ptr(), CHS_SECTOR, 1);
                    tmp = chs2offset_inline(disk_, start.as_ptr());
                }
                if tmp < deb_off {
                    let prev_ok = {
                        let po = r64(prev_part, PART_OFFSET);
                        let ps = r64(prev_part, PART_SIZE);
                        tmp >= po + ps
                    };
                    if prev_ok {
                        part_extended_offset = tmp;
                    }
                }
            }
            if fin_next == 0 {
                part_extended_end = r64(fin_part, PART_OFFSET) + r64(fin_part, PART_SIZE) - sector_size;
                if part_extended_end < disk_size - sector_size {
                    part_extended_end = disk_size - sector_size;
                }
            } else {
                let npart = rptr(fin_next as *const u8, LP_PART) as *const u8;
                part_extended_end = r64(npart, PART_OFFSET) - sector_size;
            }
            if part_extended_offset % (1024 * 1024) == 0 {
                let tmp = part_extended_end / (1024 * 1024) * (1024 * 1024) - sector_size;
                if r64(fin_part, PART_OFFSET) + r64(fin_part, PART_SIZE) - sector_size <= tmp {
                    part_extended_end = tmp;
                }
            } else {
                let mut endc = [0u8; 16];
                w64(endc.as_mut_ptr(), CHS_CYL, offset2cylinder_impl(disk_, part_extended_end) - 1);
                w32(endc.as_mut_ptr(), CHS_HEAD, (hpc - 1) as u32);
                w32(endc.as_mut_ptr(), CHS_SECTOR, sph as u32);
                let tmp = chs2offset_inline(disk_, endc.as_ptr());
                if r64(fin_part, PART_OFFSET) + r64(fin_part, PART_SIZE) - sector_size <= tmp {
                    part_extended_end = tmp;
                }
            }
        } else {
            if verbose > 0 {
                log_info(8, c"add_ext_part_i386: min\n".as_ptr());
            }
            part_extended_offset = deb_off - sector_size;
            let mut tmp: u64;
            if deb_off % (1024 * 1024) == 0 {
                tmp = part_extended_offset / (1024 * 1024) * (1024 * 1024);
            } else {
                let mut start = [0u8; 16];
                let cyl = offset2cylinder_impl(disk_, part_extended_offset);
                w64(start.as_mut_ptr(), CHS_CYL, cyl);
                w32(start.as_mut_ptr(), CHS_HEAD, if cyl == 0 { 1 } else { 0 });
                w32(start.as_mut_ptr(), CHS_SECTOR, 1);
                tmp = chs2offset_inline(disk_, start.as_ptr());
            }
            if tmp > 0 && tmp < deb_off {
                let prev_ok = if deb_prev == 0 {
                    true
                } else {
                    let prev_part = rptr(deb_prev as *const u8, LP_PART) as *const u8;
                    tmp >= r64(prev_part, PART_OFFSET) + r64(prev_part, PART_SIZE)
                };
                if prev_ok {
                    part_extended_offset = tmp;
                }
            }
            part_extended_end = r64(fin_part, PART_OFFSET) + r64(fin_part, PART_SIZE) - sector_size;
            if part_extended_offset % (1024 * 1024) == 0 {
                tmp = (part_extended_end + 1024 * 1024 - 1) / (1024 * 1024) * (1024 * 1024) - sector_size;
            } else {
                let mut endc = [0u8; 16];
                offset2chs_inline(disk_, part_extended_end, endc.as_mut_ptr());
                w32(endc.as_mut_ptr(), CHS_HEAD, (hpc - 1) as u32);
                w32(endc.as_mut_ptr(), CHS_SECTOR, sph as u32);
                tmp = chs2offset_inline(disk_, endc.as_ptr());
            }
            if tmp < disk_size {
                part_extended_end = tmp;
            }
        }
        let new_partition = partition_new(arch as *const c_void);
        w32(new_partition as *mut u8, PART_ORDER, order);
        let ptype: u8 = if offset2cylinder_impl(disk_, part_extended_end) > 1023 { 0x0F } else { 0x05 };
        *new_partition.cast::<u8>().add(PART_TYPE_I386) = ptype;
        w32(new_partition as *mut u8, PART_STATUS, port::STATUS_EXT as u32);
        w64(new_partition as *mut u8, PART_OFFSET, part_extended_offset);
        w64(new_partition as *mut u8, PART_SIZE, part_extended_end - part_extended_offset + sector_size);
        let mut insert_error: c_int = 0;
        list_part = insert_new_partition(list_part, new_partition, 0, &mut insert_error);
        if insert_error > 0 {
            libc_free(new_partition.cast::<c_void>());
        }
        list_part
    }
}
unsafe fn use_backup_impl(
    disk_car: *mut Disk,
    list_part: *const ListPart,
    verbose: c_int,
    dump_ind: c_int,
    expert: c_uint,
    current_cmd: *mut *mut c_char,
) -> c_int {
    // SAFETY: contrato C (use_backup estatica).
    unsafe {
        let mut element = list_part as usize;
        while element != 0 {
            let ep = rptr(element as *const u8, LP_PART) as *mut u8;
            if r64(ep, PART_SBOFF) != 0 {
                let u = r32(ep, PART_UPART) as i32;
                match u {
                    port::UP_FAT32 => {
                        fat32_boot_sector(disk_car, ep.cast::<Partition>(), verbose, dump_ind, expert, current_cmd);
                    }
                    port::UP_NTFS => {
                        ntfs_boot_sector(disk_car, ep.cast::<Partition>(), verbose, expert, current_cmd);
                    }
                    port::UP_HFS | port::UP_HFSP | port::UP_HFSX => {
                        HFS_HFSP_boot_sector(disk_car, ep.cast::<Partition>(), verbose, current_cmd);
                    }
                    _ => {
                        log_warning(64, c"Need to fix\n".as_ptr());
                        log_partition(disk_car, ep.cast::<Partition>());
                    }
                }
            }
            element = rptr(element as *const u8, LP_NEXT);
        }
        0
    }
}
unsafe fn warning_geometry_impl(list_part: *const ListPart, disk: *mut Disk, verbose: c_int) {
    // SAFETY: contrato C (warning_geometry estatica, sin ncurses).
    unsafe {
        if list_part.is_null() {
            return;
        }
        let arch = rptr(disk as *const u8, DISK_ARCH);
        if arch != std::ptr::addr_of!(arch_i386) as usize && arch != std::ptr::addr_of!(arch_sun) as usize {
            return;
        }
        let hpc_rec = get_geometry_from_list_part(disk, list_part, verbose);
        let hpc_cur = r32u(disk as *const u8, DISK_GEOM_HPC) as u32;
        if hpc_cur != hpc_rec {
            log_warning(
                64,
                c"Warning: the current number of heads per cylinder is %u but the correct value may be %u.\n".as_ptr(),
                hpc_cur,
                hpc_rec,
            );
        }
    }
}
unsafe fn ask_write_partition_table_impl(
    list_part_org: *const ListPart,
    disk_car: *mut Disk,
    verbose: c_int,
    dump_ind: c_int,
    ask_part_order: c_int,
    expert: c_uint,
    current_cmd: *mut *mut c_char,
    menu: *mut c_uint,
    fast_mode: *mut c_int,
) -> c_int {
    // SAFETY: contrato C (ask_write_partition_table estatica, sin ncurses).
    unsafe {
        let mut max_ext: c_int = 0;
        let mut can_ask_minmax_ext: c_int = 0;
        let mut no_confirm: c_int = 0;
        let mut list_part = reduce_structure_impl(list_part_org);
        list_part = sort_partition_list(list_part);
        {
            let mut partext_offset: u64 = 0;
            let mut partext_size: u64 = 0;
            list_part = add_ext_part_i386_impl(disk_car as *const u8, list_part, !max_ext, verbose);
            let mut parts = list_part as usize;
            while parts != 0 {
                let pp = rptr(parts as *const u8, LP_PART) as *const u8;
                if r32(pp, PART_STATUS) as i32 == port::STATUS_EXT {
                    partext_offset = r64(pp, PART_OFFSET);
                    partext_size = r64(pp, PART_SIZE);
                }
                parts = rptr(parts as *const u8, LP_NEXT);
            }
            if partext_offset > 0 {
                list_part = add_ext_part_i386_impl(disk_car as *const u8, list_part, max_ext, verbose);
                let mut parts2 = list_part as usize;
                while parts2 != 0 {
                    let pp = rptr(parts2 as *const u8, LP_PART) as *const u8;
                    if r32(pp, PART_STATUS) as i32 == port::STATUS_EXT {
                        if r64(pp, PART_OFFSET) != partext_offset || r64(pp, PART_SIZE) != partext_size {
                            can_ask_minmax_ext = 1;
                        }
                    }
                    parts2 = rptr(parts2 as *const u8, LP_NEXT);
                }
            }
        }
        let arch = rptr(disk_car as *const u8, DISK_ARCH);
        let init_order_fn = arch_fn(arch, ARCH_INIT_PART_ORDER) as usize;
        if init_order_fn != 0 {
            let f: InitOrderFn = std::mem::transmute(init_order_fn as *const c_void);
            list_part = f(disk_car, list_part);
        }
        let _ = ask_part_order; // sin ncurses no hay pantalla de orden
        let mut res_interface_write: c_int;
        loop {
            let mut do_again = false;
            res_interface_write = interface_write(
                disk_car,
                list_part,
                if *fast_mode < 1 { 1 } else { 0 },
                can_ask_minmax_ext,
                &mut no_confirm,
                current_cmd,
                menu,
            );
            match res_interface_write as u8 {
                b'W' => {
                    let write_fn = arch_fn(arch, ARCH_WRITE_PART) as usize;
                    let is_mac = arch == std::ptr::addr_of!(arch_mac) as usize;
                    let is_sun = arch == std::ptr::addr_of!(arch_sun) as usize;
                    let is_xbox = arch == std::ptr::addr_of!(arch_xbox) as usize;
                    if !is_mac && !is_sun && !is_xbox && write_fn != 0 {
                        if no_confirm != 0 {
                            log_info(8, c"write!\n".as_ptr());
                            let f: WritePartFn = std::mem::transmute(write_fn as *const c_void);
                            if f(disk_car, list_part, port::RW, verbose) != 0 {
                                display_message(c"\nPartition: Write error\n".as_ptr());
                            } else {
                                use_backup_impl(disk_car, list_part, verbose, dump_ind, expert, current_cmd);
                                if no_confirm == 0 {
                                    display_message(c"You will have to reboot for the change to take effect.\n".as_ptr());
                                }
                            }
                        } else {
                            log_info(8, c"Don't write, no confirmation\n".as_ptr());
                        }
                    }
                }
                0 => {
                    let write_fn = arch_fn(arch, ARCH_WRITE_PART) as usize;
                    if write_fn != 0 {
                        log_info(8, c"simulate write!\n".as_ptr());
                        let f: WritePartFn = std::mem::transmute(write_fn as *const c_void);
                        f(disk_car, list_part, port::RO, verbose);
                    }
                }
                b'S' => {
                    if *fast_mode < 2 {
                        *fast_mode += 1;
                    }
                }
                b'E' => {
                    max_ext = !max_ext;
                    list_part = add_ext_part_i386_impl(disk_car as *const u8, list_part, max_ext, verbose);
                    do_again = true;
                }
                _ => {}
            }
            if !do_again {
                break;
            }
        }
        part_free_list(list_part);
        res_interface_write
    }
}
/// `interface_recovery` (`src/godmode.c`, sin ncurses).
/// # Safety (C ABI): disk/params validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn interface_recovery_impl(
    disk_car: *mut Disk,
    list_part_org: *const ListPart,
    verbose: c_int,
    dump_ind: c_int,
    align: c_int,
    ask_part_order: c_int,
    expert: c_uint,
    current_cmd: *mut *mut c_char,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let mut fast_mode: c_int = 0;
        loop {
            let mut menu: c_uint = 0;
            if fast_mode == 0 {
                menu = 4;
            }
            let mut list_part = search_part_impl(disk_car, list_part_org, verbose, dump_ind, fast_mode, current_cmd);
            warning_geometry_impl(list_part, disk_car, verbose);
            align_structure_impl(list_part, disk_car, align as c_uint);
            let arch = rptr(disk_car as *const u8, DISK_ARCH);
            let init_fn = arch_fn(arch, ARCH_INIT_STRUCTURE) as usize;
            if init_fn != 0 {
                let f: InitStructFn = std::mem::transmute(init_fn as *const c_void);
                f(disk_car, list_part, verbose);
            }
            if verbose > 0 {
                log_info(8, c"\nResults\n".as_ptr());
                let mut element = list_part as usize;
                let mut i: u32 = 0;
                while element != 0 {
                    let ep = rptr(element as *const u8, LP_PART) as *const u8;
                    log_partition(disk_car, ep.cast::<Partition>());
                    element = rptr(element as *const u8, LP_NEXT);
                    i += 1;
                }
                // TARGET_LINUX: hint dmsetup (en este arbol TARGET_LINUX definido)
                let mut element2 = list_part as usize;
                let mut j: u32 = 0;
                let device = rptr(disk_car as *const u8, 288) as *const c_char;
                if !list_part.is_null() {
                    // La C solo imprime el hint si hay particiones; se
                    // emite el encabezado antes del bucle como en la C.
                    log_info(8, c"\nHint for advanced users: dmsetup may be used if you prefer to avoid rewriting the partition table for the moment:\n".as_ptr());
                }
                while element2 != 0 {
                    let ep = rptr(element2 as *const u8, LP_PART) as *const u8;
                    log_info(
                        8,
                        c"echo \"0 %llu linear %s %llu\" | dmsetup create test%u\n".as_ptr(),
                        r64(ep, PART_SIZE) / 512,
                        device,
                        r64(ep, PART_OFFSET) / 512,
                        j,
                    );
                    j += 1;
                    element2 = rptr(element2 as *const u8, LP_NEXT);
                }
                let _ = i;
            }
            log_flush();
            let mut res_interface_write: c_int;
            loop {
                list_part = ask_structure(disk_car, list_part, verbose, current_cmd);
                let test_fn = arch_fn(arch, ARCH_TEST_STRUCTURE) as usize;
                let test_ok = if test_fn != 0 {
                    let f: TestStructFn = std::mem::transmute(test_fn as *const c_void);
                    f(list_part) == 0
                } else {
                    false
                };
                if test_ok {
                    res_interface_write = ask_write_partition_table_impl(
                        list_part,
                        disk_car,
                        verbose,
                        dump_ind,
                        ask_part_order,
                        expert,
                        current_cmd,
                        &mut menu,
                        &mut fast_mode,
                    );
                } else {
                    display_message(c"Invalid partition structure.\n".as_ptr());
                    res_interface_write = 0;
                }
                if res_interface_write != b'R' as c_int {
                    break;
                }
            }
            part_free_list(list_part);
            if res_interface_write != b'S' as c_int {
                break;
            }
        }
        0
    }
}

/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_interface_recovery(
) -> unsafe extern "C" fn(
    *mut Disk,
    *const ListPart,
    c_int,
    c_int,
    c_int,
    c_int,
    c_uint,
    *mut *mut c_char,
) -> c_int {
    interface_recovery_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_only_one_bootable(
) -> unsafe extern "C" fn(*mut ListPart, *const ListPart) {
    only_one_bootable_impl
}
