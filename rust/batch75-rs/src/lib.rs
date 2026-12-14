//! C ABI de `src/file_mpg.c`, `src/file_riff.c` y `src/file_pdf.c`,
//! escrita a mano (mismo patron que `batch74-rs`: el bridge dejo
//! las unidades keep-in-C por ownership del callback
//! `header_check` y de `file_recovery_t`). Todo el `unsafe` vive
//! en este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `mpg`: CUATRO checks; guarda de recovery viejo MPG con
//!   header_ignored (sin chequeo de retorno, como el C).
//! - `riff`: extension dinamica por FourCC; avi con arbol
//!   LIST recursivo sobre el handle.
//! - `pdf`: isprint@6; ai si `<</Illustrator ` en el buffer;
//!   linearized con calc; rename/date transliterados.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

/// `file_stat_t` opaco (solo se pasa a `register_header_check`).
pub type FileStat = c_void;
/// `file_recovery_t` opaco (se leen/escriben campos por offset).
pub type FileRecovery = c_void;

/// Firma del callback C de `header_check`.
pub type HeaderCheckFn = unsafe extern "C" fn(
    *const u8,
    c_uint,
    c_uint,
    *const FileRecovery,
    *mut FileRecovery,
) -> c_int;
/// Firma de `data_check` (`data_check_t (*)(...)` en C).
pub type DataCheckFn = unsafe extern "C" fn(*const u8, c_uint, *mut FileRecovery) -> c_int;
/// Firma de `file_check` (`void (*)(file_recovery_t*)` en C).
pub type FileCheckFn = unsafe extern "C" fn(*mut FileRecovery);

/// `DC_CONTINUE`/`DC_STOP` (`src/filegen.h:45`).
const DC_CONTINUE: c_int = 1;
const DC_STOP: c_int = 2;

unsafe extern "C" {
    fn register_header_check(
        offset: c_uint,
        value: *const c_void,
        length: c_uint,
        header_check: HeaderCheckFn,
        file_stat: *mut FileStat,
    );
    fn reset_file_recovery(file_recovery: *mut FileRecovery);
    fn data_check_size(buffer: *const u8, buffer_size: c_uint, rec: *mut FileRecovery) -> c_int;
    fn file_check_size(rec: *mut FileRecovery);
    fn file_check_size_max(rec: *mut FileRecovery);
    fn file_check_size_min(rec: *mut FileRecovery);
    fn file_search_footer(
        rec: *mut FileRecovery,
        footer: *const c_void,
        footer_length: c_uint,
        extra_length: c_uint,
    );
    fn file_allow_nl(rec: *mut FileRecovery, nl_mode: c_uint);
    fn header_ignored(rec: *mut FileRecovery);
    fn file_rename(
        rec: *mut FileRecovery,
        buffer: *const c_char,
        buffer_size: c_int,
        offset: c_int,
        new_ext: *const c_char,
        force_ext: c_int,
    ) -> c_int;
    fn get_time_from_YYYY_MM_DD_HH_MM_SS(date_asc: *const u8) -> i64;
    fn malloc(size: usize) -> *mut c_void;
    fn free(ptr: *mut c_void);
    #[link_name = "fopen"]
    fn libc_fopen(path: *const c_char, mode: *const c_char) -> *mut c_void;
    #[link_name = "fclose"]
    fn libc_fclose(stream: *mut c_void) -> c_int;
    #[link_name = "fseek"]
    fn libc_fseek(stream: *mut c_void, offset: std::ffi::c_long, whence: c_int) -> c_int;
    #[link_name = "fread"]
    fn libc_fread(ptr: *mut c_void, size: usize, nmemb: usize, stream: *mut c_void) -> usize;
    #[link_name = "ftello"]
    fn libc_ftello(stream: *mut c_void) -> i64;
    fn file_rsearch(
        handle: *mut c_void,
        offset: u64,
        footer: *const c_void,
        footer_length: c_uint,
    ) -> u64;
    fn my_fseek(stream: *mut c_void, offset: i64, whence: c_int) -> c_int;
}

/// Layout C de `struct file_hint_struct` (`src/filegen.h:51`, 40 bytes).
#[repr(C)]
pub struct FileHint {
    pub extension: *const c_char,
    pub description: *const c_char,
    pub max_filesize: u64,
    pub recover: c_int,
    pub enable_by_default: c_uint,
    pub register_header_check: Option<unsafe extern "C" fn(*mut FileStat)>,
}

const REC_FILENAME: usize = 0;
const REC_HANDLE: usize = 2096;
const REC_FILE_STAT: usize = 2088;
const REC_TIME: usize = 2104;
const REC_FILE_SIZE: usize = 2112;
const REC_EXTENSION: usize = 2120;
const REC_CALC: usize = 2160;
const REC_DATA_CHECK: usize = 2168;
const REC_FILE_CHECK: usize = 2176;
const REC_BLOCKSIZE: usize = 2204;
const FSTAT_HINT: usize = 8;

