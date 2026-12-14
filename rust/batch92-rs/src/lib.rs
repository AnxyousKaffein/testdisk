//! C ABI del bloque core (lote 92), escrita a mano (mismo
//! patron que `batch91-rs`). Todo el `unsafe` vive en este
//! fichero; `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

/// Tipos opacos C (solo direcciones).
pub type Disk = c_void;
pub type Partition = c_void;
pub type ListPart = c_void;

// --- Offsets medidos (off92.c) ------------------------------------------
const PART_UPART: usize = 476;
const PART_SIZE: usize = 392;
const PART_BLOCKSIZE: usize = 420;
const PART_FSNAME: usize = 0;
const PART_INFO: usize = 256;
const PART_SBORG: usize = 400;
const PART_SBOFF: usize = 408;
const PT_I386: usize = 460;
const PT_MAC: usize = 464;
const PT_GPT: usize = 440;
const PART_OFFSET: usize = 384;
const DISK_ARCH: usize = 368;
const DISK_GEOM: usize = 256;
const DISK_UNIT: usize = 468;
const DISK_PREAD_FN: usize = 336;
const DISK_SECTOR_SIZE: usize = 472;
const DISK_NATIVE_MAX: usize = 408;
const DISK_USER_MAX: usize = 400;
const DISK_DCO: usize = 416;
const DISK_DEVICE: usize = 288;
const ARCH_ERASE: usize = 120;
const ARCH_MBRCODE: usize = 64;
const GEOM_CYL: usize = 0;
const GEOM_HEADS: usize = 8;
const GEOM_SPH: usize = 12;
const LIST_NEXT: usize = 16;
const LIST_PART_PTR: usize = 0;

const UP_BEOS: i32 = 2;
const UP_GFS2: i32 = 16;
const UP_NETWARE: i32 = 33;
const UP_ReFS: i32 = 37;
const UP_VMFS: i32 = 48;
const UP_WBFS: i32 = 49;
const P_NETWARE: i32 = 0x65;
const P_LINUX: i32 = 0x83;
const P_BEOS: i32 = 0xeb;
const P_VMFS: i32 = 0xfb;
const P_NTFS: i32 = 0x07;
const PMAC_BEOS: i32 = 0xeb;
const DEFAULT_SECTOR_SIZE: u64 = 0x200;

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_info(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_warning(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_error(level: c_uint, fmt: *const c_char, ...);
    fn log_flush();
    fn aff_part_aux(
        options: c_int,
        disk: *const Disk,
        partition: *const Partition,
    ) -> *const c_char;
    fn size_to_unit(part_size: u64, buf: *mut c_char);
    fn set_part_name(partition: *mut Partition, name: *const c_char, name_len: c_uint);
    fn offset2cylinder(disk: *const Disk, offset: u64) -> c_uint;
    fn offset2head(disk: *const Disk, offset: u64) -> c_uint;
    fn offset2sector(disk: *const Disk, offset: u64) -> c_uint;
    fn dump_log(data: *const c_void, len: usize);
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    #[link_name = "utime"]
    fn libc_utime(path: *const c_char, times: *const c_void) -> c_int;
}

/// Firma `disk->pread`.
type PreadFn = unsafe extern "C" fn(*mut Disk, *mut c_void, c_uint, u64) -> c_int;
/// `list_part_t* fn(disk, list)` de dispatcher arch_*_cli/ncurses.
type AddFn = unsafe extern "C" fn(*mut Disk, *mut ListPart, *mut *mut c_char) -> *mut ListPart;

// SAFETY: contratas de C; `fp` opacos.
unsafe fn disk_pread(disk: *mut Disk, buf: *mut c_void, size: usize, off: u64) -> usize {
    let r = disk_pread_int(disk, buf, size, off);
    if r < 0 { 0 } else { r as usize }
}

#[allow(dead_code)]
unsafe fn disk_pread_int(disk: *mut Disk, buf: *mut c_void, size: usize, off: u64) -> c_int {
    // SAFETY: disco valido; el fn ptr se lee del struct C.
    unsafe {
        let base = disk as *const u8;
        let fp = (base.add(DISK_PREAD_FN) as *const PreadFn).read_unaligned();
        fp(disk, buf, size as c_uint, off)
    }
}

unsafe fn w32(ptr: *mut u8, off: usize, v: i32) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(ptr.add(off) as *mut i32, v) }
}
unsafe fn w64(ptr: *mut u8, off: usize, v: u64) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(ptr.add(off) as *mut u64, v) }
}
unsafe fn r64(ptr: *const u8, off: usize) -> u64 {
    // SAFETY: offsets medidos.
    unsafe { (ptr.add(off) as *const u64).read_unaligned() }
}
unsafe fn wbyte(ptr: *mut u8, off: usize, v: u8) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(ptr.add(off) as *mut u8, v) }
}
/// `partition->info[0]='\0'` + snprintf("ReFS") / "BM...": se duplican
/// el primer campo y la cadena truncada al tamano real de info[32].
unsafe fn set_info_cstr(base: *mut u8, text: &str) {
    // SAFETY: info@256 tamano 32 (fsname difiere). Verificado en offsetof.
    unsafe {
        let dst = base.add(PART_INFO) as *mut u8;
        let bytes = text.as_bytes();
        let n = bytes.len().min(31);
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), dst, n);
        *dst.add(n) = 0;
    }
}
unsafe fn clear_info_and_fsname(base: *mut u8) {
    // SAFETY: offsets medidos.
    unsafe {
        *base.add(PART_INFO) = 0;
        *base.add(PART_FSNAME) = 0;
    }
}

