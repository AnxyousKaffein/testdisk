//! C ABI de `partgpt.c`, escrita a mano (mismo patron que
//! `batch109-rs`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Disk = c_void;
pub type Partition = c_void;
pub type ListPart = c_void;

const PART_OFFSET: usize = 384;
const PART_SIZE: usize = 392;
const PART_UUID: usize = 424;
const PART_TYPE_GPT: usize = 440;
const PART_STATUS: usize = 480;
const PART_ORDER: usize = 484;
const PART_PARTNAME: usize = 128;
const DISK_SIZE: usize = 280;
const DISK_PREAD_FN: usize = 336;
const DISK_SECTOR_SIZE: usize = 472;
const LP_PART: usize = 0;
const LP_NEXT: usize = 16;
const LP_REMOVED: usize = 24;
const GPT_HDR_REVISION: u32 = 0x0001_0000;

const STATUS_DELETED: i32 = 0;
const STATUS_PRIM: i32 = 1;

const GPT_MS_BASIC_DATA: [u8; 16] = [0xa2,0xa0,0xd0,0xeb,0xe5,0xb9,0x33,0x44,0x87,0xc0,0x68,0xb6,0xb7,0x26,0x99,0xc7];
const GPT_MS_RESERVED: [u8; 16] = [0x16,0xe3,0xc9,0xe3,0x5c,0x0b,0xb8,0x4d,0x81,0x7d,0xf9,0x2d,0xf0,0x02,0x15,0xae];
const GPT_LINUX_RAID: [u8; 16] = [0x0f,0x88,0x9d,0xa1,0xfc,0x05,0x3b,0x4d,0xa0,0x06,0x74,0x3f,0x0f,0x84,0x91,0x1e];
const GPT_LINUX_LVM: [u8; 16] = [0x79,0xd3,0xd6,0xe6,0x07,0xf5,0xc2,0x44,0xa2,0x3c,0x23,0x8f,0x2a,0x3d,0xf9,0x28];
const GPT_MAC_HFS: [u8; 16] = [0x00,0x53,0x46,0x48,0x00,0x00,0xaa,0x11,0xaa,0x11,0x00,0x30,0x65,0x43,0xec,0xac];
const GPT_MAC_APFS: [u8; 16] = [0xef,0x57,0x34,0x7c,0x00,0x00,0xaa,0x11,0xaa,0x11,0x00,0x30,0x65,0x43,0xec,0xac];
const GPT_BEOS_BFS: [u8; 16] = [0x31,0x53,0x46,0x42,0xa3,0x3b,0xf1,0x10,0x80,0x2a,0x48,0x61,0x69,0x6b,0x75,0x21];

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_info(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_error(level: c_uint, fmt: *const c_char, ...);
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> c_int;
    fn memcpy(dst: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    fn partition_new(arch: *const c_void) -> *mut Partition;
    fn insert_new_partition(
        list: *mut ListPart,
        part: *mut Partition,
        force: c_int,
        err: *mut c_int,
    ) -> *mut ListPart;
    fn gen_sorted_partition_list(list: *const ListPart) -> *mut ListPart;
    fn is_part_overlapping(list: *const ListPart) -> c_int;
    fn part_free_list_only(list: *mut ListPart);
    fn screen_buffer_reset();
    #[link_name = "screen_buffer_add"]
    fn screen_buffer_add_raw(fmt: *const c_char, ...);
    fn screen_buffer_to_log();
    fn aff_part_buffer(options: c_int, disk: *const Disk, partition: *const Partition);
    fn log_partition(disk: *const Disk, partition: *const Partition);
    fn log_set_levels(levels: c_uint) -> c_uint;
    fn guid_cmp(a: *const u8, b: *const u8) -> c_int;
    fn guid_cpy(dst: *mut u8, src: *const u8);
    fn UCSle2str(dst: *mut c_char, src: *const u16, len: usize);
    fn get_crc32(data: *const c_void, len: usize, crc: u32) -> u32;
    fn write_part_gpt(disk: *mut Disk, list: *const ListPart, ro: c_int, verbose: c_int) -> c_int;
    fn check_linux(disk: *mut Disk, partition: *mut Partition, verbose: c_int) -> c_int;
    fn check_FAT(disk: *mut Disk, partition: *mut Partition, verbose: c_int) -> c_int;
    fn check_NTFS(disk: *mut Disk, partition: *mut Partition, verbose: c_int, b: c_int) -> c_int;
    fn check_exFAT(disk: *mut Disk, partition: *mut Partition) -> c_int;
    fn check_ReFS(disk: *mut Disk, partition: *mut Partition) -> c_int;
    fn check_APFS(disk: *mut Disk, partition: *mut Partition) -> c_int;
    fn check_HFS(disk: *mut Disk, partition: *mut Partition, verbose: c_int) -> c_int;
    fn check_HFSP(disk: *mut Disk, partition: *mut Partition, verbose: c_int) -> c_int;
    fn check_LVM(disk: *mut Disk, partition: *mut Partition, verbose: c_int) -> c_int;
    fn check_LVM2(disk: *mut Disk, partition: *mut Partition, verbose: c_int) -> c_int;
    fn check_MD(disk: *mut Disk, partition: *mut Partition, verbose: c_int) -> c_int;
    fn check_BeFS(disk: *mut Disk, partition: *mut Partition) -> c_int;
    fn save_header(disk: *mut Disk, partition: *const Partition, verbose: c_int) -> c_int;
    fn ask_number_cli(cmd: *mut *mut c_char, def: u64, min: u64, max: u64, msg: *const c_char) -> u64;
    fn check_command(cmd: *mut *mut c_char, needle: *const c_char, len: usize) -> c_int;
    fn skip_comma_in_command(cmd: *mut *mut c_char);
    fn change_part_type_cli(disk: *const Disk, partition: *mut Partition, cmd: *mut *mut c_char);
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
unsafe fn r64(p: *const u8, off: usize) -> u64 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const u64).read_unaligned() }
}
unsafe fn le32_at(b: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([
        b.get(off).copied().unwrap_or(0),
        b.get(off + 1).copied().unwrap_or(0),
        b.get(off + 2).copied().unwrap_or(0),
        b.get(off + 3).copied().unwrap_or(0),
    ])
}
unsafe fn le64_at(b: &[u8], off: usize) -> u64 {
    let mut a = [0u8; 8];
    for i in 0..8 {
        a[i] = b.get(off + i).copied().unwrap_or(0);
    }
    u64::from_le_bytes(a)
}
unsafe fn lp_part(node: *const u8) -> *mut Partition {
    // SAFETY: offsets medidos.
    unsafe { (node.add(LP_PART) as *const *mut Partition).read_unaligned() }
}
unsafe fn lp_next(node: *const u8) -> *mut ListPart {
    // SAFETY: offsets medidos.
    unsafe { (node.add(LP_NEXT) as *const *mut ListPart).read_unaligned() }
}
unsafe fn guid_is_unused(g: &[u8]) -> bool {
    // SAFETY: GUID de 16 bytes en el buffer.
    unsafe { g.iter().take(16).all(|&b| b == 0) }
}
unsafe fn check_part_gpt_impl(
    disk: *mut Disk,
    verbose: c_int,
    partition: *mut Partition,
    saveheader: c_int,
) -> c_int {
    // SAFETY: contrato C (check_part_gpt).
    unsafe {
        let base = partition as *const u8;
        let gpt_type = std::slice::from_raw_parts(base.add(PART_TYPE_GPT), 16);
        let mut guid = [0u8; 16];
        guid.copy_from_slice(gpt_type);
        let mut ret = 0;
        let old_levels = log_set_levels(0);
        if guid == GPT_MS_BASIC_DATA || guid == GPT_MS_RESERVED {
            ret = check_FAT(disk, partition, verbose);
            if ret != 0 {
                ret = check_exFAT(disk, partition);
            }
            if ret != 0 {
                ret = check_NTFS(disk, partition, verbose, 0);
            }
            if ret != 0 {
                ret = check_ReFS(disk, partition);
            }
            if ret != 0 {
                ret = check_linux(disk, partition, verbose);
            }
            if ret != 0 {
                screen_buffer_add_raw(c"No FAT, NTFS, ext2, JFS, Reiser, cramfs or XFS marker\n".as_ptr());
            }
        } else if guid == GPT_LINUX_RAID {
            ret = check_MD(disk, partition, verbose);
            if ret != 0 {
                screen_buffer_add_raw(c"Invalid RAID superblock\n".as_ptr());
            }
        } else if guid == GPT_LINUX_LVM {
            ret = check_LVM(disk, partition, verbose);
            if ret != 0 {
                ret = check_LVM2(disk, partition, verbose);
            }
            if ret != 0 {
                screen_buffer_add_raw(c"No LVM or LVM2 structure\n".as_ptr());
            }
        } else if guid == GPT_MAC_HFS {
            ret = check_HFS(disk, partition, verbose);
            if ret != 0 {
                ret = check_HFSP(disk, partition, verbose);
            }
            if ret != 0 {
                screen_buffer_add_raw(c"No HFS or HFS+ structure\n".as_ptr());
            }
        } else if guid == GPT_MAC_APFS {
            ret = check_APFS(disk, partition);
            if ret != 0 {
                screen_buffer_add_raw(c"No valid APFS structure\n".as_ptr());
            }
        } else if guid == GPT_BEOS_BFS {
            ret = check_BeFS(disk, partition);
            if ret != 0 {
                screen_buffer_add_raw(c"No BFS structure\n".as_ptr());
            }
        }
        log_set_levels(old_levels);
        if ret != 0 {
            log_error(128, c"check_part_gpt failed for partition\n".as_ptr());
            log_partition(disk, partition);
            aff_part_buffer(1 | 2, disk, partition);
            if saveheader > 0 {
                save_header(disk, partition, verbose);
            }
        }
        ret
    }
}
unsafe fn read_part_gpt_aux_impl(
    disk: *mut Disk,
    verbose: c_int,
    saveheader: c_int,
    hdr_lba: u64,
) -> *mut ListPart {
    // SAFETY: contrato C (read_part_gpt_aux).
    unsafe {
        let sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
        let disk_size = r64(disk as *const u8, DISK_SIZE);
        let gpt_heap = malloc(sector as usize) as *mut u8;
        if gpt_heap.is_null() {
            return std::ptr::null_mut();
        }
        if disk_pread(disk, gpt_heap.cast::<c_void>(), sector as usize, hdr_lba * sector) != sector as usize {
            libc_free(gpt_heap.cast::<c_void>());
            return std::ptr::null_mut();
        }
        let hdr = std::slice::from_raw_parts(gpt_heap, sector as usize);
        if &hdr[0..8] != b"EFI PART" {
            screen_buffer_add_raw(c"Bad GPT partition, invalid signature.\n".as_ptr());
            libc_free(gpt_heap.cast::<c_void>());
            return std::ptr::null_mut();
        }
        let hdr_size = le32_at(hdr, 12);
        let hdr_lba_self = le64_at(hdr, 24);
        let hdr_lba_alt = le64_at(hdr, 32);
        let hdr_lba_start = le64_at(hdr, 40);
        let hdr_lba_end = le64_at(hdr, 48);
        let hdr_lba_table = le64_at(hdr, 72);
        let hdr_entries = le32_at(hdr, 80);
        let hdr_entsz = le32_at(hdr, 84);
        if verbose > 0 {
            log_info(8, c"hdr_size=%llu\n".as_ptr(), u64::from(hdr_size));
            log_info(8, c"hdr_lba_self=%llu\n".as_ptr(), hdr_lba_self);
            let expected_alt = if hdr_lba == 1 {
                (disk_size - 1) / sector
            } else {
                1
            };
            log_info(
                8,
                c"hdr_lba_alt=%llu (expected %llu)\n".as_ptr(),
                hdr_lba_alt,
                expected_alt,
            );
            log_info(8, c"hdr_lba_start=%llu\n".as_ptr(), hdr_lba_start);
            log_info(8, c"hdr_lba_end=%llu\n".as_ptr(), hdr_lba_end);
            log_info(8, c"hdr_lba_table=%llu\n".as_ptr(), hdr_lba_table);
            log_info(8, c"hdr_entries=%llu\n".as_ptr(), u64::from(hdr_entries));
            log_info(8, c"hdr_entsz=%llu\n".as_ptr(), u64::from(hdr_entsz));
        }
        if hdr_size < 92 || u64::from(hdr_size) > sector {
            screen_buffer_add_raw(c"GPT: invalid header size.\n".as_ptr());
            libc_free(gpt_heap.cast::<c_void>());
            return std::ptr::null_mut();
        }
        {
            let origcrc = le32_at(hdr, 16);
            let saved = [hdr[16], hdr[17], hdr[18], hdr[19]];
            *gpt_heap.add(16) = 0;
            *gpt_heap.add(17) = 0;
            *gpt_heap.add(18) = 0;
            *gpt_heap.add(19) = 0;
            let crc = get_crc32(gpt_heap.cast::<c_void>(), hdr_size as usize, 0xFFFF_FFFF) ^ 0xFFFF_FFFF;
            // restaurar (le32(origcrc) en host little-endian = bytes LE)
            *gpt_heap.add(16) = saved[0];
            *gpt_heap.add(17) = saved[1];
            *gpt_heap.add(18) = saved[2];
            *gpt_heap.add(19) = saved[3];
            if crc != origcrc {
                screen_buffer_add_raw(c"Bad GPT partition, invalid header checksum.\n".as_ptr());
                libc_free(gpt_heap.cast::<c_void>());
                return std::ptr::null_mut();
            }
        }
        if hdr_lba_self != hdr_lba {
            screen_buffer_add_raw(c"Bad GPT partition, invalid LBA self location.\n".as_ptr());
            libc_free(gpt_heap.cast::<c_void>());
            return std::ptr::null_mut();
        }
        if hdr_lba_start >= hdr_lba_end {
            screen_buffer_add_raw(c"Bad GPT partition, invalid LBA start/end location.\n".as_ptr());
            libc_free(gpt_heap.cast::<c_void>());
            return std::ptr::null_mut();
        }
        if le32_at(hdr, 8) != GPT_HDR_REVISION {
            screen_buffer_add_raw(c"GPT: Warning - not revision 1.0\n".as_ptr());
        }
        if le32_at(hdr, 20) != 0 {
            screen_buffer_add_raw(c"GPT: Warning - __reserved!=0\n".as_ptr());
        }
        if hdr_entries == 0 || hdr_entries > 4096 {
            screen_buffer_add_raw(
                c"GPT: invalid number (%u) of partition entries.\n".as_ptr(),
                hdr_entries,
            );
            libc_free(gpt_heap.cast::<c_void>());
            return std::ptr::null_mut();
        }
        if hdr_entsz % 8 != 0 || hdr_entsz < 128 || hdr_entsz > 4096 {
            screen_buffer_add_raw(c"GPT: invalid partition entry size.\n".as_ptr());
            libc_free(gpt_heap.cast::<c_void>());
            return std::ptr::null_mut();
        }
        let entries_size = hdr_entries.wrapping_mul(hdr_entsz);
        if entries_size < 16384 {
            screen_buffer_add_raw(c"GPT: A minimum of 16,384 bytes of space must be reserved for the GUID Partition Entry array.\n".as_ptr());
            libc_free(gpt_heap.cast::<c_void>());
            return std::ptr::null_mut();
        }
        let entries_offset = hdr_lba_table * sector;
        if hdr_lba == 1 {
            if hdr_lba_self + u64::from(hdr_size) - 1 >= entries_offset
                || entries_offset >= hdr_lba_start * sector
            {
                screen_buffer_add_raw(c"GPT: The primary GUID Partition Entry array must be located after the primary GUID Partition Table Header and end before the FirstUsableLBA.\n".as_ptr());
                libc_free(gpt_heap.cast::<c_void>());
                return std::ptr::null_mut();
            }
        }
        let entries_heap = malloc(entries_size as usize) as *mut u8;
        if entries_heap.is_null() {
            libc_free(gpt_heap.cast::<c_void>());
            return std::ptr::null_mut();
        }
        if disk_pread(disk, entries_heap.cast::<c_void>(), entries_size as usize, entries_offset) != entries_size as usize {
            libc_free(entries_heap.cast::<c_void>());
            libc_free(gpt_heap.cast::<c_void>());
            return std::ptr::null_mut();
        }
        {
            let crc = get_crc32(entries_heap.cast::<c_void>(), entries_size as usize, 0xFFFF_FFFF) ^ 0xFFFF_FFFF;
            if crc != le32_at(hdr, 88) {
                screen_buffer_add_raw(c"Bad GPT partition entries, invalid checksum.\n".as_ptr());
                libc_free(entries_heap.cast::<c_void>());
                libc_free(gpt_heap.cast::<c_void>());
                return std::ptr::null_mut();
            }
        }
        let mut new_list: *mut ListPart = std::ptr::null_mut();
        for i in 0..hdr_entries {
            let off = (i as usize) * (hdr_entsz as usize);
            let ent = std::slice::from_raw_parts(entries_heap.add(off), hdr_entsz as usize);
            let type_guid: [u8; 16] = ent[0..16].try_into().unwrap();
            if !guid_is_unused(&type_guid) {
                let start = le64_at(ent, 32);
                let end = le64_at(ent, 40);
                if start < end {
                    let mut insert_error: c_int = 0;
                    let new_part = partition_new(arch_gpt_addr());
                    let nb = new_part as *mut u8;
                    wu32(nb, PART_ORDER, i + 1);
                    guid_cpy(nb.add(PART_UUID), ent.as_ptr().add(16));
                    guid_cpy(nb.add(PART_TYPE_GPT), ent.as_ptr());
                    w64(nb, PART_OFFSET, start * sector);
                    w64(nb, PART_SIZE, (end - start + 1) * sector);
                    w32(nb, PART_STATUS, STATUS_PRIM);
                    UCSle2str(
                        nb.add(PART_PARTNAME) as *mut c_char,
                        ent.as_ptr().add(56) as *const u16,
                        36,
                    );
                    check_part_gpt_impl(disk, verbose, new_part, saveheader);
                    aff_part_buffer(1 | 2, disk, new_part);
                    new_list = insert_new_partition(new_list, new_part, 0, &mut insert_error);
                    if insert_error > 0 {
                        libc_free(new_part.cast::<c_void>());
                    }
                }
            }
        }
        libc_free(entries_heap.cast::<c_void>());
        libc_free(gpt_heap.cast::<c_void>());
        new_list
    }
}
/// `read_part_gpt` (`src/partgpt.c`).
/// # Safety (C ABI): disk valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn read_part_gpt_impl(
    disk: *mut Disk,
    verbose: c_int,
    saveheader: c_int,
) -> *mut ListPart {
    // SAFETY: contrato C.
    unsafe {
        screen_buffer_reset();
        let l = read_part_gpt_aux_impl(disk, verbose, saveheader, 1);
        if !l.is_null() {
            return l;
        }
        screen_buffer_add_raw(c"Trying alternate GPT\n".as_ptr());
        let last = (r64(disk as *const u8, DISK_SIZE) - 1) / r64(disk as *const u8, DISK_SECTOR_SIZE);
        let l2 = read_part_gpt_aux_impl(disk, verbose, saveheader, last);
        screen_buffer_to_log();
        l2
    }
}
unsafe fn arch_gpt_addr() -> *const c_void {
    #[cfg(feature = "shadow")]
    {
        std::ptr::addr_of!(rust_anything_arch_gpt_obj) as *const c_void
    }
    #[cfg(not(feature = "shadow"))]
    {
        std::ptr::addr_of!(arch_gpt) as *const c_void
    }
}
unsafe fn set_next_status_gpt_impl(partition: *mut Partition) {
    // SAFETY: contrato C.
    unsafe {
        let base = partition as *mut u8;
        let st = (base.add(PART_STATUS) as *const i32).read_unaligned();
        w32(base, PART_STATUS, if st == STATUS_DELETED { STATUS_PRIM } else { STATUS_DELETED });
    }
}
/// `test_structure_gpt` (`src/partgpt.c`).
/// # Safety (C ABI): lista valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn test_structure_gpt_impl(list_part: *const ListPart) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let sorted = gen_sorted_partition_list(list_part);
        let res = is_part_overlapping(sorted);
        part_free_list_only(sorted);
        res
    }
}
unsafe fn init_structure_gpt_impl(_disk: *const Disk, list_part: *mut ListPart, _verbose: c_int) {
    // SAFETY: contrato C (init_structure_gpt).
    unsafe {
        let mut el = list_part;
        while !el.is_null() {
            ((el as *mut u8).add(LP_REMOVED) as *mut u32).write_unaligned(0);
            el = lp_next(el as *const u8);
        }
        let mut new_list: *mut ListPart = std::ptr::null_mut();
        let mut el = list_part;
        while !el.is_null() {
            let part = lp_part(el as *const u8) as *const u8;
            let mut e2 = lp_next(el as *const u8);
            while !e2.is_null() {
                let part2 = lp_part(e2 as *const u8) as *const u8;
                if r64(part, PART_OFFSET) + r64(part, PART_SIZE) - 1 >= r64(part2, PART_OFFSET) {
                    ((el as *mut u8).add(LP_REMOVED) as *mut u32).write_unaligned(1);
                    ((e2 as *mut u8).add(LP_REMOVED) as *mut u32).write_unaligned(1);
                }
                e2 = lp_next(e2 as *const u8);
            }
            if (el as *const u8).add(LP_REMOVED).cast::<u32>().read_unaligned() == 0 {
                let mut err: c_int = 0;
                new_list = insert_new_partition(new_list, lp_part(el as *const u8), 0, &mut err);
            }
            el = lp_next(el as *const u8);
        }
        let mut el = new_list;
        while !el.is_null() {
            let part = lp_part(el as *const u8) as *mut u8;
            w32(part, PART_STATUS, STATUS_PRIM);
            el = lp_next(el as *const u8);
        }
        if test_structure_gpt_impl(new_list) != 0 {
            let mut el = new_list;
            while !el.is_null() {
                let part = lp_part(el as *const u8) as *mut u8;
                w32(part, PART_STATUS, STATUS_DELETED);
                el = lp_next(el as *const u8);
            }
        }
        part_free_list_only(new_list);
    }
}
/// `init_part_order_gpt` (estatica; expuesta para el harness).
/// # Safety (C ABI): lista valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_part_order_gpt_impl(
    _disk: *const Disk,
    list_part: *mut ListPart,
) -> *mut ListPart {
    // SAFETY: contrato C.
    unsafe {
        let mut order: u32 = 1;
        let mut el = list_part;
        while !el.is_null() {
            let part = lp_part(el as *const u8) as *const u8;
            if r64(part, PART_SIZE) > 0 {
                if guid_cmp(part.add(PART_TYPE_GPT), port::GPT_ENT_TYPE_UNUSED.as_ptr()) != 0 {
                    wu32(part as *mut u8, PART_ORDER, order);
                    order += 1;
                }
            }
            el = lp_next(el as *const u8);
        }
        list_part
    }
}
/// `add_partition_gpt_cli` (`src/partgpt.c`).
/// # Safety (C ABI): disk/lista/cmd validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn add_partition_gpt_cli_impl(
    disk: *mut Disk,
    list_part: *mut ListPart,
    current_cmd: *mut *mut c_char,
) -> *mut ListPart {
    // SAFETY: contrato C.
    unsafe {
        let sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
        let disk_size = r64(disk as *const u8, DISK_SIZE);
        let new_part = partition_new(arch_gpt_addr());
        let base = new_part as *mut u8;
        w64(base, PART_OFFSET, sector);
        w64(base, PART_SIZE, disk_size - sector);
        loop {
            skip_comma_in_command(current_cmd);
            if check_command(current_cmd, c"s,".as_ptr(), 2) == 0 {
                let old_off = r64(base, PART_OFFSET);
                let chosen = ask_number_cli(
                    current_cmd,
                    old_off / sector,
                    1,
                    (disk_size - 1) / sector,
                    c"Enter the starting sector ".as_ptr(),
                );
                let new_off = chosen * sector;
                w64(base, PART_OFFSET, new_off);
                let cur_size = r64(base, PART_SIZE);
                w64(base, PART_SIZE, cur_size + old_off - new_off);
            } else if check_command(current_cmd, c"S,".as_ptr(), 2) == 0 {
                let cur_off = r64(base, PART_OFFSET);
                let chosen = ask_number_cli(
                    current_cmd,
                    (cur_off + r64(base, PART_SIZE) - 1) / sector,
                    cur_off / sector,
                    (disk_size - 1) / sector,
                    c"Enter the ending sector ".as_ptr(),
                );
                let new_size = chosen * sector + sector - cur_off;
                w64(base, PART_SIZE, new_size);
            } else if check_command(current_cmd, c"T,".as_ptr(), 2) == 0 {
                change_part_type_cli(disk, new_part, current_cmd);
            } else if r64(base, PART_SIZE) > 0
                && guid_cmp(base.add(PART_TYPE_GPT), port::GPT_ENT_TYPE_UNUSED.as_ptr()) != 0
            {
                let mut insert_error: c_int = 0;
                let new_list = insert_new_partition(list_part, new_part, 0, &mut insert_error);
                if insert_error > 0 {
                    libc_free(new_part.cast::<c_void>());
                    return new_list;
                }
                w32(base, PART_STATUS, STATUS_PRIM);
                if test_structure_gpt_impl(list_part) != 0 {
                    w32(base, PART_STATUS, STATUS_DELETED);
                }
                return new_list;
            } else {
                libc_free(new_part.cast::<c_void>());
                return list_part;
            }
        }
    }
}
/// `is_part_known_gpt` (estatica; expuesta para el harness).
/// # Safety (C ABI): partition valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_part_known_gpt_impl(partition: *const Partition) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        if guid_cmp((partition as *const u8).add(PART_TYPE_GPT), port::GPT_ENT_TYPE_UNUSED.as_ptr()) != 0 {
            1
        } else {
            0
        }
    }
}
unsafe fn typename_ptr(name: &str) -> *const c_char {
    // SAFETY: literales C estaticos (tabla de port.rs espejada abajo).
    unsafe {
        match name {
            "EFI System" => c"EFI System".as_ptr(),
            "Extended Boot" => c"Extended Boot".as_ptr(),
            "MBR" => c"MBR".as_ptr(),
            "FreeBSD" => c"FreeBSD".as_ptr(),
            "FreeBSD Swap" => c"FreeBSD Swap".as_ptr(),
            "FreeBSD UFS" => c"FreeBSD UFS".as_ptr(),
            "FreeBSD Vinum" => c"FreeBSD Vinum".as_ptr(),
            "FreeBSD ZFS" => c"FreeBSD ZFS".as_ptr(),
            "MS Reserved" => c"MS Reserved".as_ptr(),
            "MS Data" => c"MS Data".as_ptr(),
            "MS LDM MetaData" => c"MS LDM MetaData".as_ptr(),
            "MS LDM Data" => c"MS LDM Data".as_ptr(),
            "Windows Recovery Env" => c"Windows Recovery Env".as_ptr(),
            "MS Storage Spaces" => c"MS Storage Spaces".as_ptr(),
            "Linux Raid" => c"Linux Raid".as_ptr(),
            "Linux Swap" => c"Linux Swap".as_ptr(),
            "Linux LVM" => c"Linux LVM".as_ptr(),
            "Linux Reserved" => c"Linux Reserved".as_ptr(),
            "Linux /home" => c"Linux /home".as_ptr(),
            "Linux /src" => c"Linux /src".as_ptr(),
            "Linux filesys. data" => c"Linux filesys. data".as_ptr(),
            "HPUX Data" => c"HPUX Data".as_ptr(),
            "HPUX Service" => c"HPUX Service".as_ptr(),
            "Apple APFS" => c"Apple APFS".as_ptr(),
            "Mac HFS" => c"Mac HFS".as_ptr(),
            "Mac UFS" => c"Mac UFS".as_ptr(),
            "Mac Raid" => c"Mac Raid".as_ptr(),
            "Mac Raid (Offline)" => c"Mac Raid (Offline)".as_ptr(),
            "Mac Boot" => c"Mac Boot".as_ptr(),
            "Mac Label" => c"Mac Label".as_ptr(),
            "Mac TV Recovery" => c"Mac TV Recovery".as_ptr(),
            "Apple Core Storage" => c"Apple Core Storage".as_ptr(),
            "Solaris /boot" => c"Solaris /boot".as_ptr(),
            "Solaris /" => c"Solaris /".as_ptr(),
            "Solaris Swap" => c"Solaris Swap".as_ptr(),
            "Solaris Backup" => c"Solaris Backup".as_ptr(),
            "Solaris /usr" => c"Solaris /usr".as_ptr(),
            "Solaris /var" => c"Solaris /var".as_ptr(),
            "Solaris /home" => c"Solaris /home".as_ptr(),
            "Solaris EFI Alt." => c"Solaris EFI Alt.".as_ptr(),
            "Solaris Reserved1" => c"Solaris Reserved1".as_ptr(),
            "Solaris Reserved2" => c"Solaris Reserved2".as_ptr(),
            "Solaris Reserved3" => c"Solaris Reserved3".as_ptr(),
            "Solaris Reserved4" => c"Solaris Reserved4".as_ptr(),
            "Solaris Reserved5" => c"Solaris Reserved5".as_ptr(),
            "BeFS" => c"BeFS".as_ptr(),
            _ => std::ptr::null(),
        }
    }
}
/// `get_gpt_typename` (estatica; expuesta para el harness).
/// # Safety (C ABI): guid valido (16 bytes).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_gpt_typename_impl(guid: *const c_void) -> *const c_char {
    // SAFETY: contrato C (sin el log de debug de FramaC: el build de
    // harness define DISABLED_FOR_FRAMAC para ambas variantes).
    unsafe {
        let g = std::slice::from_raw_parts(guid as *const u8, 16);
        let mut arr = [0u8; 16];
        arr.copy_from_slice(g);
        match port::gpt_typename(&arr) {
            Some(name) => typename_ptr(name),
            None => {
                let tl = u32::from_le_bytes([g[0], g[1], g[2], g[3]]);
                let tm = u16::from_le_bytes([g[4], g[5]]);
                let th = u16::from_le_bytes([g[6], g[7]]);
                log_info(
                    8,
                    c"%8x %04x %04x %02x %02x %02x %02x %02x %02x %02x %02x\n".as_ptr(),
                    tl,
                    u32::from(tm),
                    u32::from(th),
                    g[8] as u32,
                    g[9] as u32,
                    g[10] as u32,
                    g[11] as u32,
                    g[12] as u32,
                    g[13] as u32,
                    g[14] as u32,
                    g[15] as u32,
                );
                std::ptr::null()
            }
        }
    }
}
/// `get_partition_typename_gpt` (estatica; expuesta para el harness).
/// # Safety (C ABI): partition valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_partition_typename_gpt_impl(
    partition: *const Partition,
) -> *const c_char {
    // SAFETY: contrato C (get_partition_typename_gpt -> get_gpt_typename).
    unsafe {
        let base = partition as *const u8;
        get_gpt_typename_impl(base.add(PART_TYPE_GPT) as *const c_void)
    }
}
/// `check_part_gpt` (estatica; expuesta para el harness).
/// # Safety (C ABI): disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_part_gpt_impl_pub(
    disk: *mut Disk,
    verbose: c_int,
    partition: *mut Partition,
    saveheader: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { check_part_gpt_impl(disk, verbose, partition, saveheader) }
}

