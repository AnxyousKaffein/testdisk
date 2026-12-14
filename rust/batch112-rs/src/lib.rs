//! C ABI de `partxbox.c`, escrita a mano (mismo patron que
//! `batch111-rs`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Disk = c_void;
pub type Partition = c_void;
pub type ListPart = c_void;

const PART_TYPE_XBOX: usize = 472;
const PART_OFFSET: usize = 384;
const PART_SIZE: usize = 392;
const PART_ORDER: usize = 484;
const PART_STATUS: usize = 480;
const DISK_SIZE: usize = 280;
const DISK_PREAD_FN: usize = 336;
const DISK_SECTOR_SIZE: usize = 472;
const LP_PART: usize = 0;
const LP_NEXT: usize = 16;
const LP_REMOVED: usize = 24;
const PXBOX_FATX: u8 = 1;

const STATUS_DELETED: i32 = 0;
const STATUS_PRIM: i32 = 1;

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
    fn check_FATX(disk: *mut Disk, partition: *mut Partition) -> c_int;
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
unsafe fn lp_part(node: *const u8) -> *mut Partition {
    // SAFETY: offsets medidos.
    unsafe { (node.add(LP_PART) as *const *mut Partition).read_unaligned() }
}
unsafe fn lp_next(node: *const u8) -> *mut ListPart {
    // SAFETY: offsets medidos.
    unsafe { (node.add(LP_NEXT) as *const *mut ListPart).read_unaligned() }
}
unsafe fn arch_xbox_addr() -> *const c_void {
    #[cfg(feature = "shadow")]
    {
        std::ptr::addr_of!(rust_anything_arch_xbox_obj) as *const c_void
    }
    #[cfg(not(feature = "shadow"))]
    {
        std::ptr::addr_of!(arch_xbox) as *const c_void
    }
}
unsafe fn check_part_xbox_impl(
    disk: *mut Disk,
    verbose: c_int,
    partition: *mut Partition,
    saveheader: c_int,
) -> c_int {
    // SAFETY: contrato C (check_part_xbox).
    unsafe {
        let base = partition as *mut u8;
        let t = *base.add(PART_TYPE_XBOX);
        let mut ret = 0;
        match t {
            PXBOX_FATX => {
                ret = check_FATX(disk, partition);
                if ret != 0 {
                    screen_buffer_add(c"Invalid FATX signature\n".as_ptr());
                }
            }
            _ => {
                if verbose > 0 {
                    log_info(
                        8,
                        c"check_part_xbox %u type %02X: no test\n".as_ptr(),
                        (base.add(PART_ORDER) as *const u32).read_unaligned(),
                        t as u32,
                    );
                }
            }
        }
        if ret != 0 {
            log_error(128, c"check_part_xbox failed for partition type %02X\n".as_ptr(), t as u32);
            aff_part_buffer(1 | 2, disk, partition);
            if saveheader > 0 {
                save_header(disk, partition, verbose);
            }
        }
        ret
    }
}
/// `read_part_xbox` (estatica; expuesta para el harness).
/// # Safety (C ABI): disk valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn read_part_xbox_impl(
    disk: *mut Disk,
    verbose: c_int,
    saveheader: c_int,
) -> *mut ListPart {
    // SAFETY: contrato C.
    unsafe {
        let mut buffer = [0u8; 0x800];
        let mut new_list: *mut ListPart = std::ptr::null_mut();
        screen_buffer_reset();
        if disk_pread(disk, buffer.as_mut_ptr().cast::<c_void>(), 0x800, 0) != 0x800 {
            return new_list;
        }
        let disk_size = r64(disk as *const u8, DISK_SIZE);
        if &buffer[0x600..0x604] != b"BRFR" {
            screen_buffer_add(c"\nBad XBOX partition, invalid signature\n".as_ptr());
            return std::ptr::null_mut();
        }
        for (i, &off) in port::XBOX_OFFSETS.iter().enumerate() {
            if off < disk_size {
                let mut insert_error: c_int = 0;
                let part = partition_new(arch_xbox_addr());
                let nb = part as *mut u8;
                *nb.add(PART_TYPE_XBOX) = PXBOX_FATX;
                w64(nb, PART_OFFSET, off);
                wu32(nb, PART_ORDER, (i + 1) as u32);
                let size = if i == port::XBOX_OFFSETS.len() - 1 || disk_size <= port::XBOX_OFFSETS[i + 1] {
                    disk_size - off
                } else {
                    port::XBOX_OFFSETS[i + 1] - off
                };
                w64(nb, PART_SIZE, size);
                w32(nb, PART_STATUS, STATUS_PRIM);
                check_part_xbox_impl(disk, verbose, part, saveheader);
                aff_part_buffer(1 | 2, disk, part);
                new_list = insert_new_partition(new_list, part, 0, &mut insert_error);
                if insert_error > 0 {
                    libc_free(part.cast::<c_void>());
                }
            }
        }
        new_list
    }
}
/// `write_part_xbox` (estatica; expuesta para el harness).
/// # Safety (C ABI): puro (TODO en el original).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn write_part_xbox_impl(
    _disk: *mut Disk,
    _list_part: *const ListPart,
    ro: c_int,
    _verbose: c_int,
) -> c_int {
    if ro == 0 { -1 } else { 0 }
}
/// `init_part_order_xbox` (estatica; expuesta para el harness).
/// # Safety (C ABI): puro.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_part_order_xbox_impl(
    _disk: *const Disk,
    list_part: *mut ListPart,
) -> *mut ListPart {
    list_part
}
/// `add_partition_xbox_cli` (`src/partxbox.c`).
/// # Safety (C ABI): disk/lista/cmd validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn add_partition_xbox_cli_impl(
    disk: *mut Disk,
    list_part: *mut ListPart,
    current_cmd: *mut *mut c_char,
) -> *mut ListPart {
    // SAFETY: contrato C.
    unsafe {
        let sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
        let disk_size = r64(disk as *const u8, DISK_SIZE);
        let new_part = partition_new(arch_xbox_addr());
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
                    0x800 / sector,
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
            } else if r64(base, PART_SIZE) > 0 && *base.add(PART_TYPE_XBOX) > 0 {
                let mut insert_error: c_int = 0;
                let new_list = insert_new_partition(list_part, new_part, 0, &mut insert_error);
                if insert_error > 0 {
                    libc_free(new_part.cast::<c_void>());
                    return new_list;
                }
                w32(base, PART_STATUS, STATUS_PRIM);
                if test_structure_xbox_impl(list_part) != 0 {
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
unsafe fn set_next_status_xbox_impl(partition: *mut Partition) {
    // SAFETY: contrato C.
    unsafe {
        let base = partition as *mut u8;
        let st = (base.add(PART_STATUS) as *const i32).read_unaligned();
        w32(base, PART_STATUS, if st == STATUS_DELETED { STATUS_PRIM } else { STATUS_DELETED });
    }
}
/// `test_structure_xbox` (`src/partxbox.c`).
/// # Safety (C ABI): lista valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn test_structure_xbox_impl(list_part: *const ListPart) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let sorted = gen_sorted_partition_list(list_part);
        let res = is_part_overlapping(sorted);
        part_free_list_only(sorted);
        res
    }
}
unsafe fn init_structure_xbox_impl(_disk: *const Disk, list_part: *mut ListPart, _verbose: c_int) {
    // SAFETY: contrato C (init_structure_xbox).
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
        if test_structure_xbox_impl(new_list) != 0 {
            let mut el = new_list;
            while !el.is_null() {
                w32(lp_part(el as *const u8) as *mut u8, PART_STATUS, STATUS_DELETED);
                el = lp_next(el as *const u8);
            }
        }
        part_free_list_only(new_list);
    }
}
/// `set_part_type_xbox` (estatica; expuesta para el harness).
/// # Safety (C ABI): partition valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn set_part_type_xbox_impl(
    partition: *mut Partition,
    part_type_xbox: c_uint,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        if port::set_part_type_ok(part_type_xbox) {
            *((partition as *mut u8).add(PART_TYPE_XBOX)) = part_type_xbox as u8;
            return 0;
        }
    }
    1
}
/// `is_part_known_xbox` (estatica; expuesta para el harness).
/// # Safety (C ABI): partition valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_part_known_xbox_impl(partition: *const Partition) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        if port::is_part_known(*(partition as *const u8).add(PART_TYPE_XBOX) as u32) { 1 } else { 0 }
    }
}
/// `get_partition_typename_xbox_aux` (estatica; expuesta para el harness).
/// # Safety (C ABI): puro.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_partition_typename_xbox_aux_impl(
    part_type_xbox: c_uint,
) -> *const c_char {
    match port::xbox_typename(part_type_xbox) {
        Some("FATX") => c"FATX".as_ptr(),
        Some("Unknown") => c"Unknown".as_ptr(),
        _ => std::ptr::null(),
    }
}
/// `get_partition_typename_xbox` (estatica; expuesta para el harness).
/// # Safety (C ABI): partition valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_partition_typename_xbox_impl(
    partition: *const Partition,
) -> *const c_char {
    // SAFETY: contrato C.
    unsafe {
        get_partition_typename_xbox_aux_impl(*(partition as *const u8).add(PART_TYPE_XBOX) as c_uint)
    }
}
/// `get_part_type_xbox` (estatica; expuesta para el harness).
/// # Safety (C ABI): partition valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_part_type_xbox_impl(partition: *const Partition) -> c_uint {
    // SAFETY: contrato C.
    unsafe { *(partition as *const u8).add(PART_TYPE_XBOX) as c_uint }
}
/// `check_part_xbox` (estatica; expuesta para el harness).
/// # Safety (C ABI): disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_part_xbox_impl_pub(
    disk: *mut Disk,
    verbose: c_int,
    partition: *mut Partition,
    saveheader: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { check_part_xbox_impl(disk, verbose, partition, saveheader) }
}

