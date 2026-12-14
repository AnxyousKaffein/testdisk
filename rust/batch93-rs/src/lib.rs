//! C ABI del bloque chgtype/zfs/f2fs/apfs/cramfs/luks/
//! ext2_sb/hpfs, escrita a mano (mismo patron que
//! `batch92-rs`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

/// Tipos opacos C (solo direcciones).
pub type Disk = c_void;
pub type Partition = c_void;
pub type ListPart = c_void;

// --- Offsets medidos (off92/off93) -----------------------------------------
const PART_UPART: usize = 476;
const PART_SIZE: usize = 392;
const PART_BLOCKSIZE: usize = 420;
const PART_FSNAME: usize = 0;
const PART_INFO: usize = 256;
const PART_SBORG: usize = 400;
const PART_SBOFF: usize = 408;
const SB_SIZE: usize = 416;
const DISK_ARCH: usize = 368;
const DISK_PREAD_FN: usize = 336;
const DISK_SECTOR_SIZE: usize = 472;
const PART_ARCH: usize = 496; // medido: partition.arch@496
const PT_I386: usize = 460;
const PT_MAC: usize = 464;
const PT_SUN: usize = 468;
const PT_GPT: usize = 440;
const PART_UUID: usize = 424;
const PART_OFFSET: usize = 384;
const ARCH_SET_PART_TYPE: usize = 104;
const LIST_NEXT: usize = 16;
const LIST_PART_PTR: usize = 0;

const UP_F2FS: i32 = 15;
const UP_CRAMFS: i32 = 4;
const UP_LUKS: i32 = 28;
const UP_HPFS: i32 = 20;
const UP_ZFS: i32 = 55;
const UP_APFS: i32 = 1;
const P_LINUX: u8 = 0x83;
const P_HPFS: u8 = 0x07;
const PT_LINUX: u8 = 0x83;
const DEFAULT_SECTOR_SIZE: u64 = 0x200;

// GUIDs en host order (LE): le32/le16 identidad en LSB, tal cual
// los escribe la asignacion C de efi_guid_t (verificado en harness).
const GPT_LINUX_DATA: [u8; 16] = [
    0xaf, 0x3d, 0xc6, 0x0f, 0x83, 0x84, 0x72, 0x47, 0x8e, 0x79, 0x3d, 0x69, 0xd8, 0x47, 0x7d, 0xe4,
];
const GPT_SOLARIS_USR: [u8; 16] = [
    0xc3, 0x8c, 0x89, 0x6a, 0xd2, 0x1d, 0xb2, 0x11, 0x99, 0xa6, 0x08, 0x00, 0x20, 0x73, 0x66, 0x31,
];
const GPT_MAC_APFS: [u8; 16] = [
    0xef, 0x57, 0x34, 0x7c, 0x00, 0x00, 0xaa, 0x11, 0xaa, 0x11, 0x00, 0x30, 0x65, 0x43, 0xec, 0xac,
];
const GPT_MAC_HFS: [u8; 16] = [
    0x00, 0x53, 0x46, 0x48, 0x00, 0x00, 0xaa, 0x11, 0xaa, 0x11, 0x00, 0x30, 0x65, 0x43, 0xec, 0xac,
];
const GPT_MS_BASIC_DATA: [u8; 16] = [
    0xa2, 0xa0, 0xd0, 0xeb, 0xe5, 0xb9, 0x33, 0x44, 0x87, 0xc0, 0x68, 0xb6, 0xb7, 0x26, 0x99, 0xc7,
];

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_info(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_error(level: c_uint, fmt: *const c_char, ...);
    fn log_flush() -> c_int;
    fn offset2cylinder(disk: *const Disk, offset: u64) -> c_uint;
    fn offset2head(disk: *const Disk, offset: u64) -> c_uint;
    fn offset2sector(disk: *const Disk, offset: u64) -> c_uint;
    fn dump_log(data: *const c_void, len: c_uint);
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn screen_buffer_reset();
    fn screen_buffer_add(fmt: *const c_char, ...);
    fn screen_buffer_to_log();
    fn aff_part_buffer(options: c_int, disk: *const Disk, partition: *const Partition);
    fn guid_cmp(a: *const u8, b: *const u8) -> c_int;
    fn guid_cpy(dst: *mut u8, src: *const u8);
    fn log_partition(disk: *const Disk, partition: *const Partition);
    fn arch_none();
    fn arch_gpt();
}

