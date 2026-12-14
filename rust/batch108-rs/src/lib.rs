//! C ABI de `partmac.c`, escrita a mano (mismo patron que
//! `batch107-rs`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Disk = c_void;
pub type Partition = c_void;
pub type ListPart = c_void;

const PART_TYPE_MAC: usize = 464;
const PART_OFFSET: usize = 384;
const PART_SIZE: usize = 392;
const PART_ORDER: usize = 484;
const PART_STATUS: usize = 480;
const PART_UPART: usize = 476;
const DISK_PREAD_FN: usize = 336;
const DISK_SECTOR_SIZE: usize = 472;
const DISK_SIZE: usize = 280;
const LP_NEXT: usize = 16;
const LP_PART: usize = 0;
const LP_REMOVED: usize = 24;
const DEFAULT_SECTOR_SIZE: u64 = 0x200;

const PMAC_DRIVER43: u8 = 1;
const PMAC_DRIVERATA: u8 = 2;
const PMAC_DRIVERIO: u8 = 3;
const PMAC_FREE: u8 = 4;
const PMAC_FWDRIVER: u8 = 5;
const PMAC_MAP: u8 = 6;
const PMAC_PATCHES: u8 = 7;
const PMAC_UNK: u8 = 8;
const PMAC_DRIVER: u8 = 10;
const PMAC_MFS: u8 = 11;
const PMAC_PRODOS: u8 = 12;
const PMAC_BEOS: u8 = 0xEB;
const PMAC_HFS: u8 = 0xAF;
const PMAC_SWAP: u8 = 0x82;
const PMAC_LINUX: u8 = 0x83;
const PMAC_FAT32: u8 = 13;
const PMAC_NewWorld: u8 = 9;

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_info(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_error(level: c_uint, fmt: *const c_char, ...);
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
    fn check_HFSP(disk: *mut Disk, partition: *mut Partition, verbose: c_int) -> c_int;
    fn check_HFS(disk: *mut Disk, partition: *mut Partition, verbose: c_int) -> c_int;
    fn check_FAT(disk: *mut Disk, partition: *mut Partition, verbose: c_int) -> c_int;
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
unsafe fn wbyte(p: *mut u8, off: usize, v: u8) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut u8, v) }
}
unsafe fn be16_at(b: &[u8], off: usize) -> u16 {
    b.get(off..off + 2)
        .map(|s| u16::from_be_bytes([s[0], s[1]]))
        .unwrap_or(0)
}
unsafe fn be32_at(b: &[u8], off: usize) -> u32 {
    b.get(off..off + 4)
        .map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
        .unwrap_or(0)
}
unsafe fn cstr_eq_at(b: &[u8], off: usize, s: &[u8]) -> bool {
    // SAFETY: lectura acotada (strcmp con buffer de sector).
    unsafe {
        let want = cstr_bytes(s);
        let have = cstr_bytes(&b[off..]);
        want == have
    }
}
unsafe fn cstr_bytes(b: &[u8]) -> Vec<u8> {
    let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
    b[..end].to_vec()
}
unsafe fn mac_type_of(dpme: &[u8]) -> (u32, Vec<u8>) {
    // SAFETY: dpme_name@16, dpme_type@48 (medidos), DPISTRLEN=32.
    unsafe {
        let name = &dpme[16..48];
        let ty = &dpme[48..80];
        let t = port::mac_type_from_dpme(ty, name);
        // Bytes del tipo con NUL final, para log_error("%s\n") byte-fiel.
        let mut type_bytes = cstr_bytes(ty);
        type_bytes.push(0);
        (t, type_bytes)
    }
}

unsafe fn check_part_mac_impl(
    disk: *mut Disk,
    verbose: c_int,
    partition: *mut Partition,
    saveheader: c_int,
) -> c_int {
    // SAFETY: contrato C (check_part_mac).
    unsafe {
        let base = partition as *mut u8;
        let ptype = *base.add(PART_TYPE_MAC);
        let mut ret = 0;
        match ptype {
            PMAC_DRIVER43 | PMAC_DRIVERATA | PMAC_DRIVERIO | PMAC_FREE | PMAC_FWDRIVER
            | PMAC_SWAP | PMAC_MAP | PMAC_PATCHES | PMAC_UNK | PMAC_NewWorld | PMAC_DRIVER
            | PMAC_MFS | PMAC_BEOS | PMAC_PRODOS => {}
            PMAC_LINUX => {
                ret = check_linux(disk, partition, verbose);
                if ret != 0 {
                    screen_buffer_add(c"No ext2, JFS, Reiser, cramfs or XFS marker\n".as_ptr());
                }
            }
            PMAC_HFS => {
                ret = check_HFSP(disk, partition, verbose);
                if ret != 0 {
                    ret = check_HFS(disk, partition, verbose);
                }
            }
            PMAC_FAT32 => {
                ret = check_FAT(disk, partition, verbose);
            }
            _ => {
                if verbose > 0 {
                    log_info(
                        8,
                        c"check_part_mac %u type %02X: no test\n".as_ptr(),
                        (base.add(PART_ORDER) as *const u32).read_unaligned(),
                        ptype as u32,
                    );
                }
            }
        }
        if ret != 0 {
            log_error(128, c"check_part_mac failed for partition type %02X\n".as_ptr(), ptype as u32);
            aff_part_buffer(1 | 2, disk, partition);
            if saveheader > 0 {
                save_header(disk, partition, verbose);
            }
        }
        ret
    }
}