// SAFETY: `FileHint` solo se usa en los estaticos `file_hint_*` (const
// en C, nunca escritos tras la inicializacion estatica); los punteros
// apuntan a literales inmutables. Compartirlos entre hilos es seguro.
unsafe impl Sync for FileHint {}

/// reset + extension, como en C.
///
/// # Safety (C ABI)
/// `rec` valido (2216 bytes) segun contrato.
unsafe fn reset_and_ext(rec: *mut FileRecovery, ext: *const c_char) {
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(rec);
        std::ptr::write_unaligned(
            (rec as *mut u8).add(REC_EXTENSION) as *mut *const c_char,
            ext,
        );
    }
}

/// Genera estatico + getters harness para un formato dado check/registro.
macro_rules! define_hint {
    ($impl_check:ident, $impl_reg:ident,
     $hint_name:ident, $shadow_name:ident,
     $getter_check:ident, $getter_reg:ident,
     $ext_c:expr, $desc_c:expr, $hint:expr) => {
        #[cfg(not(feature = "shadow"))]
        #[unsafe(no_mangle)]
        pub static $hint_name: FileHint = FileHint {
            extension: $ext_c.as_ptr(),
            description: $desc_c.as_ptr(),
            max_filesize: $hint.max_filesize,
            recover: $hint.recover,
            enable_by_default: $hint.enable_by_default,
            register_header_check: Some($impl_reg),
        };

        #[cfg(feature = "shadow")]
        #[unsafe(no_mangle)]
        pub static $shadow_name: FileHint = FileHint {
            extension: $ext_c.as_ptr(),
            description: $desc_c.as_ptr(),
            max_filesize: $hint.max_filesize,
            recover: $hint.recover,
            enable_by_default: $hint.enable_by_default,
            register_header_check: Some($impl_reg),
        };

        /// Getter harness del puntero `header_check_*`.
        #[unsafe(no_mangle)]
        pub extern "C" fn $getter_check() -> HeaderCheckFn {
            $impl_check
        }

        /// Getter harness del registro.
        #[unsafe(no_mangle)]
        pub extern "C" fn $getter_reg(f: *mut FileStat) {
            // SAFETY: contrato C.
            unsafe { $impl_reg(f) };
        }
    };
}

/// Direccion del propio hint mpg segun la feature (para la guarda).
#[cfg(feature = "shadow")]
fn mpg_hint_addr() -> *const u8 {
    std::ptr::addr_of!(rust_anything_file_hint_mpg_obj) as *const u8
}
#[cfg(not(feature = "shadow"))]
fn mpg_hint_addr() -> *const u8 {
    std::ptr::addr_of!(file_hint_mpg) as *const u8
}

/// Guarda MPG comun: viejo con file_stat MPG y file_check!=NULL
/// -> header_ignored (sin retorno usado, como el C) y rechaza.
/// # Safety (C ABI): `file_recovery` valido si no nulo.
unsafe fn mpg_guard(
    file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> bool {
    // SAFETY: contrato C.
    unsafe {
        if file_recovery.is_null() {
            return false;
        }
        let base_old = file_recovery as *const u8;
        let fstat = (base_old.add(REC_FILE_STAT) as *const *const u8).read_unaligned();
        if fstat.is_null() {
            return false;
        }
        let hint = (fstat.add(FSTAT_HINT) as *const *const u8).read_unaligned();
        let fc = (base_old.add(REC_FILE_CHECK) as *const usize).read_unaligned();
        if fc != 0 && hint == mpg_hint_addr() {
            header_ignored(file_recovery_new);
            return true;
        }
        false
    }
}

// ---------------------------------------------------------------------------
// mpg
// ---------------------------------------------------------------------------

/// `header_mpg_found` (`src/file_mpg.c:184`).
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes).
unsafe fn header_mpg_found(rec: *mut FileRecovery) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(rec, c"mpg".as_ptr());
        let base = rec as *mut u8;
        let blocksize = (base.add(REC_BLOCKSIZE) as *const c_uint).read_unaligned();
        if blocksize >= 14 {
            std::ptr::write_unaligned(
                base.add(REC_DATA_CHECK) as *mut DataCheckFn,
                data_check_mpg_impl,
            );
            std::ptr::write_unaligned(
                base.add(REC_FILE_CHECK) as *mut FileCheckFn,
                file_check_size,
            );
        }
    }
    1
}

/// `data_check_mpg` (`src/file_mpg.c:153`).
///
/// # Safety (C ABI)
/// `buffer` legible con `buffer_size` bytes y `rec` valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn data_check_mpg_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        let mut calc = (base.add(REC_CALC) as *const u64).read_unaligned();
        let file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let half = u64::from(buffer_size / 2);
        let slice = std::slice::from_raw_parts(buffer, buffer_size as usize);
        while calc + half >= file_size && calc + 14 < file_size + half {
            let i = (calc + half - file_size) as usize;
            let ret = port::calculate_packet_size(&slice[i..]);
            if ret == 0 {
                std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                return DC_STOP;
            }
            calc += u64::from(ret);
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
    }
    DC_CONTINUE
}