type PreadFn = unsafe extern "C" fn(*mut Disk, *mut c_void, c_uint, u64) -> c_int;

// SAFETY: contrato C; el fn ptr se lee del struct C.
unsafe fn disk_pread(disk: *mut Disk, buf: *mut c_void, size: usize, off: u64) -> usize {
    // SAFETY: contrato C.
    unsafe {
        let base = disk as *const u8;
        let fp = (base.add(DISK_PREAD_FN) as *const PreadFn).read_unaligned();
        let r = fp(disk, buf, size as c_uint, off);
        if r < 0 { 0 } else { r as usize }
    }
}
unsafe fn w32(p: *mut u8, off: usize, v: i32) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut i32, v) }
}
unsafe fn wu32(p: *mut u8, off: usize, v: u32) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut u32, v) }
}
unsafe fn w64(p: *mut u8, off: usize, v: u64) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut u64, v) }
}
unsafe fn r64(p: *const u8, off: usize) -> u64 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const u64).read_unaligned() }
}
unsafe fn wbyte(p: *mut u8, off: usize, v: u8) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut u8, v) }
}
unsafe fn set_info(base: *mut u8, text: &str) {
    // SAFETY: info@256, 128 bytes (fsname@0..128).
    unsafe {
        let dst = base.add(PART_INFO);
        let bytes = text.as_bytes();
        let n = bytes.len().min(127);
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), dst, n);
        *dst.add(n) = 0;
    }
}
unsafe fn set_guid(base: *mut u8, off: usize, guid: &[u8; 16]) {
    // SAFETY: offsets medidos (GUIDs de 16 bytes).
    unsafe {
        std::ptr::copy_nonoverlapping(guid.as_ptr(), base.add(off), 16);
    }
}
unsafe fn maybe_dump_fs(
    disk: *const Disk,
    data: *const c_void,
    partition: *const Partition,
    cond: bool,
    fmt: *const c_char,
) {
    // SAFETY: contrato C.
    unsafe {
        if cond {
            if !partition.is_null() && !disk.is_null() {
                let off = r64(partition as *const u8, PART_OFFSET);
                log_info(
                    8,
                    fmt,
                    offset2cylinder(disk, off),
                    offset2head(disk, off),
                    offset2sector(disk, off),
                );
            }
            dump_log(data, DEFAULT_SECTOR_SIZE as c_uint);
        }
    }
}

// ---------------------------------------------------------------------------
// ZFS
// ---------------------------------------------------------------------------
/// `recover_ZFS` (`src/zfs.c`).
/// # Safety (C ABI): disk/partition validos, sb legible.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn recover_ZFS_impl(
    disk: *const Disk,
    sb: *const c_void,
    partition: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    unsafe {
        let slice = std::slice::from_raw_parts(sb as *const u8, 24);
        if !port::test_zfs(slice) {
            return 1;
        }
        maybe_dump_fs(disk, sb, partition, dump_ind != 0, c"\nZFS magic value at %u/%u/%u\n".as_ptr());
        if partition.is_null() {
            return 0;
        }
        let (version, offset) = port::zfs_fields(slice);
        let base = partition as *mut u8;
        w32(base, PART_UPART, UP_ZFS);
        set_info(base, &format!("ZFS {version} (Data size unknown)"));
        wbyte(base, PT_I386, P_LINUX);
        wbyte(base, PT_MAC, PT_LINUX);
        wbyte(base, PT_SUN, PT_LINUX);
        set_guid(base, PT_GPT, &GPT_SOLARIS_USR);
        w64(base, PART_SIZE, offset);
        wu32(base, PART_BLOCKSIZE, 0);
        w64(base, PART_SBORG, 0);
        w64(base, PART_SBOFF, 0);
        if verbose > 0 {
            log_info(8, c"\n".as_ptr());
        }
    }
    0
}