/// `struct arch_fnct_t` de 144 bytes (misma tabla que batch108/109).
// SAFETY: punteros a literales C estaticos.
unsafe impl Sync for ArchFnct {}
#[repr(C)]
pub struct ArchFnct {
    pub part_name: *const c_char,
    pub part_name_option: *const c_char,
    pub msg_part_type: *const c_char,
    pub read_part: Option<unsafe extern "C" fn(*mut Disk, c_int, c_int) -> *mut ListPart>,
    pub write_part:
        Option<unsafe extern "C" fn(*const Disk, *const ListPart, c_int, c_int) -> c_int>,
    pub init_part_order: Option<unsafe extern "C" fn(*const Disk, *mut ListPart) -> *mut ListPart>,
    pub get_geometry_from_mbr: Option<unsafe extern "C" fn(*const u8, c_int, *mut c_void) -> c_int>,
    pub check_part: Option<unsafe extern "C" fn(*mut Disk, c_int, *mut Partition, c_int) -> c_int>,
    pub write_MBR_code: Option<unsafe extern "C" fn(*mut Disk) -> c_int>,
    pub set_prev_status: Option<unsafe extern "C" fn(*const Disk, *mut Partition)>,
    pub set_next_status: Option<unsafe extern "C" fn(*const Disk, *mut Partition)>,
    pub test_structure: Option<unsafe extern "C" fn(*const ListPart) -> c_int>,
    pub get_part_type: Option<unsafe extern "C" fn(*const Partition) -> c_uint>,
    pub set_part_type: Option<unsafe extern "C" fn(*mut Partition, c_uint) -> c_int>,
    pub init_structure: Option<unsafe extern "C" fn(*const Disk, *mut ListPart, c_int)>,
    pub erase_list_part: Option<unsafe extern "C" fn(*mut Disk) -> c_int>,
    pub get_partition_typename: Option<unsafe extern "C" fn(*const Partition) -> *const c_char>,
    pub is_part_known: Option<unsafe extern "C" fn(*const Partition) -> c_int>,
}

