//! C ABI de `partnone.c`, escrita a mano (mismo patron que
//! `batch112-rs`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Disk = c_void;
pub type Partition = c_void;
pub type ListPart = c_void;

const PART_UPART: usize = 476;
const PART_OFFSET: usize = 384;
const PART_SIZE: usize = 392;
const PART_ORDER: usize = 484;
const PART_STATUS: usize = 480;
const DISK_SIZE: usize = 280;
const DISK_PREAD_FN: usize = 336;
const DISK_SECTOR_SIZE: usize = 472;
const DEFAULT_SECTOR_SIZE: usize = 512;
const NO_ORDER: u32 = 255;
const STATUS_PRIM: i32 = 1;

const UP_EXTENDED: i32 = 9;

unsafe extern "C" {
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn partition_new(arch: *const c_void) -> *mut Partition;
    fn partition_reset(partition: *mut Partition, arch: *const c_void);
    fn insert_new_partition(
        list: *mut ListPart,
        part: *mut Partition,
        force: c_int,
        err: *mut c_int,
    ) -> *mut ListPart;
    fn screen_buffer_reset();
    fn screen_buffer_add(fmt: *const c_char, ...);
    fn aff_part_buffer(options: c_int, disk: *const Disk, partition: *const Partition);
    fn recover_MD_from_partition(disk: *mut Disk, partition: *mut Partition, verbose: c_int) -> c_int;
    fn search_type_0(buffer: *const u8, disk: *mut Disk, partition: *mut Partition, verbose: c_int, dump: c_int) -> c_int;
    fn search_type_1(buffer: *const u8, disk: *mut Disk, partition: *mut Partition, verbose: c_int, dump: c_int) -> c_int;
    fn search_type_2(buffer: *const u8, disk: *mut Disk, partition: *mut Partition, verbose: c_int, dump: c_int) -> c_int;
    fn search_type_8(buffer: *const u8, disk: *mut Disk, partition: *mut Partition, verbose: c_int, dump: c_int) -> c_int;
    fn search_type_16(buffer: *const u8, disk: *mut Disk, partition: *mut Partition, verbose: c_int, dump: c_int) -> c_int;
    fn search_type_64(buffer: *const u8, disk: *mut Disk, partition: *mut Partition, verbose: c_int, dump: c_int) -> c_int;
    fn search_type_128(buffer: *const u8, disk: *mut Disk, partition: *mut Partition, verbose: c_int, dump: c_int) -> c_int;
    fn search_type_2048(buffer: *const u8, disk: *mut Disk, partition: *mut Partition, verbose: c_int, dump: c_int) -> c_int;
    fn search_FAT_backup(buffer: *const u8, disk: *mut Disk, partition: *mut Partition, verbose: c_int, dump: c_int) -> c_int;
    fn search_exFAT_backup(buffer: *const u8, disk: *mut Disk, partition: *mut Partition) -> c_int;
    fn search_NTFS_backup(buffer: *const u8, disk: *mut Disk, partition: *mut Partition, verbose: c_int, dump: c_int) -> c_int;
    fn recover_ISO(buffer: *const u8, partition: *mut Partition) -> c_int;
    fn recover_EXT2(disk: *mut Disk, sb: *const u8, partition: *mut Partition, dump_ind: c_int, backup: c_int) -> c_int;
    fn check_APFS(disk: *mut Disk, partition: *mut Partition) -> c_int;
    fn check_BeFS(disk: *mut Disk, partition: *mut Partition) -> c_int;
    fn check_btrfs(disk: *mut Disk, partition: *mut Partition) -> c_int;
    fn check_cramfs(disk: *mut Disk, partition: *mut Partition, verbose: c_int) -> c_int;
    fn check_EXT2(disk: *mut Disk, partition: *mut Partition, verbose: c_int) -> c_int;
    fn check_exFAT(disk: *mut Disk, partition: *mut Partition) -> c_int;
    fn check_FAT(disk: *mut Disk, partition: *mut Partition, verbose: c_int) -> c_int;
    fn check_FATX(disk: *mut Disk, partition: *mut Partition) -> c_int;
    fn check_BSD(disk: *mut Disk, partition: *mut Partition, verbose: c_int, max: c_int) -> c_int;
    fn check_f2fs(disk: *mut Disk, partition: *mut Partition) -> c_int;
    fn check_gfs2(disk: *mut Disk, partition: *mut Partition) -> c_int;
    fn check_HFS(disk: *mut Disk, partition: *mut Partition, verbose: c_int) -> c_int;
    fn check_HFSP(disk: *mut Disk, partition: *mut Partition, verbose: c_int) -> c_int;
    fn check_HPFS(disk: *mut Disk, partition: *mut Partition, verbose: c_int) -> c_int;
    fn check_ISO(disk: *mut Disk, partition: *mut Partition) -> c_int;
    fn check_JFS(disk: *mut Disk, partition: *mut Partition) -> c_int;
    fn check_Linux_SWAP(disk: *mut Disk, partition: *mut Partition) -> c_int;
    fn check_LUKS(disk: *mut Disk, partition: *mut Partition) -> c_int;
    fn check_LVM(disk: *mut Disk, partition: *mut Partition, verbose: c_int) -> c_int;
    fn check_LVM2(disk: *mut Disk, partition: *mut Partition, verbose: c_int) -> c_int;
    fn check_netware(disk: *mut Disk, partition: *mut Partition) -> c_int;
    fn check_NTFS(disk: *mut Disk, partition: *mut Partition, verbose: c_int, b: c_int) -> c_int;
    fn check_OS2MB(disk: *mut Disk, partition: *mut Partition, verbose: c_int) -> c_int;
    fn check_MD(disk: *mut Disk, partition: *mut Partition, verbose: c_int) -> c_int;
    fn check_ReFS(disk: *mut Disk, partition: *mut Partition) -> c_int;
    fn check_rfs(disk: *mut Disk, partition: *mut Partition, verbose: c_int) -> c_int;
    fn check_sun_i386(disk: *mut Disk, partition: *mut Partition, verbose: c_int) -> c_int;
    fn check_sysv(disk: *mut Disk, partition: *mut Partition, verbose: c_int) -> c_int;
    fn check_ufs(disk: *mut Disk, partition: *mut Partition, verbose: c_int) -> c_int;
    fn check_VMFS(disk: *mut Disk, partition: *mut Partition) -> c_int;
    fn check_WBFS(disk: *mut Disk, partition: *mut Partition) -> c_int;
    fn check_xfs(disk: *mut Disk, partition: *mut Partition, verbose: c_int) -> c_int;
    fn check_ZFS(disk: *mut Disk, partition: *mut Partition) -> c_int;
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
unsafe fn le16_at(b: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([b.get(off).copied().unwrap_or(0), b.get(off + 1).copied().unwrap_or(0)])
}
unsafe fn arch_none_addr() -> *const c_void {
    #[cfg(feature = "shadow")]
    {
        std::ptr::addr_of!(rust_anything_arch_none_obj) as *const c_void
    }
    #[cfg(not(feature = "shadow"))]
    {
        std::ptr::addr_of!(arch_none) as *const c_void
    }
}
unsafe fn get_geometry_from_nonembr_impl(
    buffer: &[u8],
    _verbose: c_int,
    geometry: *mut c_void,
) -> c_int {
    // SAFETY: contrato C (get_geometry_from_nonembr): FAT boot en buffer[0..512].
    unsafe {
        if le16_at(buffer, 510) == 0xAA55 {
            let secs_track = u32::from(le16_at(buffer, 24));
            let heads = u32::from(le16_at(buffer, 26));
            let sector_size = u32::from(le16_at(buffer, 11));
            if port::fat_geom_ok(secs_track, heads, sector_size) {
                let gbase = geometry as *mut u8;
                (gbase.add(12) as *mut u32).write_unaligned(secs_track);
                (gbase.add(8) as *mut u32).write_unaligned(heads);
                (gbase.add(16) as *mut u64).write_unaligned(u64::from(sector_size));
            }
        }
    }
    0
}
unsafe fn check_part_none_impl(
    disk: *mut Disk,
    verbose: c_int,
    partition: *mut Partition,
    _saveheader: c_int,
) -> c_int {
    // SAFETY: contrato C (check_part_none).
    unsafe {
        let base = partition as *const u8;
        let up = (base.add(PART_UPART) as *const i32).read_unaligned();
        let mut ret = 0;
        match up {
            1 => ret = check_APFS(disk, partition),
            2 => ret = check_BeFS(disk, partition),
            3 => ret = check_btrfs(disk, partition),
            4 => ret = check_cramfs(disk, partition, verbose),
            6 | 7 | 8 => ret = check_EXT2(disk, partition, verbose),
            UP_EXTENDED => {}
            5 => ret = check_exFAT(disk, partition),
            10 | 11 | 12 => ret = check_FAT(disk, partition, verbose),
            13 => ret = check_FATX(disk, partition),
            14 => ret = check_BSD(disk, partition, verbose, 8),
            15 => ret = check_f2fs(disk, partition),
            16 => ret = check_gfs2(disk, partition),
            17 => ret = check_HFS(disk, partition, verbose),
            18 | 19 => ret = check_HFSP(disk, partition, verbose),
            20 => ret = check_HPFS(disk, partition, verbose),
            21 => ret = check_ISO(disk, partition),
            22 => ret = check_JFS(disk, partition),
            23 | 24 | 25 | 26 | 27 => ret = check_Linux_SWAP(disk, partition),
            28 => ret = check_LUKS(disk, partition),
            29 => ret = check_LVM(disk, partition, verbose),
            30 => ret = check_LVM2(disk, partition, verbose),
            33 => ret = check_netware(disk, partition),
            34 => {
                ret = check_NTFS(disk, partition, verbose, 0);
                if ret != 0 {
                    screen_buffer_add(c"Invalid NTFS boot\n".as_ptr());
                }
            }
            35 => ret = check_BSD(disk, partition, verbose, 16),
            36 => ret = check_OS2MB(disk, partition, verbose),
            31 | 32 => {
                ret = check_MD(disk, partition, verbose);
                if ret != 0 {
                    screen_buffer_add(c"Invalid RAID superblock\n".as_ptr());
                }
            }
            37 => ret = check_ReFS(disk, partition),
            38 | 39 | 40 | 41 => ret = check_rfs(disk, partition, verbose),
            42 => ret = check_sun_i386(disk, partition, verbose),
            43 => ret = check_sysv(disk, partition, verbose),
            44 | 45 | 46 | 47 => ret = check_ufs(disk, partition, verbose),
            48 => ret = check_VMFS(disk, partition),
            49 => ret = check_WBFS(disk, partition),
            50 | 51 | 52 | 53 | 54 => ret = check_xfs(disk, partition, verbose),
            55 => ret = check_ZFS(disk, partition),
            _ => {}
        }
        ret
    }
}
/// `read_part_none` (estatica; expuesta para el harness).
/// # Safety (C ABI): disk valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn read_part_none_impl(
    disk: *mut Disk,
    verbose: c_int,
    saveheader: c_int,
) -> *mut ListPart {
    // SAFETY: contrato C (read_part_none, variante sin FramaC).
    unsafe {
        let arch_addr = arch_none_addr();
        let partition = partition_new(arch_addr);
        let buffer_disk = malloc(16 * DEFAULT_SECTOR_SIZE) as *mut u8;
        if partition.is_null() || buffer_disk.is_null() {
            if !buffer_disk.is_null() {
                libc_free(buffer_disk.cast::<c_void>());
            }
            return std::ptr::null_mut();
        }
        let base = partition as *mut u8;
        let disk_size = r64(disk as *const u8, DISK_SIZE);
        let sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
        w64(base, PART_SIZE, disk_size);
        let mut res: c_int = 0;
        if recover_MD_from_partition(disk, partition, verbose) == 0 {
            res = 1;
        } else {
            partition_reset(partition, arch_addr);
        }
        if res <= 0 {
            if disk_pread(disk, buffer_disk.cast::<c_void>(), 16 * DEFAULT_SECTOR_SIZE, r64(base, PART_OFFSET))
                == 16 * DEFAULT_SECTOR_SIZE
            {
                res = search_type_2(buffer_disk, disk, partition, verbose, 0);
            }
        }
        if res <= 0 {
            res = search_type_1(buffer_disk, disk, partition, verbose, 0);
        }
        if res <= 0 {
            res = search_type_0(buffer_disk, disk, partition, verbose, 0);
        }
        if res <= 0 {
            res = search_type_8(buffer_disk, disk, partition, verbose, 0);
        }
        if res <= 0 {
            if disk_pread(disk, buffer_disk.cast::<c_void>(), 3 * DEFAULT_SECTOR_SIZE, r64(base, PART_OFFSET) + 16 * 512)
                == 3 * DEFAULT_SECTOR_SIZE
            {
                res = search_type_16(buffer_disk, disk, partition, verbose, 0);
            }
        }
        if res <= 0 {
            if disk_pread(disk, buffer_disk.cast::<c_void>(), 3 * DEFAULT_SECTOR_SIZE, r64(base, PART_OFFSET) + 63 * 512)
                == 3 * DEFAULT_SECTOR_SIZE
            {
                res = search_type_64(buffer_disk, disk, partition, verbose, 0);
            }
        }
        if res <= 0 {
            res = i32::from(recover_ISO(buffer_disk.add(0x200), partition) == 0);
        }
        if res <= 0 {
            if disk_pread(disk, buffer_disk.cast::<c_void>(), 11 * DEFAULT_SECTOR_SIZE, r64(base, PART_OFFSET) + 126 * 512)
                == 11 * DEFAULT_SECTOR_SIZE
            {
                res = search_type_128(buffer_disk, disk, partition, verbose, 0);
            }
        }
        if res <= 0 {
            res = search_type_2048(buffer_disk, disk, partition, verbose, 0);
        }
        if res <= 0 {
            w64(base, PART_OFFSET, 6 * 512);
            res = search_FAT_backup(buffer_disk, disk, partition, verbose, 0);
        }
        if res <= 0 {
            w64(base, PART_OFFSET, 12 * sector);
            res = search_exFAT_backup(buffer_disk, disk, partition);
        }
        if res <= 0 && disk_size > sector {
            w64(base, PART_OFFSET, disk_size - sector);
            res = search_NTFS_backup(buffer_disk, disk, partition, verbose, 0);
            if res > 0 && r64(base, PART_OFFSET) != 0 {
                res = 0;
            }
        }
        if res <= 0 {
            for s_log_block_size in 0..=2i32 {
                let blk = 1024u64 << s_log_block_size;
                let hd_offset = 3 * blk * 8 * blk + if s_log_block_size == 0 { 2 * DEFAULT_SECTOR_SIZE as u64 } else { 0 };
                if disk_pread(disk, buffer_disk.cast::<c_void>(), 1024, hd_offset) == 1024 {
                    let sb = std::slice::from_raw_parts(buffer_disk, 1024);
                    w64(base, PART_OFFSET, hd_offset);
                    if le16_at(sb, 90) > 0
                        && le16_at(sb, 56) == 0xEF53
                        && recover_EXT2(disk, sb.as_ptr(), partition, 0, 0) == 0
                    {
                        res = 1;
                    }
                    if res > 0 && r64(base, PART_OFFSET) != 0 {
                        res = 0;
                    }
                }
            }
        }
        libc_free(buffer_disk.cast::<c_void>());
        if res <= 0 {
            partition_reset(partition, arch_addr);
        }
        w64(base, PART_OFFSET, 0);
        w64(base, PART_SIZE, disk_size);
        wu32(base, PART_ORDER, NO_ORDER);
        w32(base, PART_STATUS, STATUS_PRIM);
        screen_buffer_reset();
        check_part_none_impl(disk, verbose, partition, saveheader);
        aff_part_buffer(1 | 2, disk, partition);
        let mut insert_error: c_int = 0;
        let list_part = insert_new_partition(std::ptr::null_mut(), partition, 0, &mut insert_error);
        if insert_error > 0 {
            libc_free(partition.cast::<c_void>());
        }
        list_part
    }
}
/// `init_part_order_none` (estatica; expuesta para el harness).
/// # Safety (C ABI): puro.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_part_order_none_impl(
    _disk: *const Disk,
    list_part: *mut ListPart,
) -> *mut ListPart {
    list_part
}
/// `set_next_status_none` (estatica; expuesta para el harness).
/// # Safety (C ABI): puro (vacia en la C).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn set_next_status_none_impl(_disk: *const Disk, _partition: *mut Partition) {}
/// `test_structure_none` (estatica; expuesta para el harness).
/// # Safety (C ABI): puro (devuelve 0).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn test_structure_none_impl(_list_part: *const ListPart) -> c_int {
    0
}
/// `set_part_type_none` (estatica; expuesta para el harness).
/// # Safety (C ABI): partition valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn set_part_type_none_impl(
    partition: *mut Partition,
    part_type: c_uint,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        w32(partition as *mut u8, PART_UPART, part_type as i32);
    }
    0
}
/// `is_part_known_none` (estatica; expuesta para el harness).
/// # Safety (C ABI): puro (devuelve 1).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_part_known_none_impl(_partition: *const Partition) -> c_int {
    1
}
unsafe fn init_structure_none_impl(_disk: *const Disk, list_part: *mut ListPart, _verbose: c_int) {
    // SAFETY: contrato C (init_structure_none).
    unsafe {
        let mut el = list_part;
        while !el.is_null() {
            let part = (*(el as *const *const u8)) as *mut u8;
            w32(part, PART_STATUS, STATUS_PRIM);
            el = (el as *const u8).add(16).cast::<*mut ListPart>().read_unaligned();
        }
    }
}
/// `get_part_type_none` (estatica; expuesta para el harness).
/// # Safety (C ABI): partition valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_part_type_none_impl(partition: *const Partition) -> c_uint {
    // SAFETY: contrato C.
    unsafe { (partition as *const u8).add(PART_UPART).cast::<i32>().read_unaligned() as c_uint }
}
unsafe fn typename_ptr(name: &str) -> *const c_char {
    // SAFETY: literales C estaticos.
    unsafe {
        match name {
            "APFS" => c"APFS".as_ptr(),
            "BeFS" => c"BeFS".as_ptr(),
            "btrfs" => c"btrfs".as_ptr(),
            "CramFS" => c"CramFS".as_ptr(),
            "ext2" => c"ext2".as_ptr(),
            "ext3" => c"ext3".as_ptr(),
            "ext4" => c"ext4".as_ptr(),
            "exFAT" => c"exFAT".as_ptr(),
            "FAT12" => c"FAT12".as_ptr(),
            "FAT16" => c"FAT16".as_ptr(),
            "FAT32" => c"FAT32".as_ptr(),
            "FreeBSD" => c"FreeBSD".as_ptr(),
            "f2fs" => c"f2fs".as_ptr(),
            "GFS2" => c"GFS2".as_ptr(),
            "HFS" => c"HFS".as_ptr(),
            "HFS+" => c"HFS+".as_ptr(),
            "HFSX" => c"HFSX".as_ptr(),
            "HPFS" => c"HPFS".as_ptr(),
            "ISO" => c"ISO".as_ptr(),
            "JFS" => c"JFS".as_ptr(),
            "Linux SWAP" => c"Linux SWAP".as_ptr(),
            "Linux SWAP 2" => c"Linux SWAP 2".as_ptr(),
            "Linux LUKS" => c"Linux LUKS".as_ptr(),
            "Linux LVM" => c"Linux LVM".as_ptr(),
            "Linux LVM2" => c"Linux LVM2".as_ptr(),
            "Linux md 0.9 RAID" => c"Linux md 0.9 RAID".as_ptr(),
            "Linux md 1.x RAID" => c"Linux md 1.x RAID".as_ptr(),
            "Netware" => c"Netware".as_ptr(),
            "NTFS" => c"NTFS".as_ptr(),
            "OpenBSD" => c"OpenBSD".as_ptr(),
            "OS2 Multiboot" => c"OS2 Multiboot".as_ptr(),
            "ReFS" => c"ReFS".as_ptr(),
            "ReiserFS 3.5" => c"ReiserFS 3.5".as_ptr(),
            "ReiserFS 3.6" => c"ReiserFS 3.6".as_ptr(),
            "ReiserFS 3.x" => c"ReiserFS 3.x".as_ptr(),
            "ReiserFS 4" => c"ReiserFS 4".as_ptr(),
            "Sun" => c"Sun".as_ptr(),
            "SysV 4" => c"SysV 4".as_ptr(),
            "UFS" => c"UFS".as_ptr(),
            "UFS 2" => c"UFS 2".as_ptr(),
            "UFS - Little Endian" => c"UFS - Little Endian".as_ptr(),
            "UFS 2 - Little Endian" => c"UFS 2 - Little Endian".as_ptr(),
            "Unknown" => c"Unknown".as_ptr(),
            "VMFS" => c"VMFS".as_ptr(),
            "WBFS" => c"WBFS".as_ptr(),
            "XFS" => c"XFS".as_ptr(),
            "XFS 2" => c"XFS 2".as_ptr(),
            "XFS 3" => c"XFS 3".as_ptr(),
            "XFS 4" => c"XFS 4".as_ptr(),
            "XFS 5" => c"XFS 5".as_ptr(),
            "ZFS" => c"ZFS".as_ptr(),
            _ => std::ptr::null(),
        }
    }
}
/// `get_partition_typename_none_aux` (estatica; expuesta para el harness).
/// # Safety (C ABI): puro.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_partition_typename_none_aux_impl(
    part_type_none: c_uint,
) -> *const c_char {
    match port::none_typename(part_type_none as i32) {
        Some(n) => typename_ptr(n),
        None => std::ptr::null(),
    }
}
/// `get_partition_typename_none` (estatica; expuesta para el harness).
/// # Safety (C ABI): partition valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_partition_typename_none_impl(
    partition: *const Partition,
) -> *const c_char {
    // SAFETY: contrato C.
    unsafe {
        let up = (partition as *const u8).add(PART_UPART).cast::<i32>().read_unaligned();
        get_partition_typename_none_aux_impl(up as c_uint)
    }
}
/// `check_part_none` (estatica; expuesta para el harness).
/// # Safety (C ABI): disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_part_none_impl_pub(
    disk: *mut Disk,
    verbose: c_int,
    partition: *mut Partition,
    saveheader: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { check_part_none_impl(disk, verbose, partition, saveheader) }
}
/// `get_geometry_from_nonembr` (estatica; expuesta para el harness).
/// # Safety (C ABI): buffer/geometry validos (512 bytes).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_geometry_from_nonembr_impl_pub(
    buffer: *const c_void,
    verbose: c_int,
    geometry: *mut c_void,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let slice = std::slice::from_raw_parts(buffer as *const u8, 512);
        get_geometry_from_nonembr_impl(slice, verbose, geometry)
    }
}

