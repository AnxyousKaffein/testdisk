//! C ABI del bloque savehdr/phcfg/sun/xfs/hfsp, escrita a
//! mano (mismo patron que `batch95-rs`). Todo el `unsafe`
//! vive en este fichero; `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

/// Tipos opacos C (solo direcciones).
pub type Disk = c_void;
pub type Partition = c_void;
pub type ListPart = c_void;
pub type BackupDisk = c_void;

const PART_UPART: usize = 476;
const PART_SIZE: usize = 392;
const PART_BLOCKSIZE: usize = 420;
const PART_FSNAME: usize = 0;
const PART_INFO: usize = 256;
const PART_SBORG: usize = 400;
const PART_SBOFF: usize = 408;
const SB_SIZE: usize = 416;
const PART_UUID: usize = 424;
const PT_GPT: usize = 440;
const PT_I386: usize = 460;
const PT_MAC: usize = 464;
const PT_SUN: usize = 468;
const PART_OFFSET: usize = 384;
const PART_ORDER: usize = 484;
const PART_STATUS: usize = 480;
const DISK_ARCH: usize = 368;
const DISK_PREAD_FN: usize = 336;
const DISK_SECTOR_SIZE: usize = 472;
const DISK_DESCRIPTION: usize = 320;
const ARCH_GET_PART_TYPE: usize = 96; // medido
const ARCH_SET_PART_TYPE: usize = 104;
const HINT_EXTENSION: usize = 0;
const HINT_ENABLE_BY_DEFAULT: usize = 28;
const ENABLE_HINT: usize = 0;
const ENABLE_FLAG: usize = 8;
const BACKUP_LIST_NEXT: usize = 0;
const BACKUP_DESCRIPTION: usize = 24;
const BACKUP_LIST_PART: usize = 152; // medido
const BACKUP_MY_TIME: usize = 16; // medido
const LIST_NEXT: usize = 16;

const UP_SUN: i32 = 42;
const UP_XFS: i32 = 50;
const UP_XFS2: i32 = 51;
const UP_XFS3: i32 = 52;
const UP_XFS4: i32 = 53;
const UP_XFS5: i32 = 54;
const UP_HFSP: i32 = 18;
const UP_HFSX: i32 = 19;
const DEFAULT_SECTOR_SIZE: u64 = 0x200;

const GPT_LINUX_DATA: [u8; 16] = [
    0xaf, 0x3d, 0xc6, 0x0f, 0x83, 0x84, 0x72, 0x47, 0x8e, 0x79, 0x3d, 0x69, 0xd8, 0x47, 0x7d, 0xe4,
];
// le32(0x6a85cf4d),le16(0x1dd2),le16(0x11b2),99,a6,{08,00,20,73,66,31} en host order LSB
const GPT_SOLARIS_ROOT: [u8; 16] = [
    0x4d, 0xcf, 0x85, 0x6a, 0xd2, 0x1d, 0xb2, 0x11, 0x99, 0xa6, 0x08, 0x00, 0x20, 0x73, 0x66, 0x31,
];
const GPT_MAC_HFS: [u8; 16] = [
    0x00, 0x53, 0x46, 0x48, 0x00, 0x00, 0xaa, 0x11, 0xaa, 0x11, 0x00, 0x30, 0x65, 0x43, 0xec, 0xac,
];

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_info(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_error(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_critical(level: c_uint, fmt: *const c_char, ...);
    fn offset2cylinder(disk: *const Disk, offset: u64) -> c_uint;
    fn offset2head(disk: *const Disk, offset: u64) -> c_uint;
    fn offset2sector(disk: *const Disk, offset: u64) -> c_uint;
    fn dump_log(data: *const c_void, len: c_uint);
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn partition_new(arch: *const c_void) -> *mut Partition;
    fn partition_reset(partition: *mut Partition, arch: *const c_void);
    fn insert_new_partition(
        list: *mut ListPart,
        partition: *mut Partition,
        verbose: c_int,
        insert_error: *mut c_int,
    ) -> *mut ListPart;
    fn set_part_name(partition: *mut Partition, name: *const c_char, len: c_uint);
    fn arch_sun();
    #[link_name = "fopen"]
    fn libc_fopen(path: *const c_char, mode: *const c_char) -> *mut c_void;
    #[link_name = "fclose"]
    fn libc_fclose(stream: *mut c_void) -> c_int;
    #[link_name = "fwrite"]
    fn libc_fwrite(ptr: *const c_void, size: usize, nmemb: usize, stream: *mut c_void) -> usize;
    #[link_name = "fread"]
    fn libc_fread(ptr: *mut c_void, size: usize, nmemb: usize, stream: *mut c_void) -> usize;
    #[link_name = "fgets"]
    fn libc_fgets(buf: *mut c_char, size: c_int, stream: *mut c_void) -> *mut c_char;
    #[link_name = "fprintf"]
    fn libc_fprintf(stream: *mut c_void, fmt: *const c_char, ...) -> c_int;
    #[link_name = "getenv"]
    fn libc_getenv(name: *const c_char) -> *const c_char;
    #[link_name = "strerror"]
    fn libc_strerror(errnum: c_int) -> *const c_char;
    #[link_name = "__errno_location"]
    fn libc_errno() -> *mut c_int;
    #[link_name = "time"]
    fn libc_time(timer: *mut i64) -> i64;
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
unsafe fn errstr() -> *const c_char {
    // SAFETY: contrato C (errno del thread).
    unsafe { libc_strerror(*libc_errno()) }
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
    // SAFETY: info@256, 128 bytes.
    unsafe {
        let dst = base.add(PART_INFO);
        let bytes = text.as_bytes();
        let n = bytes.len().min(127);
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), dst, n);
        *dst.add(n) = 0;
    }
}
unsafe fn set_guid(base: *mut u8, off: usize, guid: &[u8; 16]) {
    // SAFETY: offsets medidos.
    unsafe {
        std::ptr::copy_nonoverlapping(guid.as_ptr(), base.add(off), 16);
    }
}
unsafe fn disk_description(disk: *const Disk) -> *const c_char {
    // SAFETY: contrato C (disk->description fn ptr @320).
    unsafe {
        let base = disk as *const u8;
        let fp = (base.add(DISK_DESCRIPTION) as *const usize).read_unaligned();
        if fp == 0 {
            return std::ptr::null();
        }
        let f: unsafe extern "C" fn(*const Disk) -> *const c_char = std::mem::transmute(fp);
        f(disk)
    }
}
unsafe fn arch_get_part_type(disk: *const Disk, partition: *const Partition) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let arch = r64(disk as *const u8, DISK_ARCH) as *const u8;
        if arch.is_null() {
            return 0;
        }
        let fp = (arch.add(ARCH_GET_PART_TYPE) as *const usize).read_unaligned();
        if fp == 0 {
            return 0;
        }
        let f: unsafe extern "C" fn(*const Partition) -> c_int = std::mem::transmute(fp);
        f(partition)
    }
}
unsafe fn arch_set_part_type(disk: *const Disk, partition: *mut Partition, v: c_int) {
    // SAFETY: contrato C.
    unsafe {
        let arch = r64(disk as *const u8, DISK_ARCH) as *const u8;
        if arch.is_null() {
            return;
        }
        let fp = (arch.add(ARCH_SET_PART_TYPE) as *const usize).read_unaligned();
        if fp == 0 {
            return;
        }
        let f: unsafe extern "C" fn(*mut Partition, c_int) = std::mem::transmute(fp);
        f(partition, v);
    }
}