/// `check_ZFS` (`src/zfs.c`). # Safety: disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_ZFS_impl(disk: *mut Disk, partition: *mut Partition) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let buf = malloc(DEFAULT_SECTOR_SIZE as usize);
        if buf.is_null() {
            return 1;
        }
        let off = r64(partition as *const u8, PART_OFFSET);
        if disk_pread(disk, buf, DEFAULT_SECTOR_SIZE as usize, off.wrapping_add(0x2000))
            != DEFAULT_SECTOR_SIZE as usize
        {
            libc_free(buf);
            return 1;
        }
        let slice = std::slice::from_raw_parts(buf as *const u8, 24);
        if !port::test_zfs(slice) {
            libc_free(buf);
            return 1;
        }
        let (version, _) = port::zfs_fields(slice);
        let base = partition as *mut u8;
        w32(base, PART_UPART, UP_ZFS);
        set_info(base, &format!("ZFS {version} (Data size unknown)"));
        libc_free(buf);
    }
    0
}

// ---------------------------------------------------------------------------
// F2FS
// ---------------------------------------------------------------------------
unsafe fn set_f2fs_info_impl(partition: *mut Partition, slice: &[u8]) {
    // SAFETY: contrato C.
    unsafe {
        let base = partition as *mut u8;
        let (blocksize, _shift, _) = port::f2fs_fields(slice);
        w32(base, PART_UPART, UP_F2FS);
        wu32(base, PART_BLOCKSIZE, blocksize);
        *base.add(PART_FSNAME) = 0;
        let sb_offset = r64(base, PART_SBOFF);
        if sb_offset == 0 {
            set_info(base, &format!("F2FS, blocksize={blocksize}"));
        } else {
            set_info(
                base,
                &format!("F2FS found using backup sector, blocksize={blocksize}"),
            );
        }
    }
}

/// `test_f2fs` (`src/f2fs.c`).
/// # Safety (C ABI): hdr legible.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn test_f2fs_impl(hdr: *const c_void) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let slice = std::slice::from_raw_parts(hdr as *const u8, 44);
        if port::test_f2fs(slice) { 0 } else { 1 }
    }
}
/// `recover_f2fs` (`src/f2fs.c`).
/// # Safety (C ABI): disk/partition validos, hdr legible.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn recover_f2fs_impl(
    _disk: *const Disk,
    hdr: *const c_void,
    partition: *mut Partition,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    unsafe {
        let slice = std::slice::from_raw_parts(hdr as *const u8, 44);
        if !port::test_f2fs(slice) {
            return 1;
        }
        let base = partition as *mut u8;
        let (_bs, shift, block_count) = port::f2fs_fields(slice);
        w64(base, PART_SBORG, 0);
        wu32(base, SB_SIZE, 4096);
        wbyte(base, PT_I386, P_LINUX);
        set_guid(base, PT_GPT, &GPT_MS_BASIC_DATA);
        let part_size = if shift >= 64 { 0 } else { block_count << shift };
        w64(base, PART_SIZE, part_size);
        set_f2fs_info_impl(partition, slice);
    }
    0
}
/// `check_f2fs` (`src/f2fs.c`). # Safety: disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_f2fs_impl(disk: *mut Disk, partition: *mut Partition) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let buf = malloc(4096);
        if buf.is_null() {
            return 1;
        }
        let off = r64(partition as *const u8, PART_OFFSET);
        if disk_pread(disk, buf, 4096, off.wrapping_add(0x400)) != 4096 {
            libc_free(buf);
            return 1;
        }
        let slice = std::slice::from_raw_parts(buf as *const u8, 44);
        if !port::test_f2fs(slice) {
            libc_free(buf);
            return 1;
        }
        set_f2fs_info_impl(partition, slice);
        libc_free(buf);
    }
    0
}

// ---------------------------------------------------------------------------
// APFS (apfs.c; test_APFS viene de batch92 via crate propio en el harness)
// ---------------------------------------------------------------------------
unsafe extern "C" {
    fn test_APFS(sb: *const c_void, partition: *const Partition) -> c_int;
}