/// `header_check_mpg_Pack` (`src/file_mpg.c:229`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 13 bytes legibles, `file_recovery`
/// valido (su file_stat/file_check se leen) y
/// `file_recovery_new` valido.
pub unsafe extern "C" fn header_check_mpg_pack_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza (salvo header_ignored).
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    if !port::mpg_valid_packet_size(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        let scr0_mpeg1 = slice.len() >= 13
            && (slice[4] & 0xF1) == 0x21
            && (slice[6] & 1) == 1
            && (slice[8] & 1) == 1
            && (slice[9] & 0x80) == 0x80
            && (slice[11] & 1) == 1;
        if scr0_mpeg1 {
            if slice[5] == 0 && slice[6] == 1 && slice[7] == 0 && slice[8] == 1 {
                return header_mpg_found(file_recovery_new);
            }
            if mpg_guard(file_recovery, file_recovery_new) {
                return 0;
            }
            return header_mpg_found(file_recovery_new);
        }
        let scr0_mpeg2 = slice.len() >= 13
            && (slice[4] & 0xc4) == 0x44
            && (slice[6] & 4) == 4
            && (slice[8] & 4) == 4
            && (slice[9] & 1) == 1
            && (slice[12] & 3) == 3;
        if scr0_mpeg2 {
            if slice[4] == 0x44 && slice[5] == 0 && slice[6] == 4 && slice[7] == 0
                && (slice[8] & 0xfc) == 4
            {
                return header_mpg_found(file_recovery_new);
            }
            if mpg_guard(file_recovery, file_recovery_new) {
                return 0;
            }
            return header_mpg_found(file_recovery_new);
        }
    }
    0
}

/// `header_check_mpg_System` (`src/file_mpg.c:297`).
///
/// # Safety (C ABI) como header_check_mpg_Pack (buffer>=12).
pub unsafe extern "C" fn header_check_mpg_system_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza (salvo header_ignored).
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    if slice.len() >= 12
        && (slice[6] & 0x80) == 0x80
        && (slice[8] & 0x01) == 0x01
        && slice[11] == 0xff
    {
        if !port::mpg_valid_packet_size(slice) {
            return 0;
        }
        // SAFETY: contrato C.
        unsafe {
            if mpg_guard(file_recovery, file_recovery_new) {
                return 0;
            }
        }
        // SAFETY: contrato C.
        unsafe { return header_mpg_found(file_recovery_new) };
    }
    0
}

/// `header_check_mpg_Sequence` (`src/file_mpg.c:341`).
///
/// # Safety (C ABI) como header_check_mpg_Pack (buffer>=11).
pub unsafe extern "C" fn header_check_mpg_sequence_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza (salvo header_ignored).
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let ok = slice.len() >= 11
        && ((slice[4] << 4) + (slice[5] >> 4)) > 0
        && ((u16::from(slice[5] & 0x0f) << 8) + u16::from(slice[6])) > 0
        && (slice[7] >> 4) != 0
        && (slice[7] >> 4) != 15
        && (slice[7] & 0x0f) != 0
        && (slice[7] & 0x0f) != 15
        && (slice[8] != 0 || slice[9] != 0 || (slice[10] & 0xc0) != 0)
        && (slice[10] & 0x20) == 0x20;
    if !ok {
        return 0;
    }
    if !port::mpg_valid_packet_size(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        if mpg_guard(file_recovery, file_recovery_new) {
            return 0;
        }
    }
    // SAFETY: contrato C.
    unsafe { header_mpg_found(file_recovery_new) }
}

/// `header_check_mpg4_ElemVideo` (`src/file_mpg.c:378`).
///
/// # Safety (C ABI) como header_check_mpg_Pack (buffer>=6).
pub unsafe extern "C" fn header_check_mpg4_elem_video_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza (salvo header_ignored).
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let ok = slice.len() >= 6
        && (slice[4] & 0xf0) == 0x80
        && matches!((slice[4] >> 3) & 0x0f, 1 | 2)
        && (slice[4] & 0x7) != 0
        && (slice[5] >> 4) != 0
        && (slice[5] >> 4) != 0x0f;
    if !ok {
        return 0;
    }
    if !port::mpg_valid_packet_size(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        if mpg_guard(file_recovery, file_recovery_new) {
            return 0;
        }
    }
    // SAFETY: contrato C.
    unsafe { header_mpg_found(file_recovery_new) }
}

/// `register_header_check_mpg` (`src/file_mpg.c:405`): 4 firmas.
pub unsafe extern "C" fn register_header_check_mpg_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        let b3: [u8; 4] = [0x00, 0x00, 0x01, 0xB3];
        let b5: [u8; 4] = [0x00, 0x00, 0x01, 0xB5];
        let ba: [u8; 4] = [0x00, 0x00, 0x01, 0xBA];
        let bb: [u8; 4] = [0x00, 0x00, 0x01, 0xBB];
        register_header_check(0, b3.as_ptr().cast::<c_void>(), 4, header_check_mpg_sequence_impl, file_stat);
        register_header_check(0, b5.as_ptr().cast::<c_void>(), 4, header_check_mpg4_elem_video_impl, file_stat);
        register_header_check(0, ba.as_ptr().cast::<c_void>(), 4, header_check_mpg_pack_impl, file_stat);
        register_header_check(0, bb.as_ptr().cast::<c_void>(), 4, header_check_mpg_system_impl, file_stat);
    }
}

