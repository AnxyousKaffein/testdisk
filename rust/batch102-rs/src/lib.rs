//! C ABI de `md.c`, escrita a mano (mismo patron que
//! `batch101-rs`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Disk = c_void;
pub type Partition = c_void;

const PART_UPART: usize = 476;
const PART_SIZE: usize = 392;
const PART_FSNAME: usize = 0;
const PART_INFO: usize = 256;
const PART_UUID: usize = 424;
const PT_GPT: usize = 440;
const PT_I386: usize = 460;
const PT_SUN: usize = 468;
const PART_OFFSET: usize = 384;
const DISK_PREAD_FN: usize = 336;
const SB_BYTES: usize = 4096;

const UP_MD: i32 = 31;
const UP_MD1: i32 = 32;
const DEFAULT_SECTOR_SIZE: u64 = 0x200;

const GPT_LINUX_RAID: [u8; 16] = [
    // le32(0xa19d880f),le16(0x05fc),le16(0x4d3b),a0,06,{74,3f,0f,84,91,1e}
    0x0f, 0x88, 0x9d, 0xa1, 0xfc, 0x05, 0x3b, 0x4d, 0xa0, 0x06, 0x74, 0x3f, 0x0f, 0x84, 0x91, 0x1e,
];

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_info(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_verbose(level: c_uint, fmt: *const c_char, ...);
    fn offset2cylinder(disk: *const Disk, offset: u64) -> c_uint;
    fn offset2head(disk: *const Disk, offset: u64) -> c_uint;
    fn offset2sector(disk: *const Disk, offset: u64) -> c_uint;
    fn dump_log(data: *const c_void, len: c_uint);
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn set_part_name(partition: *mut Partition, name: *const c_char, len: c_uint);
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
unsafe fn w32(p: *mut u8, off: usize, v: i32) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut i32, v) }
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
    // SAFETY: info@256, 128 bytes (sprintf del C trunca igual).
    unsafe {
        let dst = base.add(PART_INFO);
        let bytes = text.as_bytes();
        let n = bytes.len().min(127);
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), dst, n);
        *dst.add(n) = 0;
    }
}
unsafe fn append_info(base: *mut u8, suffix: &str) {
    // SAFETY: info@256 128 bytes; el C usa sprintf(&info[strlen]) con limite previo.
    unsafe {
        let dst = base.add(PART_INFO);
        let mut len = 0usize;
        while len < 128 && *dst.add(len) != 0 {
            len += 1;
        }
        for (i, &ch) in suffix.as_bytes().iter().enumerate() {
            if len + i < 127 {
                *dst.add(len + i) = ch;
            }
        }
        let end = (len + suffix.len()).min(127);
        *dst.add(end) = 0;
    }
}
unsafe fn set_guid(base: *mut u8, off: usize, guid: &[u8; 16]) {
    // SAFETY: offsets medidos.
    unsafe {
        std::ptr::copy_nonoverlapping(guid.as_ptr(), base.add(off), 16);
    }
}
unsafe fn info_len(base: *const u8) -> usize {
    // SAFETY: info@256 NUL-terminada en 128.
    unsafe {
        let mut n = 0usize;
        while n < 128 && *base.add(PART_INFO + n) != 0 {
            n += 1;
        }
        n
    }
}