/// `struct arch_fnct_t` de 144 bytes (misma tabla que batch108-112).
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

/// Wrapper C-ABI para test_structure (arch vtable).
/// # Safety (C ABI): puro.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn test_structure_none_wrap(_list: *const ListPart) -> c_int {
    0
}
/// Wrapper C-ABI para init_structure (arch vtable).
/// # Safety (C ABI): disk/lista validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_structure_none_wrap(disk: *const Disk, list: *mut ListPart, verbose: c_int) {
    // SAFETY: contrato C.
    unsafe { init_structure_none_impl(disk, list, verbose) }
}
/// Wrapper C-ABI para get_geometry_from_mbr (arch vtable).
/// # Safety (C ABI): buffer/geometry validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_geometry_from_nonembr_wrap(buffer: *const u8, verbose: c_int, geometry: *mut c_void) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let slice = std::slice::from_raw_parts(buffer, 512);
        get_geometry_from_nonembr_impl(slice, verbose, geometry)
    }
}

/// `arch_none` (`src/partnone.c`).
#[cfg(not(feature = "shadow"))]
#[unsafe(no_mangle)]
pub static arch_none: ArchFnct = ArchFnct {
    part_name: c"None".as_ptr(),
    part_name_option: c"partition_none".as_ptr(),
    msg_part_type: std::ptr::null(),
    read_part: Some(read_part_none_impl),
    write_part: None,
    init_part_order: Some(init_part_order_none_impl),
    get_geometry_from_mbr: Some(get_geometry_from_nonembr_wrap),
    check_part: Some(check_part_none_impl_pub),
    write_MBR_code: None,
    set_prev_status: Some(set_next_status_none_impl),
    set_next_status: Some(set_next_status_none_impl),
    test_structure: Some(test_structure_none_wrap),
    get_part_type: Some(get_part_type_none_impl),
    set_part_type: Some(set_part_type_none_impl),
    init_structure: Some(init_structure_none_wrap),
    erase_list_part: None,
    get_partition_typename: Some(get_partition_typename_none_impl),
    is_part_known: Some(is_part_known_none_impl),
};
/// Shadow del objeto arch para el harness.
#[cfg(feature = "shadow")]
#[unsafe(no_mangle)]
pub static rust_anything_arch_none_obj: ArchFnct = ArchFnct {
    part_name: c"None".as_ptr(),
    part_name_option: c"partition_none".as_ptr(),
    msg_part_type: std::ptr::null(),
    read_part: Some(read_part_none_impl),
    write_part: None,
    init_part_order: Some(init_part_order_none_impl),
    get_geometry_from_mbr: Some(get_geometry_from_nonembr_wrap),
    check_part: Some(check_part_none_impl_pub),
    write_MBR_code: None,
    set_prev_status: Some(set_next_status_none_impl),
    set_next_status: Some(set_next_status_none_impl),
    test_structure: Some(test_structure_none_wrap),
    get_part_type: Some(get_part_type_none_impl),
    set_part_type: Some(set_part_type_none_impl),
    init_structure: Some(init_structure_none_wrap),
    erase_list_part: None,
    get_partition_typename: Some(get_partition_typename_none_impl),
    is_part_known: Some(is_part_known_none_impl),
};