/// Wrapper C-ABI para set_next/prev_status (arch vtable).
/// # Safety (C ABI): partition valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn set_next_status_gpt_wrap(_disk: *const Disk, partition: *mut Partition) {
    // SAFETY: contrato C.
    unsafe { set_next_status_gpt_impl(partition) }
}
/// Wrapper C-ABI para test_structure (arch vtable).
/// # Safety (C ABI): lista valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn test_structure_gpt_wrap(list: *const ListPart) -> c_int {
    // SAFETY: contrato C.
    unsafe { test_structure_gpt_impl(list) }
}
/// Wrapper C-ABI para init_structure (arch vtable).
/// # Safety (C ABI): disk/lista validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_structure_gpt_wrap(disk: *const Disk, list: *mut ListPart, verbose: c_int) {
    // SAFETY: contrato C.
    unsafe { init_structure_gpt_impl(disk, list, verbose) }
}
/// Wrapper C-ABI para write_part (externa en partgptw/partgptro).
/// # Safety (C ABI): disk/lista validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn write_part_gpt_wrap(disk: *const Disk, list: *const ListPart, ro: c_int, verbose: c_int) -> c_int {
    // SAFETY: contrato C (la C recibe disk_t* no const).
    unsafe { write_part_gpt(disk as *mut Disk, list, ro, verbose) }
}

