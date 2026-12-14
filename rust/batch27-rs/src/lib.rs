//! C ABI de `src/file_hds.c`, `src/file_hfsp.c`, `src/file_hr9.c` y
//! `src/file_http.c`, escrita a mano (mismo patron que `gz-rs`: el
//! bridge dejo las unidades keep-in-C por ownership del callback
//! `header_check` y de `file_recovery_t`). Todo el `unsafe` vive en
//! este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma(s)
//! exacta(s), y checks fieles:
//! - `hds`: geometria no cero antes del reset.
//! - `hfsp`: blocksize/free/total antes del reset (recover=0).
//! - `hr9`: fija file_check propio (footer via file_search_footer).
//! - `http`: reset+extension+1, sin chequeo (enable=0).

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

const REC_EXTENSION: usize = 2120;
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
    header_check_http_impl, register_header_check_http_impl,
    file_hint_http, rust_anything_file_hint_http_obj,
    rust_anything_header_check_http, rust_anything_register_header_check_http,
    c"http", c"HTTP Cache", port::HINT_HTTP, port::HINT_HTTP.signature
);

// ---------------------------------------------------------------------------
// hds
// ---------------------------------------------------------------------------

/// `header_check_hds` (`src/file_hds.c:65`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 64 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_hds_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= sizeof(parallels_header)=64).
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(64))
    };
    if !port::hds_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"hds".as_ptr()) };
    1
}

/// `register_header_check_hds` (`src/file_hds.c:80`).
pub unsafe extern "C" fn register_header_check_hds_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::HDS_HEADER.as_ptr().cast::<c_void>(),
            port::HDS_HEADER.len() as c_uint,
            header_check_hds_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_hds_impl, register_header_check_hds_impl,
    file_hint_hds, rust_anything_file_hint_hds_obj,
    rust_anything_header_check_hds, rust_anything_register_header_check_hds,
    c"hds", c"Parallels disk image", port::HINT_HDS
);

// ---------------------------------------------------------------------------
// hfsp
// ---------------------------------------------------------------------------

/// `header_check_hfsp` (`src/file_hfsp.c:55`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 512 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_hfsp_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= sizeof(hfsp_vh)=512).
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(512))
    };
    if !port::hfsp_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"hfsp".as_ptr()) };
    1
}

/// `register_header_check_hfsp` (`src/file_hfsp.c:67`): dos firmas.
pub unsafe extern "C" fn register_header_check_hfsp_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C (HX siempre en este build: sin FRAMAC).
    unsafe {
        register_header_check(
            0,
            b"H+\0\x04".as_ptr().cast::<c_void>(),
            4,
            header_check_hfsp_impl,
            file_stat,
        );
        register_header_check(
            0,
            b"HX\0\x05".as_ptr().cast::<c_void>(),
            4,
            header_check_hfsp_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_hfsp_impl, register_header_check_hfsp_impl,
    file_hint_hfsp, rust_anything_file_hint_hfsp_obj,
    rust_anything_header_check_hfsp, rust_anything_register_header_check_hfsp,
    c"hfsp", c"HFS+/HFSX", port::HINT_HFSP
);

// ---------------------------------------------------------------------------
// hr9 (+ file_check_hr9 via file_search_footer)
// ---------------------------------------------------------------------------

/// `file_check_hr9` (`src/file_hr9.c:51`).
///
/// # Safety (C ABI)
/// `rec` valido con `handle` abierto, como en C.
pub unsafe extern "C" fn file_check_hr9_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        file_search_footer(
            rec,
            port::HR9_FOOTER.as_ptr().cast::<c_void>(),
            port::HR9_FOOTER.len() as c_uint,
            port::HR9_FOOTER_EXTRA,
        );
    }
}

/// `header_check_hr9` (`src/file_hr9.c:63`).
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_hr9_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"hr9".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_hr9_impl,
        );
    }
    1
}

/// `register_header_check_hr9` (`src/file_hr9.c:73`).
pub unsafe extern "C" fn register_header_check_hr9_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::HR9_HEADER.as_ptr().cast::<c_void>(),
            port::HR9_HEADER.len() as c_uint,
            header_check_hr9_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_hr9_impl, register_header_check_hr9_impl,
    file_hint_hr9, rust_anything_file_hint_hr9_obj,
    rust_anything_header_check_hr9, rust_anything_register_header_check_hr9,
    c"hr9", c"Heredis - Genealogy", port::HINT_HR9
);

/// Getter harness de `file_check_hr9`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_hr9() -> FileCheckFn {
    file_check_hr9_impl
}