struct CPath;
unsafe fn cstr(ptr: *const u8) -> std::ffi::CString {
    // SAFETY: cadena C valida.
    unsafe {
        let mut len = 0;
        while *ptr.add(len) != 0 {
            len += 1;
        }
        std::ffi::CString::new(std::slice::from_raw_parts(ptr, len)).unwrap_or_default()
    }
}
unsafe fn log_info_c(fmt: *const c_char, arg: *const c_char) {
    // SAFETY: C contrato.
    unsafe { log_info(8, fmt, arg) }
}

// ---------------------------------------------------------------------------
// fat_common / unicode / setdate / hidden
// ---------------------------------------------------------------------------
/// `fat_sector_size` (`src/fat_common.c`).
/// # Safety (C ABI): header valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fat_sector_size_impl(h: *const u8) -> c_uint {
    // SAFETY: contrato C.
    unsafe {
        let hi = u32::from(*h.add(11 + 1));
        let lo = u32::from(*h.add(11));
        (hi << 8) | lo
    }
}
/// `get_dir_entries` (`src/fat_common.c`).
/// # Safety (C ABI): header valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_dir_entries_impl(h: *const u8) -> c_uint {
    // SAFETY: contrato C.
    unsafe {
        let hi = u32::from(*h.add(17 + 1));
        let lo = u32::from(*h.add(17));
        (hi << 8) | lo
    }
}
/// `fat_sectors` (`src/fat_common.c`).
/// # Safety (C ABI): header valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fat_sectors_impl(h: *const u8) -> c_uint {
    // SAFETY: contrato C.
    unsafe {
        let hi = u32::from(*h.add(19 + 1));
        let lo = u32::from(*h.add(19));
        (hi << 8) | lo
    }
}
/// `fat_get_cluster_from_entry` (`src/fat_common.c`).
/// # Safety (C ABI): entrada valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fat_get_cluster_from_entry_impl(e: *const u8) -> c_uint {
    // SAFETY: contrato C.
    unsafe {
        let hi = u32::from(u16::from_le_bytes([*e.add(20), *e.add(21)]));
        let lo = u32::from(u16::from_le_bytes([*e.add(26), *e.add(27)]));
        (hi << 16) | lo
    }
}
/// `is_fat_directory` (`src/fat_common.c`).
/// # Safety (C ABI): buffer >= 64 bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_fat_directory_impl(buffer: *const u8) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let slice = std::slice::from_raw_parts(buffer, 64);
        if port::is_fat_directory(slice) { 1 } else { 0 }
    }
}
/// `UCSle2str` (`src/unicode.c`).
/// # Safety (C ABI): to/from validos con len.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn UCSle2str_impl(to: *mut c_char, from: *const u16, len: c_uint) -> c_uint {
    // SAFETY: contrato C.
    unsafe {
        let from_b = std::slice::from_raw_parts(from as *const u8, len as usize * 2);
        let to_s = std::slice::from_raw_parts_mut(to as *mut u8, len as usize);
        port::ucsle_to_ascii(to_s, from_b, len as usize) as c_uint
    }
}
/// `str2UCSle` (`src/unicode.c`).
/// # Safety (C ABI): to/from validos con len.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn str2UCSle_impl(to: *mut u16, from: *const c_char, len: c_uint) -> c_uint {
    // SAFETY: contrato C.
    unsafe {
        let from_b = std::slice::from_raw_parts(from as *const u8, len as usize);
        let to_b = std::slice::from_raw_parts_mut(to as *mut u8, len as usize * 2);
        port::ascii_to_ucsle(to_b, from_b, len as usize) as c_uint
    }
}
/// `set_date` (`src/setdate.c`).
/// # Safety (C ABI): pathname valido o nulo.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn set_date_impl(pathname: *const c_char, actime: i64, modtime: i64) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        if pathname.is_null() {
            return -1;
        }
        #[repr(C)]
        struct Utimbuf {
            actime: i64,
            modtime: i64,
        }
        let ut = Utimbuf { actime, modtime };
        if libc_utime(pathname, &ut as *const _ as *const c_void) != 0 {
            log_error(128, c"ERROR: Couldn't set the file's date and time for %s\n".as_ptr(), pathname);
            return -1;
        }
    }
    0
}
/// `is_hpa_or_dco` (`src/hidden.c`).
/// # Safety (C ABI): disk valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_hpa_or_dco_impl(disk: *const Disk) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let base = disk as *const u8;
        let native_max = r64(base, DISK_NATIVE_MAX);
        let user_max = r64(base, DISK_USER_MAX);
        let dco = r64(base, DISK_DCO);
        let res = port::hpa_dco_bits(native_max, user_max, dco);
        // El C loguea en la rama else-if (dco>0 && user_max < dco+1).
        if !(native_max > 0 && user_max < native_max + 1) && dco > 0 && user_max < dco + 1 {
            log_info(8, c"user_max=%llu dco=%llu\n".as_ptr(), user_max, dco);
        }
        if res > 0 {
            let device = (base.add(DISK_DEVICE) as *const *const c_char).read_unaligned();
            if res & 1 != 0 {
                log_warning(64, c"%s: Host Protected Area (HPA) present.\n".as_ptr(), device);
            }
            if res & 2 != 0 {
                log_warning(64, c"%s: Device Configuration Overlay (DCO) present.\n".as_ptr(), device);
            }
            log_flush();
        }
        res
    }
}