// ---------------------------------------------------------------------------
// savehdr.c
// ---------------------------------------------------------------------------
/// `save_header` (`src/savehdr.c`).
/// # Safety (C ABI): disk/partition validos; escribe header.log en cwd.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn save_header_impl(
    disk: *mut Disk,
    partition: *const Partition,
    verbose: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        if verbose > 1 {
            log_info(2, c"save_header\n".as_ptr());
        }
        let f = libc_fopen(c"header.log".as_ptr(), c"ab".as_ptr());
        if f.is_null() {
            log_critical(512, c"Can't create header.log file: %s\n".as_ptr(), errstr());
            return -1;
        }
        let mut res: c_int = 0;
        let buffer = malloc(256 * DEFAULT_SECTOR_SIZE as usize);
        if buffer.is_null() {
            libc_fclose(f);
            return -1;
        }
        // memset(buffer,0,512) y snprintf en los primeros 512 bytes.
        std::ptr::write_bytes(buffer as *mut u8, 0, DEFAULT_SECTOR_SIZE as usize);
        let base = partition as *const u8;
        let status = *(base.add(PART_STATUS) as *const i32);
        let st = port::status_char(status);
        let desc = disk_description(disk);
        let off = r64(base, PART_OFFSET);
        let size = r64(base, PART_SIZE);
        let sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
        let end_off = off + size - sector;
        let order = *(base.add(PART_ORDER) as *const u32);
        let ptype = arch_get_part_type(disk, partition);
        let line = format!(
            "{}\n{:2} {} Sys={:02X} {:5} {:3} {:2} {:5} {:3} {:2} {:10}\n\0",
            cstr_to_string(desc),
            order,
            st as char,
            ptype as u32,
            offset2cylinder(disk, off),
            offset2head(disk, off),
            offset2sector(disk, off),
            offset2cylinder(disk, end_off),
            offset2head(disk, end_off),
            offset2sector(disk, end_off),
            (size / sector) as u64,
        );
        std::ptr::copy_nonoverlapping(
            line.as_ptr(),
            buffer as *mut u8,
            line.len().min(256 * DEFAULT_SECTOR_SIZE as usize),
        );
        if libc_fwrite(buffer, DEFAULT_SECTOR_SIZE as usize, 1, f) != 1 {
            res = -1;
        }
        if res >= 0
            && disk_pread(disk, buffer, 256 * DEFAULT_SECTOR_SIZE as usize, off)
                != 256 * DEFAULT_SECTOR_SIZE as usize
        {
            res = -1;
        }
        if res >= 0
            && libc_fwrite(buffer, DEFAULT_SECTOR_SIZE as usize, 256, f) != 256
        {
            res = -1;
        }
        libc_fclose(f);
        libc_free(buffer);
        res
    }
}