/// `struct arch_fnct_t` de 144 bytes (misma tabla que batch108-111).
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
pub unsafe extern "C" fn set_next_status_xbox_wrap(_disk: *const Disk, partition: *mut Partition) {
    // SAFETY: contrato C.
    unsafe { set_next_status_xbox_impl(partition) }
}
/// Wrapper C-ABI para test_structure (arch vtable).
/// # Safety (C ABI): lista valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn test_structure_xbox_wrap(list: *const ListPart) -> c_int {
    // SAFETY: contrato C.
    unsafe { test_structure_xbox_impl(list) }
}
/// Wrapper C-ABI para init_structure (arch vtable).
/// # Safety (C ABI): disk/lista validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_structure_xbox_wrap(disk: *const Disk, list: *mut ListPart, verbose: c_int) {
    // SAFETY: contrato C.
    unsafe { init_structure_xbox_impl(disk, list, verbose) }
}
/// Wrapper C-ABI para write_part (arch vtable, disk const en la C).
/// # Safety (C ABI): puro (TODO).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn write_part_xbox_wrap(disk: *const Disk, list_part: *const ListPart, ro: c_int, verbose: c_int) -> c_int {
    // SAFETY: contrato C.
    unsafe { write_part_xbox_impl(disk as *mut Disk, list_part, ro, verbose) }
}
/// Wrapper C-ABI para init_part_order (arch vtable, disk const).
/// # Safety (C ABI): puro.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_part_order_xbox_wrap(disk: *const Disk, list_part: *mut ListPart) -> *mut ListPart {
    // SAFETY: contrato C.
    unsafe { init_part_order_xbox_impl(disk as *mut Disk, list_part) }
}

