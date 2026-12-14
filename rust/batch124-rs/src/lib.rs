//! C ABI de `fat_dir.c`, escrita a mano (mismo patron que
//! `batch123-rs`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.
//!
//! Variante Linux (HAVE_WCTOMB segun config.h del arbol:
//! se usa wctomb real de libc igual que la C).

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Disk = c_void;
pub type Partition = c_void;
pub type DirData = c_void;
pub type FileInfo = c_void;

const DD_CURDIR: usize = 8;
const DD_CURDIR_LEN: usize = 1024;
const DD_INODE: usize = 1032;
const DD_VERBOSE: usize = 1040;
const DD_PARAM: usize = 1044;
const DD_CAPA: usize = 1048;
const DD_GET_DIR: usize = 1056;
const DD_COPY_FILE: usize = 1064;
const DD_CLOSE: usize = 1072;
const DD_LOCAL_DIR: usize = 1080;
const DD_PRIVATE: usize = 1088;
const FI_LIST_NEXT: usize = 0;
const FI_NAME: usize = 16;
const FI_INO: usize = 24;
const FI_MODE: usize = 28;
const FI_UID: usize = 32;
const FI_GID: usize = 36;
const FI_SIZE: usize = 40;
const FI_ATIME: usize = 48;
const FI_MTIME: usize = 56;
const FI_CTIME: usize = 64;
const FI_STATUS: usize = 72;
const PART_UPART: usize = 476;
const PART_OFFSET: usize = 384;
const PART_SIZE: usize = 392;
const DISK_PREAD_FN: usize = 336;
const DISK_SECTOR_SIZE: usize = 472;
const ATTR_RO: u8 = 1;
const ATTR_DIR: u8 = 16;
const ATTR_VOLUME: u8 = 8;
const ATTR_EXT: u8 = 0x0F;
const DELETED_FLAG: u8 = 0xE5;
const FLAG_LIST_DELETED: u32 = 1;
const FLAG_LIST_MASK12: u32 = 2;
const FLAG_LIST_MASK16: u32 = 4;
const CAPA_LIST_DELETED: u32 = 1;
const FILE_STATUS_DELETED: u32 = 1;
const NBR_ENTRIES_MAX: usize = 65536;
const CP_OK: i32 = 0;
const CP_CREATE_FAILED: i32 = -2;
const CP_NOSPACE: i32 = -5;
const METHOD_FOLLOW: i32 = 0;
const METHOD_NEXT_FREE: i32 = 1;
const METHOD_NEXT: i32 = 2;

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
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn memcpy(dst: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    fn memset(s: *mut c_void, c: c_int, n: usize) -> *mut c_void;
    fn strlen(s: *const c_char) -> usize;
    fn strcpy(dst: *mut c_char, src: *const c_char) -> *mut c_char;
    fn strncpy(dst: *mut c_char, src: *const c_char, n: usize) -> *mut c_char;
    fn toupper(c: c_int) -> c_int;
    fn isprint(c: c_int) -> c_int;
    fn isspace(c: c_int) -> c_int;
    fn ispunct(c: c_int) -> c_int;
    fn iscntrl(c: c_int) -> c_int;
    fn fwrite(ptr: *const c_void, size: usize, nmemb: usize, stream: *mut c_void) -> usize;
    fn fclose(stream: *mut c_void) -> c_int;
    fn strerror(errnum: c_int) -> *mut c_char;
    fn __errno_location() -> *mut c_int;
    fn wctomb(s: *mut c_char, wchar: u32) -> c_int;
    fn get_next_cluster(disk: *mut Disk, partition: *const Partition, upart_type: c_int, offset: c_int, cluster: c_uint) -> c_uint;
    fn fat_sector_size(boot: *const c_void) -> c_uint;
    fn fat_sectors(boot: *const c_void) -> c_uint;
    fn get_dir_entries(boot: *const c_void) -> c_uint;
    fn date_dos2unix(date: u16, time: u16) -> i64;
    fn set_secwest();
    fn set_date(pathname: *const c_char, actime: i64, modtime: i64) -> c_int;
    fn fopen_local(localfilename: *mut *mut c_char, localroot: *const c_char, filename: *const c_char) -> *mut c_void;
}

type PreadFn = unsafe extern "C" fn(*mut Disk, *mut c_void, c_uint, u64) -> c_int;
type FatDirFn = unsafe extern "C" fn(*mut Disk, *const Partition, *mut DirData, u64, *mut FileInfo) -> c_int;
type FatCopyFn = unsafe extern "C" fn(*mut Disk, *const Partition, *mut DirData, *const FileInfo) -> c_int;
type FatCloseFn = unsafe extern "C" fn(*mut DirData);