/// `arch_gpt` (`src/partgpt.c`).
#[cfg(not(feature = "shadow"))]
#[unsafe(no_mangle)]
pub static arch_gpt: ArchFnct = ArchFnct {
    part_name: c"EFI GPT".as_ptr(),
    part_name_option: c"partition_gpt".as_ptr(),
    msg_part_type: c"                P=Primary  D=Deleted".as_ptr(),
    read_part: Some(read_part_gpt_impl),
    write_part: Some(write_part_gpt_wrap),
    init_part_order: Some(init_part_order_gpt_impl),
    get_geometry_from_mbr: None,
    check_part: Some(check_part_gpt_impl_pub),
    write_MBR_code: None,
    set_prev_status: Some(set_next_status_gpt_wrap),
    set_next_status: Some(set_next_status_gpt_wrap),
    test_structure: Some(test_structure_gpt_wrap),
    get_part_type: None,
    set_part_type: None,
    init_structure: Some(init_structure_gpt_wrap),
    erase_list_part: None,
    get_partition_typename: Some(get_partition_typename_gpt_impl),
    is_part_known: Some(is_part_known_gpt_impl),
};
/// Shadow del objeto arch para el harness.
#[cfg(feature = "shadow")]
#[unsafe(no_mangle)]
pub static rust_anything_arch_gpt_obj: ArchFnct = ArchFnct {
    part_name: c"EFI GPT".as_ptr(),
    part_name_option: c"partition_gpt".as_ptr(),
    msg_part_type: c"                P=Primary  D=Deleted".as_ptr(),
    read_part: Some(read_part_gpt_impl),
    write_part: Some(write_part_gpt_wrap),
    init_part_order: Some(init_part_order_gpt_impl),
    get_geometry_from_mbr: None,
    check_part: Some(check_part_gpt_impl_pub),
    write_MBR_code: None,
    set_prev_status: Some(set_next_status_gpt_wrap),
    set_next_status: Some(set_next_status_gpt_wrap),
    test_structure: Some(test_structure_gpt_wrap),
    get_part_type: None,
    set_part_type: None,
    init_structure: Some(init_structure_gpt_wrap),
    erase_list_part: None,
    get_partition_typename: Some(get_partition_typename_gpt_impl),
    is_part_known: Some(is_part_known_gpt_impl),
};

// Getters para el harness shadow.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_read_part_gpt() -> unsafe extern "C" fn(*mut Disk, c_int, c_int) -> *mut ListPart {
    read_part_gpt_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_init_part_order_gpt() -> unsafe extern "C" fn(*const Disk, *mut ListPart) -> *mut ListPart {
    init_part_order_gpt_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_add_partition_gpt_cli() -> unsafe extern "C" fn(*mut Disk, *mut ListPart, *mut *mut c_char) -> *mut ListPart {
    add_partition_gpt_cli_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_test_structure_gpt() -> unsafe extern "C" fn(*const ListPart) -> c_int {
    test_structure_gpt_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_is_part_known_gpt() -> unsafe extern "C" fn(*const Partition) -> c_int {
    is_part_known_gpt_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_get_partition_typename_gpt() -> unsafe extern "C" fn(*const Partition) -> *const c_char {
    get_partition_typename_gpt_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_get_gpt_typename() -> unsafe extern "C" fn(*const c_void) -> *const c_char {
    get_gpt_typename_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_part_gpt() -> unsafe extern "C" fn(*mut Disk, c_int, *mut Partition, c_int) -> c_int {
    check_part_gpt_impl_pub
}