unsafe fn cstr_to_string(p: *const c_char) -> String {
    // SAFETY: cadena C valida (o nula -> vacia defensiva).
    unsafe {
        if p.is_null() {
            return String::new();
        }
        let mut len = 0usize;
        while *p.add(len) != 0 {
            len += 1;
        }
        String::from_utf8_lossy(std::slice::from_raw_parts(p as *const u8, len)).into_owned()
    }
}

/// `partition_save` (`src/savehdr.c`).
/// # Safety (C ABI): disk/lista validos; escribe backup.log en cwd.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn partition_save_impl(
    disk: *mut Disk,
    list_part: *const ListPart,
    verbose: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        if verbose > 0 {
            log_info(2, c"partition_save\n".as_ptr());
        }
        let f = libc_fopen(c"backup.log".as_ptr(), c"a".as_ptr());
        if f.is_null() {
            log_critical(512, c"Can't create backup.log file: %s\n".as_ptr(), errstr());
            return -1;
        }
        let now = libc_time(std::ptr::null_mut());
        libc_fprintf(
            f,
            c"#%lu %s\n".as_ptr(),
            now as u64,
            disk_description(disk),
        );
        let sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
        let mut cur = list_part;
        while !cur.is_null() {
            let part = (cur as *const *const Partition).read_unaligned();
            let base = part as *const u8;
            let status = *(base.add(PART_STATUS) as *const i32);
            let order = *(base.add(PART_ORDER) as *const u32);
            let st = port::status_char(status);
            libc_fprintf(
                f,
                c"%2u : start=%9lu, size=%9lu, Id=%02X, %c\n".as_ptr(),
                if order < 100 { order } else { 0 },
                (r64(base, PART_OFFSET) / sector) as u64,
                (r64(base, PART_SIZE) / sector) as u64,
                arch_get_part_type(disk, part) as u32,
                st as c_int,
            );
            cur = (cur as *const u8).add(LIST_NEXT).cast::<*const ListPart>().read_unaligned();
        }
        libc_fclose(f);
    }
    0
}

/// `partition_load` (`src/savehdr.c`).
/// # Safety (C ABI): disk valido; lee backup.log en cwd.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn partition_load_impl(
    disk: *const Disk,
    verbose: c_int,
) -> *mut BackupDisk {
    // SAFETY: contrato C (transliteracion del parser).
    unsafe {
        let list_backup = malloc(160) as *mut u8;
        if list_backup.is_null() {
            return std::ptr::null_mut();
        }
        // list_backup->list.{prev,next} = &list_backup->list (offset 0)
        (list_backup as *mut usize).write_unaligned(list_backup as usize);
        (list_backup.add(8) as *mut usize).write_unaligned(list_backup as usize);
        if verbose > 1 {
            log_info(2, c"partition_load\n".as_ptr());
        }
        let f = libc_fopen(c"backup.log".as_ptr(), c"r".as_ptr());
        if f.is_null() {
            log_error(128, c"Can't open backup.log file: %s\n".as_ptr(), errstr());
            return list_backup as *mut BackupDisk;
        }
        let buffer = malloc(5120) as *mut u8;
        if buffer.is_null() {
            libc_fclose(f);
            return list_backup as *mut BackupDisk;
        }
        let nread = libc_fread(buffer.cast::<c_void>(), 1, 5120, f);
        let taille = nread.min(usize::MAX);
        let nul_at = if taille < 5120 { taille } else { 5119 };
        *buffer.add(nul_at) = 0;
        if verbose > 1 {
            log_info(8, c"partition_load backup.log size=%d\n".as_ptr(), taille as c_int);
        }
        // '\n' -> '\0'
        let raw = std::slice::from_raw_parts_mut(buffer, taille);
        for b in raw.iter_mut() {
            if *b == b'\n' {
                *b = 0;
            }
        }
        let mut new_backup: *mut u8 = std::ptr::null_mut();
        let mut pos = 0usize;
        let end = taille;
        let mut stop = false;
        while !stop && pos < end {
            let first = *buffer.add(pos);
            if first == b'#' {
                pos += 1;
                if verbose > 1 {
                    let s = cstr_to_string(buffer.add(pos) as *const c_char);
                    log_info(16, c"new disk: %s\n".as_ptr(), std::ffi::CString::new(s).map(|c| c.into_raw()).unwrap_or(std::ptr::null_mut()));
                }
                if !new_backup.is_null() {
                    backup_add_tail(list_backup, new_backup);
                }
                new_backup = malloc(160) as *mut u8;
                if new_backup.is_null() {
                    break;
                }
                *new_backup.add(BACKUP_DESCRIPTION) = 0;
                (new_backup.add(BACKUP_LIST_PART) as *mut usize).write_unaligned(0);
                // my_time = strtol(pos,&pos,10)
                let (val, np) = parse_long(buffer.add(pos), end - pos);
                (new_backup.add(BACKUP_MY_TIME) as *mut i64).write_unaligned(val);
                pos += np;
                if pos < end {
                    pos += 1; // ++pos en el C (salta el espacio tras el numero)
                    let dlen = strnlen0(buffer.add(pos), 127);
                    std::ptr::copy_nonoverlapping(
                        buffer.add(pos),
                        new_backup.add(BACKUP_DESCRIPTION),
                        dlen,
                    );
                    *new_backup.add(BACKUP_DESCRIPTION + dlen) = 0;
                    *new_backup.add(BACKUP_DESCRIPTION + 127) = 0;
                }
            } else if !new_backup.is_null() {
                let disk_arch = r64(disk as *const u8, DISK_ARCH) as *const c_void;
                let np = partition_new(disk_arch);
                if np.is_null() {
                    break;
                }
                let base = np as *mut u8;
                let line = std::slice::from_raw_parts(buffer.add(pos), end - pos);
                if verbose > 1 {
                    log_info(16, c"new partition\n".as_ptr());
                }
                match sscanf_partition_line(line) {
                    Some((order, part_offset_s, part_size_s, part_type, status)) => {
                        wu32(base, PART_ORDER, order);
                        let sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
                        w64(base, PART_OFFSET, part_offset_s * sector);
                        w64(base, PART_SIZE, part_size_s * sector);
                        arch_set_part_type(disk, np, part_type as c_int);
                        let st_val = match status {
                            b'P' => 1,
                            b'*' => 2,
                            b'L' => 3,
                            _ => 0,
                        };
                        w32(base, PART_STATUS, st_val);
                        let lp_ptr = (new_backup.add(BACKUP_LIST_PART) as *const *const ListPart)
                            .read_unaligned();
                        let mut insert_error: c_int = 0;
                        let new_list = insert_new_partition(
                            lp_ptr as *mut ListPart,
                            np,
                            0,
                            &mut insert_error,
                        );
                        (new_backup.add(BACKUP_LIST_PART) as *mut usize)
                            .write_unaligned(new_list as usize);
                        if insert_error > 0 {
                            libc_free(np as *mut c_void);
                        }
                    }
                    None => {
                        log_critical(512, c"partition_load: sscanf failed\n".as_ptr());
                        libc_free(np as *mut c_void);
                        stop = true;
                    }
                }
            }
            if !stop {
                while pos < end && *buffer.add(pos) != 0 {
                    pos += 1;
                }
                pos += 1;
            }
        }
        if !new_backup.is_null() {
            backup_add_tail(list_backup, new_backup);
        }
        libc_fclose(f);
        libc_free(buffer.cast::<c_void>());
        list_backup as *mut BackupDisk
    }
}

