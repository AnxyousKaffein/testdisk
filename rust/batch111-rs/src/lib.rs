//! C ABI de `partsun.c`, escrita a mano (mismo patron que
//! `batch110-rs`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Disk = c_void;
pub type Partition = c_void;
pub type ListPart = c_void;

const PART_TYPE_SUN: usize = 468;
const PART_OFFSET: usize = 384;
const PART_SIZE: usize = 392;
const PART_ORDER: usize = 484;
const PART_STATUS: usize = 480;
const DISK_SIZE: usize = 280;
const DISK_PREAD_FN: usize = 336;
const DISK_SECTOR_SIZE: usize = 472;
const DISK_GEOM: usize = 256;
const GEOM_CYL: usize = 0;
const GEOM_HEADS: usize = 8;
const GEOM_SPH: usize = 12;
const LP_PART: usize = 0;
const LP_NEXT: usize = 16;
const LP_REMOVED: usize = 24;
const DEFAULT_SECTOR_SIZE: u64 = 512;
const SUN_LABEL_MAGIC: u16 = 0xDABE;
const PSUN_WHOLE_DISK: u8 = 5;

const STATUS_DELETED: i32 = 0;
const STATUS_PRIM: i32 = 1;
const STATUS_PRIM_BOOT: i32 = 2;

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_info(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_error(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_critical(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_trace(level: c_uint, fmt: *const c_char, ...);
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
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
    fn screen_buffer_add(fmt: *const c_char, ...);
    fn aff_part_buffer(options: c_int, disk: *const Disk, partition: *const Partition);
    fn check_linux(disk: *mut Disk, partition: *mut Partition, verbose: c_int) -> c_int;
    fn check_ufs(disk: *mut Disk, partition: *mut Partition, verbose: c_int) -> c_int;
    fn check_Linux_SWAP(disk: *mut Disk, partition: *mut Partition) -> c_int;
    fn check_LVM(disk: *mut Disk, partition: *mut Partition, verbose: c_int) -> c_int;
    fn check_LVM2(disk: *mut Disk, partition: *mut Partition, verbose: c_int) -> c_int;
    fn check_MD(disk: *mut Disk, partition: *mut Partition, verbose: c_int) -> c_int;
    fn save_header(disk: *mut Disk, partition: *const Partition, verbose: c_int) -> c_int;
    fn ask_number_cli(cmd: *mut *mut c_char, def: u64, min: u64, max: u64, msg: *const c_char) -> u64;
    fn check_command(cmd: *mut *mut c_char, needle: *const c_char, len: usize) -> c_int;
    fn skip_comma_in_command(cmd: *mut *mut c_char);
    fn change_part_type_cli(disk: *const Disk, partition: *mut Partition, cmd: *mut *mut c_char);
    fn CHS2offset(disk: *const Disk, chs: *const c_void) -> u64;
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
unsafe fn be16_at(b: &[u8], off: usize) -> u16 {
    u16::from_be_bytes([b.get(off).copied().unwrap_or(0), b.get(off + 1).copied().unwrap_or(0)])
}
unsafe fn be32_at(b: &[u8], off: usize) -> u32 {
    u32::from_be_bytes([
        b.get(off).copied().unwrap_or(0),
        b.get(off + 1).copied().unwrap_or(0),
        b.get(off + 2).copied().unwrap_or(0),
        b.get(off + 3).copied().unwrap_or(0),
    ])
}
unsafe fn lp_part(node: *const u8) -> *mut Partition {
    // SAFETY: offsets medidos.
    unsafe { (node.add(LP_PART) as *const *mut Partition).read_unaligned() }
}
unsafe fn lp_next(node: *const u8) -> *mut ListPart {
    // SAFETY: offsets medidos.
    unsafe { (node.add(LP_NEXT) as *const *mut ListPart).read_unaligned() }
}
unsafe fn arch_sun_addr() -> *const c_void {
    #[cfg(feature = "shadow")]
    {
        std::ptr::addr_of!(rust_anything_arch_sun_obj) as *const c_void
    }
    #[cfg(not(feature = "shadow"))]
    {
        std::ptr::addr_of!(arch_sun) as *const c_void
    }
}
unsafe fn check_part_sun_impl(
    disk: *mut Disk,
    verbose: c_int,
    partition: *mut Partition,
    saveheader: c_int,
) -> c_int {
    // SAFETY: contrato C (check_part_sun).
    unsafe {
        let base = partition as *mut u8;
        let t = *base.add(PART_TYPE_SUN);
        let mut ret = 0;
        match t {
            1 | 2 | 4 | 6 | 7 | 8 | 9 => {
                ret = check_ufs(disk, partition, verbose);
            }
            131 => {
                ret = check_linux(disk, partition, verbose);
                if ret != 0 {
                    screen_buffer_add(c"No EXT2, JFS, Reiser, cramfs or XFS marker\n".as_ptr());
                }
            }
            130 => {
                ret = check_Linux_SWAP(disk, partition);
            }
            142 => {
                ret = check_LVM(disk, partition, verbose);
                if ret != 0 {
                    ret = check_LVM2(disk, partition, verbose);
                }
            }
            253 => {
                ret = check_MD(disk, partition, verbose);
            }
            _ => {
                if verbose > 0 {
                    log_info(
                        8,
                        c"check_part_sun %u type %02X: no test\n".as_ptr(),
                        (base.add(PART_ORDER) as *const u32).read_unaligned(),
                        t as u32,
                    );
                }
            }
        }
        if ret != 0 {
            log_error(128, c"check_part_sun failed for partition type %02X\n".as_ptr(), t as u32);
            aff_part_buffer(1 | 2, disk, partition);
            if saveheader > 0 {
                save_header(disk, partition, verbose);
            }
        }
        ret
    }
}
unsafe fn get_geometry_from_sunmbr_impl(
    buffer: &[u8],
    verbose: c_int,
    geometry: *mut c_void,
) -> c_int {
    // SAFETY: contrato C (get_geometry_from_sunmbr): ntrks@436, nsect@438.
    unsafe {
        if verbose > 1 {
            log_trace(2, c"get_geometry_from_sunmbr\n".as_ptr());
        }
        let gbase = geometry as *mut u8;
        (gbase.add(0) as *mut u64).write_unaligned(0);
        let heads = u32::from(be16_at(buffer, 436));
        let sph = u32::from(be16_at(buffer, 438));
        (gbase.add(8) as *mut u32).write_unaligned(heads);
        (gbase.add(12) as *mut u32).write_unaligned(sph);
        if sph > 0 {
            log_info(8, c"Geometry from SUN MBR: head=%u sector=%u\n".as_ptr(), heads, sph);
        }
    }
    0
}
/// `read_part_sun` (estatica; expuesta para el harness).
/// # Safety (C ABI): disk valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn read_part_sun_impl(
    disk: *mut Disk,
    verbose: c_int,
    saveheader: c_int,
) -> *mut ListPart {
    // SAFETY: contrato C.
    unsafe {
        let sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
        if sector < DEFAULT_SECTOR_SIZE {
            return std::ptr::null_mut();
        }
        let buffer = malloc(sector as usize) as *mut u8;
        if buffer.is_null() {
            return std::ptr::null_mut();
        }
        screen_buffer_reset();
        if disk_pread(disk, buffer.cast::<c_void>(), 512, 0) != 512 {
            screen_buffer_add(c"\nPartition: Read error\n".as_ptr());
            libc_free(buffer.cast::<c_void>());
            return std::ptr::null_mut();
        }
        let label = std::slice::from_raw_parts(buffer, 512);
        if be16_at(label, 508) != SUN_LABEL_MAGIC {
            screen_buffer_add(c"Bad SUN partition\n".as_ptr());
            libc_free(buffer.cast::<c_void>());
            return std::ptr::null_mut();
        }
        let ntrks = u64::from(be16_at(label, 436));
        let nsect = u64::from(be16_at(label, 438));
        let mut new_list: *mut ListPart = std::ptr::null_mut();
        for i in 0..8 {
            let num = be32_at(label, 444 + i * 8 + 4);
            let id = label.get(143 + i * 4).copied().unwrap_or(0);
            if num > 0 && id > 0 && id != PSUN_WHOLE_DISK {
                let mut insert_error: c_int = 0;
                let new_part = partition_new(arch_sun_addr());
                let nb = new_part as *mut u8;
                wu32(nb, PART_ORDER, i as u32);
                *nb.add(PART_TYPE_SUN) = id;
                let start_cyl = u64::from(be32_at(label, 444 + i * 8));
                w64(nb, PART_OFFSET, start_cyl * ntrks * nsect * sector);
                w64(nb, PART_SIZE, u64::from(num) * sector);
                w32(nb, PART_STATUS, STATUS_PRIM);
                check_part_sun_impl(disk, verbose, new_part, saveheader);
                aff_part_buffer(1 | 2, disk, new_part);
                new_list = insert_new_partition(new_list, new_part, 0, &mut insert_error);
                if insert_error > 0 {
                    libc_free(new_part.cast::<c_void>());
                }
            }
        }
        libc_free(buffer.cast::<c_void>());
        new_list
    }
}
/// `write_part_sun` (estatica; expuesta para el harness).
/// # Safety (C ABI): puro (TODO en el original).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn write_part_sun_impl(
    _disk: *mut Disk,
    _list_part: *const ListPart,
    ro: c_int,
    _verbose: c_int,
) -> c_int {
    if ro == 0 { -1 } else { 0 }
}
/// `init_part_order_sun` (estatica; expuesta para el harness).
/// # Safety (C ABI): disk/lista validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_part_order_sun_impl(
    disk: *mut Disk,
    list_part: *mut ListPart,
) -> *mut ListPart {
    // SAFETY: contrato C.
    unsafe {
        let mut nbr_prim: u32 = 0;
        let mut el = list_part;
        while !el.is_null() {
            let part = lp_part(el as *const u8) as *const u8;
            let status = (part.add(PART_STATUS) as *const i32).read_unaligned();
            match status {
                STATUS_PRIM | STATUS_PRIM_BOOT => {
                    if nbr_prim == 2 {
                        nbr_prim += 1;
                    }
                    wu32(part as *mut u8, PART_ORDER, nbr_prim);
                    nbr_prim += 1;
                }
                _ => {
                    log_critical(512, c"init_part_order_sun: severe error\n".as_ptr());
                }
            }
            el = lp_next(el as *const u8);
        }
        let new_part = partition_new(arch_sun_addr());
        let nb = new_part as *mut u8;
        w64(nb, PART_OFFSET, 0);
        w64(nb, PART_SIZE, r64(disk as *const u8, DISK_SIZE));
        w32(nb, PART_STATUS, STATUS_PRIM);
        *nb.add(PART_TYPE_SUN) = PSUN_WHOLE_DISK;
        wu32(nb, PART_ORDER, 2);
        let mut insert_error: c_int = 0;
        let new_list = insert_new_partition(list_part, new_part, 0, &mut insert_error);
        if insert_error > 0 {
            libc_free(new_part.cast::<c_void>());
            return new_list;
        }
        new_list
    }
}
/// `add_partition_sun_cli` (`src/partsun.c`).
/// # Safety (C ABI): disk/lista/cmd validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn add_partition_sun_cli_impl(
    disk: *mut Disk,
    list_part: *mut ListPart,
    current_cmd: *mut *mut c_char,
) -> *mut ListPart {
    // SAFETY: contrato C.
    unsafe {
        let gcyl = (disk as *const u8).add(DISK_GEOM + GEOM_CYL).cast::<u64>().read_unaligned();
        let gheads = (disk as *const u8).add(DISK_GEOM + GEOM_HEADS).cast::<u32>().read_unaligned();
        let gsph = (disk as *const u8).add(DISK_GEOM + GEOM_SPH).cast::<u32>().read_unaligned();
        let mut start = [0u64; 3]; // cylinder, head, sector (como CHS_t u32x3 empaquetado abajo)
        let mut end_cyl: u64 = gcyl - 1;
        let end_head: u64 = u64::from(gheads - 1);
        let end_sect: u64 = u64::from(gsph);
        start[0] = 0;
        start[1] = 0;
        start[2] = 1;
        let new_part = partition_new(arch_sun_addr());
        loop {
            skip_comma_in_command(current_cmd);
            if check_command(current_cmd, c"c,".as_ptr(), 2) == 0 {
                start[0] = ask_number_cli(current_cmd, start[0], 0, gcyl - 1, c"Enter the starting cylinder ".as_ptr());
            } else if check_command(current_cmd, c"C,".as_ptr(), 2) == 0 {
                end_cyl = ask_number_cli(current_cmd, end_cyl, start[0], gcyl - 1, c"Enter the ending cylinder ".as_ptr());
            } else if check_command(current_cmd, c"T,".as_ptr(), 2) == 0 {
                change_part_type_cli(disk, new_part, current_cmd);
            } else {
                let mut end_chs = [0u8; 16];
                (end_chs.as_mut_ptr().add(0) as *mut u32).write_unaligned(end_cyl as u32);
                (end_chs.as_mut_ptr().add(8) as *mut u32).write_unaligned(end_head as u32);
                (end_chs.as_mut_ptr().add(12) as *mut u32).write_unaligned(end_sect as u32);
                let base = new_part as *mut u8;
                if CHS2offset(disk, end_chs.as_ptr() as *const c_void) > r64(base, PART_OFFSET)
                    && *base.add(PART_TYPE_SUN) > 0
                {
                    let mut insert_error: c_int = 0;
                    let new_list = insert_new_partition(list_part, new_part, 0, &mut insert_error);
                    if insert_error > 0 {
                        libc_free(new_part.cast::<c_void>());
                        return new_list;
                    }
                    w32(base, PART_STATUS, STATUS_PRIM);
                    if test_structure_sun_impl(list_part) != 0 {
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
}
unsafe fn set_next_status_sun_impl(partition: *mut Partition) {
    // SAFETY: contrato C.
    unsafe {
        let base = partition as *mut u8;
        let st = (base.add(PART_STATUS) as *const i32).read_unaligned();
        w32(base, PART_STATUS, if st == STATUS_DELETED { STATUS_PRIM } else { STATUS_DELETED });
    }
}
/// `test_structure_sun` (`src/partsun.c`).
/// # Safety (C ABI): lista valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn test_structure_sun_impl(list_part: *const ListPart) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let sorted = gen_sorted_partition_list(list_part);
        let res = is_part_overlapping(sorted);
        part_free_list_only(sorted);
        res
    }
}
unsafe fn init_structure_sun_impl(_disk: *const Disk, list_part: *mut ListPart, _verbose: c_int) {
    // SAFETY: contrato C (init_structure_sun).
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
            w32(lp_part(el as *const u8) as *mut u8, PART_STATUS, STATUS_PRIM);
            el = lp_next(el as *const u8);
        }
        if test_structure_sun_impl(new_list) != 0 {
            let mut el = new_list;
            while !el.is_null() {
                w32(lp_part(el as *const u8) as *mut u8, PART_STATUS, STATUS_DELETED);
                el = lp_next(el as *const u8);
            }
        }
        part_free_list_only(new_list);
    }
}
/// `set_part_type_sun` (estatica; expuesta para el harness).
/// # Safety (C ABI): partition valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn set_part_type_sun_impl(
    partition: *mut Partition,
    part_type_sun: c_uint,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        if port::set_part_type_ok(part_type_sun) {
            *((partition as *mut u8).add(PART_TYPE_SUN)) = part_type_sun as u8;
            return 0;
        }
    }
    1
}
/// `is_part_known_sun` (estatica; expuesta para el harness).
/// # Safety (C ABI): partition valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_part_known_sun_impl(partition: *const Partition) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        if port::is_part_known(*(partition as *const u8).add(PART_TYPE_SUN) as u32) { 1 } else { 0 }
    }
}
unsafe fn typename_ptr(name: &str) -> *const c_char {
    // SAFETY: literales C estaticos.
    unsafe {
        match name {
            "Empty" => c"Empty".as_ptr(),
            "Boot" => c"Boot".as_ptr(),
            "SunOS root" => c"SunOS root".as_ptr(),
            "SunOS swap" => c"SunOS swap".as_ptr(),
            "SunOS usr" => c"SunOS usr".as_ptr(),
            "Whole disk" => c"Whole disk".as_ptr(),
            "SunOS stand" => c"SunOS stand".as_ptr(),
            "SunOS var" => c"SunOS var".as_ptr(),
            "SunOS home" => c"SunOS home".as_ptr(),
            "SunOS alt." => c"SunOS alt.".as_ptr(),
            "SunOS cachefs" => c"SunOS cachefs".as_ptr(),
            "Linux swap" => c"Linux swap".as_ptr(),
            "Linux native" => c"Linux native".as_ptr(),
            "Linux LVM" => c"Linux LVM".as_ptr(),
            "Linux raid autodetect" => c"Linux raid autodetect".as_ptr(),
            _ => std::ptr::null(),
        }
    }
}
/// `get_partition_typename_sun_aux` (estatica; expuesta para el harness).
/// # Safety (C ABI): puro.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_partition_typename_sun_aux_impl(
    part_type_sun: c_uint,
) -> *const c_char {
    match port::sun_typename(part_type_sun) {
        Some(n) => typename_ptr(n),
        None => std::ptr::null(),
    }
}
/// `get_partition_typename_sun` (estatica; expuesta para el harness).
/// # Safety (C ABI): partition valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_partition_typename_sun_impl(
    partition: *const Partition,
) -> *const c_char {
    // SAFETY: contrato C.
    unsafe {
        get_partition_typename_sun_aux_impl(*(partition as *const u8).add(PART_TYPE_SUN) as c_uint)
    }
}
/// `get_part_type_sun` (estatica; expuesta para el harness).
/// # Safety (C ABI): partition valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_part_type_sun_impl(partition: *const Partition) -> c_uint {
    // SAFETY: contrato C.
    unsafe { *(partition as *const u8).add(PART_TYPE_SUN) as c_uint }
}
/// `check_part_sun` (estatica; expuesta para el harness).
/// # Safety (C ABI): disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_part_sun_impl_pub(
    disk: *mut Disk,
    verbose: c_int,
    partition: *mut Partition,
    saveheader: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { check_part_sun_impl(disk, verbose, partition, saveheader) }
}
/// `get_geometry_from_sunmbr` (estatica; expuesta para el harness).
/// # Safety (C ABI): buffer/geometry validos (512 bytes).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_geometry_from_sunmbr_impl_pub(
    buffer: *const c_void,
    verbose: c_int,
    geometry: *mut c_void,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let slice = std::slice::from_raw_parts(buffer as *const u8, 512);
        get_geometry_from_sunmbr_impl(slice, verbose, geometry)
    }
}

