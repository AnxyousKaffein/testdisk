//! C ABI de `src/file_fdb.c`, `src/file_fds.c`, `src/file_fh10.c` y
//! `src/file_fh5.c`, escrita a mano (mismo patron que `batch19-rs`:
//! el bridge dejo las unidades keep-in-C por ownership del callback
//! `header_check` y de `file_recovery_t`). Todo el `unsafe` vive en
//! este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `fdb`: guarda seca por hint (sin header_ignored, como el C).
//! - `fds`: calc por caras + min=16 + callbacks Size compartidos.
//! - `fh10`: min=4096 antes de la extension (orden del C).
//! - `fh5`: valida datalen; fija calc/min y file_check propio
//!   con clamp transliterado (margen 4096).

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

const REC_FILE_SIZE: usize = 2112;
const REC_FILE_STAT: usize = 2088;
const REC_EXTENSION: usize = 2120;
const REC_MIN_FILESIZE: usize = 2128;
const REC_CALC: usize = 2160;
const REC_DATA_CHECK: usize = 2168;
const REC_FILE_CHECK: usize = 2176;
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

/// Direccion del propio hint `fdb` segun la feature (para la guarda).
#[cfg(feature = "shadow")]
fn fdb_hint_addr() -> *const u8 {
    std::ptr::addr_of!(rust_anything_file_hint_fdb_obj) as *const u8
}
#[cfg(not(feature = "shadow"))]
fn fdb_hint_addr() -> *const u8 {
    std::ptr::addr_of!(file_hint_fdb) as *const u8
}

// ---------------------------------------------------------------------------
// fdb (guarda seca por hint)
// ---------------------------------------------------------------------------

/// `header_check_fdb` (`src/file_fdb.c:52`).
///
/// # Safety (C ABI)
/// `file_recovery` valido (su file_stat se lee) y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_fdb_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C. Guarda: mismo hint -> 0 sin tocar nada.
    unsafe {
        let fstat =
            ((file_recovery as *const u8).add(REC_FILE_STAT) as *const *const u8).read_unaligned();
        if !fstat.is_null() {
            let hint = (fstat.add(FSTAT_HINT) as *const *const u8).read_unaligned();
            if hint == fdb_hint_addr() {
                return 0;
            }
        }
        reset_and_ext(file_recovery_new, c"fdb".as_ptr());
    }
    1
}

/// `register_header_check_fdb` (`src/file_fdb.c:66`): firma en 5.
pub unsafe extern "C" fn register_header_check_fdb_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            5,
            port::FDB_HEADER.as_ptr().cast::<c_void>(),
            port::FDB_HEADER.len() as c_uint,
            header_check_fdb_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_fdb_impl, register_header_check_fdb_impl,
    file_hint_fdb, rust_anything_file_hint_fdb_obj,
    rust_anything_header_check_fdb, rust_anything_register_header_check_fdb,
    c"fdb", c"Microsoft Dynamics NAV (MS Navision)", port::HINT_FDB
);

// ---------------------------------------------------------------------------
// fds
// ---------------------------------------------------------------------------

/// `header_check_fds` (`src/file_fds.c:59`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 5 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_fds_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin chequeo previo (siempre acepta).
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(5))
    };
    let calc = port::fds_calculated(slice).unwrap_or(16);
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"fds".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, 16);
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

/// `register_header_check_fds` (`src/file_fds.c:74`).
pub unsafe extern "C" fn register_header_check_fds_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::FDS_HEADER.as_ptr().cast::<c_void>(),
            port::FDS_HEADER.len() as c_uint,
            header_check_fds_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_fds_impl, register_header_check_fds_impl,
    file_hint_fds, rust_anything_file_hint_fds_obj,
    rust_anything_header_check_fds, rust_anything_register_header_check_fds,
    c"fds", c"fwNES Disk Image (with header)", port::HINT_FDS
);

// ---------------------------------------------------------------------------
// fh10
// ---------------------------------------------------------------------------

/// `header_check_fh10` (`src/file_fh10.c:54`): min antes que extension.
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_fh10_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (orden: reset, min, extension).
    unsafe {
        reset_file_recovery(file_recovery_new);
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, port::FH10_MIN);
        std::ptr::write_unaligned(
            base.add(REC_EXTENSION) as *mut *const c_char,
            c"fh10".as_ptr(),
        );
    }
    1
}

/// `register_header_check_fh10` (`src/file_fh10.c:68`).
pub unsafe extern "C" fn register_header_check_fh10_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::FH10_HEADER.as_ptr().cast::<c_void>(),
            port::FH10_HEADER.len() as c_uint,
            header_check_fh10_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_fh10_impl, register_header_check_fh10_impl,
    file_hint_fh10, rust_anything_file_hint_fh10_obj,
    rust_anything_header_check_fh10, rust_anything_register_header_check_fh10,
    c"fh10", c"Macromedia Freehand 10", port::HINT_FH10
);

// ---------------------------------------------------------------------------
// fh5 (+ file_check_fh5 con clamp)
// ---------------------------------------------------------------------------

/// `file_check_fh5` (`src/file_fh5.c:61`): clamp con margen 4096.
///
/// # Safety (C ABI)
/// `rec` valido (2216 bytes), como en C.
pub unsafe extern "C" fn file_check_fh5_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        let fs = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let calc = (base.add(REC_CALC) as *const u64).read_unaligned();
        let out = port::fh5_file_size(fs, calc);
        std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, out);
    }
}

/// `header_check_fh5` (`src/file_fh5.c:76`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 12 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_fh5_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= sizeof(fh5_header)=12).
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(12))
    };
    let Some(datalen) = port::fh5_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"fh5".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, port::FH5_MIN);
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, datalen);
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_fh5_impl,
        );
    }
    1
}

/// `register_header_check_fh5` (`src/file_fh5.c:92`).
pub unsafe extern "C" fn register_header_check_fh5_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::FH5_HEADER.as_ptr().cast::<c_void>(),
            port::FH5_HEADER.len() as c_uint,
            header_check_fh5_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_fh5_impl, register_header_check_fh5_impl,
    file_hint_fh5, rust_anything_file_hint_fh5_obj,
    rust_anything_header_check_fh5, rust_anything_register_header_check_fh5,
    c"fh5", c"Macromedia Freehand 5", port::HINT_FH5
);

/// Getter harness de `file_check_fh5`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_fh5() -> FileCheckFn {
    file_check_fh5_impl
}
