//! C ABI de `src/file_drw.c`, `src/file_drw2.c`, `src/file_ds2.c` y
//! `src/file_dsc.c`, escrita a mano (mismo patron que `batch11-rs`:
//! el bridge dejo las unidades keep-in-C por ownership del callback
//! `header_check` y de `file_recovery_t`). Todo el `unsafe` vive en
//! este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `drw`: valida isprint antes del reset; fija `file_check_drw`
//!   (footer via `file_search_footer` externa).
//! - `drw2`: reset+extension+1 (misma extension "drw").
//! - `ds2`: valida 24 digitos antes del reset; fija min y `time`
//!   via `get_time_from_YYMMDDHHMMSS` externa.
//! - `dsc`: exige buffer_size>=1024; fija min=591 (recover=0).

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
    fn file_search_footer(
        rec: *mut FileRecovery,
        footer: *const c_void,
        footer_length: c_uint,
        extra_length: c_uint,
    );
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

/// Genera check simple (reset+extension+1) + registro de una firma.
macro_rules! define_simple {
    ($check_impl:ident, $reg_impl:ident,
     $hint_name:ident, $shadow_name:ident,
     $getter_check:ident, $getter_reg:ident,
     $ext_c:expr, $desc_c:expr, $hint:expr, $sig_expr:expr) => {
        /// `header_check_*` simple (sin chequeo previo).
        ///
        /// # Safety (C ABI)
        /// `file_recovery_new` valido (2216 bytes); buffer ignorado.
        pub unsafe extern "C" fn $check_impl(
            _buffer: *const u8,
            _buffer_size: c_uint,
            _safe_header_only: c_uint,
            _file_recovery: *const FileRecovery,
            file_recovery_new: *mut FileRecovery,
        ) -> c_int {
            // SAFETY: contrato C.
            unsafe { reset_and_ext(file_recovery_new, $ext_c.as_ptr()) };
            1
        }

        /// `register_header_check_*`.
        pub unsafe extern "C" fn $reg_impl(file_stat: *mut FileStat) {
            // SAFETY: contrato C.
            unsafe {
                register_header_check(
                    $hint.sig_offset,
                    $sig_expr.as_ptr().cast::<c_void>(),
                    $sig_expr.len() as c_uint,
                    $check_impl,
                    file_stat,
                );
            }
        }

        define_hint!(
            $check_impl, $reg_impl,
            $hint_name, $shadow_name,
            $getter_check, $getter_reg,
            $ext_c, $desc_c, $hint
        );
    };
}

define_simple!(
    header_check_drw2_impl, register_header_check_drw2_impl,
    file_hint_drw2, rust_anything_file_hint_drw2_obj,
    rust_anything_header_check_drw2, rust_anything_register_header_check_drw2,
    c"drw", c"Designer DRW file", port::HINT_DRW2, port::DRW2_HEADER.as_slice()
);

// ---------------------------------------------------------------------------
// drw (+ file_check_drw via file_search_footer)
// ---------------------------------------------------------------------------

/// `file_check_drw` (`src/file_drw.c:54`).
///
/// # Safety (C ABI)
/// `rec` valido con `handle` abierto, como en C.
pub unsafe extern "C" fn file_check_drw_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        file_search_footer(
            rec,
            port::DRW_FOOTER.as_ptr().cast::<c_void>(),
            port::DRW_FOOTER.len() as c_uint,
            port::DRW_FOOTER_EXTRA,
        );
    }
}

/// `header_check_drw` (`src/file_drw.c:69`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 18 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_drw_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= 18); sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(18))
    };
    if !port::drw_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C (file_check antes que extension, como el C).
    unsafe {
        reset_file_recovery(file_recovery_new);
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_drw_impl,
        );
        std::ptr::write_unaligned(
            base.add(REC_EXTENSION) as *mut *const c_char,
            c"drw".as_ptr(),
        );
    }
    1
}

/// `register_header_check_drw` (`src/file_drw.c:80`).
pub unsafe extern "C" fn register_header_check_drw_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::DRW_HEADER.as_ptr().cast::<c_void>(),
            port::DRW_HEADER.len() as c_uint,
            header_check_drw_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_drw_impl, register_header_check_drw_impl,
    file_hint_drw, rust_anything_file_hint_drw_obj,
    rust_anything_header_check_drw, rust_anything_register_header_check_drw,
    c"drw", c"Pro/ENGINEER Drawing", port::HINT_DRW
);

/// Getter harness de `file_check_drw`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_drw() -> FileCheckFn {
    file_check_drw_impl
}

// ---------------------------------------------------------------------------
// ds2
// ---------------------------------------------------------------------------

/// `header_check_ds2` (`src/file_ds2.c:67`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 0x32 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_ds2_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C. El prior FramaC dice >=0x32 pero el bucle
    // lee 24 digitos desde 0x26 (hasta 0x3e); se acota a lo leido.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(0x26 + 24))
    };
    if !port::ds2_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"ds2".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, port::DS2_MIN);
        let t = get_time_from_YYMMDDHHMMSS(buffer.add(port::DS2_DATE_OFF) as *const c_char);
        std::ptr::write_unaligned(base.add(REC_TIME) as *mut i64, t);
    }
    1
}

/// `register_header_check_ds2` (`src/file_ds2.c:86`).
pub unsafe extern "C" fn register_header_check_ds2_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::DS2_HEADER.as_ptr().cast::<c_void>(),
            port::DS2_HEADER.len() as c_uint,
            header_check_ds2_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_ds2_impl, register_header_check_ds2_impl,
    file_hint_ds2, rust_anything_file_hint_ds2_obj,
    rust_anything_header_check_ds2, rust_anything_register_header_check_ds2,
    c"ds2", c"Digital Speech Standard v2", port::HINT_DS2
);

// ---------------------------------------------------------------------------
// dsc
// ---------------------------------------------------------------------------

/// `header_check_dsc` (`src/file_dsc.c:51`).
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer solo se mide.
pub unsafe extern "C" fn header_check_dsc_impl(
    _buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    if (buffer_size as usize) < port::DSC_MIN_BUFFER {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"dsc".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, port::DSC_MIN);
    }
    1
}

/// `register_header_check_dsc` (`src/file_dsc.c:62`): firma en 588.
pub unsafe extern "C" fn register_header_check_dsc_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            588,
            c"MLT".as_ptr().cast::<c_void>(),
            3,
            header_check_dsc_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_dsc_impl, register_header_check_dsc_impl,
    file_hint_dsc, rust_anything_file_hint_dsc_obj,
    rust_anything_header_check_dsc, rust_anything_register_header_check_dsc,
    c"dsc", c"Nikon dsc", port::HINT_DSC
);
