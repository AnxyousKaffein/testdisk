//! C ABI de `intrf.c`, escrita a mano (mismo patron que
//! `batch101-rs`: va_list SysV copiado antes de formatear).
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};
use std::sync::Mutex;

pub type Disk = c_void;
pub type Partition = c_void;

const PART_STATUS: usize = 480;
const PART_ORDER: usize = 484;
const PART_OFFSET: usize = 384;
const PART_SIZE: usize = 392;
const PART_PARTNAME: usize = 128;
const PART_FSNAME: usize = 0;
const PART_ARCH: usize = 496;
const DISK_UNIT: usize = 468;
const DISK_SECTOR_SIZE: usize = 472;
const DISK_GEOM: usize = 256;
const GEOM_HEADS: usize = 8;
const GEOM_SPH: usize = 12;
const ARCH_GET_TYPENAME: usize = 128;
const ARCH_GET_PART_TYPE: usize = 96;
const STATUS_DELETED: i32 = 0;
const STATUS_EXT_IN_EXT: i32 = 5;
const NO_ORDER: u32 = 255;
const AFF_PART_ORDER: u32 = 1;
const AFF_PART_STATUS: u32 = 2;
const UNIT_SECTOR: u32 = 1;

static SCREEN: Mutex<Vec<String>> = Mutex::new(Vec::new());

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_info(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_error(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_warning(level: c_uint, fmt: *const c_char, ...);
    fn vsnprintf(dst: *mut c_char, n: usize, fmt: *const c_char, ap: *const c_void) -> c_int;
    fn offset2cylinder(disk: *const Disk, offset: u64) -> c_uint;
    fn offset2head(disk: *const Disk, offset: u64) -> c_uint;
    fn offset2sector(disk: *const Disk, offset: u64) -> c_uint;
    fn skip_comma_in_command(cmd: *mut *mut c_char);
    fn get_int_from_command(cmd: *mut *mut c_char) -> u64;
}

type VaList = *const c_void;
type GetTypenameFn = unsafe extern "C" fn(*const Partition) -> *const c_char;
type GetPartTypeFn = unsafe extern "C" fn(*const Partition) -> c_uint;

// SAFETY: contrato C (va_list SysV: 24 bytes en pila/stack del llamante).
unsafe fn va_copy24(ap: VaList) -> [u8; 24] {
    // SAFETY: el llamante garantiza un va_list valido de 24 bytes.
    unsafe {
        let mut buf = [0u8; 24];
        std::ptr::copy_nonoverlapping(ap as *const u8, buf.as_mut_ptr(), 24);
        buf
    }
}
unsafe fn vsnprintf_to_string(fmt: *const c_char, ap_copy: &[u8; 24]) -> String {
    // SAFETY: contrato C (vsnprintf consume la copia, no el original).
    unsafe {
        let mut tmp = [0u8; 256];
        vsnprintf(
            tmp.as_mut_ptr() as *mut c_char,
            256,
            fmt,
            ap_copy.as_ptr() as *const c_void,
        );
        let end = tmp.iter().position(|&c| c == 0).unwrap_or(255);
        String::from_utf8_lossy(&tmp[..end]).into_owned()
    }
}
unsafe fn r64(p: *const u8, off: usize) -> u64 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const u64).read_unaligned() }
}
unsafe fn cstr_bytes(p: *const c_char) -> Vec<u8> {
    // SAFETY: cadena C valida.
    unsafe {
        let mut n = 0usize;
        while *p.add(n) != 0 {
            n += 1;
        }
        std::slice::from_raw_parts(p as *const u8, n).to_vec()
    }
}

