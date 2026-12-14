//! C ABI de `fnctdsk.c`, escrita a mano (mismo patron que
//! `batch106-rs`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Disk = c_void;
pub type Partition = c_void;
pub type ListPart = c_void;
pub type ListDisk = c_void;

const PART_UPART: usize = 476;
const PART_SIZE: usize = 392;
const PART_FSNAME: usize = 0;
const PART_PARTNAME: usize = 128;
const PART_INFO: usize = 256;
const PART_OFFSET: usize = 384;
const PART_SBORG: usize = 400;
const PART_SBOFF: usize = 408;
const PART_BLOCKSIZE: usize = 420;
const SB_SIZE_OFF: usize = 416;
const PART_UUID: usize = 424;
const PT_GPT: usize = 440;
const PT_I386: usize = 460;
const PT_MAC: usize = 464;
const PT_SUN: usize = 468;
const PT_XBOX: usize = 472;
const PART_STATUS: usize = 480;
const PART_ORDER: usize = 484;
const PART_ERRCODE: usize = 488;
const PART_ARCH: usize = 496;
const DISK_GEOM: usize = 256;
const DISK_DEVICE: usize = 288;
const DISK_MODEL: usize = 296;
const DISK_SERIAL: usize = 304;
const DISK_FW: usize = 312;
const DISK_DESCRIPTION: usize = 320;
const DISK_CLEAN_FN: usize = 360;
const DISK_WRITE_USED: usize = 456;
const DISK_SECTOR_SIZE: usize = 472;
const GEOM_CYL: usize = 0;
const GEOM_HEADS: usize = 8;
const GEOM_SPH: usize = 12;
const LP_PART: usize = 0;
const LP_PREV: usize = 8;
const LP_NEXT: usize = 16;
const LP_REMOVED: usize = 24;
const LD_DISK: usize = 0;
const LD_PREV: usize = 8;
const LD_NEXT: usize = 16;
const CHS_CYL: usize = 0;
const CHS_HEAD: usize = 8;
const CHS_SECT: usize = 12;

const GPT_ENT_TYPE_UNUSED: [u8; 16] = [
    // le32(0x00000000),le16(0),le16(0),0,0,{0...} verificado en harness via guid_cpy en C:
    // GPT_ENT_TYPE_UNUSED = zero GUID
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_info(level: c_uint, fmt: *const c_char, ...);
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn memcpy(dst: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    fn guid_cpy(dst: *mut u8, src: *const u8);
    fn log_partition(disk: *const Disk, partition: *const Partition);
}

unsafe fn geom(disk: *const u8) -> (u64, u32, u32) {
    // SAFETY: offsets medidos.
    unsafe {
        let cyl = (disk.add(DISK_GEOM + GEOM_CYL) as *const u64).read_unaligned();
        let heads = (disk.add(DISK_GEOM + GEOM_HEADS) as *const u32).read_unaligned();
        let sph = (disk.add(DISK_GEOM + GEOM_SPH) as *const u32).read_unaligned();
        (cyl, heads, sph)
    }
}
unsafe fn sector_size(disk: *const u8) -> u64 {
    // SAFETY: offsets medidos.
    unsafe { (disk.add(DISK_SECTOR_SIZE) as *const u64).read_unaligned() }
}
unsafe fn w64(p: *mut u8, off: usize, v: u64) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut u64, v) }
}
unsafe fn wu32(p: *mut u8, off: usize, v: u32) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut u32, v) }
}
unsafe fn w32(p: *mut u8, off: usize, v: i32) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut i32, v) }
}
unsafe fn set_guid(base: *mut u8, off: usize, guid: &[u8; 16]) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::copy_nonoverlapping(guid.as_ptr(), base.add(off), 16); }
}
unsafe fn wbyte(p: *mut u8, off: usize, v: u8) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut u8, v) }
}
unsafe fn r64(p: *const u8, off: usize) -> u64 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const u64).read_unaligned() }
}
unsafe fn cstr_eq(a: *const c_char, b: *const c_char) -> bool {
    // SAFETY: cadenas C validas.
    unsafe {
        if a.is_null() || b.is_null() {
            return false;
        }
        let mut i = 0usize;
        loop {
            if *a.add(i) != *b.add(i) {
                return false;
            }
            if *a.add(i) == 0 {
                return true;
            }
            i += 1;
        }
    }
}

