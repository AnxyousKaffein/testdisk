//! C ABI de `src/file_mat.c`, `src/file_max.c`, `src/file_maxis.c` y
//! `src/file_mb.c`, escrita a mano (mismo patron que `batch33-rs`:
//! el bridge dejo las unidades keep-in-C por ownership del callback
//! `header_check` y de `file_recovery_t`). Todo el `unsafe` vive en
//! este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `mat`: endian le/be@0x7c antes del reset; max 10 MiB propio.
//! - `max`: reset+extension+1, sin chequeo.
//! - `maxis`: ceros@5..8 antes del reset; min=0x60.
//! - `mb`: dos checks (mb con calc+Size, mp solo min=16), firmas
//!   en offset 8.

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

// ---------------------------------------------------------------------------
// mat
// ---------------------------------------------------------------------------

/// `header_check_mat` (`src/file_mat.c:66`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 0x80 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_mat_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(0x80))
    };
    if !port::mat_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"mat".as_ptr()) };
    1
}

/// `register_header_check_mat` (`src/file_mat.c:79`).
pub unsafe extern "C" fn register_header_check_mat_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            b"MATLAB ".as_ptr().cast::<c_void>(),
            7,
            header_check_mat_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_mat_impl, register_header_check_mat_impl,
    file_hint_mat, rust_anything_file_hint_mat_obj,
    rust_anything_header_check_mat, rust_anything_register_header_check_mat,
    c"mat", c"Matlab", port::HINT_MAT
);

define_simple!(
    header_check_max_impl, register_header_check_max_impl,
    file_hint_max, rust_anything_file_hint_max_obj,
    rust_anything_header_check_max, rust_anything_register_header_check_max,
    c"max", c"PaperPort", port::HINT_MAX, b"ViGFk".as_slice()
);

// ---------------------------------------------------------------------------
// maxis
// ---------------------------------------------------------------------------

/// `header_check_maxis` (`src/file_maxis.c:52`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 8 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_maxis_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(8)) };
    if !port::maxis_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"maxis".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_MIN_FILESIZE) as *mut u64,
            port::MAXIS_MIN,
        );
    }
    1
}

/// `register_header_check_maxis` (`src/file_maxis.c:64`).
pub unsafe extern "C" fn register_header_check_maxis_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            b"DBPF".as_ptr().cast::<c_void>(),
            4,
            header_check_maxis_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_maxis_impl, register_header_check_maxis_impl,
    file_hint_maxis, rust_anything_file_hint_maxis_obj,
    rust_anything_header_check_maxis, rust_anything_register_header_check_maxis,
    c"maxis", c"Maxis games (ie. The Sims)", port::HINT_MAXIS
);

// ---------------------------------------------------------------------------
// mb (+ header_check_mp)
// ---------------------------------------------------------------------------

/// `header_check_mb` (`src/file_mb.c:61`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 16 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_mb_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(16))
    };
    let Some(calc) = port::mb_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"mb".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, port::MB_MIN);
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

/// `header_check_mp` (`src/file_mb.c:85`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 4 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_mp_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(4)) };
    if !port::mp_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"mp".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_MIN_FILESIZE) as *mut u64,
            port::MB_MIN,
        );
    }
    1
}

/// `register_header_check_mb` (`src/file_mb.c:97`): tres firmas en 8.
pub unsafe extern "C" fn register_header_check_mb_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            8,
            b"MayaFOR4".as_ptr().cast::<c_void>(),
            8,
            header_check_mb_impl,
            file_stat,
        );
        register_header_check(
            8,
            b"MAYAFOR4".as_ptr().cast::<c_void>(),
            8,
            header_check_mb_impl,
            file_stat,
        );
        register_header_check(
            8,
            b"MPLEFOR4".as_ptr().cast::<c_void>(),
            8,
            header_check_mp_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_mb_impl, register_header_check_mb_impl,
    file_hint_mb, rust_anything_file_hint_mb_obj,
    rust_anything_header_check_mb, rust_anything_register_header_check_mb,
    c"mb", c"Maya", port::HINT_MB
);

/// Getter harness de `header_check_mp`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_mp() -> HeaderCheckFn {
    header_check_mp_impl
}