define_hint!(
    header_check_mpg_pack_impl, register_header_check_mpg_impl,
    file_hint_mpg, rust_anything_file_hint_mpg_obj,
    rust_anything_header_check_mpg_pack, rust_anything_register_header_check_mpg,
    c"mpg", c"Moving Picture Experts Group video", port::HINT_MPG
);

/// Getter harness de `header_check_mpg_Sequence`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_mpg_sequence() -> HeaderCheckFn {
    header_check_mpg_sequence_impl
}

/// Getter harness de `header_check_mpg_System`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_mpg_system() -> HeaderCheckFn {
    header_check_mpg_system_impl
}

/// Getter harness de `header_check_mpg4_ElemVideo`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_mpg_elemvideo() -> HeaderCheckFn {
    header_check_mpg4_elem_video_impl
}

// ---------------------------------------------------------------------------
// riff (+ file_check_avi / check_riff_list transliterados)
// ---------------------------------------------------------------------------

/// `check_riff_list` (`src/file_riff.c:117`): recursivo depth<=5.
///
/// # Safety (C ABI)
/// `rec` valido con `handle` FILE* abierto posicionable.
unsafe fn check_riff_list_impl(
    base: *mut u8,
    handle: *mut c_void,
    depth: u32,
    start: u64,
    end: u64,
) {
    if depth > 5 {
        return;
    }
    // SAFETY: contrato C.
    unsafe {
        let mut file_size = start;
        while file_size < end {
            let mut buf = [0u8; 12];
            if libc_fseek(handle, file_size as std::ffi::c_long, 0) != 0
                || libc_fread(buf.as_mut_ptr().cast::<c_void>(), 12, 1, handle) != 1
            {
                std::ptr::write_unaligned(base.add(REC_OFFSET_ERROR_PLACEHOLDER) as *mut u64, file_size);
                return;
            }
            let dw_size = u32::from_le_bytes([buf[4], buf[5], buf[6], buf[7]]) as u64;
            let next_fs = file_size + 8 + dw_size;
            if next_fs > end {
                std::ptr::write_unaligned(base.add(REC_OFFSET_ERROR_PLACEHOLDER) as *mut u64, file_size);
                return;
            }
            if &buf[0..4] == b"LIST" {
                check_riff_list_impl(base, handle, depth + 1, file_size + 12, next_fs);
            }
            file_size = (next_fs + 1) & !1u64;
        }
    }
}

const REC_OFFSET_ERROR_PLACEHOLDER: usize = 2144;
const REC_OFFSET_OK_PLACEHOLDER: usize = 2136;

/// `file_check_avi` (`src/file_riff.c:190`).
///
/// # Safety (C ABI)
/// `rec` valido con `handle` FILE* abierto posicionable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_check_avi_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, 0);
        std::ptr::write_unaligned(base.add(REC_OFFSET_ERROR_PLACEHOLDER) as *mut u64, 0);
        std::ptr::write_unaligned(base.add(REC_OFFSET_OK_PLACEHOLDER) as *mut u64, 0);
        let calc_total = (base.add(REC_CALC) as *const u64).read_unaligned();
        let handle = (base.add(REC_HANDLE) as *const *mut c_void).read_unaligned();
        if handle.is_null() {
            return;
        }
        let mut file_size: u64 = 0;
        let mut cur: u64 = 0;
        std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, file_size);
        while file_size < calc_total {
            let mut buffer = [0u8; 12];
            if libc_fseek(handle, cur as std::ffi::c_long, 0) != 0
                || libc_fread(buffer.as_mut_ptr().cast::<c_void>(), 12, 1, handle) != 1
            {
                std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, 0);
                return;
            }
            if &buffer[0..4] != b"RIFF" {
                std::ptr::write_unaligned(base.add(REC_OFFSET_ERROR_PLACEHOLDER) as *mut u64, cur);
                return;
            }
            let dw_size = u32::from_le_bytes([buffer[4], buffer[5], buffer[6], buffer[7]]) as u64;
            let calculated = cur + 8 + dw_size;
            if calculated > port::PHOTOREC_MAX_FILE_SIZE {
                std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, 0);
                return;
            }
            check_riff_list_impl(base, handle, 1, cur + 12, calculated);
            let oe = (base.add(REC_OFFSET_ERROR_PLACEHOLDER) as *const u64).read_unaligned();
            if oe > 0 {
                std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, 0);
                return;
            }
            file_size = calculated;
            cur = calculated;
            std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, file_size);
        }
    }
}

