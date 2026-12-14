//! C ABI de `src/file_ado.c`, `src/file_all.c`, `src/file_atd.c` y
//! `src/file_bdm.c`, escrita a mano (mismo patron que `batch2-rs`:
//! el bridge dejo las unidades keep-in-C por ownership del callback
//! `header_check`). Todo el `unsafe` vive en este fichero; `port.rs`
//! es safe Rust (tabla + chequeos por formato).
//!
//! Por formato: objeto `file_hint_*` con layout `#[repr(C)]` real
//! (40 bytes), `register_header_check_*` con offset/firma exactos
//! (en `bdm`, dos llamadas), y `header_check_*` fiel:
//! - `ado`: valida los 2 primeros bytes ANTES de resetear; si fallan
//!   devuelve 0 sin tocar `file_recovery_new`.
//! - `all`: reset, `min_filesize=122` (offset 2128), extension, 1.
//! - `atd`/`bdm`: reset, extension, 1 (sin chequeo previo).

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

/// `file_stat_t` opaco (solo se pasa a `register_header_check`).
pub type FileStat = c_void;
/// `file_recovery_t` opaco (solo se resetea y se fijan campos).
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
const REC_MIN_FILESIZE: usize = 2128;

// SAFETY: `FileHint` solo se usa en los estaticos `file_hint_*` (const
// en C, nunca escritos tras la inicializacion estatica); los punteros
// apuntan a literales inmutables. Compartirlos entre hilos es seguro.
unsafe impl Sync for FileHint {}

/// reset + extension (+ min_filesize opcional si `Some`), como en C.
///
/// # Safety (C ABI)
/// `rec` valido (2216 bytes) segun contrato.
unsafe fn reset_and_ext(rec: *mut FileRecovery, ext: *const c_char, min_fs: Option<u64>) {
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(rec);
        if let Some(v) = min_fs {
            std::ptr::write_unaligned(
                (rec as *mut u8).add(REC_MIN_FILESIZE) as *mut u64,
                v,
            );
        }
        std::ptr::write_unaligned(
            (rec as *mut u8).add(REC_EXTENSION) as *mut *const c_char,
            ext,
        );
    }
}

/// Genera por formato el check simple (reset+extension+1, con
/// min_filesize opcional), el registro (1..N firmas), el estatico y
/// los getters harness. `ado` usa su propio check (ver abajo) porque
/// valida ANTES del reset.
macro_rules! define_format {
    (
        $check_impl:ident, $reg_impl:ident,
        $hint_name:ident, $shadow_name:ident,
        $getter_check:ident, $getter_reg:ident,
        $ext_c:expr, $desc_c:expr, $hint:expr, $min_fs:expr, $sigs:expr
    ) => {
        /// `header_check_*` de este formato.
        ///
        /// # Safety (C ABI)
        /// `file_recovery_new` valido (2216 bytes); buffer ignorado salvo ado.
        pub unsafe extern "C" fn $check_impl(
            _buffer: *const u8,
            _buffer_size: c_uint,
            _safe_header_only: c_uint,
            _file_recovery: *const FileRecovery,
            file_recovery_new: *mut FileRecovery,
        ) -> c_int {
            // SAFETY: contrato C.
            unsafe { reset_and_ext(file_recovery_new, $ext_c.as_ptr(), $min_fs) };
            1
        }

        /// `register_header_check_*` de este formato (una entrada por firma).
        pub unsafe extern "C" fn $reg_impl(file_stat: *mut FileStat) {
            // SAFETY: contrato C; entradas de `port` (offset/firma/longitud).
            unsafe {
                for (off, sig) in $sigs {
                    register_header_check(
                        *off,
                        sig.as_ptr().cast::<c_void>(),
                        sig.len() as c_uint,
                        $check_impl,
                        file_stat,
                    );
                }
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
// ado (check propio: valida antes del reset)
// ---------------------------------------------------------------------------

/// `header_check_ado` (`src/file_ado.c:52`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 2 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_ado_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= 2); no tocamos nada si falla.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(2))
    };
    if !port::ado_prefix_ok(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"ado".as_ptr(), None) };
    1
}

/// `register_header_check_ado` (`src/file_ado.c:63`): firma en 0x2c.
pub unsafe extern "C" fn register_header_check_ado_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0x2c,
            port::HINT_ADO.signatures[0].1.as_ptr().cast::<c_void>(),
            8,
            header_check_ado_impl,
            file_stat,
        );
    }
}

/// `file_hint_ado` (`src/file_ado.c:37`).
#[cfg(not(feature = "shadow"))]
#[unsafe(no_mangle)]
pub static file_hint_ado: FileHint = FileHint {
    extension: c"ado".as_ptr(),
    description: c"Adobe Duotone Options".as_ptr(),
    max_filesize: port::PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    register_header_check: Some(register_header_check_ado_impl),
};

/// `file_hint_ado` como `rust_anything_file_hint_ado_obj` (shadow).
#[cfg(feature = "shadow")]
#[unsafe(no_mangle)]
pub static rust_anything_file_hint_ado_obj: FileHint = FileHint {
    extension: c"ado".as_ptr(),
    description: c"Adobe Duotone Options".as_ptr(),
    max_filesize: port::PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    register_header_check: Some(register_header_check_ado_impl),
};

/// Getter harness del puntero `header_check_ado`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_ado() -> HeaderCheckFn {
    header_check_ado_impl
}

/// Getter harness del registro ado.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_register_header_check_ado(f: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe { register_header_check_ado_impl(f) };
}

// ---------------------------------------------------------------------------
// all / atd / bdm (check simple o doble firma)
// ---------------------------------------------------------------------------

define_format!(
    header_check_all_impl, register_header_check_all_impl,
    file_hint_all, rust_anything_file_hint_all_obj,
    rust_anything_header_check_all, rust_anything_register_header_check_all,
    c"all", c"Cubase Song file: .all", port::HINT_ALL,
    Some(port::ALL_MIN_FILESIZE), port::HINT_ALL.signatures
);
define_format!(
    header_check_atd_impl, register_header_check_atd_impl,
    file_hint_atd, rust_anything_file_hint_atd_obj,
    rust_anything_header_check_atd, rust_anything_register_header_check_atd,
    c"atd", c"Agelong Tree Database/Abs0luteDatabase", port::HINT_ATD,
    None, port::HINT_ATD.signatures
);
define_format!(
    header_check_bdm_impl, register_header_check_bdm_impl,
    file_hint_bdm, rust_anything_file_hint_bdm_obj,
    rust_anything_header_check_bdm, rust_anything_register_header_check_bdm,
    c"bdm", c"AVHCD index", port::HINT_BDM,
    None, port::HINT_BDM.signatures
);
