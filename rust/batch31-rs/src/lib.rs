//! C ABI de `src/file_jks.c`, `src/file_kdbx.c`, `src/file_key.c` y
//! `src/file_ldf.c`, escrita a mano (mismo patron que `batch30-rs`:
//! el bridge dejo las unidades keep-in-C por ownership del callback
//! `header_check` y de `file_recovery_t`). Todo el `unsafe` vive en
//! este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `jks`: nbr_of_entries!=0 antes del reset; min=26.
//! - `kdbx`: min=124 sin chequeo de contenido.
//! - `key`: calc FIJO 32 + Size, sin chequeo de contenido.
//! - `ldf`: patron completo de 28 bytes antes del reset.
//! (`file_jpg.c` y `file_lnk.c` van en bloques separados.)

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

// ---------------------------------------------------------------------------
// jks
// ---------------------------------------------------------------------------

/// `header_check_jks` (`src/file_jks.c:62`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 12 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_jks_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= sizeof(jks_header)=12).
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(12))
    };
    if !port::jks_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"jks".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_MIN_FILESIZE) as *mut u64,
            port::JKS_MIN,
        );
    }
    1
}

/// `register_header_check_jks` (`src/file_jks.c:75`).
pub unsafe extern "C" fn register_header_check_jks_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::JKS_HEADER.as_ptr().cast::<c_void>(),
            port::JKS_HEADER.len() as c_uint,
            header_check_jks_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_jks_impl, register_header_check_jks_impl,
    file_hint_jks, rust_anything_file_hint_jks_obj,
    rust_anything_header_check_jks, rust_anything_register_header_check_jks,
    c"jks", c"Java Keystore", port::HINT_JKS
);

// ---------------------------------------------------------------------------
// kdbx
// ---------------------------------------------------------------------------

/// `header_check_kdbx` (`src/file_kdbx.c:52`): min=124, sin chequeo.
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_kdbx_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"kdbx".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_MIN_FILESIZE) as *mut u64,
            port::KDBX_MIN,
        );
    }
    1
}

/// `register_header_check_kdbx` (`src/file_kdbx.c:62`).
pub unsafe extern "C" fn register_header_check_kdbx_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::KDBX_HEADER.as_ptr().cast::<c_void>(),
            port::KDBX_HEADER.len() as c_uint,
            header_check_kdbx_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_kdbx_impl, register_header_check_kdbx_impl,
    file_hint_kdbx, rust_anything_file_hint_kdbx_obj,
    rust_anything_header_check_kdbx, rust_anything_register_header_check_kdbx,
    c"kdbx", c"KeePassX", port::HINT_KDBX
);

// ---------------------------------------------------------------------------
// key (calc fijo 32)
// ---------------------------------------------------------------------------

/// `header_check_key` (`src/file_key.c:52`): calc fijo + Size.
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_key_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"key".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, port::KEY_CALC);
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

/// `register_header_check_key` (`src/file_key.c:64`).
pub unsafe extern "C" fn register_header_check_key_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            c"323382b3c4f1c6d2".as_ptr().cast::<c_void>(),
            16,
            header_check_key_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_key_impl, register_header_check_key_impl,
    file_hint_key, rust_anything_file_hint_key_obj,
    rust_anything_header_check_key, rust_anything_register_header_check_key,
    c"key", c"Synology AES key", port::HINT_KEY
);

// ---------------------------------------------------------------------------
// ldf
// ---------------------------------------------------------------------------

/// `header_check_ldf` (`src/file_ldf.c:53`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 0x1c bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_ldf_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= 0x1c); sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(0x1c))
    };
    if !port::ldf_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"ldf".as_ptr()) };
    1
}

/// `register_header_check_ldf` (`src/file_ldf.c:71`).
pub unsafe extern "C" fn register_header_check_ldf_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::LDF_HEADER.as_ptr().cast::<c_void>(),
            port::LDF_HEADER.len() as c_uint,
            header_check_ldf_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_ldf_impl, register_header_check_ldf_impl,
    file_hint_ldf, rust_anything_file_hint_ldf_obj,
    rust_anything_header_check_ldf, rust_anything_register_header_check_ldf,
    c"ldf", c"Microsoft SQL Server Log Data File", port::HINT_LDF
);