/// `recover_APFS` (`src/apfs.c`).
/// # Safety (C ABI): disk/partition validos, sb legible (4096).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn recover_APFS_impl(
    disk: *const Disk,
    sb: *const c_void,
    partition: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    unsafe {
        if test_APFS(sb, partition) != 0 {
            return 1;
        }
        if dump_ind != 0 {
            if !partition.is_null() && !disk.is_null() {
                let off = r64(partition as *const u8, PART_OFFSET);
                log_info(
                    8,
                    c"\nAPFS magic value at %u/%u/%u\n".as_ptr(),
                    offset2cylinder(disk, off),
                    offset2head(disk, off),
                    offset2sector(disk, off),
                );
            }
            dump_log(sb, DEFAULT_SECTOR_SIZE as c_uint);
        }
        if partition.is_null() {
            return 0;
        }
        let slice = std::slice::from_raw_parts(sb as *const u8, 4096);
        let block_size =
            u32::from_le_bytes([slice[36], slice[37], slice[38], slice[39]]);
        let block_count = u64::from_le_bytes([
            slice[40], slice[41], slice[42], slice[43], slice[44], slice[45], slice[46],
            slice[47],
        ]);
        let base = partition as *mut u8;
        w32(base, PART_UPART, UP_APFS);
        wbyte(base, PT_I386, P_LINUX);
        wbyte(base, PT_MAC, P_LINUX);
        wbyte(base, PT_SUN, P_LINUX);
        set_guid(base, PT_GPT, &GPT_MAC_APFS);
        w64(base, PART_SIZE, u64::from(block_size) * block_count);
        // guid_cpy(&part_uuid@424, nx_uuid@72)
        std::ptr::copy_nonoverlapping(slice.as_ptr().add(72), base.add(PART_UUID), 16);
        if verbose > 0 {
            log_info(8, c"\n".as_ptr());
        }
        w64(base, PART_SBORG, 0);
        wu32(base, SB_SIZE, block_size);
        w64(base, PART_SBOFF, 0);
        if verbose > 0 {
            let bs = (base.add(PART_BLOCKSIZE) as *const u32).read_unaligned();
            log_info(8, c"recover_APFS: s_blocksize=%u\n".as_ptr(), bs);
            log_info(8, c"recover_APFS: s_blocks_count %lu\n".as_ptr(), block_count);
            let sector = if disk.is_null() {
                DEFAULT_SECTOR_SIZE
            } else {
                r64(disk as *const u8, DISK_SECTOR_SIZE)
            };
            let part_size = r64(base, PART_SIZE);
            log_info(8, c"recover_APFS: part_size %lu\n".as_ptr(), part_size / sector);
        }
    }
    0
}

/// `check_APFS` (`src/apfs.c`). # Safety: disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_APFS_impl(disk: *mut Disk, partition: *mut Partition) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let buf = malloc(4096);
        if buf.is_null() {
            return 1;
        }
        let off = r64(partition as *const u8, PART_OFFSET);
        if disk_pread(disk, buf, 4096, off) != 4096 {
            libc_free(buf);
            return 1;
        }
        if test_APFS(buf, partition) != 0 {
            libc_free(buf);
            return 1;
        }
        w32(partition as *mut u8, PART_UPART, UP_APFS);
        libc_free(buf);
    }
    0
}

// ---------------------------------------------------------------------------
// cramfs / LUKS / HPFS
// ---------------------------------------------------------------------------
/// `recover_cramfs` (`src/cramfs.c`).
/// # Safety (C ABI): disk/partition validos, sb legible.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn recover_cramfs_impl(
    disk: *const Disk,
    sb: *const c_void,
    partition: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    unsafe {
        let slice = std::slice::from_raw_parts(sb as *const u8, 512);
        if !port::test_cramfs(slice) {
            return 1;
        }
        if verbose > 0 && !partition.is_null() {
            let off = r64(partition as *const u8, PART_OFFSET);
            log_info(
                8,
                c"\ncramfs Marker at %u/%u/%u\n".as_ptr(),
                offset2cylinder(disk, off),
                offset2head(disk, off),
                offset2sector(disk, off),
            );
        }
        if verbose > 0 || dump_ind != 0 {
            // LOG_TRACE = 1<<1 = 2 (src/log.h)
            log_info(2, c"\nrecover_cramfs\n".as_ptr());
            if dump_ind != 0 {
                dump_log(sb, DEFAULT_SECTOR_SIZE as c_uint);
            }
        }
        let base = partition as *mut u8;
        w64(base, PART_SIZE, u64::from(port::cramfs_size(slice)));
        wbyte(base, PT_I386, P_LINUX);
        wbyte(base, PT_MAC, P_LINUX);
        wbyte(base, PT_SUN, P_LINUX);
        set_guid(base, PT_GPT, &GPT_LINUX_DATA);
        w32(base, PART_UPART, UP_CRAMFS);
        let name = port::cramfs_name(slice);
        set_part_name_rs(partition, &name);
        set_info(base, "cramfs");
    }
    0
}