// ---------------------------------------------------------------------------
// apfs_common / gfs2 / bfs / vmfs / wbfs / refs / netware
// ---------------------------------------------------------------------------
unsafe fn maybe_dump(
    disk: *const Disk,
    data: *const c_void,
    part: *const Partition,
    dump: i32,
    fmt: *const c_char,
) {
    // SAFETY: contrato C (solo con dump_ind, formato literal por FS).
    unsafe {
        if dump != 0 && !part.is_null() {
            let off = r64(part as *const u8, PART_OFFSET);
            log_info(
                8,
                fmt,
                offset2cylinder(disk, off),
                offset2head(disk, off),
                offset2sector(disk, off),
            );
            dump_log(data, DEFAULT_SECTOR_SIZE as usize);
        }
    }
}
/// `test_APFS` (`src/apfs_common.c`).
/// # Safety (C ABI): sb >= 4096 bytes validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn test_APFS_impl(
    sb: *const c_void,
    _partition: *const Partition,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let slice = std::slice::from_raw_parts(sb as *const u8, 4096);
        port::test_apfs(slice)
    }
}
/// `recover_netware` (`src/netware.c`).
/// # Safety (C ABI): disk/partition validos, nw_block legible.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn recover_netware_impl(
    disk: *const Disk,
    nw: *const c_void,
    partition: *mut Partition,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    unsafe {
        let slice = std::slice::from_raw_parts(nw as *const u8, 24);
        if !port::test_netware(slice) {
            return 1;
        }
        let base = partition as *mut u8;
        let sector_size = r64(disk as *const u8, DISK_SECTOR_SIZE);
        w32(base, PART_UPART, UP_NETWARE);
        w32(base, PT_I386, P_NETWARE);
        w64(base, PART_SIZE, u64::from(port::netware_nbr_sectors(slice)) * sector_size);
        *base.add(PART_FSNAME) = 0;
        *base.add(PART_INFO) = 0;
    }
    0
}
/// `check_netware` (`src/netware.c`).
/// # Safety (C ABI): disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_netware_impl(disk: *mut Disk, partition: *mut Partition) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let buf = malloc(DEFAULT_SECTOR_SIZE as usize);
        if buf.is_null() {
            return 1;
        }
        let off = r64(partition as *const u8, PART_OFFSET);
        let got = disk_pread(disk, buf, DEFAULT_SECTOR_SIZE as usize, off);
        if got != DEFAULT_SECTOR_SIZE as usize {
            libc_free(buf);
            return 1;
        }
        let slice = std::slice::from_raw_parts(buf as *const u8, DEFAULT_SECTOR_SIZE as usize);
        if !port::test_netware(slice) {
            libc_free(buf);
            return 1;
        }
        w32(partition as *mut u8, PART_UPART, UP_NETWARE);
        libc_free(buf);
    }
    0
}
/// `recover_ReFS` (`src/refs.c`).
/// # Safety (C ABI): disk/partition validos, refs_header legible.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn recover_ReFS_impl(
    disk: *const Disk,
    refs_header: *const c_void,
    partition: *mut Partition,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    unsafe {
        let slice = std::slice::from_raw_parts(refs_header as *const u8, 0x200);
        if !port::test_refs(slice) {
            return 1;
        }
        let base = partition as *mut u8;
        w64(base, PART_SBORG, 0);
        w64(base, PART_SIZE, 0);
        w32(base, 416, 0x200); // sb_size (unsigned int)
        w32(base, PT_I386, P_NTFS);
        let gpt = base.add(PT_GPT);
        // GPT_ENT_TYPE_MS_BASIC_DATA = le32(ebd0a0a2),le16(b9e5),le16(4433),87,c0,{68,b6,b7,26,99,c7}
        let guid: [u8; 16] = [
            0xa2, 0xa0, 0xd0, 0xeb, 0xe5, 0xb9, 0x33, 0x44, 0x87, 0xc0, 0x68, 0xb6, 0xb7, 0x26, 0x99, 0xc7,
        ];
        std::ptr::copy_nonoverlapping(guid.as_ptr(), gpt, 16);
        let sector_size = r64(disk as *const u8, DISK_SECTOR_SIZE);
        w64(base, PART_SIZE, sector_size);
        w32(base, PART_UPART, UP_ReFS);
        *base.add(PART_FSNAME) = 0;
        set_info_cstr(base, "ReFS");
    }
    0
}
/// `check_ReFS` (`src/refs.c`).
/// # Safety (C ABI): disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_ReFS_impl(disk: *mut Disk, partition: *mut Partition) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let buf = malloc(0x200);
        if buf.is_null() {
            return 1;
        }
        let off = r64(partition as *const u8, PART_OFFSET);
        if disk_pread(disk, buf, 0x200, off) != 0x200 {
            libc_free(buf);
            return 1;
        }
        let slice = std::slice::from_raw_parts(buf as *const u8, 0x200);
        if !port::test_refs(slice) {
            libc_free(buf);
            return 1;
        }
        let base = partition as *mut u8;
        w32(base, PART_UPART, UP_ReFS);
        *base.add(PART_FSNAME) = 0;
        set_info_cstr(base, "ReFS");
        libc_free(buf);
    }
    0
}
/// `recover_gfs2` (`src/gfs2.c`).
/// # Safety (C ABI): disk/partition validos, sb legible.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn recover_gfs2_impl(
    disk: *const Disk,
    sb: *const c_void,
    partition: *mut Partition,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    unsafe {
        let slice = std::slice::from_raw_parts(sb as *const u8, 24);
        if !port::test_gfs2(slice) {
            return 1;
        }
        if dump_ind != 0 && !partition.is_null() {
            maybe_dump(disk, sb, partition, dump_ind, c"\ngfs2 magic value at %u/%u/%u\n".as_ptr());
        }
        let base = partition as *mut u8;
        w32(base, PART_UPART, UP_GFS2);
        *base.add(PART_INFO) = 0;
        let sector_size = r64(disk as *const u8, DISK_SECTOR_SIZE);
        w64(base, PART_SIZE, sector_size);
        w32(base, PT_I386, P_LINUX);
    }
    0
}
/// `check_gfs2` (`src/gfs2.c`).
/// # Safety (C ABI): disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_gfs2_impl(disk: *mut Disk, partition: *mut Partition) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let buf = malloc(512);
        if buf.is_null() {
            return 1;
        }
        let off = r64(partition as *const u8, PART_OFFSET);
        // GFS2_SB_ADDR=128 bloques basicos (1<<9)
        let want_off = off + (128u64 << 9);
        if disk_pread(disk, buf, 512, want_off) != 512 {
            libc_free(buf);
            return 1;
        }
        let slice = std::slice::from_raw_parts(buf as *const u8, 512);
        if !port::test_gfs2(slice) {
            libc_free(buf);
            return 1;
        }
        let base = partition as *mut u8;
        w32(base, PART_UPART, UP_GFS2);
        *base.add(PART_INFO) = 0;
        libc_free(buf);
    }
    0
}
/// `recover_BeFS` (`src/bfs.c`).
/// # Safety (C ABI): disk/partition validos, beos_block legible.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn recover_BeFS_impl(
    disk: *const Disk,
    beos_block: *const c_void,
    partition: *mut Partition,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    unsafe {
        let slice = std::slice::from_raw_parts(beos_block as *const u8, 512);
        if !port::test_befs(slice) {
            return 1;
        }
        if dump_ind != 0 && !partition.is_null() {
            maybe_dump(disk, beos_block, partition, dump_ind, c"\nBeFS magic value at %u/%u/%u\n".as_ptr());
        }
        let base = partition as *mut u8;
        let (bshift, nblocks, name) = port::bfs_fields(slice);
        w32(base, PART_UPART, UP_BEOS);
        w64(base, PART_BLOCKSIZE, 1u64 << bshift);
        *base.add(PART_INFO) = 0;
        set_info_cstr(base, &format!("BeFS blocksize={}", 1u64 << bshift));
        set_part_name(partition, name.as_ptr() as *const c_char, 32);
        w64(base, PART_SIZE, nblocks << bshift);
        wbyte(base, PT_I386, P_BEOS as u8);
        wbyte(base, PT_MAC, PMAC_BEOS as u8);
        let guid: [u8; 16] = [
            0x31, 0x53, 0x46, 0x42, 0xa3, 0x3b, 0xf1, 0x10, 0x80, 0x2a, 0x48, 0x61, 0x69, 0x6b, 0x75, 0x21,
        ];
        std::ptr::copy_nonoverlapping(guid.as_ptr(), base.add(PT_GPT), 16);
    }
    0
}
/// `check_BeFS` (`src/bfs.c`).
/// # Safety (C ABI): disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_BeFS_impl(disk: *mut Disk, partition: *mut Partition) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let buf = malloc(512);
        if buf.is_null() {
            return 1;
        }
        let off = r64(partition as *const u8, PART_OFFSET);
        if disk_pread(disk, buf, 512, off + 0x200) != 512 {
            libc_free(buf);
            return 1;
        }
        let slice = std::slice::from_raw_parts(buf as *const u8, 512);
        if !port::test_befs(slice) {
            libc_free(buf);
            return 1;
        }
        let (bshift, _nb, name) = port::bfs_fields(slice);
        let base = partition as *mut u8;
        w32(base, PART_UPART, UP_BEOS);
        w64(base, PART_BLOCKSIZE, 1u64 << bshift);
        set_info_cstr(base, &format!("BeFS blocksize={}", 1u64 << bshift));
        set_part_name(partition, name.as_ptr() as *const c_char, 32);
        libc_free(buf);
    }
    0
}
/// `recover_VMFS` (`src/vmfs.c`).
/// # Safety (C ABI): disk/partition validos, sb legible (sb+0x200).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn recover_VMFS_impl(
    disk: *const Disk,
    sb: *const c_void,
    partition: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    unsafe {
        let slice = std::slice::from_raw_parts(sb as *const u8, 0x208);
        if !port::test_vmfs(slice) {
            return 1;
        }
        if dump_ind != 0 && !partition.is_null() {
            maybe_dump(disk, sb, partition, dump_ind, c"\nVMFS magic value at %u/%u/%u\n".as_ptr());
        }
        if partition.is_null() {
            return 0;
        }
        let base = partition as *mut u8;
        w32(base, PART_UPART, UP_VMFS);
        let ver = u32::from_le_bytes([slice[4], slice[5], slice[6], slice[7]]);
        set_info_cstr(base, &format!("VMFS {ver}"));
        wbyte(base, PT_I386, P_VMFS as u8);
        w64(base, PART_SIZE, port::vmfs_lvm_size(slice));
        w64(base, PART_BLOCKSIZE, 0);
        w64(base, PART_SBORG, 0);
        w64(base, 408, 0);
        if verbose > 0 {
            log_info(8, c"\n".as_ptr());
        }
    }
    0
}
/// `check_VMFS` (`src/vmfs.c`).
/// # Safety (C ABI): disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_VMFS_impl(disk: *mut Disk, partition: *mut Partition) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let buf = malloc(2 * DEFAULT_SECTOR_SIZE as usize);
        if buf.is_null() {
            return 1;
        }
        let off = r64(partition as *const u8, PART_OFFSET);
        if disk_pread(disk, buf, 2 * DEFAULT_SECTOR_SIZE as usize, off + 0x100000) != DEFAULT_SECTOR_SIZE as usize {
            libc_free(buf);
            return 1;
        }
        let slice = std::slice::from_raw_parts(buf as *const u8, 8);
        if !port::test_vmfs(slice) {
            libc_free(buf);
            return 1;
        }
        let base = partition as *mut u8;
        w32(base, PART_UPART, UP_VMFS);
        let ver = u32::from_le_bytes([slice[4], slice[5], slice[6], slice[7]]);
        set_info_cstr(base, &format!("VMFS {ver}"));
        libc_free(buf);
    }
    0
}
/// `recover_WBFS` (`src/wbfs.c`).
/// # Safety (C ABI): disk/partition validos, sb legible.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn recover_WBFS_impl(
    disk: *const Disk,
    sb: *const c_void,
    partition: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    unsafe {
        let slice = std::slice::from_raw_parts(sb as *const u8, 512);
        if !port::test_wbfs(slice) {
            return 1;
        }
        if dump_ind != 0 && !partition.is_null() {
            maybe_dump(disk, sb, partition, dump_ind, c"\nWBFS magic value at %u/%u/%u\n".as_ptr());
        }
        if partition.is_null() {
            return 0;
        }
        let base = partition as *mut u8;
        w32(base, PART_UPART, UP_WBFS);
        std::ptr::copy_nonoverlapping(b"WBFS\0".as_ptr(), base.add(PART_INFO), 5);
        wbyte(base, PT_I386, P_NTFS as u8);
        w64(base, PART_SIZE, port::wbfs_part_size(slice));
        w64(base, PART_BLOCKSIZE, 0);
        w64(base, PART_SBORG, 0);
        w64(base, 408, 0);
        if verbose > 0 {
            log_info(8, c"\n".as_ptr());
        }
    }
    0
}
/// `check_WBFS` (`src/wbfs.c`).
/// # Safety (C ABI): disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_WBFS_impl(disk: *mut Disk, partition: *mut Partition) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let buf = malloc(2 * DEFAULT_SECTOR_SIZE as usize);
        if buf.is_null() {
            return 1;
        }
        let off = r64(partition as *const u8, PART_OFFSET);
        if disk_pread(disk, buf, 2 * DEFAULT_SECTOR_SIZE as usize, off + 0x100000) != DEFAULT_SECTOR_SIZE as usize {
            libc_free(buf);
            return 1;
        }
        let slice = std::slice::from_raw_parts(buf as *const u8, 512);
        if !port::test_wbfs(slice) {
            libc_free(buf);
            return 1;
        }
        let base = partition as *mut u8;
        w32(base, PART_UPART, UP_WBFS);
        std::ptr::copy_nonoverlapping(b"WBFS\0".as_ptr(), base.add(PART_INFO), 5);
        libc_free(buf);
    }
    0
}