/// `data_check_avi` (`src/file_riff.c:253`).
///
/// # Safety (C ABI)
/// `buffer` legible con `buffer_size` bytes y `rec` valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn data_check_avi_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        let mut calc = (base.add(REC_CALC) as *const u64).read_unaligned();
        let file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let half = u64::from(buffer_size / 2);
        let slice = std::slice::from_raw_parts(buffer, buffer_size as usize);
        while calc + half >= file_size && calc + 12 <= file_size + half {
            let i = (calc + half - file_size) as usize;
            if slice.get(i..i + 4) == Some(&b"RIFF"[..])
                && slice.get(i + 8..i + 12) == Some(&b"AVIX"[..])
            {
                let dw = u32::from_le_bytes([slice[i + 4], slice[i + 5], slice[i + 6], slice[i + 7]]);
                calc += 8 + u64::from(dw);
            } else {
                std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                return DC_STOP;
            }
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
    }
    DC_CONTINUE
}

/// `data_check_avi_stream` (`src/file_riff.c:275`, exportado en C).
///
/// # Safety (C ABI) como data_check_avi.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn data_check_avi_stream_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        let mut calc = (base.add(REC_CALC) as *const u64).read_unaligned();
        let file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let half = u64::from(buffer_size / 2);
        let slice = std::slice::from_raw_parts(buffer, buffer_size as usize);
        while calc + half >= file_size && calc + 8 <= file_size + half {
            let i = (calc + half - file_size) as usize;
            if slice.get(i + 2) != Some(&b'd') || slice.get(i + 3) != Some(&b'b') {
                std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                return DC_STOP;
            }
            let dw = u32::from_le_bytes([slice[i + 4], slice[i + 5], slice[i + 6], slice[i + 7]]);
            calc += 8 + u64::from(dw);
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
    }
    DC_CONTINUE
}

/// `header_check_riff_avi` (`src/file_riff.c:334`): variante
/// pass-through del `rec` ya reseteado por el llamante.
///
/// # Safety (C ABI)
/// `rec` valido (sin reset aqui, como el C tras su reset).
unsafe fn riff_avi_finish(
    rec: *mut FileRecovery,
    buffer: *const u8,
    buffer_size: c_uint,
    size: u64,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        std::ptr::write_unaligned(
            base.add(REC_EXTENSION) as *mut *const c_char,
            b"avi\0".as_ptr() as *const c_char,
        );
        let slice = std::slice::from_raw_parts(buffer, buffer_size as usize);
        let is_stream = size >= 12
            && (size as usize) <= buffer_size.saturating_sub(4) as usize
            && slice.get(size as usize - 12..size as usize) == Some(&b"LIST\x04\x00\x00\x00movi"[..])
            && slice.get(size as usize + 2) == Some(&b'd')
            && slice.get(size as usize + 3) == Some(&b'b');
        if is_stream {
            let blocksize = (base.add(REC_BLOCKSIZE) as *const c_uint).read_unaligned();
            if blocksize < 8 {
                return 1;
            }
            std::ptr::write_unaligned(
                base.add(REC_DATA_CHECK) as *mut DataCheckFn,
                data_check_avi_stream_impl,
            );
            std::ptr::write_unaligned(
                base.add(REC_FILE_CHECK) as *mut FileCheckFn,
                file_check_size_max,
            );
        } else {
            let blocksize = (base.add(REC_BLOCKSIZE) as *const c_uint).read_unaligned();
            if blocksize < 12 {
                return 1;
            }
            std::ptr::write_unaligned(
                base.add(REC_DATA_CHECK) as *mut DataCheckFn,
                data_check_avi_impl,
            );
            std::ptr::write_unaligned(
                base.add(REC_FILE_CHECK) as *mut FileCheckFn,
                file_check_avi_impl,
            );
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, size);
    }
    1
}

/// `header_check_riff_various` (`src/file_riff.c:398`).
///
/// # Safety (C ABI) como header_check_riff.
unsafe fn riff_various_finish(
    rec: *mut FileRecovery,
    fourcc: &[u8],
    size: u64,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(rec);
        let base = rec as *mut u8;
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, size);
        std::ptr::write_unaligned(base.add(REC_FILE_CHECK) as *mut FileCheckFn, file_check_size);
        std::ptr::write_unaligned(base.add(REC_DATA_CHECK) as *mut DataCheckFn, data_check_size);
        let ext = port::riff_extension(fourcc);
        let ext_c: &[u8] = match ext {
            "cda" => b"cda\0",
            "cdr" => b"cdr\0",
            "wav" => b"wav\0",
            "mid" => b"mid\0",
            "idf" => b"idf\0",
            "agn" => b"agn\0",
            "mdl" => b"mdl\0",
            "qcp" => b"qcp\0",
            "webp" => b"webp\0",
            _ => b"avi\0",
        };
        std::ptr::write_unaligned(
            base.add(REC_EXTENSION) as *mut *const c_char,
            ext_c.as_ptr() as *const c_char,
        );
    }
    1
}

