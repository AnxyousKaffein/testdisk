//! C ABI de `src/file_cam.c` + `src/file_cm.c` + `src/file_binvox.c`,
//! escrita a mano (el bridge de rust-anything dejo las tres unidades
//! keep-in-C por ownership: callback `header_check` con
//! `file_recovery_t*`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust (tabla de datos + decision constante).
//!
//! La frontera reproduce fielmente el C:
//! - Tres objetos `file_hint_*` con el layout real de
//!   `struct file_hint_struct` (40 bytes, `#[repr(C)]`):
//!   extension@0, description@8, max_filesize@16, recover@24,
//!   enable_by_default@28, register_header_check@32. Los punteros
//!   `extension`/`description` apuntan a literales C (`c"..."`, con
//!   terminador) para que el objeto sea byte-identico al C; el campo
//!   funcion apunta a la funcion Rust equivalente.
//! - `header_check_*` (static en C): llaman al `reset_file_recovery`
//!   externo, fijan `extension` (offset 2120 en `file_recovery_t`) y
//!   devuelven 1 siempre. No usan `buffer` ni tamanos (como el C).
//!   Solo se exportan como `rust_anything_*` para el harness (en C son
//!   static y solo se alcanzan via el puntero de funcion).
//! - `register_header_check_*` (static en C): llaman al
//!   `register_header_check` externo con (offset, firma, longitud,
//!   funcion, file_stat). Mismos bytes que el C; las firmas literales
//!   son `static` en C y aqui literales `&'static [u8]` equivalentes.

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
/// Firma de `register_header_check` en `filegen.c`.
type RegisterHeaderCheckFn = unsafe extern "C" fn(
    c_uint,
    *const c_void,
    c_uint,
    HeaderCheckFn,
    *mut FileStat,
);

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

// SAFETY: `FileHint` solo se usa en los tres estaticos `file_hint_*`
// (const en C, nunca escritos tras la inicializacion estatica); los
// punteros apuntan a literales inmutables. Compartirlos entre hilos
// es seguro porque ningun campo se muta jamas.
unsafe impl Sync for FileHint {}

// ---------------------------------------------------------------------------
// cam
// ---------------------------------------------------------------------------

/// `header_check_cam` (`src/file_cam.c:52`): reset + extension + 1.
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); `buffer` se ignora como en C.
pub unsafe extern "C" fn header_check_cam_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(file_recovery_new);
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_EXTENSION) as *mut *const c_char,
            c"cam".as_ptr(),
        );
    }
    1
}

/// `register_header_check_cam` (`src/file_cam.c:60`).
pub unsafe extern "C" fn register_header_check_cam_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C; firma literal de `port::CAM_HEADER`.
    unsafe {
        register_header_check(
            0,
            port::CAM_HEADER.as_ptr().cast::<c_void>(),
            port::CAM_HEADER.len() as c_uint,
            header_check_cam_impl,
            file_stat,
        );
    }
}

/// `file_hint_cam` (`src/file_cam.c:37`).
#[cfg(not(feature = "shadow"))]
#[unsafe(no_mangle)]
pub static file_hint_cam: FileHint = FileHint {
    extension: c"cam".as_ptr(),
    description: c"Casio QV Digital Camera Image".as_ptr(),
    max_filesize: 10 * 1024 * 1024,
    recover: 1,
    enable_by_default: 1,
    register_header_check: Some(register_header_check_cam_impl),
};

/// `file_hint_cam` como `rust_anything_file_hint_cam` (shadow).
#[cfg(feature = "shadow")]
#[unsafe(no_mangle)]
pub static rust_anything_file_hint_cam_obj: FileHint = FileHint {
    extension: c"cam".as_ptr(),
    description: c"Casio QV Digital Camera Image".as_ptr(),
    max_filesize: 10 * 1024 * 1024,
    recover: 1,
    enable_by_default: 1,
    register_header_check: Some(register_header_check_cam_impl),
};

// ---------------------------------------------------------------------------
// cm
// ---------------------------------------------------------------------------

