//! C ABI de `src/file_dss.c`, `src/file_ds_store.c`,
//! `src/file_dst.c` y `src/file_dta.c`, escrita a mano (mismo patron
//! que `batch12-rs`: el bridge dejo las unidades keep-in-C por
//! ownership del callback `header_check` y de `file_recovery_t`).
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma(s)
//! exacta(s), y checks fieles:
//! - `dss`: 24 digitos antes del reset; min=1024 + time externa.
//! - `ds_store`: offset==offset2 (crudo); min=be32(off)+be32(size).
//! - `dst`: LA:+\rCO: + sscanf %u; calc=512+3*n + callbacks Size.
//! - `dta`: doble firma 71/72, sin chequeo (enable=0 en el hint).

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
    fn get_time_from_YYMMDDHHMMSS(date_asc: *const c_char) -> i64;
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

const REC_TIME: usize = 2104;
const REC_EXTENSION: usize = 2120;
const REC_MIN_FILESIZE: usize = 2128;
const REC_CALC: usize = 2160;
const REC_DATA_CHECK: usize = 2168;
const REC_FILE_CHECK: usize = 2176;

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

// ---------------------------------------------------------------------------
// dss
// ---------------------------------------------------------------------------

/// `header_check_dss` (`src/file_dss.c:69`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 62 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_dss_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= 0x26+24); sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(0x26 + 24))
    };
    if !port::dss_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"dss".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, port::DSS_MIN);
        let t = get_time_from_YYMMDDHHMMSS(buffer.add(port::DSS_DATE_OFF) as *const c_char);
        std::ptr::write_unaligned(base.add(REC_TIME) as *mut i64, t);
    }
    1
}

/// `register_header_check_dss` (`src/file_dss.c:90`).
pub unsafe extern "C" fn register_header_check_dss_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::DSS_HEADER.as_ptr().cast::<c_void>(),
            port::DSS_HEADER.len() as c_uint,
            header_check_dss_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_dss_impl, register_header_check_dss_impl,
    file_hint_dss, rust_anything_file_hint_dss_obj,
    rust_anything_header_check_dss, rust_anything_register_header_check_dss,
    c"dss", c"Digital Speech Standard", port::HINT_DSS
);

// ---------------------------------------------------------------------------
// ds_store
// ---------------------------------------------------------------------------

/// `header_check_ds_store` (`src/file_ds_store.c:64`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 36 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_ds_store_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= sizeof(ds_store_header)=36).
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(36))
    };
    let Some(min_fs) = port::ds_store_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"DS_Store".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, min_fs);
    }
    1
}

/// `register_header_check_ds_store` (`src/file_ds_store.c:76`).
pub unsafe extern "C" fn register_header_check_ds_store_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::DS_STORE_HEADER.as_ptr().cast::<c_void>(),
            port::DS_STORE_HEADER.len() as c_uint,
            header_check_ds_store_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_ds_store_impl, register_header_check_ds_store_impl,
    file_hint_ds_store, rust_anything_file_hint_ds_store_obj,
    rust_anything_header_check_ds_store, rust_anything_register_header_check_ds_store,
    c"DS_Store", c"Apple Desktop Services Store", port::HINT_DS_STORE
);

// ---------------------------------------------------------------------------
// dst
// ---------------------------------------------------------------------------

/// `header_check_dst` (`src/file_dst.c:53`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 34 bytes legibles (512 por contrato).
pub unsafe extern "C" fn header_check_dst_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= 512); se acota a lo que el
    // check lee (hasta el offset 34).
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(512))
    };
    let Some(calc) = port::dst_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"dst".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
        std::ptr::write_unaligned(
            base.add(REC_DATA_CHECK) as *mut DataCheckFn,
            data_check_size,
        );
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_size,
        );
    }
    1
}

/// `register_header_check_dst` (`src/file_dst.c:74`): firma en 0x13.
pub unsafe extern "C" fn register_header_check_dst_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0x13,
            c"\rST:".as_ptr().cast::<c_void>(),
            4,
            header_check_dst_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_dst_impl, register_header_check_dst_impl,
    file_hint_dst, rust_anything_file_hint_dst_obj,
    rust_anything_header_check_dst, rust_anything_register_header_check_dst,
    c"dst", c"Tajima", port::HINT_DST
);

// ---------------------------------------------------------------------------
// dta (doble firma, sin chequeo)
// ---------------------------------------------------------------------------

/// `header_check_dta` (`src/file_dta.c:52`): reset+extension+1.
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_dta_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"dta".as_ptr()) };
    1
}

/// `register_header_check_dta` (`src/file_dta.c:70`): 71 + 72.
pub unsafe extern "C" fn register_header_check_dta_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C (72 siempre en este build: sin FRAMAC).
    unsafe {
        register_header_check(
            0,
            port::DTA_SIG_71.as_ptr().cast::<c_void>(),
            3,
            header_check_dta_impl,
            file_stat,
        );
        register_header_check(
            0,
            port::DTA_SIG_72.as_ptr().cast::<c_void>(),
            3,
            header_check_dta_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_dta_impl, register_header_check_dta_impl,
    file_hint_dta, rust_anything_file_hint_dta_obj,
    rust_anything_header_check_dta, rust_anything_register_header_check_dta,
    c"dta", c"SPSS", port::HINT_DTA
);