/// `C_H_S2LBA` (`src/fnctdsk.c`).
/// # Safety (C ABI): disk valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn C_H_S2LBA_impl(disk: *const Disk, c: c_uint, h: c_uint, s: c_uint) -> u64 {
    // SAFETY: contrato C.
    unsafe {
        let (_, heads, sph) = geom(disk as *const u8);
        port::c_h_s2lba(c, h, s, heads, sph)
    }
}
/// `CHS2offset` (`src/fnctdsk.c`).
/// # Safety (C ABI): disk/CHS validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn CHS2offset_impl(disk: *const Disk, chs: *const c_void) -> u64 {
    // SAFETY: contrato C.
    unsafe {
        let c = (chs as *const u8).add(CHS_CYL).cast::<u32>().read_unaligned();
        let h = (chs as *const u8).add(CHS_HEAD).cast::<u32>().read_unaligned();
        let s = (chs as *const u8).add(CHS_SECT).cast::<u32>().read_unaligned();
        let (_, heads, sph) = geom(disk as *const u8);
        port::chs2offset(c, h, s, heads, sph, sector_size(disk as *const u8))
    }
}
/// `offset2sector` (`src/fnctdsk.c`).
/// # Safety (C ABI): disk valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn offset2sector_impl(disk: *const Disk, offset: u64) -> c_uint {
    // SAFETY: contrato C.
    unsafe {
        let (_, _h, sph) = geom(disk as *const u8);
        port::offset2sector(offset, sector_size(disk as *const u8), sph)
    }
}
/// `offset2head` (`src/fnctdsk.c`).
/// # Safety (C ABI): disk valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn offset2head_impl(disk: *const Disk, offset: u64) -> c_uint {
    // SAFETY: contrato C.
    unsafe {
        let (_, heads, sph) = geom(disk as *const u8);
        port::offset2head(offset, sector_size(disk as *const u8), sph, heads)
    }
}
/// `offset2cylinder` (`src/fnctdsk.c`).
/// # Safety (C ABI): disk valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn offset2cylinder_impl(disk: *const Disk, offset: u64) -> c_uint {
    // SAFETY: contrato C.
    unsafe {
        let (_, heads, sph) = geom(disk as *const u8);
        port::offset2cylinder(offset, sector_size(disk as *const u8), sph, heads)
    }
}
/// `offset2CHS` (`src/fnctdsk.c`).
/// # Safety (C ABI): disk/CHS validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn offset2CHS_impl(disk: *const Disk, offset: u64, chs: *mut c_void) {
    // SAFETY: contrato C.
    unsafe {
        let (_, heads, sph) = geom(disk as *const u8);
        let (c, h, s) = port::offset2chs(offset, sector_size(disk as *const u8), sph, heads);
        (chs as *mut u8).add(CHS_CYL).cast::<u32>().write_unaligned(c);
        (chs as *mut u8).add(CHS_HEAD).cast::<u32>().write_unaligned(h);
        (chs as *mut u8).add(CHS_SECT).cast::<u32>().write_unaligned(s);
    }
}
/// `dup_partition_t` (`src/fnctdsk.c`): memcpy completo.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dup_partition_t_impl(dst: *mut Partition, src: *const Partition) {
    // SAFETY: contrato C.
    unsafe {
        memcpy(dst.cast::<c_void>(), src.cast::<c_void>(), 504);
    }
}
unsafe fn element_new(part: *mut Partition) -> *mut ListPart {
    // SAFETY: contrato C (element_new estatica).
    unsafe {
        let node = malloc(32) as *mut u8;
        if node.is_null() {
            return std::ptr::null_mut();
        }
        (node.add(LP_PART) as *mut usize).write_unaligned(part as usize);
        (node.add(LP_PREV) as *mut usize).write_unaligned(0);
        (node.add(LP_NEXT) as *mut usize).write_unaligned(0);
        (node.add(LP_REMOVED) as *mut u32).write_unaligned(0);
        node as *mut ListPart
    }
}
unsafe fn lp_part(node: *const u8) -> *mut Partition {
    // SAFETY: offsets medidos.
    unsafe { (node.add(LP_PART) as *const *mut Partition).read_unaligned() }
}
unsafe fn lp_next(node: *const u8) -> *mut ListPart {
    // SAFETY: offsets medidos.
    unsafe { (node.add(LP_NEXT) as *const *mut ListPart).read_unaligned() }
}
/// `insert_new_partition` (`src/fnctdsk.c`).
/// # Safety (C ABI): lista/part/insert_error validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn insert_new_partition_impl(
    list_part: *mut ListPart,
    part: *mut Partition,
    force_insert: c_int,
    insert_error: *mut c_int,
) -> *mut ListPart {
    // SAFETY: contrato C.
    unsafe {
        *insert_error = 0;
        let base = part as *mut u8;
        let p_off = r64(base, PART_OFFSET);
        let p_size = r64(base, PART_SIZE);
        let mut prev: *mut ListPart = std::ptr::null_mut();
        let mut next = list_part;
        loop {
            let insert_here = if next.is_null() {
                true
            } else {
                let np = lp_part(next as *const u8) as *const u8;
                let n_off = r64(np, PART_OFFSET);
                let n_size = r64(np, PART_SIZE);
                let n_sb = r64(np, PART_SBOFF);
                let p_sb = r64(base, PART_SBOFF);
                p_off < n_off
                    || (p_off == n_off
                        && (p_size < n_size
                            || (p_size == n_size && (force_insert == 0 || p_sb < n_sb))))
            };
            if insert_here {
                if force_insert == 0 && !next.is_null() {
                    let np = lp_part(next as *const u8) as *const u8;
                    let same_type = *np.add(PT_I386) == *base.add(PT_I386)
                        && *np.add(PT_MAC) == *base.add(PT_MAC)
                        && *np.add(PT_SUN) == *base.add(PT_SUN)
                        && *np.add(PT_XBOX) == *base.add(PT_XBOX);
                    let n_upart = (np.add(PART_UPART) as *const i32).read_unaligned();
                    let p_upart = (base.add(PART_UPART) as *const i32).read_unaligned();
                    if r64(np, PART_OFFSET) == p_off
                        && r64(np, PART_SIZE) == p_size
                        && same_type
                        && (n_upart == p_upart || p_upart == 0)
                    {
                        let n_status =
                            (np.add(PART_STATUS) as *const i32).read_unaligned();
                        if n_status == 0 {
                            // STATUS_DELETED=0
                            (np.add(PART_STATUS) as *mut i32).write_unaligned(
                                (base.add(PART_STATUS) as *const i32).read_unaligned(),
                            );
                        }
                        *insert_error = 1;
                        return list_part;
                    }
                }
                let node = element_new(part);
                (node as *mut u8).add(LP_NEXT).cast::<usize>().write_unaligned(next as usize);
                (node as *mut u8).add(LP_PREV).cast::<usize>().write_unaligned(prev as usize);
                if !next.is_null() {
                    ((next as *mut u8).add(LP_PREV) as *mut usize).write_unaligned(node as usize);
                }
                if !prev.is_null() {
                    ((prev as *mut u8).add(LP_NEXT) as *mut usize).write_unaligned(node as usize);
                    return list_part;
                }
                return node;
            }
            prev = next;
            next = lp_next(next as *const u8);
        }
    }
}
unsafe fn search_disk(list_disk: *const ListDisk, disk: *const Disk) -> *mut Disk {
    // SAFETY: contrato C (search_disk estatica).
    unsafe {
        let mut tmp = list_disk;
        let want = (disk as *const u8).add(DISK_DEVICE).cast::<*const c_char>().read_unaligned();
        while !tmp.is_null() {
            let d = (tmp as *const usize).read_unaligned() as *const u8;
            let dev = (d.add(DISK_DEVICE) as *const *const c_char).read_unaligned();
            if !dev.is_null() && !want.is_null() && cstr_eq(dev, want) {
                return d as *mut Disk;
            }
            tmp = (tmp as *mut u8).add(LD_NEXT).cast::<*mut ListDisk>().read_unaligned();
        }
        std::ptr::null_mut()
    }
}
/// `insert_new_disk_aux` (`src/fnctdsk.c`).
/// # Safety (C ABI): lista/disk validos (the_disk puede ser nulo).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn insert_new_disk_aux_impl(
    list_disk: *mut ListDisk,
    disk: *mut Disk,
    the_disk: *mut *mut Disk,
) -> *mut ListDisk {
    // SAFETY: contrato C.
    unsafe {
        if disk.is_null() {
            if !the_disk.is_null() {
                *the_disk = std::ptr::null_mut();
            }
            return list_disk;
        }
        let found = search_disk(list_disk, disk);
        if !found.is_null() {
            let clean_fp = (disk as *const u8).add(DISK_CLEAN_FN).cast::<usize>().read_unaligned();
            if clean_fp != 0 {
                let f: unsafe extern "C" fn(*mut Disk) = std::mem::transmute(clean_fp);
                f(disk);
            }
            if !the_disk.is_null() {
                *the_disk = found;
            }
            return list_disk;
        }
        let mut prev: *mut ListDisk = std::ptr::null_mut();
        let mut tmp = list_disk;
        while !tmp.is_null() {
            prev = tmp;
            tmp = (tmp as *mut u8).add(LD_NEXT).cast::<*mut ListDisk>().read_unaligned();
        }
        let node = malloc(24) as *mut u8;
        if node.is_null() {
            return list_disk;
        }
        (node.add(LD_DISK) as *mut usize).write_unaligned(disk as usize);
        (node.add(LD_PREV) as *mut usize).write_unaligned(prev as usize);
        (node.add(LD_NEXT) as *mut usize).write_unaligned(0);
        if !prev.is_null() {
            ((prev as *mut u8).add(LD_NEXT) as *mut usize).write_unaligned(node as usize);
        }
        if !the_disk.is_null() {
            *the_disk = disk;
        }
        if list_disk.is_null() { node as *mut ListDisk } else { list_disk }
    }
}
/// `insert_new_disk` (`src/fnctdsk.c`).
/// # Safety (C ABI): lista/disk validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn insert_new_disk_impl(
    list_disk: *mut ListDisk,
    disk: *mut Disk,
) -> *mut ListDisk {
    // SAFETY: contrato C.
    unsafe { insert_new_disk_aux_impl(list_disk, disk, std::ptr::null_mut()) }
}
/// `delete_list_disk` (`src/fnctdsk.c`).
/// # Safety (C ABI): lista valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn delete_list_disk_impl(list_disk: *mut ListDisk) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let mut write_used: i32 = 0;
        let mut cur = list_disk;
        while !cur.is_null() {
            let next = (cur as *const u8).add(LD_NEXT).cast::<*const ListDisk>().read_unaligned();
            let disk = (cur as *const usize).read_unaligned() as *mut u8;
            let wu = (disk.add(DISK_WRITE_USED) as *const u32).read_unaligned();
            write_used |= wu as i32;
            let clean_fp = (disk.add(DISK_CLEAN_FN) as *const usize).read_unaligned();
            if clean_fp != 0 {
                let f: unsafe extern "C" fn(*mut Disk) = std::mem::transmute(clean_fp);
                f(disk as *mut Disk);
            }
            libc_free(cur.cast::<c_void>());
            cur = next as *mut ListDisk;
        }
        write_used
    }
}
/// `sort_partition_list` (`src/fnctdsk.c`).
/// # Safety (C ABI): lista valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sort_partition_list_impl(list_part: *mut ListPart) -> *mut ListPart {
    // SAFETY: contrato C.
    unsafe {
        let mut new_list: *mut ListPart = std::ptr::null_mut();
        let mut element = list_part;
        while !element.is_null() {
            let next = lp_next(element as *const u8);
            let part = lp_part(element as *const u8);
            let mut insert_error: c_int = 0;
            new_list = insert_new_partition_impl(new_list, part, 0, &mut insert_error);
            if insert_error > 0 {
                libc_free(part.cast::<c_void>());
            }
            libc_free(element.cast::<c_void>());
            element = next;
        }
        new_list
    }
}
/// `gen_sorted_partition_list` (`src/fnctdsk.c`).
/// # Safety (C ABI): lista valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen_sorted_partition_list_impl(
    list_part: *const ListPart,
) -> *mut ListPart {
    // SAFETY: contrato C.
    unsafe {
        let mut new_list: *mut ListPart = std::ptr::null_mut();
        let mut element = list_part;
        while !element.is_null() {
            let part = lp_part(element as *const u8);
            let status = (part as *const u8).add(PART_STATUS).cast::<i32>().read_unaligned();
            if status != 0 {
                // STATUS_DELETED=0 en el enum: ojo, en C STATUS_DELETED es 0 y el resto != 0
                let mut insert_error: c_int = 0;
                new_list = insert_new_partition_impl(new_list, part, 1, &mut insert_error);
            }
            element = lp_next(element as *const u8);
        }
        new_list
    }
}
/// `part_free_list` (`src/fnctdsk.c`).
/// # Safety (C ABI): lista valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn part_free_list_impl(list_part: *mut ListPart) {
    // SAFETY: contrato C.
    unsafe {
        let mut element = list_part;
        while !element.is_null() {
            let next = lp_next(element as *const u8);
            libc_free(lp_part(element as *const u8).cast::<c_void>());
            libc_free(element.cast::<c_void>());
            element = next;
        }
    }
}
/// `part_free_list_only` (`src/fnctdsk.c`).
/// # Safety (C ABI): lista valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn part_free_list_only_impl(list_part: *mut ListPart) {
    // SAFETY: contrato C.
    unsafe {
        let mut element = list_part;
        while !element.is_null() {
            let next = lp_next(element as *const u8);
            libc_free(element.cast::<c_void>());
            element = next;
        }
    }
}
/// `is_part_overlapping` (`src/fnctdsk.c`).
/// # Safety (C ABI): lista valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_part_overlapping_impl(list_part: *const ListPart) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        if list_part.is_null() {
            return 0;
        }
        let mut element = list_part;
        loop {
            let part = lp_part(element as *const u8) as *const u8;
            let next_node = lp_next(element as *const u8);
            if next_node.is_null() {
                return 0;
            }
            let npart = lp_part(next_node as *const u8) as *const u8;
            let pend = r64(part, PART_OFFSET) + r64(part, PART_SIZE) - 1;
            let noff = r64(npart, PART_OFFSET);
            let status = (part.add(PART_STATUS) as *const i32).read_unaligned();
            let nstatus = (npart.add(PART_STATUS) as *const i32).read_unaligned();
            if pend >= noff
                || ((matches!(status, 1 | 2 | 3)) && nstatus == 3 && pend + 1 >= noff)
            {
                return 1;
            }
            element = next_node;
        }
    }
}
/// `partition_reset` (`src/fnctdsk.c`).
/// # Safety (C ABI): partition valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn partition_reset_impl(partition: *mut Partition, arch: *const c_void) {
    // SAFETY: contrato C (sin tocar lba).
    unsafe {
        let base = partition as *mut u8;
        w64(base, PART_SIZE, 0);
        w64(base, PART_SBORG, 0);
        w64(base, PART_SBOFF, 0);
        wu32(base, SB_SIZE_OFF, 0);
        wu32(base, PART_BLOCKSIZE, 0);
        wbyte(base, PT_I386, 0x00); // P_NO_OS
        wbyte(base, PT_SUN, 255); // PSUN_UNK
        wbyte(base, PT_MAC, 8); // PMAC_UNK
        wbyte(base, PT_XBOX, 0); // PXBOX_UNK
        set_guid(base, PT_GPT, &GPT_ENT_TYPE_UNUSED);
        guid_cpy(base.add(PART_UUID), GPT_ENT_TYPE_UNUSED.as_ptr());
        w32(base, PART_UPART, 0); // UP_UNK
        w32(base, PART_STATUS, 0); // STATUS_DELETED
        wu32(base, PART_ORDER, 255); // NO_ORDER
        w32(base, PART_ERRCODE, 0); // BAD_NOERR
        *base.add(PART_FSNAME) = 0;
        *base.add(PART_PARTNAME) = 0;
        *base.add(PART_INFO) = 0;
        (base.add(PART_ARCH) as *mut usize).write_unaligned(arch as *const () as usize);
    }
}
/// `partition_new` (`src/fnctdsk.c`).
/// # Safety (C ABI): puro (malloc + reset).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn partition_new_impl(arch: *const c_void) -> *mut Partition {
    // SAFETY: contrato C.
    unsafe {
        let p = malloc(504) as *mut Partition;
        if !p.is_null() {
            partition_reset_impl(p, arch);
        }
        p
    }
}
unsafe fn geom_aux(
    disk: *const Disk,
    list_part: *const ListPart,
    verbose: c_int,
) -> u32 {
    // SAFETY: contrato C (get_geometry_from_list_part_aux).
    unsafe {
        let (_, heads, _sph) = geom(disk as *const u8);
        let mut nbr: u32 = 0;
        let mut element = list_part;
        while !element.is_null() {
            let part = lp_part(element as *const u8) as *const u8;
            let off = r64(part, PART_OFFSET);
            let end = off + r64(part, PART_SIZE) - 1;
            let ss = offset2sector_impl(disk, off);
            let sh = offset2head_impl(disk, off);
            let eh = offset2head_impl(disk, end);
            nbr += port::geom_score_part((0, sh, ss), (0, eh, 0), heads);
            element = lp_next(element as *const u8);
        }
        if nbr > 0 {
            log_info(8, c"get_geometry_from_list_part_aux head=%u nbr=%u\n".as_ptr(), heads, nbr);
            if verbose > 1 {
                let mut element2 = list_part;
                while !element2.is_null() {
                    let part = lp_part(element2 as *const u8) as *const u8;
                    let off = r64(part, PART_OFFSET);
                    let end = off + r64(part, PART_SIZE) - 1;
                    if offset2sector_impl(disk, off) == 1
                        && offset2head_impl(disk, off) <= 1
                        && offset2head_impl(disk, end) == heads.wrapping_sub(1)
                    {
                        log_partition(disk, lp_part(element2 as *const u8));
                    }
                    element2 = lp_next(element2 as *const u8);
                }
            }
        }
        nbr
    }
}
/// `get_geometry_from_list_part` (`src/fnctdsk.c`).
/// # Safety (C ABI): disk/lista validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_geometry_from_list_part_impl(
    disk: *const Disk,
    list_part: *const ListPart,
    verbose: c_int,
) -> c_uint {
    // SAFETY: contrato C.
    unsafe {
        let mut copy = vec![0u8; 480];
        memcpy(copy.as_mut_ptr() as *mut c_void, disk.cast::<c_void>(), 480);
        let mut heads_per_cylinder = (disk as *const u8).add(DISK_GEOM + GEOM_HEADS).cast::<c_uint>().read_unaligned();
        let mut best_score = geom_aux(copy.as_ptr() as *const Disk, list_part, verbose);
        for &h in port::HEAD_LIST.iter() {
            (copy.as_mut_ptr().add(DISK_GEOM + GEOM_HEADS) as *mut u32).write_unaligned(h);
            let score = geom_aux(copy.as_ptr() as *const Disk, list_part, verbose);
            if score >= best_score {
                best_score = score;
                heads_per_cylinder = h;
            }
        }
        heads_per_cylinder
    }
}
/// `size_to_unit` (`src/fnctdsk.c`).
/// # Safety (C ABI): buffer de 100 bytes valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn size_to_unit_impl(disk_size: u64, buffer: *mut c_char) {
    // SAFETY: contrato C.
    unsafe {
        let s = port::size_to_unit(disk_size);
        let mut i = 0usize;
        for &b in s.as_bytes() {
            *buffer.add(i) = b as c_char;
            i += 1;
        }
        *buffer.add(i) = 0;
    }
}
/// `log_disk_list` (`src/fnctdsk.c`).
/// # Safety (C ABI): lista valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn log_disk_list_impl(list_disk: *const ListDisk) {
    // SAFETY: contrato C.
    unsafe {
        log_info(8, c"Hard disk list\n".as_ptr());
        let mut cur = list_disk;
        while !cur.is_null() {
            let disk = (cur as *const usize).read_unaligned() as *const u8;
            let fp = (disk.add(DISK_DESCRIPTION) as *const usize).read_unaligned();
            let desc = if fp != 0 {
                let f: unsafe extern "C" fn(*const Disk) -> *const c_char =
                    std::mem::transmute(fp);
                f(disk as *const Disk)
            } else {
                std::ptr::null()
            };
            log_info(
                8,
                c"%s, sector size=%u".as_ptr(),
                desc,
                (disk.add(DISK_SECTOR_SIZE) as *const u64).read_unaligned() as u32,
            );
            let model = (disk.add(DISK_MODEL) as *const *const c_char).read_unaligned();
            if !model.is_null() {
                log_info(8, c" - %s".as_ptr(), model);
            }
            let serial = (disk.add(DISK_SERIAL) as *const *const c_char).read_unaligned();
            if !serial.is_null() {
                log_info(8, c", S/N:%s".as_ptr(), serial);
            }
            let fw = (disk.add(DISK_FW) as *const *const c_char).read_unaligned();
            if !fw.is_null() {
                log_info(8, c", FW:%s".as_ptr(), fw);
            }
            log_info(8, c"\n".as_ptr());
            cur = (cur as *const u8).add(LD_NEXT).cast::<*const ListDisk>().read_unaligned();
        }
        log_info(8, c"\n".as_ptr());
    }
}