// ---------------------------------------------------------------------------
// autoset / diskcapa / addpart dispatcher / write_* / log_part / suspend_no
// ---------------------------------------------------------------------------
unsafe extern "C" {
    #[link_name = "add_partition_gpt_cli"]
    fn add_gpt_cli(disk: *mut Disk, list: *mut ListPart, cmd: *mut *mut c_char) -> *mut ListPart;
    #[link_name = "add_partition_i386_cli"]
    fn add_i386_cli(disk: *mut Disk, list: *mut ListPart, cmd: *mut *mut c_char) -> *mut ListPart;
    #[link_name = "add_partition_humax_cli"]
    fn add_humax_cli(disk: *mut Disk, list: *mut ListPart, cmd: *mut *mut c_char) -> *mut ListPart;
    #[link_name = "add_partition_mac_cli"]
    fn add_mac_cli(disk: *mut Disk, list: *mut ListPart, cmd: *mut *mut c_char) -> *mut ListPart;
    #[link_name = "add_partition_sun_cli"]
    fn add_sun_cli(disk: *mut Disk, list: *mut ListPart, cmd: *mut *mut c_char) -> *mut ListPart;
    #[link_name = "add_partition_xbox_cli"]
    fn add_xbox_cli(disk: *mut Disk, list: *mut ListPart, cmd: *mut *mut c_char) -> *mut ListPart;
    fn arch_gpt();
    fn arch_i386();
    fn arch_humax();
    fn arch_mac();
    fn arch_sun();
    fn arch_xbox();
}