unsafe fn set_part_name_rs(partition: *mut Partition, name: &[u8; 16]) {
    // SAFETY: contrato C (set_part_name real enlazado en el harness).
    unsafe {
        set_part_name_extern(partition, name.as_ptr() as *const c_char, 16);
    }
}

unsafe extern "C" {
    #[link_name = "set_part_name"]
    fn set_part_name_extern(partition: *mut Partition, name: *const c_char, len: c_uint);
}

/// `check_cramfs` (`src/cramfs.c`). # Safety: disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_cramfs_impl(
    disk: *mut Disk,
    partition: *mut Partition,
    verbose: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let buf = malloc(512);
        if buf.is_null() {
            return 1;
        }
        let off = r64(partition as *const u8, PART_OFFSET);
        for probe_off in [off.wrapping_add(0x200), off] {
            if disk_pread(disk, buf, 512, probe_off) == 512 {
                let slice = std::slice::from_raw_parts(buf as *const u8, 512);
                if port::test_cramfs(slice) {
                    if verbose > 0 {
                        log_info(
                            8,
                            c"\ncramfs Marker at %u/%u/%u\n".as_ptr(),
                            offset2cylinder(disk, off),
                            offset2head(disk, off),
                            offset2sector(disk, off),
                        );
                    }
                    let base = partition as *mut u8;
                    w32(base, PART_UPART, UP_CRAMFS);
                    let name = port::cramfs_name(slice);
                    set_part_name_rs(partition, &name);
                    set_info(base, "cramfs");
                    libc_free(buf);
                    return 0;
                }
            }
        }
        libc_free(buf);
    }
    1
}

/// `recover_LUKS` (`src/luks.c`).
/// # Safety (C ABI): disk/partition validos, sb legible.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn recover_LUKS_impl(
    disk: *const Disk,
    sb: *const c_void,
    partition: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    unsafe {
        let slice = std::slice::from_raw_parts(sb as *const u8, 512);
        if !port::test_luks(slice) {
            return 1;
        }
        maybe_dump_fs(disk, sb, partition, dump_ind != 0, c"\nLUKS magic value at %u/%u/%u\n".as_ptr());
        if partition.is_null() {
            return 0;
        }
        let base = partition as *mut u8;
        let version = port::luks_version(slice);
        w32(base, PART_UPART, UP_LUKS);
        let part_size_old = r64(base, PART_SIZE);
        if part_size_old > 0 {
            set_info(base, &format!("LUKS {version}"));
        } else {
            set_info(base, &format!("LUKS {version} (Data size unknown)"));
        }
        wbyte(base, PT_I386, P_LINUX);
        wbyte(base, PT_MAC, P_LINUX);
        wbyte(base, PT_SUN, P_LINUX);
        set_guid(base, PT_GPT, &GPT_LINUX_DATA);
        let (payload_off, uuid) = port::luks_fields(slice);
        let sector_size = r64(disk as *const u8, DISK_SECTOR_SIZE);
        w64(base, PART_SIZE, u64::from(payload_off) * sector_size);
        wu32(base, PART_BLOCKSIZE, 0);
        w64(base, PART_SBORG, 0);
        w64(base, PART_SBOFF, 0);
        // guid_cpy(&part_uuid, uuid@168): 16 bytes directos
        std::ptr::copy_nonoverlapping(uuid.as_ptr(), base.add(PART_UUID), 16);
        if verbose > 0 {
            log_info(8, c"\n".as_ptr());
        }
    }
    0
}