// Getters para el harness shadow.
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_C_H_S2LBA() -> unsafe extern "C" fn(*const Disk, c_uint, c_uint, c_uint) -> u64 {
    C_H_S2LBA_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_CHS2offset() -> unsafe extern "C" fn(*const Disk, *const c_void) -> u64 {
    CHS2offset_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_offset2sector() -> unsafe extern "C" fn(*const Disk, u64) -> c_uint {
    offset2sector_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_offset2head() -> unsafe extern "C" fn(*const Disk, u64) -> c_uint {
    offset2head_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_offset2cylinder() -> unsafe extern "C" fn(*const Disk, u64) -> c_uint {
    offset2cylinder_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_offset2CHS() -> unsafe extern "C" fn(*const Disk, u64, *mut c_void) {
    offset2CHS_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_dup_partition_t() -> unsafe extern "C" fn(*mut Partition, *const Partition) {
    dup_partition_t_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_insert_new_disk_aux() -> unsafe extern "C" fn(*mut ListDisk, *mut Disk, *mut *mut Disk) -> *mut ListDisk {
    insert_new_disk_aux_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_insert_new_disk() -> unsafe extern "C" fn(*mut ListDisk, *mut Disk) -> *mut ListDisk {
    insert_new_disk_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_insert_new_partition() -> unsafe extern "C" fn(*mut ListPart, *mut Partition, c_int, *mut c_int) -> *mut ListPart {
    insert_new_partition_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_delete_list_disk() -> unsafe extern "C" fn(*mut ListDisk) -> c_int {
    delete_list_disk_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_sort_partition_list() -> unsafe extern "C" fn(*mut ListPart) -> *mut ListPart {
    sort_partition_list_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_gen_sorted_partition_list() -> unsafe extern "C" fn(*const ListPart) -> *mut ListPart {
    gen_sorted_partition_list_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_part_free_list() -> unsafe extern "C" fn(*mut ListPart) {
    part_free_list_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_part_free_list_only() -> unsafe extern "C" fn(*mut ListPart) {
    part_free_list_only_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_is_part_overlapping() -> unsafe extern "C" fn(*const ListPart) -> c_int {
    is_part_overlapping_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_partition_reset() -> unsafe extern "C" fn(*mut Partition, *const c_void) {
    partition_reset_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_partition_new() -> unsafe extern "C" fn(*const c_void) -> *mut Partition {
    partition_new_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_get_geometry_from_list_part() -> unsafe extern "C" fn(*const Disk, *const ListPart, c_int) -> c_uint {
    get_geometry_from_list_part_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_size_to_unit() -> unsafe extern "C" fn(u64, *mut c_char) {
    size_to_unit_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_log_disk_list() -> unsafe extern "C" fn(*const ListDisk) {
    log_disk_list_impl
}