unsafe fn backup_add_tail(head: *mut u8, node: *mut u8) {
    // SAFETY: td_list_add_tail(&node->list, &head->list) con list@0.
    unsafe {
        let prev = (head.add(8) as *const usize).read_unaligned();
        (node as *mut usize).write_unaligned(head as usize);
        (node.add(8) as *mut usize).write_unaligned(prev);
        (head.add(8) as *mut usize).write_unaligned(node as usize);
        ((prev + 0) as *mut usize).write_unaligned(node as usize);
    }
}
unsafe fn strnlen0(p: *const u8, max: usize) -> usize {
    // SAFETY: lectura acotada por max/junto al NUL del buffer.
    unsafe {
        let mut n = 0;
        while n < max && *p.add(n) != 0 {
            n += 1;
        }
        n
    }
}
unsafe fn parse_long(p: *const u8, avail: usize) -> (i64, usize) {
    // SAFETY: strtol base10 sobre buffer con NUL.
    unsafe {
        let s = std::slice::from_raw_parts(p, avail);
        let mut i = 0usize;
        while i < s.len() && matches!(s[i], b' ' | b'\t') {
            i += 1;
        }
        let mut neg = false;
        if i < s.len() && (s[i] == b'-' || s[i] == b'+') {
            neg = s[i] == b'-';
            i += 1;
        }
        let mut v: i64 = 0;
        let start = i;
        while i < s.len() && s[i].is_ascii_digit() {
            v = v.wrapping_mul(10).wrapping_add(i64::from(s[i] - b'0'));
            i += 1;
        }
        if i == start {
            return (0, 0);
        }
        if neg {
            v = -v;
        }
        (v, i)
    }
}
unsafe fn sscanf_partition_line(line: &[u8]) -> Option<(u32, u64, u64, u32, u8)> {
    // "%2u : start=%10lu, size=%10lu, Id=%02X, %c\n"
    let s = std::str::from_utf8(line).ok()?;
    let s = s.split('\0').next()?;
    let mut it = s.splitn(2, " : start=");
    let order_s = it.next()?.trim();
    let order: u32 = order_s.parse().ok()?;
    let rest = it.next()?;
    let (off_s, rest) = rest.split_once(", size=")?;
    let part_offset: u64 = off_s.trim().parse().ok()?;
    let (size_s, rest) = rest.split_once(", Id=")?;
    let part_size: u64 = size_s.trim().parse().ok()?;
    let (id_s, rest) = rest.split_once(", ")?;
    let part_type = u32::from_str_radix(id_s.trim(), 16).ok()?;
    let status = *rest.trim_start().as_bytes().first()?;
    Some((order, part_offset, part_size, part_type, status))
}