/// `header_check_cm` (`src/file_cm.c:52`).
pub unsafe extern "C" fn header_check_cm_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(file_recovery_new);
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_EXTENSION) as *mut *const c_char,
            c"comicdoc".as_ptr(),
        );
    }
    1
}

/// `register_header_check_cm` (`src/file_cm.c:60`).
pub unsafe extern "C" fn register_header_check_cm_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C; firma literal de `port::CM_HEADER`.
    unsafe {
        register_header_check(
            0,
            port::CM_HEADER.as_ptr().cast::<c_void>(),
            port::CM_HEADER.len() as c_uint,
            header_check_cm_impl,
            file_stat,
        );
    }
}

/// `file_hint_cm` (`src/file_cm.c:37`).
#[cfg(not(feature = "shadow"))]
#[unsafe(no_mangle)]
pub static file_hint_cm: FileHint = FileHint {
    extension: c"comicdoc".as_ptr(),
    description: c"Comic Life".as_ptr(),
    max_filesize: port::PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    register_header_check: Some(register_header_check_cm_impl),
};

/// `file_hint_cm` como `rust_anything_file_hint_cm` (shadow).
#[cfg(feature = "shadow")]
#[unsafe(no_mangle)]
pub static rust_anything_file_hint_cm_obj: FileHint = FileHint {
    extension: c"comicdoc".as_ptr(),
    description: c"Comic Life".as_ptr(),
    max_filesize: port::PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    register_header_check: Some(register_header_check_cm_impl),
};

// ---------------------------------------------------------------------------
// binvox
// ---------------------------------------------------------------------------

/// `header_check_binvox` (`src/file_binvox.c:52`).
pub unsafe extern "C" fn header_check_binvox_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(file_recovery_new);
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_EXTENSION) as *mut *const c_char,
            c"binvox".as_ptr(),
        );
    }
    1
}

/// `register_header_check_binvox` (`src/file_binvox.c:60`).
pub unsafe extern "C" fn register_header_check_binvox_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C; firma literal `"#binvox 1\ndim "` (14 bytes).
    unsafe {
        register_header_check(
            0,
            c"#binvox 1\ndim ".as_ptr().cast::<c_void>(),
            14,
            header_check_binvox_impl,
            file_stat,
        );
    }
}

/// `file_hint_binvox` (`src/file_binvox.c:37`).
#[cfg(not(feature = "shadow"))]
#[unsafe(no_mangle)]
pub static file_hint_binvox: FileHint = FileHint {
    extension: c"binvox".as_ptr(),
    description: c"Binvox Voxel File".as_ptr(),
    max_filesize: port::PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    register_header_check: Some(register_header_check_binvox_impl),
};

/// `file_hint_binvox` como `rust_anything_file_hint_binvox` (shadow).
#[cfg(feature = "shadow")]
#[unsafe(no_mangle)]
pub static rust_anything_file_hint_binvox_obj: FileHint = FileHint {
    extension: c"binvox".as_ptr(),
    description: c"Binvox Voxel File".as_ptr(),
    max_filesize: port::PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    register_header_check: Some(register_header_check_binvox_impl),
};

// ---------------------------------------------------------------------------
// Shadow helpers para el harness: punteros de funcion + registro.
// ---------------------------------------------------------------------------

/// `rust_anything_header_check_cam` (puntero de funcion para el harness).
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_cam() -> HeaderCheckFn {
    header_check_cam_impl
}

/// `rust_anything_header_check_cm`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_cm() -> HeaderCheckFn {
    header_check_cm_impl
}

/// `rust_anything_header_check_binvox`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_binvox() -> HeaderCheckFn {
    header_check_binvox_impl
}

/// `rust_anything_register_header_check_cam` (registro para el harness).
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_register_header_check_cam(f: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe { register_header_check_cam_impl(f) };
}

/// `rust_anything_register_header_check_cm`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_register_header_check_cm(f: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe { register_header_check_cm_impl(f) };
}

/// `rust_anything_register_header_check_binvox`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_register_header_check_binvox(f: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe { register_header_check_binvox_impl(f) };
}

#[allow(dead_code)]
fn _marker(_: RegisterHeaderCheckFn) {}