/// `struct arch_fnct_t` de 144 bytes (misma tabla que batch108-110).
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
pub unsafe extern "C" fn set_next_status_sun_wrap(_disk: *const Disk, partition: *mut Partition) {
    // SAFETY: contrato C.
    unsafe { set_next_status_sun_impl(partition) }
}
/// Wrapper C-ABI para test_structure (arch vtable).
/// # Safety (C ABI): lista valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn test_structure_sun_wrap(list: *const ListPart) -> c_int {
    // SAFETY: contrato C.
    unsafe { test_structure_sun_impl(list) }
}
/// Wrapper C-ABI para init_structure (arch vtable).
/// # Safety (C ABI): disk/lista validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_structure_sun_wrap(disk: *const Disk, list: *mut ListPart, verbose: c_int) {
    // SAFETY: contrato C.
    unsafe { init_structure_sun_impl(disk, list, verbose) }
}
/// Wrapper C-ABI para get_geometry_from_mbr (arch vtable).
/// # Safety (C ABI): buffer/geometry validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_geometry_from_sunmbr_wrap(buffer: *const u8, verbose: c_int, geometry: *mut c_void) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let slice = std::slice::from_raw_parts(buffer, 512);
        get_geometry_from_sunmbr_impl(slice, verbose, geometry)
    }
}