unsafe fn arch_is(disk: *mut Disk, which: u32) -> bool {
    // SAFETY: arch@368 es el puntero al arch_fnct_t; las externs son los objetos.
    unsafe {
        let base = disk as *const u8;
        let arch = (base.add(DISK_ARCH) as *const *const u8).read_unaligned();
        let want = match which {
            0 => arch_gpt as *const () as usize,
            1 => arch_i386 as *const () as usize,
            2 => arch_humax as *const () as usize,
            3 => arch_mac as *const () as usize,
            4 => arch_sun as *const () as usize,
            _ => arch_xbox as *const () as usize,
        };
        arch as *const () as usize == want
    }
}

/// `autoset_unit` (`src/autoset.c`).
/// # Safety (C ABI): disk valido o nulo.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn autoset_unit_impl(disk: *mut Disk) {
    // SAFETY: contrato C.
    unsafe {
        if disk.is_null() {
            return;
        }
        let base = disk as *mut u8;
        let arch_match = arch_is(disk, 0) || arch_is(disk, 2) || arch_is(disk, 3);
        if arch_match {
            w32(base, DISK_UNIT, 1); // UNIT_SECTOR
            return;
        }
        let cyl = r64(base, DISK_GEOM + GEOM_CYL);
        let _ = cyl;
        let heads = (base.add(DISK_GEOM + GEOM_HEADS) as *const c_uint).read_unaligned();
        let sph = (base.add(DISK_GEOM + GEOM_SPH) as *const c_uint).read_unaligned();
        let unit = port::autoset_unit(heads, sph);
        w32(base, DISK_UNIT, unit);
    }
}