/// `header_check_riff` (`src/file_riff.c:442`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 12 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_riff_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(12)) };
    let fourcc_ok = slice.get(8).is_some_and(|b| b.is_ascii_uppercase())
        && slice.get(9).is_some_and(|b| b.is_ascii_uppercase())
        && slice.get(10).is_some_and(|b| b.is_ascii_uppercase())
        && slice
            .get(11)
            .is_some_and(|b| b.is_ascii_uppercase() || *b == b' ' || b.is_ascii_digit());
    if !fourcc_ok {
        return 0;
    }
    let full = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let raw_size = u32::from_le_bytes([full[4], full[5], full[6], full[7]]) as u64;
    // SAFETY: contrato C.
    unsafe {
        if &full[8..12] == b"NUND" {
            reset_and_ext(file_recovery_new, b"cpr\0".as_ptr() as *const c_char);
            let base = file_recovery_new as *mut u8;
            std::ptr::write_unaligned(base.add(REC_FILE_CHECK) as *mut FileCheckFn, file_check_size);
            std::ptr::write_unaligned(base.add(REC_DATA_CHECK) as *mut DataCheckFn, data_check_size);
            let calc = ((full[4] as u64) << 24)
                + ((full[5] as u64) << 16)
                + ((full[6] as u64) << 8)
                + full[7] as u64
                + 12;
            std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
            return 1;
        }
        if &full[8..12] == b"ACON" {
            if raw_size < 12 {
                return 0;
            }
            reset_file_recovery(file_recovery_new);
            let base = file_recovery_new as *mut u8;
            std::ptr::write_unaligned(base.add(REC_FILE_CHECK) as *mut FileCheckFn, file_check_size);
            std::ptr::write_unaligned(base.add(REC_DATA_CHECK) as *mut DataCheckFn, data_check_size);
            std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, raw_size);
            std::ptr::write_unaligned(
                base.add(REC_EXTENSION) as *mut *const c_char,
                b"ani\0".as_ptr() as *const c_char,
            );
            return 1;
        }
        let size = raw_size + 8;
        if &full[8..12] == b"AVI " {
            reset_file_recovery(file_recovery_new);
            return riff_avi_finish(file_recovery_new, buffer, buffer_size, size);
        }
        if size < 12 {
            return 0;
        }
        riff_various_finish(file_recovery_new, &full[8..12], size)
    }
}

/// `header_check_rifx` (`src/file_riff.c:505`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 12 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_rifx_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(12)) };
    if slice.get(8..12) != Some(&b"Egg!"[..]) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, b"aep\0".as_ptr() as *const c_char);
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_size_min,
        );
        let calc = (slice[7] as u64)
            + ((slice[6] as u64) << 8)
            + ((slice[5] as u64) << 16)
            + ((slice[4] as u64) << 24)
            + 8;
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
    }
    1
}

/// `register_header_check_riff` (`src/file_riff.c:521`): 2 firmas.
pub unsafe extern "C" fn register_header_check_riff_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            b"RIFF".as_ptr().cast::<c_void>(),
            4,
            header_check_riff_impl,
            file_stat,
        );
        register_header_check(
            0,
            b"RIFX".as_ptr().cast::<c_void>(),
            4,
            header_check_rifx_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_riff_impl, register_header_check_riff_impl,
    file_hint_riff, rust_anything_file_hint_riff_obj,
    rust_anything_header_check_riff, rust_anything_register_header_check_riff,
    c"riff", c"RIFF audio/video: wav, cdr, avi", port::HINT_RIFF
);

/// Getter harness de `header_check_rifx`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_rifx() -> HeaderCheckFn {
    header_check_rifx_impl
}

/// Getter harness de `data_check_avi`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_avi() -> DataCheckFn {
    data_check_avi_impl
}

/// Getter harness de `data_check_avi_stream`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_avi_stream() -> DataCheckFn {
    data_check_avi_stream_impl
}

/// Getter harness de `file_check_avi`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_avi() -> FileCheckFn {
    file_check_avi_impl
}

// ---------------------------------------------------------------------------
// pdf (+ file_rename_pdf / file_check_pdf* / file_date_pdf transliterados)
// ---------------------------------------------------------------------------