// Getters para el harness shadow.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_read_part_none() -> unsafe extern "C" fn(*mut Disk, c_int, c_int) -> *mut ListPart {
    read_part_none_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_init_part_order_none() -> unsafe extern "C" fn(*const Disk, *mut ListPart) -> *mut ListPart {
    init_part_order_none_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_test_structure_none() -> unsafe extern "C" fn(*const ListPart) -> c_int {
    test_structure_none_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_set_part_type_none() -> unsafe extern "C" fn(*mut Partition, c_uint) -> c_int {
    set_part_type_none_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_is_part_known_none() -> unsafe extern "C" fn(*const Partition) -> c_int {
    is_part_known_none_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_get_partition_typename_none() -> unsafe extern "C" fn(*const Partition) -> *const c_char {
    get_partition_typename_none_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_get_partition_typename_none_aux() -> unsafe extern "C" fn(c_uint) -> *const c_char {
    get_partition_typename_none_aux_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_get_part_type_none() -> unsafe extern "C" fn(*const Partition) -> c_uint {
    get_part_type_none_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_part_none() -> unsafe extern "C" fn(*mut Disk, c_int, *mut Partition, c_int) -> c_int {
    check_part_none_impl_pub
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_get_geometry_from_nonembr() -> unsafe extern "C" fn(*const c_void, c_int, *mut c_void) -> c_int {
    get_geometry_from_nonembr_impl_pub
}