/// `interface_check_disk_capacity` (`src/diskcapa.c`, sin ncurses).
/// # Safety (C ABI): disk valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn interface_check_disk_capacity_impl(disk: *mut Disk) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let cyl = r64(disk as *const u8, DISK_GEOM + GEOM_CYL);
        let heads = (disk as *const u8).add(DISK_GEOM + GEOM_HEADS).cast::<c_uint>().read_unaligned();
        let sph = (disk as *const u8).add(DISK_GEOM + GEOM_SPH).cast::<c_uint>().read_unaligned();
        if port::lba28_limit(cyl, heads, sph) {
            log_warning(64, c"LBA28 limitation\n".as_ptr());
            log_flush();
            return 0;
        }
    }
    0
}

/// `add_partition_cli` (`src/addpart.c`).
/// # Safety (C ABI): disk/list/cmd validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn add_partition_cli_impl(
    disk: *mut Disk,
    list: *mut ListPart,
    cmd: *mut *mut c_char,
) -> *mut ListPart {
    // SAFETY: contrato C; el assert(!NULL) del C se conserva como abort.
    unsafe {
        if cmd.is_null() {
            std::process::abort();
        }
        if arch_is(disk, 0) { return add_gpt_cli(disk, list, cmd) }
        if arch_is(disk, 1) { return add_i386_cli(disk, list, cmd) }
        if arch_is(disk, 2) { return add_humax_cli(disk, list, cmd) }
        if arch_is(disk, 3) { return add_mac_cli(disk, list, cmd) }
        if arch_is(disk, 4) { return add_sun_cli(disk, list, cmd) }
        if arch_is(disk, 5) { return add_xbox_cli(disk, list, cmd) }
        list
    }
}