/// `read_part_mac` (estatica en C; expuesta para el harness).
/// # Safety (C ABI): disk valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn read_part_mac_impl(
    disk: *mut Disk,
    verbose: c_int,
    saveheader: c_int,
) -> *mut ListPart {
    // SAFETY: contrato C.
    unsafe {
        let arch_addr = arch_mac_addr();
        screen_buffer_reset();
        let mut buffer = [0u8; 512];
        if disk_pread(disk, buffer.as_mut_ptr().cast::<c_void>(), 512, 0) != 512 {
            return std::ptr::null_mut();
        }
        if be16_at(&buffer, 0) != 0x4552 {
            screen_buffer_add(c"Bad MAC partition, invalid block0 signature\n".as_ptr());
        }
        let mut new_list: *mut ListPart = std::ptr::null_mut();
        let mut limit: u32 = 1;
        let mut i: u32 = 1;
        while i <= limit {
            if disk_pread(
                disk,
                buffer.as_mut_ptr().cast::<c_void>(),
                512,
                i as u64 * 512,
            ) != 512
            {
                return new_list;
            }
            if be16_at(&buffer, 0) != 0x504D {
                screen_buffer_add(c"read_part_mac: bad DPME signature\n".as_ptr());
                return new_list;
            }
            let (ptype, type_str) = mac_type_of(&buffer);
            if ptype == PMAC_UNK as u32 {
                log_error(128, c"%s\n".as_ptr(), type_str.as_ptr() as *const c_char);
            }
            let new_part = partition_new(arch_addr);
            if new_part.is_null() {
                return new_list;
            }
            let nb = new_part as *mut u8;
            wu32(nb, PART_ORDER, i);
            wbyte(nb, PART_TYPE_MAC, ptype as u8);
            w64(nb, PART_OFFSET, u64::from(be32_at(&buffer, 8)) * 512);
            w64(nb, PART_SIZE, u64::from(be32_at(&buffer, 12)) * 512);
            w32(nb, PART_STATUS, 1); // STATUS_PRIM
            check_part_mac_impl(disk, verbose, new_part, saveheader);
            aff_part_buffer(1 | 2, disk, new_part);
            let mut insert_error: c_int = 0;
            new_list = insert_new_partition(new_list, new_part, 0, &mut insert_error);
            if insert_error > 0 {
                libc_free(new_part.cast::<c_void>());
            }
            if i == 1 {
                limit = be32_at(&buffer, 4);
            }
            i += 1;
        }
        new_list
    }
}
unsafe fn arch_mac_addr() -> *const c_void {
    #[cfg(feature = "shadow")]
    {
        std::ptr::addr_of!(rust_anything_arch_mac_obj) as *const c_void
    }
    #[cfg(not(feature = "shadow"))]
    {
        std::ptr::addr_of!(arch_mac) as *const c_void
    }
}
/// `write_part_mac` (estatica en C; expuesta para el harness).
/// # Safety (C ABI): puro (TODO en el original).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn write_part_mac_impl(
    _disk: *const Disk,
    _list_part: *const ListPart,
    ro: c_int,
    _verbose: c_int,
) -> c_int {
    if ro == 0 { -1 } else { 0 }
}
/// `init_part_order_mac` (estatico en C; expuesto para el harness).
/// # Safety (C ABI): lista valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_part_order_mac_impl(
    _disk: *const Disk,
    list_part: *mut ListPart,
) -> *mut ListPart {
    list_part
}
/// `add_partition_mac_cli` (`src/partmac.c`).
/// # Safety (C ABI): disk/lista/cmd validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn add_partition_mac_cli_impl(
    disk: *mut Disk,
    list_part: *mut ListPart,
    current_cmd: *mut *mut c_char,
) -> *mut ListPart {
    // SAFETY: contrato C.
    unsafe {
        let new_part = partition_new(arch_mac_addr());
        if new_part.is_null() {
            return list_part;
        }
        let base = new_part as *mut u8;
        let dbase = disk as *const u8;
        let sector = r64(dbase, DISK_SECTOR_SIZE);
        let disk_size = r64(dbase, DISK_SIZE);
        w64(base, PART_OFFSET, sector);
        w64(base, PART_SIZE, disk_size - sector);
        loop {
            skip_comma_in_command(current_cmd);
            if check_command(current_cmd, c"s,".as_ptr(), 2) == 0 {
                let old_off = r64(base, PART_OFFSET);
                let chosen = ask_number_cli(
                    current_cmd,
                    old_off / sector,
                    4096 / sector,
                    (disk_size - 1) / sector,
                    c"Enter the starting sector ".as_ptr(),
                );
                let new_off = chosen * sector;
                w64(base, PART_OFFSET, new_off);
                let cur_size = r64(base, PART_SIZE);
                w64(base, PART_SIZE, cur_size + old_off - new_off);
            } else if check_command(current_cmd, c"S,".as_ptr(), 2) == 0 {
                let cur_off = r64(base, PART_OFFSET);
                let cur_size = r64(base, PART_SIZE);
                let chosen = ask_number_cli(
                    current_cmd,
                    (cur_off + cur_size - 1) / sector,
                    cur_off / sector,
                    (disk_size - 1) / sector,
                    c"Enter the ending sector ".as_ptr(),
                );
                let new_size = chosen * sector + sector - cur_off;
                w64(base, PART_SIZE, new_size);
            } else if check_command(current_cmd, c"T,".as_ptr(), 2) == 0 {
                change_part_type_cli(disk, new_part, current_cmd);
            } else if r64(base, PART_SIZE) > 0 && *base.add(PART_TYPE_MAC) > 0 {
                let mut insert_error: c_int = 0;
                let new_list = insert_new_partition(list_part, new_part, 0, &mut insert_error);
                if insert_error > 0 {
                    libc_free(new_part.cast::<c_void>());
                    return new_list;
                }
                w32(base, PART_STATUS, 1);
                // OJO: la C pasa `list_part` (la lista original), no la nueva.
                if test_structure_mac_impl(list_part) != 0 {
                    w32(base, PART_STATUS, 0);
                }
                return new_list;
            } else {
                libc_free(new_part.cast::<c_void>());
                return list_part;
            }
        }
    }
}
unsafe fn set_next_status_mac_impl(partition: *mut Partition) {
    // SAFETY: contrato C.
    unsafe {
        let base = partition as *mut u8;
        let st = (base.add(PART_STATUS) as *const i32).read_unaligned();
        w32(base, PART_STATUS, if st == 0 { 1 } else { 0 });
    }
}
/// `test_structure_mac` (`src/partmac.c`).
/// # Safety (C ABI): lista valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn test_structure_mac_impl(list_part: *const ListPart) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let sorted = gen_sorted_partition_list(list_part);
        let res = is_part_overlapping(sorted);
        part_free_list_only(sorted);
        res
    }
}
/// `set_part_type_mac` (estatica en C; expuesta para el harness).
/// # Safety (C ABI): partition valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn set_part_type_mac_impl(
    partition: *mut Partition,
    part_type_mac: c_uint,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        if port::set_part_type_ok(part_type_mac) {
            *((partition as *mut u8).add(PART_TYPE_MAC)) = part_type_mac as u8;
            return 0;
        }
    }
    1
}
/// `is_part_known_mac` (estatica en C; expuesta para el harness).
/// # Safety (C ABI): partition valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_part_known_mac_impl(partition: *const Partition) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let t = *(partition as *const u8).add(PART_TYPE_MAC);
        if t != PMAC_UNK { 1 } else { 0 }
    }
}
unsafe fn init_structure_mac_impl(
    _disk: *const Disk,
    list_part: *mut ListPart,
    _verbose: c_int,
) {
    // SAFETY: contrato C (init_structure_mac).
    unsafe {
        let mut el = list_part;
        while !el.is_null() {
            ((el as *mut u8).add(LP_REMOVED) as *mut u32).write_unaligned(0);
            el = (el as *const u8).add(LP_NEXT).cast::<*mut ListPart>().read_unaligned();
        }
        let mut new_list: *mut ListPart = std::ptr::null_mut();
        let mut el2 = list_part;
        while !el2.is_null() {
            let part2 = *(el2 as *const *const u8) as *const u8;
            let mut e3 = (el2 as *const u8).add(LP_NEXT).cast::<*const ListPart>().read_unaligned();
            while !e3.is_null() {
                let part3 = *(e3 as *const *const u8) as *const u8;
                if r64(part2, PART_OFFSET) + r64(part2, PART_SIZE) - 1 >= r64(part3, PART_OFFSET) {
                    ((el2 as *mut u8).add(LP_REMOVED) as *mut u32).write_unaligned(1);
                    ((e3 as *mut u8).add(LP_REMOVED) as *mut u32).write_unaligned(1);
                }
                e3 = (e3 as *const u8).add(LP_NEXT).cast::<*const ListPart>().read_unaligned();
            }
            if (el2 as *const u8).add(LP_REMOVED).cast::<u32>().read_unaligned() == 0 {
                let mut insert_error: c_int = 0;
                new_list = insert_new_partition(
                    new_list,
                    *(el2 as *const *mut Partition),
                    0,
                    &mut insert_error,
                );
            }
            el2 = (el2 as *const u8).add(LP_NEXT).cast::<*mut ListPart>().read_unaligned();
        }
        let mut el4 = new_list;
        while !el4.is_null() {
            let part4 = *(el4 as *const *const u8) as *mut u8;
            w32(part4, PART_STATUS, 1);
            el4 = (el4 as *const u8).add(LP_NEXT).cast::<*mut ListPart>().read_unaligned();
        }
        if test_structure_mac_impl(new_list) != 0 {
            let mut el5 = new_list;
            while !el5.is_null() {
                let part5 = *(el5 as *const *const u8) as *mut u8;
                w32(part5, PART_STATUS, 0);
                el5 = (el5 as *const u8).add(LP_NEXT).cast::<*mut ListPart>().read_unaligned();
            }
        }
        part_free_list_only(new_list);
    }
}
/// `get_partition_typename_mac_aux` (estatica en C; expuesta para el harness).
/// # Safety (C ABI): puro.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_partition_typename_mac_aux_impl(
    part_type_mac: c_uint,
) -> *const c_char {
    match port::mac_typename(part_type_mac) {
        Some(n) => match n {
            "Driver43" => c"Driver43".as_ptr(),
            "Driver_ATA" => c"Driver_ATA".as_ptr(),
            "Driver_IOKit" => c"Driver_IOKit".as_ptr(),
            "Free" => c"Free".as_ptr(),
            "FWDriver" => c"FWDriver".as_ptr(),
            "Swap" => c"Swap".as_ptr(),
            "Linux" => c"Linux".as_ptr(),
            "BeFS" => c"BeFS".as_ptr(),
            "HFS" => c"HFS".as_ptr(),
            "partition_map" => c"partition_map".as_ptr(),
            "Patches" => c"Patches".as_ptr(),
            "Unknown" => c"Unknown".as_ptr(),
            "NewWorld" => c"NewWorld".as_ptr(),
            "Driver" => c"Driver".as_ptr(),
            "MFS" => c"MFS".as_ptr(),
            "ProDOS" => c"ProDOS".as_ptr(),
            "DOS_FAT_32" => c"DOS_FAT_32".as_ptr(),
            _ => std::ptr::null(),
        },
        None => std::ptr::null(),
    }
}
/// `get_partition_typename_mac` (estatica en C; expuesta para el harness).
/// # Safety (C ABI): partition valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_partition_typename_mac_impl(
    partition: *const Partition,
) -> *const c_char {
    // SAFETY: contrato C.
    unsafe {
        get_partition_typename_mac_aux_impl(
            *(partition as *const u8).add(PART_TYPE_MAC) as c_uint,
        )
    }
}
/// `get_part_type_mac` (estatica en C; expuesta para el harness).
/// # Safety (C ABI): partition valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_part_type_mac_impl(partition: *const Partition) -> c_uint {
    // SAFETY: contrato C.
    unsafe { *(partition as *const u8).add(PART_TYPE_MAC) as c_uint }
}
/// `check_part_mac` (estatica en C; expuesta para el harness).
/// # Safety (C ABI): disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_part_mac_impl_pub(
    disk: *mut Disk,
    verbose: c_int,
    partition: *mut Partition,
    saveheader: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { check_part_mac_impl(disk, verbose, partition, saveheader) }
}