unsafe fn test_md_common(
    disk: *const Disk,
    sb: *const c_void,
    partition: *const Partition,
    dump_ind: c_int,
    be: bool,
) -> c_int {
    // SAFETY: contrato C (test_MD / test_MD_be).
    unsafe {
        let slice = std::slice::from_raw_parts(sb as *const u8, SB_BYTES);
        let (ok, major) = if be {
            port::test_md_be(slice)
        } else {
            port::test_md_le(slice)
        };
        if !ok {
            return 1;
        }
        let off = r64(partition as *const u8, PART_OFFSET);
        // El C imprime (sb->size<<1) sin swap: bytes tal cual en host LE,
        // con el desplazamiento en 32 bits (wrap) antes de promover.
        let _ = be;
        let size_sectors = u64::from(
            u32::from_le_bytes([slice[32], slice[33], slice[34], slice[35]]).wrapping_shl(1),
        );
        log_info(
            8,
            c"\nRaid magic value at %u/%u/%u\n".as_ptr(),
            offset2cylinder(disk, off),
            offset2head(disk, off),
            offset2sector(disk, off),
        );
        log_info(8, c"Raid apparent size: %llu sectors\n".as_ptr(), size_sectors);
        if major == 0 {
            let chunk = if be {
                u32::from_be_bytes([slice[260], slice[261], slice[262], slice[263]])
            } else {
                u32::from_le_bytes([slice[260], slice[261], slice[262], slice[263]])
            };
            log_info(8, c"Raid chunk size: %llu bytes\n".as_ptr(), chunk as u64);
        }
        if dump_ind != 0 {
            dump_log(sb, DEFAULT_SECTOR_SIZE as c_uint);
        }
    }
    0
}
unsafe fn names_md1_roles(
    base: *mut u8,
    sb: &[u8],
    be: bool,
    max_dev: u32,
) {
    // SAFETY: contrato C (bloque dev_roles de set_MD_info[_be]).
    unsafe {
        if max_dev <= 384 {
            let mut i = max_dev as usize;
            while i > 0 {
                let role = if be {
                    port::md1_role_be(sb, i - 1)
                } else {
                    port::md1_role_le(sb, i - 1)
                };
                if role != 0xffff {
                    break;
                }
                i -= 1;
            }
            append_info(base, " (");
            for d in 0..i {
                if info_len(base) >= 128 - 9 {
                    break;
                }
                let role = if be {
                    port::md1_role_be(sb, d)
                } else {
                    port::md1_role_le(sb, d)
                };
                if d > 0 {
                    append_info(base, ", ");
                }
                if role == 0xffff {
                    append_info(base, "empty");
                } else if role == 0xfffe {
                    append_info(base, "failed");
                } else {
                    append_info(base, &format!("{role}"));
                }
            }
            append_info(base, ")");
        }
    }
}
unsafe fn set_md_info_impl(
    partition: *mut Partition,
    sb: &[u8],
    verbose: c_int,
    be: bool,
) {
    // SAFETY: contrato C (set_MD_info / set_MD_info_be).
    unsafe {
        let base = partition as *mut u8;
        let (major, minor, patch, level, _size, _chunk, md_minor) = if be {
            port::md0_fields_be(sb)
        } else {
            port::md0_fields(sb)
        };
        if major == 0 {
            w32(base, PART_UPART, UP_MD);
            // sprintf(fsname,"md%u",md_minor); sprintf(info,...) y appends con limite 26.
            let fsname = format!("md{md_minor}");
            std::ptr::copy_nonoverlapping(
                fsname.as_bytes().as_ptr(),
                base.add(PART_FSNAME),
                fsname.len().min(127),
            );
            *base.add(PART_FSNAME + fsname.len().min(127)) = 0;
            let endian = if be { "B.Endian" } else { "L.Endian" };
            set_info(
                base,
                &format!("md {major}.{minor}.{patch} {endian} Raid {level}: devices"),
            );
            let (td_major, td_minor) = if be {
                port::md_this_disk_be(sb)
            } else {
                port::md_this_disk(sb)
            };
            for i in 0..27usize {
                let (num, dmaj, dmin) = if be {
                    port::md_disk_be(sb, i)
                } else {
                    port::md_disk(sb, i)
                };
                if dmaj != 0 && dmin != 0 {
                    if info_len(base) < 128 - 26 {
                        append_info(base, &format!(" {num}({dmaj},{dmin})"));
                        if dmaj == td_major && dmin == td_minor {
                            append_info(base, "*");
                        }
                    }
                }
            }
        } else {
            let (_maj1, level1, dev_number, max_dev, _soff, _size1, _uuid, set_name) = if be {
                port::md1_fields_be(sb)
            } else {
                port::md1_fields(sb)
            };
            w32(base, PART_UPART, UP_MD1);
            set_part_name(partition, set_name.as_ptr() as *const c_char, 32);
            let endian = if be { "B.Endian" } else { "L.Endian" };
            set_info(
                base,
                &format!("md {major}.x {endian} Raid {level1} - Array Slot : {dev_number}"),
            );
            names_md1_roles(base, sb, be, max_dev);
        }
        if verbose > 0 {
            let fsname = cstr_at(base.add(PART_FSNAME), 128);
            let info = cstr_at(base.add(PART_INFO), 128);
            log_info(8, c"%s %s\n".as_ptr(), fsname.as_ptr(), info.as_ptr());
        }
    }
}
unsafe fn cstr_at(p: *const u8, max: usize) -> std::ffi::CString {
    // SAFETY: lectura acotada.
    unsafe {
        let mut n = 0usize;
        while n < max && *p.add(n) != 0 {
            n += 1;
        }
        std::ffi::CString::new(std::slice::from_raw_parts(p, n)).unwrap_or_default()
    }
}