// ---------------------------------------------------------------------------
// phcfg.c
// ---------------------------------------------------------------------------
unsafe fn home_cfg_path() -> Option<Vec<u8>> {
    // SAFETY: getenv("HOME") + "/.photorec.cfg" (variante no-Windows del C).
    unsafe {
        let home = libc_getenv(c"HOME".as_ptr());
        if home.is_null() {
            return None;
        }
        let mut v = Vec::new();
        let mut i = 0;
        while *home.add(i) != 0 {
            v.push(*home.add(i) as u8);
            i += 1;
        }
        v.extend_from_slice(b"/.photorec.cfg");
        v.push(0);
        Some(v)
    }
}
unsafe fn phcfg_save_aux() -> *mut c_void {
    // SAFETY: contrato C (file_options_save_aux, rama no-Windows).
    unsafe {
        if let Some(path) = home_cfg_path() {
            let h = libc_fopen(path.as_ptr() as *const c_char, c"wb".as_ptr());
            if !h.is_null() {
                log_info(8, c"Create file %s\n".as_ptr(), path.as_ptr() as *const c_char);
                return h;
            }
            log_error(128, c"Can't create file %s: %s\n".as_ptr(), path.as_ptr() as *const c_char, errstr());
        }
        let h = libc_fopen(c"photorec.cfg".as_ptr(), c"wb".as_ptr());
        if !h.is_null() {
            log_info(8, c"Create file %s\n".as_ptr(), c"photorec.cfg".as_ptr());
            return h;
        }
        log_error(128, c"Can't create file %s: %s\n".as_ptr(), c"photorec.cfg".as_ptr(), errstr());
        std::ptr::null_mut()
    }
}
unsafe fn phcfg_load_aux() -> *mut c_void {
    // SAFETY: contrato C (file_options_load_aux, rama no-Windows).
    unsafe {
        if let Some(path) = home_cfg_path() {
            let h = libc_fopen(path.as_ptr() as *const c_char, c"rb".as_ptr());
            if !h.is_null() {
                log_info(8, c"Load parameters from %s\n".as_ptr(), path.as_ptr() as *const c_char);
                return h;
            }
        }
        let h = libc_fopen(c"photorec.cfg".as_ptr(), c"rb".as_ptr());
        if !h.is_null() {
            log_info(8, c"Load parameters from %s\n".as_ptr(), c"photorec.cfg".as_ptr());
        }
        h
    }
}
/// `reset_array_file_enable` (`src/phcfg.c`).
/// # Safety (C ABI): array valido terminado en hint NULL.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reset_array_file_enable_impl(files_enable: *mut c_void) {
    // SAFETY: contrato C.
    unsafe {
        let mut cur = files_enable as *mut u8;
        loop {
            let hint = (cur.add(ENABLE_HINT) as *const *const u8).read_unaligned();
            if hint.is_null() {
                break;
            }
            let def = (hint.add(HINT_ENABLE_BY_DEFAULT) as *const u32).read_unaligned();
            (cur.add(ENABLE_FLAG) as *mut u32).write_unaligned(def);
            cur = cur.add(16);
        }
    }
}
/// `file_options_save` (`src/phcfg.c`).
/// # Safety (C ABI): array valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_options_save_impl(files_enable: *const c_void) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let handle = phcfg_save_aux();
        if handle.is_null() {
            return -1;
        }
        let mut cur = files_enable as *const u8;
        loop {
            let hint = (cur.add(ENABLE_HINT) as *const *const u8).read_unaligned();
            if hint.is_null() {
                break;
            }
            let ext = (hint.add(HINT_EXTENSION) as *const *const c_char).read_unaligned();
            if !ext.is_null() {
                let enable = (cur.add(ENABLE_FLAG) as *const u32).read_unaligned();
                if enable == 0 {
                    libc_fprintf(handle, c"%s,disable\n".as_ptr(), ext);
                } else {
                    libc_fprintf(handle, c"%s,enable\n".as_ptr(), ext);
                }
            }
            cur = cur.add(16);
        }
        libc_fclose(handle);
    }
    0
}
/// `file_options_load` (`src/phcfg.c`).
/// # Safety (C ABI): array valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_options_load_impl(files_enable: *mut c_void) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let handle = phcfg_load_aux();
        if handle.is_null() {
            return -1;
        }
        let mut buffer = [0u8; 512];
        while !libc_fgets(buffer.as_mut_ptr() as *mut c_char, 511, handle).is_null() {
            buffer[511] = 0;
            let line = std::slice::from_raw_parts(buffer.as_ptr(), 512);
            let Some(comma) = line.iter().position(|&b| b == b',') else {
                continue;
            };
            let ext_len = comma;
            let mut cur = files_enable as *mut u8;
            loop {
                let hint = (cur.add(ENABLE_HINT) as *const *const u8).read_unaligned();
                if hint.is_null() {
                    break;
                }
                let ext = (hint.add(HINT_EXTENSION) as *const *const c_char).read_unaligned();
                if !ext.is_null() {
                    let mut elen = 0usize;
                    while *ext.add(elen) != 0 {
                        elen += 1;
                    }
                    if elen == ext_len
                        && std::slice::from_raw_parts(ext as *const u8, elen)
                            == &line[..ext_len]
                    {
                        let status = &line[comma + 1..];
                        let is_enable = status.len() >= 6 && &status[..6] == b"enable";
                        (cur.add(ENABLE_FLAG) as *mut u32).write_unaligned(is_enable as u32);
                    }
                }
                cur = cur.add(16);
            }
        }
        libc_fclose(handle);
    }
    0
}