/// `struct arch_fnct_t` de 144 bytes (verificado en lotes previos).
// SAFETY: los punteros son a literales C estaticos (inmutables).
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
pub unsafe extern "C" fn set_next_status_mac_wrap(_disk: *const Disk, partition: *mut Partition) {
    // SAFETY: contrato C.
    unsafe { set_next_status_mac_impl(partition) }
}
/// Wrapper C-ABI para init_structure (arch vtable).
/// # Safety (C ABI): disk/lista validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_structure_mac_wrap(disk: *const Disk, list_part: *mut ListPart, verbose: c_int) {
    // SAFETY: contrato C.
    unsafe { init_structure_mac_impl(disk, list_part, verbose) }
}

/// `arch_mac` (`src/partmac.c`).
#[cfg(not(feature = "shadow"))]
#[unsafe(no_mangle)]
pub static arch_mac: ArchFnct = ArchFnct {
    part_name: c"Mac".as_ptr(),
    part_name_option: c"partition_mac".as_ptr(),
    msg_part_type: c"                P=Primary  D=Deleted".as_ptr(),
    read_part: Some(read_part_mac_impl),
    write_part: Some(write_part_mac_impl),
    init_part_order: Some(init_part_order_mac_impl),
    get_geometry_from_mbr: None,
    check_part: Some(check_part_mac_impl_pub),
    write_MBR_code: None,
    set_prev_status: Some(set_next_status_mac_wrap),
    set_next_status: Some(set_next_status_mac_wrap),
    test_structure: Some(test_structure_mac_impl),
    get_part_type: Some(get_part_type_mac_impl),
    set_part_type: Some(set_part_type_mac_impl),
    init_structure: Some(init_structure_mac_wrap),
    erase_list_part: None,
    get_partition_typename: Some(get_partition_typename_mac_impl),
    is_part_known: Some(is_part_known_mac_impl),
};
/// Shadow del objeto arch para el harness.
#[cfg(feature = "shadow")]
#[unsafe(no_mangle)]
pub static rust_anything_arch_mac_obj: ArchFnct = ArchFnct {
    part_name: c"Mac".as_ptr(),
    part_name_option: c"partition_mac".as_ptr(),
    msg_part_type: c"                P=Primary  D=Deleted".as_ptr(),
    read_part: Some(read_part_mac_impl),
    write_part: Some(write_part_mac_impl),
    init_part_order: Some(init_part_order_mac_impl),
    get_geometry_from_mbr: None,
    check_part: Some(check_part_mac_impl_pub),
    write_MBR_code: None,
    set_prev_status: Some(set_next_status_mac_wrap),
    set_next_status: Some(set_next_status_mac_wrap),
    test_structure: Some(test_structure_mac_impl),
    get_part_type: Some(get_part_type_mac_impl),
    set_part_type: Some(set_part_type_mac_impl),
    init_structure: Some(init_structure_mac_wrap),
    erase_list_part: None,
    get_partition_typename: Some(get_partition_typename_mac_impl),
    is_part_known: Some(is_part_known_mac_impl),
};