/// `recover_MD` (`src/md.c`).
/// # Safety (C ABI): disk/partition/sb validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn recover_MD_impl(
    disk: *const Disk,
    sb: *const c_void,
    partition: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let slice = std::slice::from_raw_parts(sb as *const u8, SB_BYTES);
        for be in [false, true] {
            if test_md_common(disk, sb, partition, dump_ind, be) == 0 {
                set_md_info_impl(partition, slice, verbose, be);
                let base = partition as *mut u8;
                wbyte(base, PT_I386, 0xfd);
                wbyte(base, PT_SUN, 0xfd);
                set_guid(base, PT_GPT, &GPT_LINUX_RAID);
                let major = if be {
                    port::md0_fields_be(slice).0
                } else {
                    port::md0_fields(slice).0
                };
                if major == 0 {
                    let size = if be {
                        port::md0_fields_be(slice).4
                    } else {
                        port::md0_fields(slice).4
                    };
                    w64(base, PART_SIZE, (u64::from(size) << 1) * 512 + 65536);
                    let uuid = port::md0_uuid(slice);
                    std::ptr::copy_nonoverlapping(uuid.as_ptr(), base.add(PART_UUID), 16);
                } else {
                    let f = if be { port::md1_fields_be(slice) } else { port::md1_fields(slice) };
                    w64(base, PART_SIZE, f.5 * 512 + 4096);
                    std::ptr::copy_nonoverlapping(f.6.as_ptr(), base.add(PART_UUID), 16);
                }
                return 0;
            }
        }
    }
    1
}
unsafe fn le32_at(b: &[u8], off: usize) -> u32 {
    b.get(off..off + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
        .unwrap_or(0)
}
unsafe fn be32_at(b: &[u8], off: usize) -> u32 {
    b.get(off..off + 4)
        .map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
        .unwrap_or(0)
}
unsafe fn le64_at(b: &[u8], off: usize) -> u64 {
    b.get(off..off + 8)
        .map(|s| u64::from_le_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]]))
        .unwrap_or(0)
}
unsafe fn be64_at(b: &[u8], off: usize) -> u64 {
    b.get(off..off + 8)
        .map(|s| u64::from_be_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]]))
        .unwrap_or(0)
}