/// `check_LUKS` (`src/luks.c`). # Safety: disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_LUKS_impl(disk: *mut Disk, partition: *mut Partition) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let buf = malloc(DEFAULT_SECTOR_SIZE as usize);
        if buf.is_null() {
            return 1;
        }
        let off = r64(partition as *const u8, PART_OFFSET);
        if disk_pread(disk, buf, DEFAULT_SECTOR_SIZE as usize, off)
            != DEFAULT_SECTOR_SIZE as usize
        {
            libc_free(buf);
            return 1;
        }
        let slice = std::slice::from_raw_parts(buf as *const u8, 512);
        if !port::test_luks(slice) {
            libc_free(buf);
            return 1;
        }
        let base = partition as *mut u8;
        let version = port::luks_version(slice);
        w32(base, PART_UPART, UP_LUKS);
        let part_size_old = r64(base, PART_SIZE);
        if part_size_old > 0 {
            set_info(base, &format!("LUKS {version}"));
        } else {
            set_info(base, &format!("LUKS {version} (Data size unknown)"));
        }
        libc_free(buf);
    }
    0
}

/// `recover_HPFS` (`src/hpfs.c`).
/// # Safety (C ABI): disk/partition validos, header legible.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn recover_HPFS_impl(
    disk: *const Disk,
    header: *const c_void,
    partition: *mut Partition,
    verbose: c_int,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    unsafe {
        let slice = std::slice::from_raw_parts(header as *const u8, 512);
        if !port::test_hpfs(slice) {
            return 1;
        }
        if verbose != 0 {
            let off = r64(partition as *const u8, PART_OFFSET);
            log_info(
                8,
                c"\nHPFS maybe at %u/%u/%u\n".as_ptr(),
                offset2cylinder(disk, off),
                offset2head(disk, off),
                offset2sector(disk, off),
            );
        }
        let base = partition as *mut u8;
        w32(base, PART_UPART, UP_HPFS);
        wbyte(base, PT_I386, P_HPFS);
        set_guid(base, PT_GPT, &GPT_MAC_HFS);
        *base.add(PART_FSNAME) = 0;
        *base.add(PART_INFO) = 0;
        let (sectors, secsize) = port::hpfs_fields(slice);
        w64(base, PART_SIZE, u64::from(sectors) * u64::from(secsize));
    }
    0
}

/// `check_HPFS` (`src/hpfs.c`). # Safety: disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_HPFS_impl(
    disk: *mut Disk,
    partition: *mut Partition,
    verbose: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let sector_size = r64(disk as *const u8, DISK_SECTOR_SIZE) as usize;
        let buf = malloc(sector_size);
        if buf.is_null() {
            return 1;
        }
        let off = r64(partition as *const u8, PART_OFFSET);
        if disk_pread(disk, buf, sector_size, off) != sector_size {
            screen_buffer_add(c"check_HPFS: Read error\n".as_ptr());
            log_error(128, c"check_HPFS: Read error\n".as_ptr());
            libc_free(buf);
            return 1;
        }
        let slice = std::slice::from_raw_parts(buf as *const u8, sector_size);
        if !port::test_hpfs(slice) {
            if verbose > 0 {
                log_info(8, c"\n\ntest_HPFS()\n".as_ptr());
                log_partition(disk, partition);
            }
            libc_free(buf);
            return 1;
        }
        w32(partition as *mut u8, PART_UPART, UP_HPFS);
        libc_free(buf);
    }
    0
}

