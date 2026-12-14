//! C ABI de `src/file_bim.c`, `src/file_bz2.c`, `src/file_gho.c` y
//! `src/file_hm.c`, escrita a mano (mismo patron que `batch3-rs`:
//! el bridge dejo las unidades keep-in-C por ownership del callback
//! `header_check`). Todo el `unsafe` vive en este fichero; `port.rs`
//! es safe Rust (tabla + predicados).
//!
//! Por formato: objeto `file_hint_*` `#[repr(C)]` (40 bytes),
//! registro con firma exacta, y `header_check_*` fiel:
//! - `bim`/`hm`: reset+extension+1 (sin chequeo previo).
//! - `bz2`: valida los 10 bytes ANTES del reset; si no, 0 sin tocar.
//! - `gho` (`header_check_ghost`): valida `buffer[8..16]` antes del
//!   reset; si no, 0 sin tocar.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

/// `file_stat_t` opaco (solo se pasa a `register_header_check`).
pub type FileStat = c_void;
/// `file_recovery_t` opaco (solo se resetea y se fija `extension`).
pub type FileRecovery = c_void;

/// Firma del callback C de `header_check`.
pub type HeaderCheckFn = unsafe extern "C" fn(
    *const u8,
    c_uint,
    c_uint,
    *const FileRecovery,
    *mut FileRecovery,
) -> c_int;

unsafe extern "C" {
    fn register_header_check(
        offset: c_uint,
        value: *const c_void,
        length: c_uint,
        header_check: HeaderCheckFn,
        file_stat: *mut FileStat,
    );
    fn reset_file_recovery(file_recovery: *mut FileRecovery);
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

// SAFETY: `FileHint` solo se usa en los estaticos `file_hint_*` (const
// en C, nunca escritos tras la inicializacion estatica); los punteros
// apuntan a literales inmutables. Compartirlos entre hilos es seguro.
unsafe impl Sync for FileHint {}

/// reset + extension, como en C (sin min_filesize en este lote).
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

/// Genera por formato el check simple (reset+extension+1), el
/// registro (una firma), el estatico y los getters harness.
macro_rules! define_format {
    (
        $check_impl:ident, $reg_impl:ident,
        $hint_name:ident, $shadow_name:ident,
        $getter_check:ident, $getter_reg:ident,
        $ext_c:expr, $desc_c:expr, $hint:expr, $sig_expr:expr
    ) => {
        /// `header_check_*` de este formato (sin chequeo previo).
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

        /// `register_header_check_*` de este formato.
        pub unsafe extern "C" fn $reg_impl(file_stat: *mut FileStat) {
            // SAFETY: contrato C; firma/longitud de `port`.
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

        #[cfg(not(feature = "shadow"))]
        #[unsafe(no_mangle)]
        pub static $hint_name: FileHint = FileHint {
            extension: $ext_c.as_ptr(),
            description: $desc_c.as_ptr(),
            max_filesize: $hint.max_filesize,
            recover: $hint.recover,
            enable_by_default: $hint.enable_by_default,
            register_header_check: Some($reg_impl),
        };

        #[cfg(feature = "shadow")]
        #[unsafe(no_mangle)]
        pub static $shadow_name: FileHint = FileHint {
            extension: $ext_c.as_ptr(),
            description: $desc_c.as_ptr(),
            max_filesize: $hint.max_filesize,
            recover: $hint.recover,
            enable_by_default: $hint.enable_by_default,
            register_header_check: Some($reg_impl),
        };

        /// Getter harness del puntero `header_check_*`.
        #[unsafe(no_mangle)]
        pub extern "C" fn $getter_check() -> HeaderCheckFn {
            $check_impl
        }

        /// Getter harness del registro.
        #[unsafe(no_mangle)]
        pub extern "C" fn $getter_reg(f: *mut FileStat) {
            // SAFETY: contrato C.
            unsafe { $reg_impl(f) };
        }
    };
}

// ---------------------------------------------------------------------------
// bim / hm (check simple)
// ---------------------------------------------------------------------------

define_format!(
    header_check_bim_impl, register_header_check_bim_impl,
    file_hint_bim, rust_anything_file_hint_bim_obj,
    rust_anything_header_check_bim, rust_anything_register_header_check_bim,
    c"bim", c"Broadcast Interface Module", port::HINT_BIM, port::BIM_HEADER.as_slice()
);
define_format!(
    header_check_hm_impl, register_header_check_hm_impl,
    file_hint_hm, rust_anything_file_hint_hm_obj,
    rust_anything_header_check_hm, rust_anything_register_header_check_hm,
    c"hm", c"HyperMesh, structural analysis software", port::HINT_HM, port::HM_HEADER.as_slice()
);

// ---------------------------------------------------------------------------
// bz2 (check propio: 10 bytes antes del reset)
// ---------------------------------------------------------------------------

/// `header_check_bz2` (`src/file_bz2.c:52`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 10 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_bz2_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= 10); sin tocar si falla.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(10))
    };
    if !port::bz2_header_ok(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"bz2".as_ptr()) };
    1
}