/// `write_clean_table` (`src/tdelete.c`, sin ncurses).
/// # Safety (C ABI): disk valido con arch.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn write_clean_table_impl(disk: *mut Disk) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let arch = ((disk as *const u8).add(DISK_ARCH) as *const *const u8).read_unaligned();
        let erase = (arch.add(ARCH_ERASE) as *const usize).read_unaligned();
        if erase == 0 {
            log_error(128, c"Partition table clearing is not implemented for this partition type.\n".as_ptr());
            return 1;
        }
        let erase_fn: unsafe extern "C" fn(*mut Disk) -> c_int =
            std::mem::transmute(erase);
        if erase_fn(disk) != 0 {
            log_error(128, c"Write error: Can't clear partition table.\n".as_ptr());
            return 2;
        }
        log_info(8, c"Partition table has been cleared.\nYou have to reboot for the change to take effect.\n".as_ptr());
    }
    0
}

/// `write_MBR_code` (`src/tmbrcode.c`, sin ncurses).
/// # Safety (C ABI): disk valido con arch.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn write_MBR_code_impl(disk: *mut Disk) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let arch = ((disk as *const u8).add(DISK_ARCH) as *const *const u8).read_unaligned();
        let mbr = (arch.add(ARCH_MBRCODE) as *const usize).read_unaligned();
        if mbr == 0 {
            log_error(128, c"Function to write a new MBR code not implemented for this partition type.\n".as_ptr());
            return 1;
        }
        let mbr_fn: unsafe extern "C" fn(*mut Disk) -> c_int = std::mem::transmute(mbr);
        if mbr_fn(disk) != 0 {
            log_error(128, c"Write error: Can't write new MBR code.\n".as_ptr());
            return 2;
        }
        log_info(8, c"A new copy of MBR code has been written.\nYou have to reboot for the change to take effect.\n".as_ptr());
    }
    0
}

/// `log_partition` / `log_all_partitions` (`src/log_part.c`).
/// # Safety (C ABI): disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn log_partition_impl(disk: *const Disk, partition: *const Partition) {
    // SAFETY: contrato C.
    unsafe {
        let msg = aff_part_aux(1 | 2, disk, partition);
        log_info(8, c"%s".as_ptr(), msg);
        let part_size = r64(partition as *const u8, PART_SIZE);
        let mut buf = [0i8; 100];
        size_to_unit(part_size, buf.as_mut_ptr());
        let info0 = *(partition as *const u8).add(PART_INFO);
        if info0 != 0 {
            let info = (partition as *const u8).add(PART_INFO) as *const c_char;
            log_info(8, c"\n     %s, %s".as_ptr(), info, buf.as_ptr());
        }
        log_info(8, c"\n".as_ptr());
    }
}
/// `log_all_partitions`.
/// # Safety (C ABI): lista valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn log_all_partitions_impl(disk: *const Disk, list: *const ListPart) {
    // SAFETY: contrato C.
    unsafe {
        let mut cur = list;
        while !cur.is_null() {
            let part = (cur as *const *const Partition).read_unaligned();
            log_partition_impl(disk, part);
            cur = (cur as *const u8).add(LIST_NEXT).cast::<*const ListPart>().read_unaligned();
        }
    }
}

/// `suspend_memory` / `resume_memory` (`src/suspend_no.c`, variante sin JPEG compilada).
/// # Safety (C ABI): simbolos puros; el puntero cinfo (j_common_ptr opaco) se ignora.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn suspend_memory_impl(_cinfo: *mut c_void) {}
/// `resume_memory` sin JPEG.
/// # Safety: contrato C.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn resume_memory_impl(_cinfo: *mut c_void) -> c_int { -1 }