/// `check_MD` (`src/md.c`). # Safety: disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_MD_impl(
    disk: *mut Disk,
    partition: *mut Partition,
    verbose: c_int,
) -> c_int {
    // SAFETY: contrato C (cuatro sondas 1.1/1.2/0.90/1.0).
    unsafe {
        let buf = malloc(SB_BYTES);
        if buf.is_null() {
            return 1;
        }
        let part_off = r64(partition as *const u8, PART_OFFSET);
        let part_size = r64(partition as *const u8, PART_SIZE);
        let rd = |off: u64| -> bool {
            disk_pread(disk, buf, SB_BYTES, part_off.wrapping_add(off)) == SB_BYTES
        };
        let slice = std::slice::from_raw_parts(buf as *const u8, SB_BYTES);
        // 1.1 en 0
        if rd(0) {
            for be in [false, true] {
                let (m, mj, so) = if be {
                    (
                        be32_at(slice, 0),
                        be32_at(slice, 4),
                        be64_at(slice, 144),
                    )
                } else {
                    (
                        le32_at(slice, 0),
                        le32_at(slice, 4),
                        le64_at(slice, 144),
                    )
                };
                if m == 0xa92b_4efc && mj == 1 && so == 0
                    && test_md_common(disk, buf, partition, 0, be) == 0
                {
                    log_info(
                        8,
                        if be {
                            c"check_MD 1.1 (BigEndian)\n".as_ptr()
                        } else {
                            c"check_MD 1.1\n".as_ptr()
                        },
                    );
                    set_md_info_impl(partition, slice, verbose, be);
                    libc_free(buf);
                    return 0;
                }
            }
        }
        // 1.2 en 4096
        if rd(4096) {
            for be in [false, true] {
                let (m, mj, so) = if be {
                    (
                        be32_at(slice, 0),
                        be32_at(slice, 4),
                        be64_at(slice, 144),
                    )
                } else {
                    (
                        le32_at(slice, 0),
                        le32_at(slice, 4),
                        le64_at(slice, 144),
                    )
                };
                if m == 0xa92b_4efc && mj == 1 && so == 8
                    && test_md_common(disk, buf, partition, 0, be) == 0
                {
                    log_info(
                        8,
                        if be {
                            c"check_MD 1.2 (BigEndian)\n".as_ptr()
                        } else {
                            c"check_MD 1.2\n".as_ptr()
                        },
                    );
                    set_md_info_impl(partition, slice, verbose, be);
                    libc_free(buf);
                    return 0;
                }
            }
        }
        // 0.90 al final alineado
        {
            let offset = port::md_new_size_sectors(part_size / 512) * 512;
            if verbose > 1 {
                log_verbose(16, c"Raid md 0.90 offset %llu\n".as_ptr(), offset / 512);
            }
            if rd(offset) {
                for be in [false, true] {
                    let (m, mj) = if be {
                        (be32_at(slice, 0), be32_at(slice, 4))
                    } else {
                        (le32_at(slice, 0), le32_at(slice, 4))
                    };
                    if m == 0xa92b_4efc && mj == 0
                        && test_md_common(disk, buf, partition, 0, be) == 0
                    {
                        log_info(
                            8,
                            if be {
                                c"check_MD 0.90 (BigEndian)\n".as_ptr()
                            } else {
                                c"check_MD 0.90\n".as_ptr()
                            },
                        );
                        set_md_info_impl(partition, slice, verbose, be);
                        libc_free(buf);
                        return 0;
                    }
                }
            }
        }
        // 1.0 al final
        if part_size > 8 * 2 * 512 {
            let offset = (((part_size / 512) - 16) & !7u64) * 512;
            if verbose > 1 {
                log_verbose(16, c"Raid md 1.0 offset %llu\n".as_ptr(), offset / 512);
            }
            if rd(offset) {
                for be in [false, true] {
                    let (m, mj, so) = if be {
                        (
                            be32_at(slice, 0),
                            be32_at(slice, 4),
                            be64_at(slice, 144),
                        )
                    } else {
                        (
                            le32_at(slice, 0),
                            le32_at(slice, 4),
                            le64_at(slice, 144),
                        )
                    };
                    if m == 0xa92b_4efc
                        && mj == 1
                        && so == offset / 512
                        && test_md_common(disk, buf, partition, 0, be) == 0
                    {
                        log_info(
                            8,
                            if be {
                                c"check_MD 1.0 (BigEndian)\n".as_ptr()
                            } else {
                                c"check_MD 1.0\n".as_ptr()
                            },
                        );
                        set_md_info_impl(partition, slice, verbose, be);
                        libc_free(buf);
                        return 0;
                    }
                }
            }
        }
        libc_free(buf);
    }
    1
}
/// `recover_MD_from_partition` (`src/md.c`).
/// # Safety (C ABI): disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn recover_MD_from_partition_impl(
    disk: *mut Disk,
    partition: *mut Partition,
    verbose: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let buf = malloc(SB_BYTES);
        if buf.is_null() {
            return 1;
        }
        let part_off = r64(partition as *const u8, PART_OFFSET);
        let part_size = r64(partition as *const u8, PART_SIZE);
        // 0.90
        {
            let offset = port::md_new_size_sectors(part_size / 512) * 512;
            if disk_pread(disk, buf, SB_BYTES, part_off + offset) == SB_BYTES
                && recover_MD_impl(disk, buf, partition, verbose, 0) == 0
            {
                libc_free(buf);
                return 0;
            }
        }
        // 1.0
        if part_size > 8 * 2 * 512 {
            let offset = (((part_size / 512) - 16) & !7u64) * 512;
            if disk_pread(disk, buf, SB_BYTES, part_off + offset) == SB_BYTES {
                let slice = std::slice::from_raw_parts(buf as *const u8, SB_BYTES);
                if le32_at(slice, 4) == 1
                    && recover_MD_impl(disk, buf, partition, verbose, 0) == 0
                {
                    let so = le64_at(slice, 144);
                    let po = r64(partition as *const u8, PART_OFFSET);
                    w64(
                        partition as *mut u8,
                        PART_OFFSET,
                        po.wrapping_sub(so * 512 - offset),
                    );
                    libc_free(buf);
                    return 0;
                }
            }
        }
        libc_free(buf);
    }
    1
}

// Getters para el harness shadow.
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_recover_MD() -> unsafe extern "C" fn(*const Disk, *const c_void, *mut Partition, c_int, c_int) -> c_int {
    recover_MD_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_MD() -> unsafe extern "C" fn(*mut Disk, *mut Partition, c_int) -> c_int {
    check_MD_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_recover_MD_from_partition() -> unsafe extern "C" fn(*mut Disk, *mut Partition, c_int) -> c_int {
    recover_MD_from_partition_impl
}