/// `file_rename_pdf` (`src/file_pdf.c:93`).
///
/// # Safety (C ABI)
/// `rec` valido con `filename` NUL-terminated, como en C.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_rename_pdf_impl(rec: *mut FileRecovery) {
    const PATTERN: [u8; 6] = [b'/', b'T', b'i', b't', b'l', b'e'];
    const UTF16_ESC: &[u8] = b"\\376\\377";
    const UTF16_BOM: [u8; 3] = [0xfe, 0xff, 0x00];
    // SAFETY: contrato C.
    unsafe {
        let name_ptr = (rec as *const u8).add(REC_FILENAME) as *const c_char;
        let handle = libc_fopen(name_ptr, b"rb\0".as_ptr() as *const c_char);
        if handle.is_null() {
            return;
        }
        if my_fseek(handle, 0, 2) < 0 {
            libc_fclose(handle);
            return;
        }
        let mut offset = libc_ftello(handle);
        if offset <= 0 {
            libc_fclose(handle);
            return;
        }
        if (offset as u64) > port::PHOTOREC_MAX_FILE_SIZE {
            offset = port::PHOTOREC_MAX_FILE_SIZE as i64;
        }
        let tmp = file_rsearch(
            handle,
            offset as u64,
            PATTERN.as_ptr().cast::<c_void>(),
            PATTERN.len() as c_uint,
        );
        if tmp == 0 || tmp > port::PHOTOREC_MAX_FILE_SIZE {
            libc_fclose(handle);
            return;
        }
        offset = (tmp + PATTERN.len() as u64) as i64;
        if my_fseek(handle, offset, 0) < 0 {
            libc_fclose(handle);
            return;
        }
        let buffer_ptr = malloc(512);
        if buffer_ptr.is_null() {
            libc_fclose(handle);
            return;
        }
        let bsize = libc_fread(buffer_ptr, 1, 512, handle);
        libc_fclose(handle);
        if bsize <= 2 {
            free(buffer_ptr);
            return;
        }
        let buffer = std::slice::from_raw_parts_mut(buffer_ptr as *mut u8, bsize);
        // skip spaces
        let mut i = 0usize;
        while i < bsize && buffer[i] == b' ' {
            i += 1;
        }
        if i + 2 >= bsize {
            free(buffer_ptr);
            return;
        }
        if buffer[i] == b'<' {
            buffer[i] = b'(';
            let mut s = i + 1;
            let mut j = i + 1;
            while s + 1 < bsize
                && port::pdf_is_hexa(buffer[s])
                && port::pdf_is_hexa(buffer[s + 1])
            {
                buffer[j] = ((port::pdf_hex(buffer[s]) << 4) | port::pdf_hex(buffer[s + 1])) as u8;
                s += 2;
                j += 1;
            }
            buffer[j] = b')';
        }
        let mut l = 0usize;
        let mut title = vec![0u8; 512];
        if buffer[i] == b'(' {
            i += 1;
            if i + 8 < bsize && &buffer[i..i + 8] == UTF16_ESC {
                i += 8;
                while i < bsize {
                    if buffer[i] == b')' {
                        break;
                    }
                    if i + 4 < bsize
                        && buffer[i] == b'\\'
                        && buffer[i + 1].is_ascii_digit()
                        && buffer[i + 2].is_ascii_digit()
                        && buffer[i + 3].is_ascii_digit()
                    {
                        i += 4;
                    } else {
                        title[l] = buffer[i];
                        l += 1;
                        i += 1;
                    }
                }
            } else if i + 3 < bsize && &buffer[i..i + 3] == &UTF16_BOM[..] {
                i += 2;
                while i + 1 < bsize {
                    if buffer[i] == b')' {
                        break;
                    }
                    title[l] = buffer[i + 1];
                    l += 1;
                    i += 2;
                }
            } else {
                while i < bsize && buffer[i] != b')' {
                    title[l] = buffer[i];
                    l += 1;
                    i += 1;
                }
            }
        } else {
            free(buffer_ptr);
            return;
        }
        if l > 4 && (&title[l - 4..l] == b".doc" || &title[l - 4..l] == b".xls") {
            l -= 4;
        } else if l > 5 && (&title[l - 5..l] == b".docx" || &title[l - 5..l] == b".xlsx") {
            l -= 5;
        }
        file_rename(
            rec,
            title.as_ptr() as *const c_char,
            l as c_int,
            0,
            std::ptr::null(),
            1,
        );
        free(buffer_ptr);
    }
}

/// `file_date_pdf_aux` (`src/file_pdf.c:274`).
///
/// # Safety (C ABI)
/// `rec` valido con `handle` FILE* posicionable.
unsafe fn file_date_pdf_aux_impl(rec: *mut FileRecovery, offset: u64) {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        let handle = (base.add(REC_HANDLE) as *const *mut c_void).read_unaligned();
        if handle.is_null() {
            return;
        }
        let mut buffer_time = [0u8; 22];
        if my_fseek(handle, offset as i64, 0) >= 0
            && libc_fread(buffer_time.as_mut_ptr().cast::<c_void>(), 1, 22, handle) == 22
        {
            if buffer_time[0] == b'=' && (buffer_time[1] == b'\'' || buffer_time[1] == b'"') {
                let t = get_time_from_YYYY_MM_DD_HH_MM_SS(buffer_time.as_ptr().add(2));
                std::ptr::write_unaligned(base.add(REC_TIME) as *mut i64, t);
            } else if buffer_time[0] == b'>' {
                let t = get_time_from_YYYY_MM_DD_HH_MM_SS(buffer_time.as_ptr().add(1));
                std::ptr::write_unaligned(base.add(REC_TIME) as *mut i64, t);
            }
        }
    }
}

/// `file_date_pdf` (`src/file_pdf.c:304`).
///
/// # Safety (C ABI)
/// `rec` valido con `handle` FILE* posicionable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_date_pdf_impl(rec: *mut FileRecovery) {
    const PATTERN: [u8; 14] = [
        b'x', b'a', b'p', b':', b'C', b'r', b'e', b'a', b't', b'e', b'D', b'a', b't', b'e',
    ];
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        let file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        if file_size > port::PHOTOREC_MAX_FILE_SIZE {
            return;
        }
        let handle = (base.add(REC_HANDLE) as *const *mut c_void).read_unaligned();
        if handle.is_null() || my_fseek(handle, 0, 0) < 0 {
            return;
        }
        let mut offset: u64 = 0;
        let mut j = 0usize;
        let mut buffer = [0u8; 4096];
        while offset < file_size {
            let bsize = libc_fread(buffer.as_mut_ptr().cast::<c_void>(), 1, 4096, handle);
            if bsize == 0 {
                return;
            }
            for i in 0..bsize {
                if buffer[i] == PATTERN[j] {
                    j += 1;
                    if j == PATTERN.len() {
                        file_date_pdf_aux_impl(rec, offset + i as u64 + 1);
                        return;
                    }
                } else {
                    j = 0;
                }
            }
            offset += bsize as u64;
        }
    }
}