/// Wrapper C-ABI para write_part (arch vtable, disk const en la C).
/// # Safety (C ABI): puro.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn write_part_sun_wrap(disk: *const Disk, list_part: *const ListPart, ro: c_int, verbose: c_int) -> c_int {
    // SAFETY: contrato C.
    unsafe { write_part_sun_impl(disk as *mut Disk, list_part, ro, verbose) }
}
/// Wrapper C-ABI para init_part_order (arch vtable, disk const).
/// # Safety (C ABI): disk/lista validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_part_order_sun_wrap(disk: *const Disk, list_part: *mut ListPart) -> *mut ListPart {
    // SAFETY: contrato C.
    unsafe { init_part_order_sun_impl(disk as *mut Disk, list_part) }
}

/// `arch_sun` (`src/partsun.c`).
#[cfg(not(feature = "shadow"))]
#[unsafe(no_mangle)]
pub static arch_sun: ArchFnct = ArchFnct {
    part_name: c"Sun".as_ptr(),
    part_name_option: c"partition_sun".as_ptr(),
    msg_part_type: c"                P=Primary  D=Deleted".as_ptr(),
    read_part: Some(read_part_sun_impl),
    write_part: Some(write_part_sun_wrap),
    init_part_order: Some(init_part_order_sun_wrap),
    get_geometry_from_mbr: Some(get_geometry_from_sunmbr_wrap),
    check_part: Some(check_part_sun_impl_pub),
    write_MBR_code: None,
    set_prev_status: Some(set_next_status_sun_wrap),
    set_next_status: Some(set_next_status_sun_wrap),
    test_structure: Some(test_structure_sun_wrap),
    get_part_type: Some(get_part_type_sun_impl),
    set_part_type: Some(set_part_type_sun_impl),
    init_structure: Some(init_structure_sun_wrap),
    erase_list_part: None,
    get_partition_typename: Some(get_partition_typename_sun_impl),
    is_part_known: Some(is_part_known_sun_impl),
};
/// Shadow del objeto arch para el harness.
#[cfg(feature = "shadow")]
#[unsafe(no_mangle)]
pub static rust_anything_arch_sun_obj: ArchFnct = ArchFnct {
    part_name: c"Sun".as_ptr(),
    part_name_option: c"partition_sun".as_ptr(),
    msg_part_type: c"                P=Primary  D=Deleted".as_ptr(),
    read_part: Some(read_part_sun_impl),
    write_part: Some(write_part_sun_wrap),
    init_part_order: Some(init_part_order_sun_wrap),
    get_geometry_from_mbr: Some(get_geometry_from_sunmbr_wrap),
    check_part: Some(check_part_sun_impl_pub),
    write_MBR_code: None,
    set_prev_status: Some(set_next_status_sun_wrap),
    set_next_status: Some(set_next_status_sun_wrap),
    test_structure: Some(test_structure_sun_wrap),
    get_part_type: Some(get_part_type_sun_impl),
    set_part_type: Some(set_part_type_sun_impl),
    init_structure: Some(init_structure_sun_wrap),
    erase_list_part: None,
    get_partition_typename: Some(get_partition_typename_sun_impl),
    is_part_known: Some(is_part_known_sun_impl),
};