// Getters para el harness shadow.
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_fat_sector_size() -> unsafe extern "C" fn(*const u8) -> c_uint {
    fat_sector_size_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_get_dir_entries() -> unsafe extern "C" fn(*const u8) -> c_uint {
    get_dir_entries_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_fat_sectors() -> unsafe extern "C" fn(*const u8) -> c_uint {
    fat_sectors_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_fat_get_cluster_from_entry() -> unsafe extern "C" fn(*const u8) -> c_uint {
    fat_get_cluster_from_entry_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_is_fat_directory() -> unsafe extern "C" fn(*const u8) -> c_int {
    is_fat_directory_impl
}
/// Getter harness UCSle2str.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_UCSle2str() -> unsafe extern "C" fn(*mut c_char, *const u16, c_uint) -> c_uint {
    UCSle2str_impl
}
/// Getter harness str2UCSle.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_str2UCSle() -> unsafe extern "C" fn(*mut u16, *const c_char, c_uint) -> c_uint {
    str2UCSle_impl
}
/// Getter harness set_date.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_set_date() -> unsafe extern "C" fn(*const c_char, i64, i64) -> c_int {
    set_date_impl
}
/// Getter harness is_hpa_or_dco.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_is_hpa_or_dco() -> unsafe extern "C" fn(*const Disk) -> c_int {
    is_hpa_or_dco_impl
}
/// Getter harness test_APFS.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_test_APFS() -> unsafe extern "C" fn(*const c_void, *const Partition) -> c_int {
    test_APFS_impl
}
/// Getter harness recover_netware.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_recover_netware() -> unsafe extern "C" fn(*const Disk, *const c_void, *mut Partition) -> c_int {
    recover_netware_impl
}
/// Getter harness check_netware.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_netware() -> unsafe extern "C" fn(*mut Disk, *mut Partition) -> c_int {
    check_netware_impl
}
/// Getter harness recover_ReFS.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_recover_ReFS() -> unsafe extern "C" fn(*const Disk, *const c_void, *mut Partition) -> c_int {
    recover_ReFS_impl
}
/// Getter harness check_ReFS.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_ReFS() -> unsafe extern "C" fn(*mut Disk, *mut Partition) -> c_int {
    check_ReFS_impl
}
/// Getter harness recover_gfs2.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_recover_gfs2() -> unsafe extern "C" fn(*const Disk, *const c_void, *mut Partition, c_int) -> c_int {
    recover_gfs2_impl
}
/// Getter harness check_gfs2.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_gfs2() -> unsafe extern "C" fn(*mut Disk, *mut Partition) -> c_int {
    check_gfs2_impl
}
/// Getter harness recover_BeFS.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_recover_BeFS() -> unsafe extern "C" fn(*const Disk, *const c_void, *mut Partition, c_int) -> c_int {
    recover_BeFS_impl
}
/// Getter harness check_BeFS.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_BeFS() -> unsafe extern "C" fn(*mut Disk, *mut Partition) -> c_int {
    check_BeFS_impl
}
/// Getter harness recover_VMFS.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_recover_VMFS() -> unsafe extern "C" fn(*const Disk, *const c_void, *mut Partition, c_int, c_int) -> c_int {
    recover_VMFS_impl
}
/// Getter harness check_VMFS.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_VMFS() -> unsafe extern "C" fn(*mut Disk, *mut Partition) -> c_int {
    check_VMFS_impl
}
/// Getter harness recover_WBFS.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_recover_WBFS() -> unsafe extern "C" fn(*const Disk, *const c_void, *mut Partition, c_int, c_int) -> c_int {
    recover_WBFS_impl
}
/// Getter harness check_WBFS.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_WBFS() -> unsafe extern "C" fn(*mut Disk, *mut Partition) -> c_int {
    check_WBFS_impl
}
/// Getter harness autoset_unit.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_autoset_unit() -> unsafe extern "C" fn(*mut Disk) {
    autoset_unit_impl
}
/// Getter harness capacity.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_interface_check_disk_capacity() -> unsafe extern "C" fn(*mut Disk) -> c_int {
    interface_check_disk_capacity_impl
}
/// Getter harness add_partition_cli.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_add_partition_cli() -> unsafe extern "C" fn(*mut Disk, *mut ListPart, *mut *mut c_char) -> *mut ListPart {
    add_partition_cli_impl
}
/// Getter harness write_clean_table.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_write_clean_table() -> unsafe extern "C" fn(*mut Disk) -> c_int {
    write_clean_table_impl
}
/// Getter harness write_MBR_code.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_write_MBR_code() -> unsafe extern "C" fn(*mut Disk) -> c_int {
    write_MBR_code_impl
}
/// Getter harness log_partition.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_log_partition() -> unsafe extern "C" fn(*const Disk, *const Partition) {
    log_partition_impl
}
/// Getter harness log_all_partitions.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_log_all_partitions() -> unsafe extern "C" fn(*const Disk, *const ListPart) {
    log_all_partitions_impl
}
/// Getter harness suspend_memory.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_suspend_memory() -> unsafe extern "C" fn(*mut c_void) {
    suspend_memory_impl
}
/// Getter harness resume_memory.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_resume_memory() -> unsafe extern "C" fn(*mut c_void) -> c_int {
    resume_memory_impl
}