// ---------------------------------------------------------------------------
// sun.c
// ---------------------------------------------------------------------------
unsafe fn set_sun_info_impl(partition: *mut Partition) {
    // SAFETY: contrato C.
    unsafe {
        let base = partition as *mut u8;
        w32(base, PART_UPART, UP_SUN);
        *base.add(PART_INFO) = 0;
        *base.add(PART_FSNAME) = 0;
    }
}
unsafe fn test_sun_impl(
    disk: *const Disk,
    label: *const c_void,
    partition: *const Partition,
    verbose: c_int,
) -> c_int {
    // SAFETY: contrato C (test_sun_i386).
    unsafe {
        let slice = std::slice::from_raw_parts(label as *const u8, 512);
        if !port::test_sun(slice) {
            return 1;
        }
        if verbose > 0 {
            let off = r64(partition as *const u8, PART_OFFSET);
            log_info(
                8,
                c"\nSUN Marker at %u/%u/%u\n".as_ptr(),
                offset2cylinder(disk, off),
                offset2head(disk, off),
                offset2sector(disk, off),
            );
        }
        let sector_size = u64::from(port::sun_sector_size(slice));
        let np = partition_new(std::ptr::null());
        if !np.is_null() {
            for i in 0..16usize {
                let (id, start, num) = port::sun_part(slice, i);
                if num > 0 && id > 0 {
                    partition_reset(np, arch_sun as *const () as *const c_void);
                    let base = np as *mut u8;
                    wu32(base, PART_ORDER, i as u32);
                    (base.add(PT_SUN) as *mut u16).write_unaligned(id);
                    let poff = r64(partition as *const u8, PART_OFFSET);
                    w64(base, PART_OFFSET, poff + u64::from(start) * sector_size);
                    w64(base, PART_SIZE, u64::from(num) * sector_size);
                    w32(base, PART_STATUS, 1); // STATUS_PRIM
                    log_partition_extern(disk, np);
                }
            }
            libc_free(np as *mut c_void);
        }
    }
    0
}

unsafe extern "C" {
    #[link_name = "log_partition"]
    fn log_partition_extern(disk: *const Disk, partition: *const Partition);
}

/// `recover_sun_i386` (`src/sun.c`).
/// # Safety (C ABI): disk/partition/label validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn recover_sun_i386_impl(
    disk: *const Disk,
    label: *const c_void,
    partition: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    unsafe {
        if test_sun_impl(disk, label, partition, verbose) != 0 {
            return 1;
        }
        if verbose > 0 || dump_ind != 0 {
            log_info(8, c"\nrecover_sun\n".as_ptr());
            if dump_ind != 0 {
                dump_log(label, 512);
            }
        }
        let slice = std::slice::from_raw_parts(label as *const u8, 512);
        let sector_size = u64::from(port::sun_sector_size(slice));
        let (_, _, num2) = port::sun_part(slice, 2);
        let base = partition as *mut u8;
        w64(base, PART_SIZE, u64::from(num2) * sector_size);
        set_sun_info_impl(partition);
        wbyte(base, PT_I386, 0xbf);
        set_guid(base, PT_GPT, &GPT_SOLARIS_ROOT);
    }
    0
}
/// `check_sun_i386` (`src/sun.c`). # Safety: disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_sun_i386_impl(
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
        if disk_pread(disk, buf, 512, off.wrapping_add(0x200)) != 512 {
            libc_free(buf);
            return 1;
        }
        if test_sun_impl(disk, buf, partition, verbose) != 0 {
            libc_free(buf);
            return 1;
        }
        set_sun_info_impl(partition);
        libc_free(buf);
    }
    0
}

