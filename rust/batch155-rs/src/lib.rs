//! C ABI de `src/file_a.c`, `src/file_bin.c` y
//! `src/file_kdb.c`, escrita a mano (mismo patron que
//! `batch31-rs`). Todo el `unsafe` vive en este
//! fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro
//! con firma exacta, y checks fieles:
//! - `a`: magic ar en fh.magic; "deb" si prefijo debian.
//! - `bin`: size le32@2 >= 65; calc=size, data/file size check.
//! - `kdb`: min=124 sin chequeo de contenido.
//! `file_list.c` es tabla de datos (`array_file_enable`):
//! se verifica por contenido enlazado, sin puerto duplicado.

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
    fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> c_int;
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
// a
// ---------------------------------------------------------------------------

/// `header_check_a` (`src/file_a.c:64`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 8+62 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_a_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= 8 + sizeof(file_header)=70).
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(70))
    };
    if !port::a_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(file_recovery_new);
        let is_debian = memcmp(
            buffer.cast::<c_void>(),
            port::A_HEADER_DEBIAN.as_ptr().cast::<c_void>(),
            port::A_HEADER_DEBIAN.len(),
        ) == 0;
        let ext = if is_debian {
            c"deb".as_ptr()
        } else {
            c"a".as_ptr()
        };
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_EXTENSION) as *mut *const c_char,
            ext,
        );
    }
    1
}

/// `register_header_check_a` (`src/file_a.c:81`).
pub unsafe extern "C" fn register_header_check_a_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::A_HEADER.as_ptr().cast::<c_void>(),
            port::A_HEADER.len() as c_uint,
            header_check_a_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_a_impl, register_header_check_a_impl,
    file_hint_a, rust_anything_file_hint_a_obj,
    rust_anything_header_check_a, rust_anything_register_header_check_a,
    c"a", c"Unix Archive/Debian package", port::HINT_A
);

// ---------------------------------------------------------------------------
// bin
// ---------------------------------------------------------------------------

/// `header_check_bin` (`src/file_bin.c:63`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 16 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_bin_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= sizeof(ticket_header)=16).
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(16))
    };
    let Some(size) = port::bin_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"Ticket.bin".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_CALC) as *mut u64,
            size as u64,
        );
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_DATA_CHECK) as *mut DataCheckFn,
            data_check_size,
        );
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_size,
        );
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_MIN_FILESIZE) as *mut u64,
            port::BIN_MIN,
        );
    }
    1
}

/// `register_header_check_bin` (`src/file_bin.c:79`).
pub unsafe extern "C" fn register_header_check_bin_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            6,
            port::BIN_HEADER.as_ptr().cast::<c_void>(),
            port::BIN_HEADER.len() as c_uint,
            header_check_bin_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_bin_impl, register_header_check_bin_impl,
    file_hint_bin, rust_anything_file_hint_bin_obj,
    rust_anything_header_check_bin, rust_anything_register_header_check_bin,
    c"bin", c"DINO", port::HINT_BIN
);

// ---------------------------------------------------------------------------
// kdb
// ---------------------------------------------------------------------------

/// `header_check_kdb` (`src/file_kdb.c:52`): min=124, sin chequeo.
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_kdb_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"kdb".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_MIN_FILESIZE) as *mut u64,
            port::KDB_MIN,
        );
    }
    1
}

/// `register_header_check_kdb` (`src/file_kdb.c:62`).
pub unsafe extern "C" fn register_header_check_kdb_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::KDB_HEADER.as_ptr().cast::<c_void>(),
            port::KDB_HEADER.len() as c_uint,
            header_check_kdb_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_kdb_impl, register_header_check_kdb_impl,
    file_hint_kdb, rust_anything_file_hint_kdb_obj,
    rust_anything_header_check_kdb, rust_anything_register_header_check_kdb,
    c"kdb", c"KeePassX", port::HINT_KDB
);