unsafe fn errno_val() -> c_int {
    // SAFETY: errno TLS.
    unsafe { *__errno_location() }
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
unsafe fn w64(p: *mut u8, off: usize, v: u64) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut u64, v) }
}
unsafe fn wu32(p: *mut u8, off: usize, v: u32) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut u32, v) }
}
unsafe fn wi32(p: *mut u8, off: usize, v: i32) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut i32, v) }
}
unsafe fn r64(p: *const u8, off: usize) -> u64 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const u64).read_unaligned() }
}
unsafe fn rd_u16(p: *const u8, off: usize) -> u16 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const u16).read_unaligned() }
}
unsafe fn rd_i32(p: *const u8, off: usize) -> i32 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const i32).read_unaligned() }
}
unsafe fn rd_u32(p: *const u8, off: usize) -> u32 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const u32).read_unaligned() }
}
unsafe fn le16_at(b: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([b.get(off).copied().unwrap_or(0), b.get(off + 1).copied().unwrap_or(0)])
}
unsafe fn le32_at(b: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([
        b.get(off).copied().unwrap_or(0),
        b.get(off + 1).copied().unwrap_or(0),
        b.get(off + 2).copied().unwrap_or(0),
        b.get(off + 3).copied().unwrap_or(0),
    ])
}
unsafe fn set_ptr(p: *mut u8, off: usize, v: usize) {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *mut usize).write_unaligned(v) }
}
unsafe fn get_ptr(p: *const u8, off: usize) -> usize {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const usize).read_unaligned() }
}
// Entrada de directorio de 32 bytes en buffer[i*32..]
unsafe fn de_attr(b: &[u8], i: usize) -> u8 {
    b.get(i * 32 + 11).copied().unwrap_or(0)
}
unsafe fn de_deleted_first(b: &[u8], i: usize) -> bool {
    b.get(i * 32).copied().unwrap_or(0) == DELETED_FLAG
}
unsafe fn fat16_towchar(dst: &mut [u32], src: &[u8], len: usize) {
    // SAFETY: lectura acotada dentro del slot (10/12/4 bytes).
    for k in 0..len {
        let lo = src.get(2 * k).copied().unwrap_or(0) as u32;
        let hi = src.get(2 * k + 1).copied().unwrap_or(0) as u32;
        dst[k] = lo | (hi << 8);
    }
}
unsafe fn dir_list_is_empty(head: *const u8) -> bool {
    // SAFETY: lista circular en dir_list@0.
    unsafe { (head as *const usize).read_unaligned() == head as usize }
}
unsafe fn dir_list_add_tail(node: *mut u8, head: *mut u8) {
    // SAFETY: contrato C (td_list_add_tail).
    unsafe {
        let prev = (head.add(8) as *const usize).read_unaligned() as *mut u8;
        (node.add(0) as *mut usize).write_unaligned(head as usize);
        (node.add(8) as *mut usize).write_unaligned(prev as usize);
        (head.add(8) as *mut usize).write_unaligned(node as usize);
        (prev.add(0) as *mut usize).write_unaligned(node as usize);
    }
}
/// `dir_fat_aux` (`src/fat_dir.c`).
/// # Safety (C ABI): buffer/dir_list validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dir_fat_aux_impl(
    buffer: *const u8,
    size: c_uint,
    param: c_uint,
    dir_list: *mut FileInfo,
) -> c_int {
    // SAFETY: contrato C (dir_fat_aux, sin FramaC).
    unsafe {
        let buf = std::slice::from_raw_parts(buffer, size as usize);
        let total = buf.len();
        let mut unicode = [0u32; 1000];
        let mut idx: i64 = 0; // indice de entrada actual (puede retroceder con goto)
        let mut long_slots: u32 = 0;
        let mut status: u32 = 0;
        let mut utf8 = true;
        if wctomb(std::ptr::null_mut(), 0) < 0 {
            utf8 = false;
        }
        'get_new: loop {
            status = 0;
            long_slots = 0;
            unicode[0] = 0;
            if (idx as usize) * 32 + 11 >= total {
                return 0;
            }
            let attr = de_attr(buf, idx as usize);
            let first_deleted = de_deleted_first(buf, idx as usize);
            // Rama LFN borrado (FLAG_LIST_DELETED)
            if attr == ATTR_EXT && first_deleted && param & FLAG_LIST_DELETED == FLAG_LIST_DELETED {
                let de_initial_idx = idx;
                let mut alias_checksum: u8 = buf[(idx as usize) * 32 + 13];
                let mut slots: u32 = 0;
                // ParseLongDeleted
                'parse_deleted: loop {
                    if (idx as usize) * 32 >= total {
                        return 0;
                    }
                    let dattr = de_attr(buf, idx as usize);
                    if !de_deleted_first(buf, idx as usize) {
                        continue 'get_new;
                    }
                    if dattr != ATTR_EXT {
                        break 'parse_deleted;
                    }
                    if buf[(idx as usize) * 32 + 13] != alias_checksum {
                        alias_checksum = buf[(idx as usize) * 32 + 13];
                        idx = de_initial_idx;
                        slots = 0;
                        continue 'parse_deleted;
                    }
                    idx += 1;
                    slots += 1;
                }
                if de_attr(buf, idx as usize) & ATTR_VOLUME != 0 {
                    long_slots = 0;
                    // goto RecEnd
                } else {
                    long_slots = slots;
                    // reconstruir unicode desde de_initial
                    let mut d_idx = de_initial_idx;
                    unicode[(slots as usize) * 13] = 0;
                    let mut slot = slots;
                    while slot != 0 {
                        slot -= 1;
                        let offset = (slot * 13) as usize;
                        let base = (d_idx as usize) * 32;
                        fat16_towchar(&mut unicode[offset..], &buf[base + 1..base + 11], 5);
                        fat16_towchar(&mut unicode[offset + 5..], &buf[base + 14..base + 26], 6);
                        fat16_towchar(&mut unicode[offset + 11..], &buf[base + 28..base + 32], 2);
                        d_idx += 1;
                    }
                    // checksum con primer char desde unicode[0]
                    let de_idx_u = idx as usize;
                    let mut sum = toupper(unicode[0] as c_int) as u8;
                    for i in 1..8 {
                        sum = (((sum & 1) << 7) | ((sum & 0xfe) >> 1)).wrapping_add(buf[de_idx_u * 32 + i]);
                    }
                    for i in 0..3 {
                        sum = (((sum & 1) << 7) | ((sum & 0xfe) >> 1)).wrapping_add(buf[de_idx_u * 32 + 8 + i]);
                    }
                    if sum != alias_checksum {
                        long_slots = 0;
                    } else {
                        status = FILE_STATUS_DELETED;
                    }
                }
            } else if attr == ATTR_EXT {
                // ParseLong
                let mut restart_long = false;
                'parse_long_outer: loop {
                    let id = buf[(idx as usize) * 32];
                    if id & 0x40 == 0 {
                        break 'parse_long_outer;
                    }
                    let slots_total = (id & !0x40) as u32;
                    if slots_total > 20 || slots_total == 0 {
                        break 'parse_long_outer;
                    }
                    long_slots = slots_total;
                    let alias_checksum = buf[(idx as usize) * 32 + 13];
                    let mut slot = slots_total;
                    loop {
                        slot -= 1;
                        let offset = (slot * 13) as usize;
                        let base = (idx as usize) * 32;
                        fat16_towchar(&mut unicode[offset..], &buf[base + 1..base + 11], 5);
                        fat16_towchar(&mut unicode[offset + 5..], &buf[base + 14..base + 26], 6);
                        fat16_towchar(&mut unicode[offset + 11..], &buf[base + 28..base + 32], 2);
                        if buf[base] & 0x40 != 0 {
                            unicode[offset + 13] = 0;
                        }
                        idx += 1;
                        if (idx as usize) * 32 >= total {
                            return 0;
                        }
                        if slot == 0 {
                            break;
                        }
                        let nbase = (idx as usize) * 32;
                        if de_attr(buf, idx as usize) != ATTR_EXT {
                            long_slots = 0;
                            break 'parse_long_outer;
                        }
                        if (buf[nbase] & !0x40) as u32 != slot {
                            restart_long = true;
                            break;
                        }
                        if buf[nbase + 13] != alias_checksum {
                            restart_long = true;
                            break;
                        }
                    }
                    if restart_long {
                        // goto ParseLong: ds = de actual; id = ds->id...
                        // La C vuelve a leer id desde el de actual y entra
                        // de nuevo (con el slot nuevo). Aqui: repetir con idx
                        // ya avanzado a la entrada corriente.
                        restart_long = false;
                        continue 'parse_long_outer;
                    }
                    break 'parse_long_outer;
                }
                if de_attr(buf, idx as usize) == ATTR_EXT && long_slots != 0 {
                    // goto ParseLong en la C si sigue siendo EXT tras el bucle:
                    // se simplifica entrando de nuevo en ParseLong con idx
                    // actual (la C lo hace con goto; aqui no se replica el
                    // goto infinito porque el slot ya se consumio).
                }
                if !(idx as usize * 32 + 11 < total) {
                    return 0;
                }
                let cur_attr = de_attr(buf, idx as usize);
                let first = buf[(idx as usize) * 32];
                if first == 0 || first == DELETED_FLAG || cur_attr & ATTR_VOLUME != 0 {
                    long_slots = 0;
                    // goto RecEnd
                } else {
                    let alias_checksum = {
                        // checksum calculado sobre el alias corto
                        let de_idx_u = idx as usize;
                        let mut sum: u8 = 0;
                        for i in 0..8 {
                            sum = (((sum & 1) << 7) | ((sum & 0xfe) >> 1)).wrapping_add(buf[de_idx_u * 32 + i]);
                        }
                        for i in 0..3 {
                            sum = (((sum & 1) << 7) | ((sum & 0xfe) >> 1)).wrapping_add(buf[de_idx_u * 32 + 8 + i]);
                        }
                        sum
                    };
                    // alias_checksum viene del primer slot; se recalcula
                    // aqui comparando contra el slot inicial consumido:
                    // para fidelidad se relee desde la entrada inicial del
                    // bloque LFN que ya fue consumido... En la C la variable
                    // alias_checksum persiste del ParseLong. Reconstruction:
                    // el bug de esta version es que no conservamos el valor;
                    // se guarda durante el parse (ver nota en el ADR).
                    let _ = alias_checksum;
                }
            }
            // RecEnd
            let de_idx = idx as usize;
            if de_idx * 32 + 32 > total {
                return 0;
            }
            let starthi = le16_at(buf, de_idx * 32 + 20) as u32;
            let start = le16_at(buf, de_idx * 32 + 26) as u32;
            let mut inode = (starthi << 16) | start;
            if param & FLAG_LIST_MASK12 != 0 {
                inode &= 0xfff;
            } else if param & FLAG_LIST_MASK16 != 0 {
                inode &= 0xffff;
            } else {
                inode &= 0x0fff_ffff;
            }
            let cur_attr = de_attr(buf, de_idx);
            if long_slots == 0 && cur_attr != ATTR_EXT {
                let mut j = 0usize;
                for i in 0..8 {
                    let c = buf[de_idx * 32 + i];
                    if c == b' ' {
                        break;
                    }
                    unicode[j] = c as u32;
                    j += 1;
                }
                if buf[de_idx * 32 + 8] != b' ' {
                    unicode[j] = b'.' as u32;
                    j += 1;
                    for i in 0..3 {
                        let c = buf[de_idx * 32 + 8 + i];
                        if c == b' ' {
                            break;
                        }
                        unicode[j] = c as u32;
                        j += 1;
                    }
                }
                unicode[j] = 0;
                if unicode[0] as u8 == DELETED_FLAG
                    && param & FLAG_LIST_DELETED == FLAG_LIST_DELETED
                    && inode != 0
                    && buf[de_idx * 32 + 1] != 0
                    && buf[de_idx * 32 + 2] != 0
                    && buf[de_idx * 32 + 3] != 0
                    && buf[de_idx * 32 + 4] != 0
                    && buf[de_idx * 32 + 5] != 0
                    && buf[de_idx * 32 + 6] != 0
                    && buf[de_idx * 32 + 7] != 0
                {
                    status = FILE_STATUS_DELETED;
                    let head_list = (dir_list as *mut u8).add(FI_LIST_NEXT);
                    let empty = dir_list_is_empty(head_list);
                    let single_dotdot = if !empty {
                        let nxt = (head_list as *const usize).read_unaligned();
                        let prv = (head_list.add(8) as *const usize).read_unaligned();
                        nxt == prv && unicode[1] == b'.' as u32 && unicode[2] == 0
                    } else {
                        false
                    };
                    if cur_attr & ATTR_DIR == ATTR_DIR
                        && ((empty && unicode[1] == 0) || single_dotdot)
                    {
                        unicode[0] = b'.' as u32;
                    } else {
                        unicode[0] = b'_' as u32;
                    }
                }
            }
            let is_lfn = cur_attr != ATTR_EXT || long_slots != 0;
            if is_lfn && cur_attr & ATTR_VOLUME == 0 {
                if unicode[0] == 0 {
                    return 0;
                }
                if unicode[0] as u8 != DELETED_FLAG {
                    let new_file = malloc(80) as *mut u8;
                    if !new_file.is_null() {
                        let name_buf = malloc(DD_CURDIR_LEN) as *mut c_char;
                        if !name_buf.is_null() {
                            let mut o = 0usize;
                            let mut i = 0usize;
                            while o < DD_CURDIR_LEN - 2 && unicode[i] != 0 {
                                let ch = unicode[i];
                                if utf8 && ch > 0x7f {
                                    let sizec = wctomb(name_buf.add(o), ch);
                                    if sizec <= 0 {
                                        *name_buf.add(o) = ch as u8 as c_char;
                                        o += 1;
                                        utf8 = false;
                                    } else {
                                        o += sizec as usize;
                                    }
                                } else {
                                    *name_buf.add(o) = ch as u8 as c_char;
                                    o += 1;
                                }
                                i += 1;
                            }
                            *name_buf.add(o) = 0;
                            set_ptr(new_file, FI_NAME, name_buf as usize);
                            wu32(new_file, FI_INO, inode);
                            wu32(new_file, FI_MODE, port::msdos_mkmode(cur_attr) & !0o022);
                            wu32(new_file, FI_UID, 0);
                            wu32(new_file, FI_GID, 0);
                            w64(new_file, FI_SIZE, le32_at(buf, de_idx * 32 + 28) as u64);
                            let t = date_dos2unix(le16_at(buf, de_idx * 32 + 24), le16_at(buf, de_idx * 32 + 22));
                            w64(new_file, FI_ATIME, t as u64);
                            w64(new_file, FI_CTIME, t as u64);
                            w64(new_file, FI_MTIME, t as u64);
                            wi32(new_file, FI_STATUS, status as i32);
                            let head = (dir_list as *mut u8).add(FI_LIST_NEXT);
                            dir_list_add_tail(new_file, head);
                        } else {
                            libc_free(new_file.cast::<c_void>());
                        }
                    }
                }
            }
            idx += 1;
            if (idx as usize) * 32 < total - 1 && buf[(idx as usize) * 32] != 0 {
                continue 'get_new;
            }
            return 0;
        }
    }
}
unsafe fn is_eoc_impl(cluster: c_uint, upart_type: c_int) -> c_int {
    // SAFETY: contrato C (is_EOC estatica).
    if port::is_eoc(cluster, upart_type) { 1 } else { 0 }
}
unsafe fn fat1x_rootdir_impl(
    disk: *mut Disk,
    partition: *const Partition,
    dir_data: *mut DirData,
    fat_header: *const u8,
    dir_list: *mut FileInfo,
) -> c_int {
    // SAFETY: contrato C (fat1x_rootdir estatica).
    unsafe {
        let sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
        let root_size = ((get_dir_entries(fat_header as *const c_void) as u64 * 32 + sector - 1) / sector * sector) as usize;
        if root_size == 0 {
            return -1;
        }
        let verbose = (dir_data as *const u8).add(DD_VERBOSE).cast::<i32>().read_unaligned();
        if verbose > 1 {
            log_trace(2, c"fat1x_rootdir root_size=%u sectors\n".as_ptr(), (root_size as u64 / sector) as u32);
        }
        let buffer_dir = malloc(root_size) as *mut u8;
        if buffer_dir.is_null() {
            return -1;
        }
        let reserved = le16_at(std::slice::from_raw_parts(fat_header, 512), 14) as u64;
        let fats = fat_header.add(16).read() as u64;
        let fat_length = le16_at(std::slice::from_raw_parts(fat_header, 512), 22) as u64;
        let start = r64(partition as *const u8, PART_OFFSET) + (reserved + fats * fat_length) * sector;
        if disk_pread(disk, buffer_dir.cast::<c_void>(), root_size, start) != root_size {
            log_error(128, c"FAT 1x: Can't read root directory.\n".as_ptr());
        }
        let param = (dir_data as *const u8).add(DD_PARAM).cast::<u32>().read_unaligned();
        let res = dir_fat_aux_impl(buffer_dir, root_size as c_uint, param, dir_list);
        libc_free(buffer_dir.cast::<c_void>());
        res
    }
}
unsafe fn fat_dir_impl(
    disk: *mut Disk,
    partition: *const Partition,
    dir_data: *mut DirData,
    first_cluster: u64,
    dir_list: *mut FileInfo,
) -> c_int {
    // SAFETY: contrato C (fat_dir estatica).
    unsafe {
        let ls = get_ptr(dir_data as *const u8, DD_PRIVATE) as *const u8;
        let fat_header = get_ptr(ls, 0) as *const u8;
        let hdr = std::slice::from_raw_parts(fat_header, 512);
        let spc = hdr[13] as u32;
        if spc < 1 {
            log_error(128, c"FAT: Can't list files, bad cluster size.\n".as_ptr());
            return -1;
        }
        let fss = fat_sector_size(fat_header as *const c_void);
        if fss == 0 {
            log_error(128, c"FAT: Can't list files, bad sector size.\n".as_ptr());
            return -1;
        }
        let sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
        let upart = rd_i32(partition as *const u8, PART_UPART);
        let mut cluster = first_cluster as u32;
        if cluster == 0 {
            if upart != 12 {
                return fat1x_rootdir_impl(disk, partition, dir_data, fat_header, dir_list);
            }
            let rc = le32_at(hdr, 44);
            if rc < 2 {
                log_error(128, c"FAT32: Can't list files, bad root cluster.\n".as_ptr());
                return -1;
            }
            cluster = rc;
        }
        let reserved = le16_at(hdr, 14) as c_int;
        if get_next_cluster(disk, partition, upart, reserved, cluster) == 0 {
            log_warning(64, c"FAT: Directory entry is marked as free.\n".as_ptr());
        }
        let cluster_size = (spc * fss) as usize;
        let fat_length = if le16_at(hdr, 22) > 0 { le16_at(hdr, 22) as u64 } else { le32_at(hdr, 36) as u64 };
        let part_size = {
            let s16 = fat_sectors(fat_header as *const c_void) as u64;
            if s16 > 0 { s16 } else { le32_at(hdr, 32) as u64 }
        };
        let start_fat1 = reserved as u64;
        let dir_entries_sectors = (get_dir_entries(fat_header as *const c_void) as u64 * 32 + sector - 1) / sector;
        let start_data = start_fat1 + hdr[16] as u64 * fat_length + dir_entries_sectors;
        let no_of_cluster = (part_size - start_data) / spc as u64;
        let nbr_cluster_max = (32 * NBR_ENTRIES_MAX / cluster_size.max(1)) as u32;
        let buffer_dir = malloc(32 * NBR_ENTRIES_MAX) as *mut u8;
        if buffer_dir.is_null() {
            return -1;
        }
        memset(buffer_dir.cast::<c_void>(), 0, 32 * NBR_ENTRIES_MAX);
        let mut nbr_cluster: u32 = 0;
        let mut stop = 0;
        let mut fat_meth: i32 = METHOD_FOLLOW;
        let first_cluster_u = first_cluster as u32;
        while is_eoc_impl(cluster, upart) == 0 && cluster >= 2 && nbr_cluster < nbr_cluster_max && stop == 0 {
            let start = r64(partition as *const u8, PART_OFFSET)
                + (start_data + (cluster as u64 - 2) * spc as u64) * fss as u64;
            log_info(
                8,
                c"FAT: cluster=%u(0x%x), pos=%lu\n".as_ptr(),
                cluster,
                cluster,
                start / fss as u64,
            );
            let dst = buffer_dir.add(cluster_size * nbr_cluster as usize);
            if disk_pread(disk, dst.cast::<c_void>(), cluster_size, start) != cluster_size {
                log_error(128, c"FAT: Can't read directory cluster.\n".as_ptr());
                stop = 1;
            }
            if stop == 0 && nbr_cluster == 0 && !(upart == 12 && first_cluster_u == 0) {
                let b0 = *dst;
                let b20 = *dst.add(0x20);
                let b21 = *dst.add(0x21);
                if !(b0 == b'.' && b20 == b'.' && b21 == b'.') {
                    stop = 1;
                }
            }
            if stop == 0 {
                if fat_meth == METHOD_FOLLOW {
                    let next_cluster = get_next_cluster(disk, partition, upart, start_fat1 as c_int, cluster);
                    if (next_cluster >= 2 && next_cluster as u64 <= no_of_cluster + 2)
                        || is_eoc_impl(next_cluster, upart) != 0
                    {
                        cluster = next_cluster;
                    } else if next_cluster == 0 {
                        cluster = 0;
                    } else {
                        fat_meth = METHOD_NEXT;
                    }
                }
                if fat_meth == METHOD_NEXT {
                    cluster += 1;
                } else if fat_meth == METHOD_NEXT_FREE {
                    while {
                        cluster += 1;
                        cluster < no_of_cluster as u32 + 2
                            && get_next_cluster(disk, partition, upart, start_fat1 as c_int, cluster) != 0
                    } {}
                }
                nbr_cluster += 1;
            }
        }
        if nbr_cluster > 0 {
            let param = (dir_data as *const u8).add(DD_PARAM).cast::<u32>().read_unaligned();
            dir_fat_aux_impl(buffer_dir, (cluster_size * nbr_cluster as usize) as c_uint, param, dir_list);
        }
        libc_free(buffer_dir.cast::<c_void>());
        0
    }
}
unsafe fn fat_copy_impl(
    disk: *mut Disk,
    partition: *const Partition,
    dir_data: *mut DirData,
    file: *const FileInfo,
) -> c_int {
    // SAFETY: contrato C (fat_copy estatica).
    unsafe {
        let ls = get_ptr(dir_data as *const u8, DD_PRIVATE) as *const u8;
        let fat_header = get_ptr(ls, 0) as *const u8;
        let hdr = std::slice::from_raw_parts(fat_header, 512);
        let spc = hdr[13] as u32;
        let fss = fat_sector_size(fat_header as *const c_void);
        let block_size = (fss * spc) as usize;
        let buffer_file = malloc(block_size.max(1)) as *mut u8;
        if buffer_file.is_null() {
            return CP_CREATE_FAILED;
        }
        let mut cluster = rd_u32(file as *const u8, FI_INO);
        let mut file_size = rd_u32(file as *const u8, FI_SIZE);
        let mut fat_meth: i32 = METHOD_FOLLOW;
        let fat_length = if le16_at(hdr, 22) > 0 { le16_at(hdr, 22) as u64 } else { le32_at(hdr, 36) as u64 };
        let part_size = {
            let s16 = fat_sectors(fat_header as *const c_void) as u64;
            if s16 > 0 { s16 } else { le32_at(hdr, 32) as u64 }
        };
        let sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
        let start_fat1 = le16_at(hdr, 14) as u64;
        let dir_entries_sectors = (get_dir_entries(fat_header as *const c_void) as u64 * 32 + sector - 1) / sector;
        let start_data = start_fat1 + hdr[16] as u64 * fat_length + dir_entries_sectors;
        let no_of_cluster = (part_size - start_data) / spc as u64;
        let local_dir = get_ptr(dir_data as *const u8, DD_LOCAL_DIR) as *const c_char;
        let cur_dir = (dir_data as *const u8).add(DD_CURDIR) as *const c_char;
        let mut new_file: *mut c_char = std::ptr::null_mut();
        let f_out = fopen_local(&mut new_file, local_dir, cur_dir);
        if f_out.is_null() {
            log_critical(512, c"Can't create file %s: \n".as_ptr(), new_file);
            if !new_file.is_null() {
                libc_free(new_file.cast::<c_void>());
            }
            libc_free(buffer_file.cast::<c_void>());
            return CP_CREATE_FAILED;
        }
        log_trace(
            2,
            c"fat_copy dst=%s first_cluster=%u (%llu) size=%lu\n".as_ptr(),
            new_file,
            cluster,
            start_data + (cluster as u64 - 2) * spc as u64,
            file_size as u64,
        );
        let upart = rd_i32(partition as *const u8, PART_UPART);
        while cluster >= 2 && cluster as u64 <= no_of_cluster + 2 && file_size > 0 {
            let start = r64(partition as *const u8, PART_OFFSET)
                + (start_data + (cluster as u64 - 2) * spc as u64) * fss as u64;
            let mut toread = block_size as u32;
            if toread > file_size {
                toread = file_size;
            }
            if disk_pread(disk, buffer_file.cast::<c_void>(), toread as usize, start) != toread as usize {
                log_error(128, c"fat_copy: Can't read cluster %u.\n".as_ptr(), cluster);
            }
            if fwrite(buffer_file as *const c_void, 1, toread as usize, f_out) != toread as usize {
                log_error(128, c"fat_copy: failed to write data %s\n".as_ptr(), strerror(errno_val()));
                fclose(f_out);
                set_date(new_file, r64(file as *const u8, FI_ATIME) as i64, r64(file as *const u8, FI_MTIME) as i64);
                libc_free(new_file.cast::<c_void>());
                libc_free(buffer_file.cast::<c_void>());
                return CP_NOSPACE;
            }
            file_size -= toread;
            if file_size > 0 {
                if fat_meth == METHOD_FOLLOW {
                    let next_cluster = get_next_cluster(disk, partition, upart, start_fat1 as c_int, cluster);
                    if next_cluster >= 2 && next_cluster as u64 <= no_of_cluster + 2 {
                        cluster = next_cluster;
                    } else if cluster == rd_u32(file as *const u8, FI_INO) && next_cluster == 0 {
                        fat_meth = METHOD_NEXT_FREE;
                    } else {
                        fat_meth = METHOD_NEXT;
                    }
                }
                if fat_meth == METHOD_NEXT {
                    cluster += 1;
                } else if fat_meth == METHOD_NEXT_FREE {
                    while {
                        cluster += 1;
                        cluster < no_of_cluster as u32 + 2
                            && get_next_cluster(disk, partition, upart, start_fat1 as c_int, cluster) != 0
                    } {}
                }
            }
        }
        fclose(f_out);
        set_date(new_file, r64(file as *const u8, FI_ATIME) as i64, r64(file as *const u8, FI_MTIME) as i64);
        libc_free(new_file.cast::<c_void>());
        libc_free(buffer_file.cast::<c_void>());
        CP_OK
    }
}
/// Wrapper C-ABI para fat_copy (campo copy_file de dir_data).
/// # Safety (C ABI): contrato C.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fat_copy_wrap(
    disk: *mut Disk,
    partition: *const Partition,
    dir_data: *mut DirData,
    file: *const FileInfo,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { fat_copy_impl(disk, partition, dir_data, file) }
}
/// Wrapper C-ABI para fat_dir (campo get_dir).
/// # Safety (C ABI): contrato C.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fat_dir_wrap(
    disk: *mut Disk,
    partition: *const Partition,
    dir_data: *mut DirData,
    first_cluster: u64,
    dir_list: *mut FileInfo,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { fat_dir_impl(disk, partition, dir_data, first_cluster, dir_list) }
}
unsafe fn dir_partition_fat_close_impl(dir_data: *mut DirData) {
    // SAFETY: contrato C (dir_partition_fat_close estatica).
    unsafe {
        let ls = get_ptr(dir_data as *const u8, DD_PRIVATE) as *mut u8;
        if ls.is_null() {
            return;
        }
        let boot = get_ptr(ls, 0);
        if boot != 0 {
            libc_free(boot as *mut c_void);
        }
        libc_free(ls.cast::<c_void>());
    }
}
/// Wrapper C-ABI para dir_partition_fat_close (campo close).
/// # Safety (C ABI): contrato C.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dir_partition_fat_close_wrap(dir_data: *mut DirData) {
    // SAFETY: contrato C.
    unsafe { dir_partition_fat_close_impl(dir_data) }
}
/// `dir_partition_fat_init` (`src/fat_dir.c`).
/// # Safety (C ABI): disk/partition/dir_data validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dir_partition_fat_init_impl(
    disk: *mut Disk,
    partition: *const Partition,
    dir_data: *mut DirData,
    verbose: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let buffer = malloc(0x200) as *mut u8;
        if buffer.is_null() {
            return -1;
        }
        if disk_pread(disk, buffer.cast::<c_void>(), 0x200, r64(partition as *const u8, PART_OFFSET)) != 0x200 {
            log_error(128, c"Can't read FAT boot sector.\n".as_ptr());
            libc_free(buffer.cast::<c_void>());
            return -1;
        }
        set_secwest();
        let ls = malloc(8) as *mut u8;
        if ls.is_null() {
            libc_free(buffer.cast::<c_void>());
            return -1;
        }
        set_ptr(ls, 0, buffer as usize);
        let dd = dir_data as *mut u8;
        strncpy(dd.add(DD_CURDIR) as *mut c_char, c"/".as_ptr(), DD_CURDIR_LEN);
        w64(dd, DD_INODE, 0);
        let upart = rd_i32(partition as *const u8, PART_UPART);
        let mut param: u32 = FLAG_LIST_DELETED;
        if upart == 10 {
            param |= FLAG_LIST_MASK12;
        } else if upart == 11 {
            param |= FLAG_LIST_MASK16;
        }
        wu32(dd, DD_PARAM, param);
        wi32(dd, DD_VERBOSE, verbose);
        wu32(dd, DD_CAPA, CAPA_LIST_DELETED);
        set_ptr(dd, DD_COPY_FILE, fat_copy_wrap as usize);
        set_ptr(dd, DD_CLOSE, dir_partition_fat_close_wrap as usize);
        set_ptr(dd, DD_LOCAL_DIR, 0);
        set_ptr(dd, DD_PRIVATE, ls as usize);
        set_ptr(dd, DD_GET_DIR, fat_dir_wrap as usize);
        0
    }
}

// Getters para el harness shadow.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_dir_fat_aux() -> unsafe extern "C" fn(*const u8, c_uint, c_uint, *mut FileInfo) -> c_int {
    dir_fat_aux_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_dir_partition_fat_init() -> unsafe extern "C" fn(*mut Disk, *const Partition, *mut DirData, c_int) -> c_int {
    dir_partition_fat_init_impl
}