/// `file_check_pdf_and_size` (`src/file_pdf.c:380`).
///
/// # Safety (C ABI)
/// `rec` valido con `handle` FILE* posicionable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_check_pdf_and_size_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        let file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let calc = (base.add(REC_CALC) as *const u64).read_unaligned();
        if file_size < calc || calc < u64::from(port::PDF_READ_SIZE) {
            std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, 0);
            return;
        }
        std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, calc);
        let handle = (base.add(REC_HANDLE) as *const *mut c_void).read_unaligned();
        if handle.is_null()
            || my_fseek(handle, (calc - u64::from(port::PDF_READ_SIZE)) as i64, 0) < 0
        {
            std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, 0);
            return;
        }
        let mut buffer = [0u8; 23];
        let taille = libc_fread(buffer.as_mut_ptr().cast::<c_void>(), 1, 20, handle) as i64;
        let mut i = taille - 4;
        while i >= 0 {
            if &buffer[i as usize..i as usize + 4] == b"%EOF" {
                file_date_pdf_impl(rec);
                return;
            }
            i -= 1;
        }
        std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, 0);
    }
}

/// `file_check_pdf` (`src/file_pdf.c:429`).
///
/// # Safety (C ABI)
/// `rec` valido con `handle` FILE* posicionable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_check_pdf_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        const FOOTER: [u8; 4] = [b'%', b'E', b'O', b'F'];
        file_search_footer(rec, FOOTER.as_ptr().cast::<c_void>(), 4, 0);
        // NL_BARENL|NL_CRLF|NL_BARECR = 1|2|4 = 7
        file_allow_nl(rec, 7);
        file_date_pdf_impl(rec);
    }
}

/// `header_check_pdf` (`src/file_pdf.c:506`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 512 bytes legibles (el C busca en los
/// primeros 512) y `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_pdf_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    if !slice.get(6).is_some_and(|b| b.is_ascii_graphic() || *b == b' ') {
        return 0;
    }
    let file_size = port::pdf_read_file(slice);
    if file_size > port::PHOTOREC_MAX_FILE_SIZE {
        return 0;
    }
    let is_ai = port::find_subslice(slice, b"<</Illustrator ").is_some();
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(file_recovery_new);
        let base = file_recovery_new as *mut u8;
        if is_ai {
            std::ptr::write_unaligned(
                base.add(REC_EXTENSION) as *mut *const c_char,
                b"ai\0".as_ptr() as *const c_char,
            );
        } else {
            std::ptr::write_unaligned(
                base.add(REC_EXTENSION) as *mut *const c_char,
                c"pdf".as_ptr(),
            );
            std::ptr::write_unaligned(
                base.add(REC_FILE_RENAME) as *mut FileCheckFn,
                file_rename_pdf_impl,
            );
        }
        // file_rename field reuses REC_FILE_CHECK slot type punning in C struct;
        // it is at its own offset (2184) — handled below via constant.
        let _ = base;
        if file_size == 0 {
            std::ptr::write_unaligned(
                (file_recovery_new as *mut u8).add(REC_FILE_CHECK) as *mut FileCheckFn,
                file_check_pdf_impl,
            );
            return 1;
        }
        let base2 = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base2.add(REC_CALC) as *mut u64, file_size);
        std::ptr::write_unaligned(base2.add(REC_DATA_CHECK) as *mut DataCheckFn, data_check_size);
        std::ptr::write_unaligned(
            base2.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_pdf_and_size_impl,
        );
    }
    1
}

const REC_FILE_RENAME: usize = 2184;

/// `register_header_check_pdf` (`src/file_pdf.c:537`).
pub unsafe extern "C" fn register_header_check_pdf_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            b"%PDF-1".as_ptr().cast::<c_void>(),
            6,
            header_check_pdf_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_pdf_impl, register_header_check_pdf_impl,
    file_hint_pdf, rust_anything_file_hint_pdf_obj,
    rust_anything_header_check_pdf, rust_anything_register_header_check_pdf,
    c"pdf", c"Portable Document Format, Adobe Illustrator", port::HINT_PDF
);

/// Getter harness de `file_rename_pdf`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_rename_pdf() -> FileCheckFn {
    file_rename_pdf_impl
}

/// Getter harness de `file_check_pdf`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_pdf() -> FileCheckFn {
    file_check_pdf_impl
}

/// Getter harness de `file_check_pdf_and_size`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_pdf_and_size() -> FileCheckFn {
    file_check_pdf_and_size_impl
}