// ---------------------------------------------------------------------------
// chgtype / ext2_sb
// ---------------------------------------------------------------------------
unsafe fn skip_comma(cmd: *mut *mut c_char) {
    // SAFETY: contrato C (skip_comma_in_command en common.h inline).
    unsafe {
        let p = *cmd;
        if !p.is_null() && *p == b',' as c_char {
            *cmd = p.add(1);
        }
    }
}
unsafe fn get_hex(cmd: *mut *mut c_char) -> c_int {
    // SAFETY: contrato C (get_hex_from_command de chgtype.c): strtol
    // se detiene en el primer no-hex (o NUL); luego avanza hasta ','
    // o NUL. Se lee byte a byte sin pasarse del NUL.
    unsafe {
        let mut p = *cmd as *const u8;
        // strtol base 16
        while matches!(*p, b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r') {
            p = p.add(1);
        }
        let mut neg = false;
        if *p == b'-' || *p == b'+' {
            neg = *p == b'-';
            p = p.add(1);
        }
        if *p == b'0' && (*p.add(1) == b'x' || *p.add(1) == b'X') {
            p = p.add(2);
        }
        let mut val: i64 = 0;
        loop {
            let v = match *p {
                b'0'..=b'9' => i64::from(*p - b'0'),
                b'a'..=b'f' => i64::from(*p - b'a') + 10,
                b'A'..=b'F' => i64::from(*p - b'A') + 10,
                _ => break,
            };
            val = val.wrapping_mul(16).wrapping_add(v);
            p = p.add(1);
        }
        if neg {
            val = val.wrapping_neg();
        }
        while *p != b',' && *p != 0 {
            p = p.add(1);
        }
        *cmd = p as *mut c_char;
        val as c_int
    }
}

/// `change_part_type_cli` (`src/chgtype.c`).
/// # Safety (C ABI): disk/partition/cmd validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn change_part_type_cli_impl(
    disk: *const Disk,
    partition: *mut Partition,
    current_cmd: *mut *mut c_char,
) {
    // SAFETY: contrato C (asserts -> abort como en C con NDEBUG off;
    // aqui se conservan como guardas por seguridad del caller).
    unsafe {
        if current_cmd.is_null() || partition.is_null() {
            std::process::abort();
        }
        if (*current_cmd).is_null() {
            return;
        }
        let base = partition as *mut u8;
        let arch = (base.add(PART_ARCH) as *const *const u8).read_unaligned();
        if arch.is_null() {
            return;
        }
        let is_gpt = arch as *const () as usize == arch_gpt as *const () as usize;
        if is_gpt {
            let none_addr = arch_none as *const () as usize;
            (base.add(PART_ARCH) as *mut usize).write_unaligned(none_addr);
            skip_comma(current_cmd);
            let tmp = get_hex(current_cmd);
            let arch_now = (base.add(PART_ARCH) as *const *const u8).read_unaligned();
            let set_fn = (arch_now.add(ARCH_SET_PART_TYPE) as *const usize).read_unaligned();
            if set_fn != 0 {
                let f: unsafe extern "C" fn(*mut Partition, c_int) =
                    std::mem::transmute(set_fn);
                f(partition, tmp);
            }
            log_info(8, c"Change partition type:\n".as_ptr());
            log_partition(disk, partition);
            (base.add(PART_ARCH) as *mut usize)
                .write_unaligned(arch_gpt as *const () as usize);
            return;
        }
        let set_fn = (arch.add(ARCH_SET_PART_TYPE) as *const usize).read_unaligned();
        if set_fn == 0 {
            return;
        }
        skip_comma(current_cmd);
        let tmp = get_hex(current_cmd);
        let f: unsafe extern "C" fn(*mut Partition, c_int) = std::mem::transmute(set_fn);
        f(partition, tmp);
        log_info(8, c"Change partition type:\n".as_ptr());
        log_partition(disk, partition);
    }
}