/// `screen_buffer_add` (`src/intrf.c`).
/// # Safety (C ABI): fmt valido y va_list SysV coherente.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn screen_buffer_add_impl(fmt: *const c_char, ap: VaList) -> c_int {
    // SAFETY: contrato C (copia del va_list antes de formatear).
    unsafe {
        let ap_copy = va_copy24(ap);
        let text = vsnprintf_to_string(fmt, &ap_copy);
        let bytes = text.as_bytes().to_vec();
        let mut guard = SCREEN.lock().unwrap();
        // Replica fiel del bucle C sobre intr_buffer_screen/intr_nbr_line.
        // intr_nbr_line = guard.len() - 1 si hay linea corriente; la C
        // mantiene la linea corriente siempre presente (reset la crea
        // vacia via memset + intr_nbr_line=0).
        if guard.is_empty() {
            guard.push(String::new());
        }
        let mut start = 0usize;
        loop {
            let line_idx = guard.len() - 1;
            if line_idx >= port::MAX_LINES {
                break;
            }
            let cur_len = guard[line_idx].len();
            let room = port::BUFFER_LINE_LENGTH.saturating_sub(cur_len);
            let (seg_end, has_nl) = match bytes[start..].iter().position(|&c| c == b'\n') {
                Some(off) => (start + off, true),
                None => (bytes.len(), false),
            };
            let take = (seg_end - start).min(room);
            let piece = String::from_utf8_lossy(&bytes[start..start + take]).into_owned();
            guard[line_idx].push_str(&piece);
            if has_nl {
                if line_idx + 1 < port::MAX_LINES {
                    guard.push(String::new());
                } else {
                    // ++intr_nbr_line == MAX_LINES: la C deja la linea
                    // corriente en MAX_LINES-1 y sale del bucle.
                    guard.push(String::new());
                }
                start = seg_end + 1;
                if start >= bytes.len() {
                    break;
                }
            } else {
                break;
            }
        }
        if guard.len() - 1 >= port::MAX_LINES {
            log_warning(
                64,
                c"Buffer can't store more than %d lines.\n".as_ptr(),
                port::MAX_LINES as c_int,
            );
            guard.push(String::new());
        }
    }
    0
}
/// `screen_buffer_reset` (`src/intrf.c`).
/// # Safety (C ABI): puro.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn screen_buffer_reset_impl() {
    let mut guard = SCREEN.lock().unwrap();
    guard.clear();
    guard.push(String::new());
}
/// `screen_buffer_to_log` (`src/intrf.c`).
/// # Safety (C ABI): puro.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn screen_buffer_to_log_impl() {
    // SAFETY: contrato C.
    unsafe {
        let guard = SCREEN.lock().unwrap();
        // La C loguea i<intr_nbr_line; la linea corriente vacia no cuenta.
        let n = if matches!(guard.last(), Some(l) if l.is_empty()) {
            guard.len() - 1
        } else {
            guard.len()
        };
        for line in guard.iter().take(n) {
            let cs = std::ffi::CString::new(line.as_str()).unwrap_or_default();
            log_info(8, c"%s\n".as_ptr(), cs.as_ptr());
        }
    }
}
/// `get_partition_status` (`src/intrf.c`).
/// # Safety (C ABI): partition valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_partition_status_impl(partition: *const Partition) -> c_char {
    // SAFETY: contrato C.
    unsafe {
        let st = (partition as *const u8).add(PART_STATUS).cast::<i32>().read_unaligned();
        port::partition_status_char(st) as c_char
    }
}
unsafe fn aff_part_aux_text(
    newline: c_uint,
    disk: *const Disk,
    partition: *const Partition,
) -> String {
    // SAFETY: contrato C (aff_part_aux, variante sin FramaC).
    unsafe {
        let base = partition as *const u8;
        let arch = (base.add(PART_ARCH) as *const usize).read_unaligned();
        if arch == 0 {
            log_error(128, c"BUG: No arch for a partition\n".as_ptr());
            return String::new();
        }
        let mut msg = String::new();
        let status = (base.add(PART_STATUS) as *const i32).read_unaligned();
        let order = (base.add(PART_ORDER) as *const u32).read_unaligned();
        if (newline & AFF_PART_ORDER) == AFF_PART_ORDER {
            if status != STATUS_EXT_IN_EXT && order != NO_ORDER {
                msg.push_str(&format!("{:2} ", order));
            } else {
                msg.push_str("   ");
            }
        }
        let mut st_char = b' ';
        if (newline & AFF_PART_STATUS) == AFF_PART_STATUS {
            st_char = port::partition_status_char(status);
            if (newline & AFF_PART_ORDER) == AFF_PART_ORDER
                && order == NO_ORDER
                && status == STATUS_DELETED
            {
                st_char = b' ';
            }
        }
        msg.push(st_char as char);
        let typename_fp = (arch as *const u8).add(ARCH_GET_TYPENAME).cast::<usize>().read_unaligned();
        let mut added_typename = false;
        if typename_fp != 0 {
            let f: GetTypenameFn = std::mem::transmute(typename_fp);
            let name = f(partition);
            if !name.is_null() {
                msg.push_str(&format!(" {:20} ", String::from_utf8_lossy(&cstr_bytes(name))));
                added_typename = true;
            }
        }
        if !added_typename {
            let gpt_fp = (arch as *const u8).add(ARCH_GET_PART_TYPE).cast::<usize>().read_unaligned();
            if gpt_fp != 0 {
                let f: GetPartTypeFn = std::mem::transmute(gpt_fp);
                msg.push_str(&format!(" Sys={:02X}               ", f(partition)));
            } else {
                msg.push_str(" Unknown              ");
            }
        }
        let sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
        let unit = (disk as *const u8).add(DISK_UNIT).cast::<u32>().read_unaligned();
        let off = r64(base, PART_OFFSET);
        let size = r64(base, PART_SIZE);
        if unit == UNIT_SECTOR {
            msg.push_str(&format!(
                " {:10} {:10} ",
                off / sector,
                (off + size - 1) / sector
            ));
        } else {
            msg.push_str(&format!(
                "{:5} {:3} {:2} {:5} {:3} {:2} ",
                offset2cylinder(disk, off),
                offset2head(disk, off),
                offset2sector(disk, off),
                offset2cylinder(disk, off + size - 1),
                offset2head(disk, off + size - 1),
                offset2sector(disk, off + size - 1),
            ));
        }
        msg.push_str(&format!("{:10}", size / sector));
        let partname = cstr_bytes(base.add(PART_PARTNAME) as *const c_char);
        if !partname.is_empty() {
            msg.push_str(&format!(" [{}]", String::from_utf8_lossy(&partname)));
        }
        let fsname = cstr_bytes(base as *const c_char);
        if !fsname.is_empty() {
            msg.push_str(&format!(" [{}]", String::from_utf8_lossy(&fsname)));
        }
        // snprintf(&msg[pos], sizeof(msg)-pos-1, ...) en cada paso deja
        // siempre el ultimo byte para el NUL: el texto util maximo es 198.
        if msg.len() > 198 {
            msg.truncate(198);
        }
        msg
    }
}
/// `aff_part_aux` (`src/intrf.c`): devuelve el buffer estatico de 200.
/// # Safety (C ABI): disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aff_part_aux_impl(
    newline: c_uint,
    disk: *const Disk,
    partition: *const Partition,
) -> *const c_char {
    // SAFETY: contrato C (msg estatico de 200 bytes, thread-local como la C
    // lo usa desde un solo hilo de UI).
    unsafe {
        static MSG: std::sync::Mutex<[u8; 200]> = std::sync::Mutex::new([0; 200]);
        let text = aff_part_aux_text(newline, disk, partition);
        let mut guard = MSG.lock().unwrap();
        for b in guard.iter_mut() {
            *b = 0;
        }
        let bytes = text.as_bytes();
        let n = bytes.len().min(198);
        guard[..n].copy_from_slice(&bytes[..n]);
        guard.as_ptr() as *const c_char
    }
}
/// `aff_part_buffer` (`src/intrf.c`).
/// # Safety (C ABI): disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aff_part_buffer_impl(
    newline: c_uint,
    disk: *const Disk,
    partition: *const Partition,
) {
    // SAFETY: contrato C (screen_buffer_add("%s\n", msg)).
    unsafe {
        let msg = aff_part_aux_text(newline, disk, partition);
        let text = format!("{}\n", msg);
        let bytes = text.as_bytes();
        let mut guard = SCREEN.lock().unwrap();
        if guard.is_empty() {
            guard.push(String::new());
        }
        let mut start = 0usize;
        loop {
            let line_idx = guard.len() - 1;
            if line_idx >= port::MAX_LINES {
                break;
            }
            let cur_len = guard[line_idx].len();
            let room = port::BUFFER_LINE_LENGTH.saturating_sub(cur_len);
            let (seg_end, has_nl) = match bytes[start..].iter().position(|&c| c == b'\n') {
                Some(off) => (start + off, true),
                None => (bytes.len(), false),
            };
            let take = (seg_end - start).min(room);
            let piece = String::from_utf8_lossy(&bytes[start..start + take]).into_owned();
            guard[line_idx].push_str(&piece);
            if has_nl {
                guard.push(String::new());
                start = seg_end + 1;
                if start >= bytes.len() {
                    break;
                }
            } else {
                break;
            }
        }
    }
}
/// `atouint64` (`src/intrf.c`).
/// # Safety (C ABI): nptr valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn atouint64_impl(nptr: *const c_char) -> u64 {
    // SAFETY: contrato C.
    unsafe {
        let bytes = cstr_bytes(nptr);
        port::atouint64(&bytes)
    }
}
/// `ask_number_cli` (`src/intrf.c`).
/// # Safety (C ABI): current_cmd valido; fmt variadico coherente.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ask_number_cli_impl(
    current_cmd: *mut *mut c_char,
    val_cur: u64,
    val_min: u64,
    val_max: u64,
    fmt: *const c_char,
    ap: VaList,
) -> u64 {
    // SAFETY: contrato C.
    unsafe {
        if !(*current_cmd).is_null() {
            skip_comma_in_command(current_cmd);
            let tmp_val = get_int_from_command(current_cmd);
            if val_min == val_max || (tmp_val >= val_min && tmp_val <= val_max) {
                return tmp_val;
            } else {
                let ap_copy = va_copy24(ap);
                let res = vsnprintf_to_string(fmt, &ap_copy);
                let cs = std::ffi::CString::new(res).unwrap_or_default();
                log_error(128, c"%s".as_ptr(), cs.as_ptr());
                if val_min != val_max {
                    log_error(128, c"(%llu-%llu) :".as_ptr(), val_min, val_max);
                }
                log_error(128, c"Invalid value\n".as_ptr());
            }
        }
        val_cur
    }
}
/// `log_CHS_from_LBA` (`src/intrf.c`).
/// # Safety (C ABI): disk valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn log_CHS_from_LBA_impl(disk: *const Disk, pos_lba: u64) {
    // SAFETY: contrato C.
    unsafe {
        let sph = u64::from((disk as *const u8).add(DISK_GEOM + GEOM_SPH).cast::<u32>().read_unaligned());
        let sector = (pos_lba % sph) + 1;
        let tmp = pos_lba / sph;
        let heads = u64::from((disk as *const u8).add(DISK_GEOM + GEOM_HEADS).cast::<u32>().read_unaligned());
        let cylinder = tmp / heads;
        let head = tmp % heads;
        log_info(8, c"%lu/%lu/%lu".as_ptr(), cylinder, head, sector);
    }
}