/// `register_header_check_bz2` (`src/file_bz2.c:63`): firma `"BZh"`.
pub unsafe extern "C" fn register_header_check_bz2_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            c"BZh".as_ptr().cast::<c_void>(),
            3,
            header_check_bz2_impl,
            file_stat,
        );
    }
}

/// `file_hint_bz2` (`src/file_bz2.c:37`).
#[cfg(not(feature = "shadow"))]
#[unsafe(no_mangle)]
pub static file_hint_bz2: FileHint = FileHint {
    extension: c"bz2".as_ptr(),
    description: c"bzip2 compressed data".as_ptr(),
    max_filesize: port::PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    register_header_check: Some(register_header_check_bz2_impl),
};

/// `file_hint_bz2` como `rust_anything_file_hint_bz2_obj` (shadow).
#[cfg(feature = "shadow")]
#[unsafe(no_mangle)]
pub static rust_anything_file_hint_bz2_obj: FileHint = FileHint {
    extension: c"bz2".as_ptr(),
    description: c"bzip2 compressed data".as_ptr(),
    max_filesize: port::PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    register_header_check: Some(register_header_check_bz2_impl),
};

/// Getter harness del puntero `header_check_bz2`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_bz2() -> HeaderCheckFn {
    header_check_bz2_impl
}

/// Getter harness del registro bz2.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_register_header_check_bz2(f: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe { register_header_check_bz2_impl(f) };
}

// ---------------------------------------------------------------------------
// gho (check propio: buffer[8..16] antes del reset)
// ---------------------------------------------------------------------------

/// `header_check_ghost` (`src/file_gho.c:52`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 16 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_ghost_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= 16); sin tocar si falla.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(16))
    };
    if !port::gho_header_ok(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"gho".as_ptr()) };
    1
}

/// `register_header_check_gho` (`src/file_gho.c:63`): firma `{fe,ef,01}`.
pub unsafe extern "C" fn register_header_check_gho_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::HINT_GHO.signature.as_ptr().cast::<c_void>(),
            3,
            header_check_ghost_impl,
            file_stat,
        );
    }
}

/// `file_hint_gho` (`src/file_gho.c:37`).
#[cfg(not(feature = "shadow"))]
#[unsafe(no_mangle)]
pub static file_hint_gho: FileHint = FileHint {
    extension: c"gho".as_ptr(),
    description: c"Ghost".as_ptr(),
    max_filesize: port::PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    register_header_check: Some(register_header_check_gho_impl),
};

/// `file_hint_gho` como `rust_anything_file_hint_gho_obj` (shadow).
#[cfg(feature = "shadow")]
#[unsafe(no_mangle)]
pub static rust_anything_file_hint_gho_obj: FileHint = FileHint {
    extension: c"gho".as_ptr(),
    description: c"Ghost".as_ptr(),
    max_filesize: port::PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    register_header_check: Some(register_header_check_gho_impl),
};

/// Getter harness del puntero `header_check_ghost`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_ghost() -> HeaderCheckFn {
    header_check_ghost_impl
}

/// Getter harness del registro gho.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_register_header_check_gho(f: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe { register_header_check_gho_impl(f) };
}