/// `arch_xbox` (`src/partxbox.c`).
#[cfg(not(feature = "shadow"))]
#[unsafe(no_mangle)]
pub static arch_xbox: ArchFnct = ArchFnct {
    part_name: c"XBox".as_ptr(),
    part_name_option: c"partition_xbox".as_ptr(),
    msg_part_type: c"                P=Primary  D=Deleted".as_ptr(),
    read_part: Some(read_part_xbox_impl),
    write_part: Some(write_part_xbox_wrap),
    init_part_order: Some(init_part_order_xbox_wrap),
    get_geometry_from_mbr: None,
    check_part: Some(check_part_xbox_impl_pub),
    write_MBR_code: None,
    set_prev_status: Some(set_next_status_xbox_wrap),
    set_next_status: Some(set_next_status_xbox_wrap),
    test_structure: Some(test_structure_xbox_wrap),
    get_part_type: Some(get_part_type_xbox_impl),
    set_part_type: Some(set_part_type_xbox_impl),
    init_structure: Some(init_structure_xbox_wrap),
    erase_list_part: None,
    get_partition_typename: Some(get_partition_typename_xbox_impl),
    is_part_known: Some(is_part_known_xbox_impl),
};
/// Shadow del objeto arch para el harness.
#[cfg(feature = "shadow")]
#[unsafe(no_mangle)]
pub static rust_anything_arch_xbox_obj: ArchFnct = ArchFnct {
    part_name: c"XBox".as_ptr(),
    part_name_option: c"partition_xbox".as_ptr(),
    msg_part_type: c"                P=Primary  D=Deleted".as_ptr(),
    read_part: Some(read_part_xbox_impl),
    write_part: Some(write_part_xbox_wrap),
    init_part_order: Some(init_part_order_xbox_wrap),
    get_geometry_from_mbr: None,
    check_part: Some(check_part_xbox_impl_pub),
    write_MBR_code: None,
    set_prev_status: Some(set_next_status_xbox_wrap),
    set_next_status: Some(set_next_status_xbox_wrap),
    test_structure: Some(test_structure_xbox_wrap),
    get_part_type: Some(get_part_type_xbox_impl),
    set_part_type: Some(set_part_type_xbox_impl),
    init_structure: Some(init_structure_xbox_wrap),
    erase_list_part: None,
    get_partition_typename: Some(get_partition_typename_xbox_impl),
    is_part_known: Some(is_part_known_xbox_impl),
};