/// Wrapper variadico C para screen_buffer_add (el impl usa va_list crudo).
/// # Safety (C ABI): ver screen_buffer_add_impl.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn screen_buffer_add_wrap(fmt: *const c_char, ap: VaList) -> c_int {
    // SAFETY: contrato C.
    unsafe { screen_buffer_add_impl(fmt, ap) }
}
/// Wrapper variadico C para ask_number_cli.
/// # Safety (C ABI): ver ask_number_cli_impl.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ask_number_cli_wrap(
    current_cmd: *mut *mut c_char,
    val_cur: u64,
    val_min: u64,
    val_max: u64,
    fmt: *const c_char,
    ap: VaList,
) -> u64 {
    // SAFETY: contrato C.
    unsafe { ask_number_cli_impl(current_cmd, val_cur, val_min, val_max, fmt, ap) }
}

// Getters para el harness shadow.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_screen_buffer_add() -> unsafe extern "C" fn(*const c_char, *const c_void) -> c_int {
    screen_buffer_add_wrap
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_screen_buffer_reset() -> unsafe extern "C" fn() {
    screen_buffer_reset_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_screen_buffer_to_log() -> unsafe extern "C" fn() {
    screen_buffer_to_log_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_get_partition_status() -> unsafe extern "C" fn(*const Partition) -> c_char {
    get_partition_status_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_aff_part_aux() -> unsafe extern "C" fn(c_uint, *const Disk, *const Partition) -> *const c_char {
    aff_part_aux_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_aff_part_buffer() -> unsafe extern "C" fn(c_uint, *const Disk, *const Partition) {
    aff_part_buffer_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_atouint64() -> unsafe extern "C" fn(*const c_char) -> u64 {
    atouint64_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_ask_number_cli() -> unsafe extern "C" fn(*mut *mut c_char, u64, u64, u64, *const c_char, *const c_void) -> u64 {
    ask_number_cli_wrap
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_log_CHS_from_LBA() -> unsafe extern "C" fn(*const Disk, u64) {
    log_CHS_from_LBA_impl
}