/// `interface_superblock` (`src/ext2_sb.c`, sin ncurses).
/// # Safety (C ABI): disk/list/cmd validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn interface_superblock_impl(
    disk: *const Disk,
    list_part: *const ListPart,
    current_cmd: *mut *mut c_char,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        screen_buffer_reset();
        let mut old_part: *const Partition = std::ptr::null();
        let mut cur = list_part;
        while !cur.is_null() {
            let partition = (cur as *const *const Partition).read_unaligned();
            let diff = if old_part.is_null() {
                true
            } else {
                let ob = old_part as *const u8;
                let pb = partition as *const u8;
                r64(ob, PART_OFFSET) != r64(pb, PART_OFFSET)
                    || r64(ob, PART_SIZE) != r64(pb, PART_SIZE)
                    || guid_cmp(ob.add(PT_GPT), pb.add(PT_GPT)) != 0
                    || *(ob.add(PT_I386) as *const u8) != *(pb.add(PT_I386) as *const u8)
                    || *(ob.add(PT_SUN) as *const u8) != *(pb.add(PT_SUN) as *const u8)
                    || *(ob.add(PT_MAC) as *const u8) != *(pb.add(PT_MAC) as *const u8)
                    || *(ob.add(PART_UPART) as *const i32) != *(pb.add(PART_UPART) as *const i32)
            };
            if diff {
                aff_part_buffer(0, disk, partition);
                old_part = partition;
            }
            let blocksize = (partition as *const u8).add(PART_BLOCKSIZE).cast::<u32>().read_unaligned();
            if blocksize != 0 {
                let sb_offset = r64(partition as *const u8, PART_SBOFF);
                screen_buffer_add(
                    c"superblock %lu, blocksize=%u [%s]\n".as_ptr(),
                    (sb_offset / u64::from(blocksize)) as u64,
                    blocksize,
                    (partition as *const u8).add(PART_FSNAME) as *const c_char,
                );
            }
            cur = (cur as *const u8).add(LIST_NEXT).cast::<*const ListPart>().read_unaligned();
        }
        if !list_part.is_null() {
            let partition = (list_part as *const *const Partition).read_unaligned();
            let upart = *((partition as usize as *const u8).add(PART_UPART) as *const i32);
            // UP_EXT2=6, UP_EXT3=7, resto 4
            let ext = if upart == 6 { 2 } else if upart == 7 { 3 } else { 4 };
            screen_buffer_add(c"\n".as_ptr());
            screen_buffer_add(
                c"To repair the filesystem using alternate superblock, run\n".as_ptr(),
            );
            screen_buffer_add(
                c"fsck.ext%u -p -b superblock -B blocksize device\n".as_ptr(),
                ext,
            );
        }
        screen_buffer_to_log();
        if (*current_cmd).is_null() {
            log_flush();
        }
    }
    0
}

// Getters para el harness shadow.
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_recover_ZFS() -> unsafe extern "C" fn(*const Disk, *const c_void, *mut Partition, c_int, c_int) -> c_int {
    recover_ZFS_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_ZFS() -> unsafe extern "C" fn(*mut Disk, *mut Partition) -> c_int {
    check_ZFS_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_test_f2fs() -> unsafe extern "C" fn(*const c_void) -> c_int {
    test_f2fs_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_recover_f2fs() -> unsafe extern "C" fn(*const Disk, *const c_void, *mut Partition) -> c_int {
    recover_f2fs_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_f2fs() -> unsafe extern "C" fn(*mut Disk, *mut Partition) -> c_int {
    check_f2fs_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_recover_APFS() -> unsafe extern "C" fn(*const Disk, *const c_void, *mut Partition, c_int, c_int) -> c_int {
    recover_APFS_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_APFS() -> unsafe extern "C" fn(*mut Disk, *mut Partition) -> c_int {
    check_APFS_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_recover_cramfs() -> unsafe extern "C" fn(*const Disk, *const c_void, *mut Partition, c_int, c_int) -> c_int {
    recover_cramfs_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_cramfs() -> unsafe extern "C" fn(*mut Disk, *mut Partition, c_int) -> c_int {
    check_cramfs_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_recover_LUKS() -> unsafe extern "C" fn(*const Disk, *const c_void, *mut Partition, c_int, c_int) -> c_int {
    recover_LUKS_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_LUKS() -> unsafe extern "C" fn(*mut Disk, *mut Partition) -> c_int {
    check_LUKS_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_recover_HPFS() -> unsafe extern "C" fn(*const Disk, *const c_void, *mut Partition, c_int) -> c_int {
    recover_HPFS_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_HPFS() -> unsafe extern "C" fn(*mut Disk, *mut Partition, c_int) -> c_int {
    check_HPFS_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_change_part_type_cli() -> unsafe extern "C" fn(*const Disk, *mut Partition, *mut *mut c_char) {
    change_part_type_cli_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_interface_superblock() -> unsafe extern "C" fn(*const Disk, *const ListPart, *mut *mut c_char) -> c_int {
    interface_superblock_impl
}