// ---------------------------------------------------------------------------
// xfs.c
// ---------------------------------------------------------------------------
unsafe fn set_xfs_info_impl(partition: *mut Partition, slice: &[u8]) {
    // SAFETY: contrato C.
    unsafe {
        let base = partition as *mut u8;
        let (version, blocksize, fname) = port::xfs_info(slice);
        wu32(base, PART_BLOCKSIZE, blocksize);
        *base.add(PART_FSNAME) = 0;
        *base.add(PART_INFO) = 0;
        let (upart, info): (i32, String) = match version {
            1 => (UP_XFS, format!("XFS <=6.1, blocksize={blocksize}")),
            2 => (UP_XFS2, format!("XFS 6.2 - attributes, blocksize={blocksize}")),
            3 => (
                UP_XFS3,
                format!("XFS 6.2 - new inode version, blocksize={blocksize}"),
            ),
            4 => (
                UP_XFS4,
                format!("XFS 6.2+ - bitmap version, blocksize={blocksize}"),
            ),
            5 => (UP_XFS5, format!("XFS CRC enabled, blocksize={blocksize}")),
            other => (0, format!("XFS unknown version {other}\n")),
        };
        if version >= 1 && version <= 5 {
            w32(base, PART_UPART, upart);
        }
        set_info(base, &info);
        set_part_name(partition, fname.as_ptr() as *const c_char, 12);
    }
}
unsafe fn test_xfs_impl(
    disk: *const Disk,
    sb: *const c_void,
    partition: *const Partition,
    verbose: c_int,
) -> c_int {
    // SAFETY: contrato C (test_xfs).
    unsafe {
        let slice = std::slice::from_raw_parts(sb as *const u8, 512);
        let (ok, version) = port::test_xfs(slice);
        if !ok {
            return 1;
        }
        if !(1..=5).contains(&version) {
            log_error(128, c"Unknown XFS version 0x%x\n".as_ptr(), version);
        }
        if verbose > 0 {
            let off = r64(partition as *const u8, PART_OFFSET);
            log_info(
                8,
                c"\nXFS Marker at %u/%u/%u\n".as_ptr(),
                offset2cylinder(disk, off),
                offset2head(disk, off),
                offset2sector(disk, off),
            );
        }
    }
    0
}
/// `recover_xfs` (`src/xfs.c`).
/// # Safety (C ABI): disk/partition/sb validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn recover_xfs_impl(
    disk: *const Disk,
    sb: *const c_void,
    partition: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    unsafe {
        if test_xfs_impl(disk, sb, partition, verbose) != 0 {
            return 1;
        }
        if verbose > 0 || dump_ind != 0 {
            log_info(8, c"\nrecover_xfs\n".as_ptr());
            if dump_ind != 0 {
                dump_log(sb, DEFAULT_SECTOR_SIZE as c_uint);
            }
        }
        let slice = std::slice::from_raw_parts(sb as *const u8, 512);
        let base = partition as *mut u8;
        set_xfs_info_impl(partition, slice);
        w64(base, PART_SIZE, port::xfs_part_size(slice));
        wbyte(base, PT_I386, 0x83);
        wbyte(base, PT_MAC, 0x83);
        wbyte(base, PT_SUN, 0x83);
        set_guid(base, PT_GPT, &GPT_LINUX_DATA);
        let uuid = port::xfs_uuid(slice);
        guid_cpy_extern(base.add(PART_UUID), uuid.as_ptr());
    }
    0
}

unsafe extern "C" {
    #[link_name = "guid_cpy"]
    fn guid_cpy_extern(dst: *mut u8, src: *const u8);
}

/// `check_xfs` (`src/xfs.c`). # Safety: disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_xfs_impl(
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
        if disk_pread(disk, buf, 512, off) != 512 {
            libc_free(buf);
            return 1;
        }
        if test_xfs_impl(disk, buf, partition, verbose) != 0 {
            libc_free(buf);
            return 1;
        }
        let slice = std::slice::from_raw_parts(buf as *const u8, 512);
        set_xfs_info_impl(partition, slice);
        libc_free(buf);
    }
    0
}