// Getters para el harness shadow.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_read_part_sun() -> unsafe extern "C" fn(*mut Disk, c_int, c_int) -> *mut ListPart {
    read_part_sun_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_write_part_sun() -> unsafe extern "C" fn(*mut Disk, *const ListPart, c_int, c_int) -> c_int {
    write_part_sun_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_init_part_order_sun() -> unsafe extern "C" fn(*mut Disk, *mut ListPart) -> *mut ListPart {
    init_part_order_sun_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_add_partition_sun_cli() -> unsafe extern "C" fn(*mut Disk, *mut ListPart, *mut *mut c_char) -> *mut ListPart {
    add_partition_sun_cli_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_test_structure_sun() -> unsafe extern "C" fn(*const ListPart) -> c_int {
    test_structure_sun_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_set_part_type_sun() -> unsafe extern "C" fn(*mut Partition, c_uint) -> c_int {
    set_part_type_sun_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_is_part_known_sun() -> unsafe extern "C" fn(*const Partition) -> c_int {
    is_part_known_sun_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_get_partition_typename_sun() -> unsafe extern "C" fn(*const Partition) -> *const c_char {
    get_partition_typename_sun_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_get_partition_typename_sun_aux() -> unsafe extern "C" fn(c_uint) -> *const c_char {
    get_partition_typename_sun_aux_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_get_part_type_sun() -> unsafe extern "C" fn(*const Partition) -> c_uint {
    get_part_type_sun_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_part_sun() -> unsafe extern "C" fn(*mut Disk, c_int, *mut Partition, c_int) -> c_int {
    check_part_sun_impl_pub
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_get_geometry_from_sunmbr() -> unsafe extern "C" fn(*const c_void, c_int, *mut c_void) -> c_int {
    get_geometry_from_sunmbr_impl_pub
}