// Getters para el harness shadow.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_read_part_xbox() -> unsafe extern "C" fn(*mut Disk, c_int, c_int) -> *mut ListPart {
    read_part_xbox_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_write_part_xbox() -> unsafe extern "C" fn(*const Disk, *const ListPart, c_int, c_int) -> c_int {
    write_part_xbox_wrap
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_init_part_order_xbox() -> unsafe extern "C" fn(*const Disk, *mut ListPart) -> *mut ListPart {
    init_part_order_xbox_wrap
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_add_partition_xbox_cli() -> unsafe extern "C" fn(*mut Disk, *mut ListPart, *mut *mut c_char) -> *mut ListPart {
    add_partition_xbox_cli_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_test_structure_xbox() -> unsafe extern "C" fn(*const ListPart) -> c_int {
    test_structure_xbox_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_set_part_type_xbox() -> unsafe extern "C" fn(*mut Partition, c_uint) -> c_int {
    set_part_type_xbox_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_is_part_known_xbox() -> unsafe extern "C" fn(*const Partition) -> c_int {
    is_part_known_xbox_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_get_partition_typename_xbox() -> unsafe extern "C" fn(*const Partition) -> *const c_char {
    get_partition_typename_xbox_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_get_partition_typename_xbox_aux() -> unsafe extern "C" fn(c_uint) -> *const c_char {
    get_partition_typename_xbox_aux_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_get_part_type_xbox() -> unsafe extern "C" fn(*const Partition) -> c_uint {
    get_part_type_xbox_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_part_xbox() -> unsafe extern "C" fn(*mut Disk, c_int, *mut Partition, c_int) -> c_int {
    check_part_xbox_impl_pub
}