// ---------------------------------------------------------------------------
// hfsp.c
// ---------------------------------------------------------------------------
unsafe fn set_hfsp_info_impl(partition: *mut Partition, slice: &[u8]) {
    // SAFETY: contrato C.
    unsafe {
        let base = partition as *mut u8;
        let (version, blocksize) = port::hfsp_info(slice);
        wu32(base, PART_BLOCKSIZE, blocksize);
        *base.add(PART_FSNAME) = 0;
        if version == 4 {
            w32(base, PART_UPART, UP_HFSP);
            set_info(base, &format!("HFS+ blocksize={blocksize}"));
        } else if version == 5 {
            w32(base, PART_UPART, UP_HFSX);
            set_info(base, &format!("HFSX blocksize={blocksize}"));
        }
    }
}
unsafe fn test_hfsp_impl(
    disk: *const Disk,
    vh: *const c_void,
    partition: *const Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C (test_HFSP).
    unsafe {
        let slice = std::slice::from_raw_parts(vh as *const u8, 512);
        let (ok, is_x, _) = port::test_hfsp(slice);
        if !ok {
            return 1;
        }
        if partition.is_null() {
            return 0;
        }
        if verbose > 0 || dump_ind != 0 {
            let off = r64(partition as *const u8, PART_OFFSET);
            log_info(
                8,
                if is_x {
                    c"\nHFSX magic value at %u/%u/%u\n".as_ptr()
                } else {
                    c"\nHFS+ magic value at %u/%u/%u\n".as_ptr()
                },
                offset2cylinder(disk, off),
                offset2head(disk, off),
                offset2sector(disk, off),
            );
        }
        if dump_ind != 0 {
            dump_log(vh, DEFAULT_SECTOR_SIZE as c_uint);
        }
        if verbose > 1 {
            let be = |o: usize, n: usize| -> u32 {
                let mut v = 0u32;
                for i in 0..n {
                    v = (v << 8) | u32::from(slice[o + i]);
                }
                v
            };
            log_info(8, c"blocksize %u\n".as_ptr(), be(40, 4));
            log_info(8, c"total_blocks %u\n".as_ptr(), be(44, 4));
            log_info(8, c"free_blocks  %u\n".as_ptr(), be(48, 4));
        }
    }
    0
}
/// `test_HFSP` (`src/hfsp.c`).
/// # Safety (C ABI): disk/partition/vh validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn test_HFSP_impl(
    disk: *const Disk,
    vh: *const c_void,
    partition: *const Partition,
    verbose: c_int,
    dump_ind: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { test_hfsp_impl(disk, vh, partition, verbose, dump_ind) }
}
unsafe fn hfsp_append_backup_text(base: *mut u8) {
    // SAFETY: contrato C (strcat " + Backup" en info[128]).
    unsafe {
        let dst = base.add(PART_INFO);
        let mut len = 0usize;
        while len < 128 && *dst.add(len) != 0 {
            len += 1;
        }
        let suffix = b" + Backup";
        for (i, &ch) in suffix.iter().enumerate() {
            if len + i < 127 {
                *dst.add(len + i) = ch;
            }
        }
        let end = (len + suffix.len()).min(127);
        *dst.add(end) = 0;
    }
}
/// `recover_HFSP` (`src/hfsp.c`).
/// # Safety (C ABI): disk/partition/vh validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn recover_HFSP_impl(
    disk: *const Disk,
    vh: *const c_void,
    partition: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
    backup: c_int,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza (salvo el retorno 1 de backup).
    unsafe {
        if test_hfsp_impl(disk, vh, partition, verbose, dump_ind) != 0 {
            return 1;
        }
        let slice = std::slice::from_raw_parts(vh as *const u8, 512);
        let (_, _, part_size) = port::test_hfsp(slice);
        let base = partition as *mut u8;
        w64(base, PART_SBORG, 0x400);
        wu32(base, SB_SIZE, 512);
        if backup > 0 {
            let sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
            let part_off = r64(base, PART_OFFSET);
            if part_off + 2 * sector < part_size {
                return 1;
            }
            let sb_off = part_size - 0x400;
            w64(base, PART_SBOFF, sb_off);
            w64(base, PART_OFFSET, part_off - sb_off);
        }
        w64(base, PART_SIZE, part_size);
        set_hfsp_info_impl(partition, slice);
        if backup == 0 {
            let buf = malloc(512);
            if !buf.is_null() {
                let po = r64(base, PART_OFFSET);
                let ps = r64(base, PART_SIZE);
                if disk_pread(disk as *mut Disk, buf, 512, po + ps - 0x400) == 512
                    && test_hfsp_impl(disk, buf, partition, verbose, 0) == 0
                {
                    hfsp_append_backup_text(base);
                }
                libc_free(buf);
            }
        }
        wbyte(base, PT_I386, 0xaf);
        wbyte(base, PT_MAC, 0xaf);
        set_guid(base, PT_GPT, &GPT_MAC_HFS);
        if verbose > 0 {
            let sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
            log_info(8, c"part_size %lu\n".as_ptr(), part_size / sector);
        }
    }
    0
}
/// `check_HFSP` (`src/hfsp.c`). # Safety: disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_HFSP_impl(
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
        if disk_pread(disk, buf, 512, off.wrapping_add(0x400)) != 512 {
            libc_free(buf);
            return 1;
        }
        if test_hfsp_impl(disk, buf, partition, verbose, 0) != 0 {
            libc_free(buf);
            return 1;
        }
        let slice = std::slice::from_raw_parts(buf as *const u8, 512);
        set_hfsp_info_impl(partition, slice);
        let ps = r64(partition as *const u8, PART_SIZE);
        if disk_pread(disk, buf, 512, off + ps - 0x400) == 512
            && test_hfsp_impl(disk, buf, partition, verbose, 0) == 0
        {
            hfsp_append_backup_text(partition as *mut u8);
        }
        libc_free(buf);
    }
    0
}

// Getters para el harness shadow.
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_save_header() -> unsafe extern "C" fn(*mut Disk, *const Partition, c_int) -> c_int {
    save_header_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_partition_save() -> unsafe extern "C" fn(*mut Disk, *const ListPart, c_int) -> c_int {
    partition_save_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_partition_load() -> unsafe extern "C" fn(*const Disk, c_int) -> *mut BackupDisk {
    partition_load_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_reset_array_file_enable() -> unsafe extern "C" fn(*mut c_void) {
    reset_array_file_enable_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_options_save() -> unsafe extern "C" fn(*const c_void) -> c_int {
    file_options_save_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_options_load() -> unsafe extern "C" fn(*mut c_void) -> c_int {
    file_options_load_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_recover_sun_i386() -> unsafe extern "C" fn(*const Disk, *const c_void, *mut Partition, c_int, c_int) -> c_int {
    recover_sun_i386_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_sun_i386() -> unsafe extern "C" fn(*mut Disk, *mut Partition, c_int) -> c_int {
    check_sun_i386_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_recover_xfs() -> unsafe extern "C" fn(*const Disk, *const c_void, *mut Partition, c_int, c_int) -> c_int {
    recover_xfs_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_xfs() -> unsafe extern "C" fn(*mut Disk, *mut Partition, c_int) -> c_int {
    check_xfs_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_test_HFSP() -> unsafe extern "C" fn(*const Disk, *const c_void, *const Partition, c_int, c_int) -> c_int {
    test_HFSP_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_recover_HFSP() -> unsafe extern "C" fn(*const Disk, *const c_void, *mut Partition, c_int, c_int, c_int) -> c_int {
    recover_HFSP_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_HFSP() -> unsafe extern "C" fn(*mut Disk, *mut Partition, c_int) -> c_int {
    check_HFSP_impl
}