// Getters para el harness shadow.
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_read_part_mac() -> unsafe extern "C" fn(*mut Disk, c_int, c_int) -> *mut ListPart {
    read_part_mac_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_write_part_mac() -> unsafe extern "C" fn(*const Disk, *const ListPart, c_int, c_int) -> c_int {
    write_part_mac_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_init_part_order_mac() -> unsafe extern "C" fn(*const Disk, *mut ListPart) -> *mut ListPart {
    init_part_order_mac_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_add_partition_mac_cli() -> unsafe extern "C" fn(*mut Disk, *mut ListPart, *mut *mut c_char) -> *mut ListPart {
    add_partition_mac_cli_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_test_structure_mac() -> unsafe extern "C" fn(*const ListPart) -> c_int {
    test_structure_mac_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_set_part_type_mac() -> unsafe extern "C" fn(*mut Partition, c_uint) -> c_int {
    set_part_type_mac_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_is_part_known_mac() -> unsafe extern "C" fn(*const Partition) -> c_int {
    is_part_known_mac_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_get_partition_typename_mac() -> unsafe extern "C" fn(*const Partition) -> *const c_char {
    get_partition_typename_mac_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_get_partition_typename_mac_aux() -> unsafe extern "C" fn(c_uint) -> *const c_char {
    get_partition_typename_mac_aux_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_get_part_type_mac() -> unsafe extern "C" fn(*const Partition) -> c_uint {
    get_part_type_mac_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_part_mac() -> unsafe extern "C" fn(*mut Disk, c_int, *mut Partition, c_int) -> c_int {
    check_part_mac_impl_pub
}
