//! C ABI de `src/file_rns.c`, `src/file_rpm.c`, `src/file_rvl.c`
//! y `src/file_rw2.c`, escrita a mano (mismo patron que
//! `batch52-rs`: el bridge dejo las unidades keep-in-C por
//! ownership del callback `header_check` y de `file_recovery_t`).
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `rns`: sin chequeo.
//! - `rpm`: type/signature_type/name antes del reset; min=128;
//!   rename propio (nombre en cabecera).
//! - `rvl`: ceros + version; min=28.
//! - `rw2`: diroff>=8; fecha TIFF + file_check_tiff_le externa.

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
/// Firma de `file_rename` (`void (*)(file_recovery_t*)` en C).
pub type FileRenameFn = unsafe extern "C" fn(*mut FileRecovery);

unsafe extern "C" {
    fn register_header_check(
        offset: c_uint,
        value: *const c_void,
        length: c_uint,
        header_check: HeaderCheckFn,
        file_stat: *mut FileStat,
    );
    fn reset_file_recovery(file_recovery: *mut FileRecovery);
    fn file_rename(
        rec: *mut FileRecovery,
        buffer: *const c_void,
        buffer_size: c_int,
        offset: c_int,
        new_ext: *const c_char,
        force_ext: c_int,
    ) -> c_int;
    fn fopen(path: *const c_char, mode: *const c_char) -> *mut c_void;
    fn fread(ptr: *mut c_void, size: usize, nmemb: usize, stream: *mut c_void) -> usize;
    fn fclose(stream: *mut c_void) -> c_int;
    fn get_date_from_tiff_header(buffer: *const u8, buffer_size: c_uint) -> i64;
    fn file_check_tiff_le(rec: *mut FileRecovery);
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

const REC_FILENAME: usize = 0;
const REC_TIME: usize = 2104;
const REC_EXTENSION: usize = 2120;
const REC_MIN_FILESIZE: usize = 2128;
const REC_FILE_CHECK: usize = 2176;
const REC_FILE_RENAME: usize = 2184;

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
    header_check_rns_impl, register_header_check_rns_impl,
    file_hint_rns, rust_anything_file_hint_rns_obj,
    rust_anything_header_check_rns, rust_anything_register_header_check_rns,
    c"rns", c"Reason Audio File", port::HINT_RNS, port::RNS_HEADER
);

// ---------------------------------------------------------------------------
// rpm (+ file_rename_rpm transliterado)
// ---------------------------------------------------------------------------

/// `file_rename_rpm` (`src/file_rpm.c:63`).
///
/// # Safety (C ABI)
/// `rec` valido con `filename` C-string en offset 0, como en C.
pub unsafe extern "C" fn file_rename_rpm_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let filename = (rec as *const u8).add(REC_FILENAME) as *const c_char;
        let file = fopen(filename, c"rb".as_ptr());
        if file.is_null() {
            return;
        }
        let mut hdr = [0u8; port::RPM_LEAD_SIZE];
        if fread(hdr.as_mut_ptr().cast::<c_void>(), port::RPM_LEAD_SIZE, 1, file) != 1 {
            fclose(file);
            return;
        }
        fclose(file);
        file_rename(
            rec,
            hdr.as_ptr().add(port::RPM_NAME_OFF).cast::<c_void>(),
            port::RPM_NAME_SIZE as c_int,
            0,
            c"rpm".as_ptr(),
            0,
        );
    }
}

/// `header_check_rpm` (`src/file_rpm.c:85`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 96 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_rpm_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(port::RPM_LEAD_SIZE))
    };
    if !port::rpm_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"rpm".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, port::RPM_MIN);
        std::ptr::write_unaligned(
            base.add(REC_FILE_RENAME) as *mut FileRenameFn,
            file_rename_rpm_impl,
        );
    }
    1
}

/// `register_header_check_rpm` (`src/file_rpm.c:110`).
pub unsafe extern "C" fn register_header_check_rpm_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::RPM_HEADER.as_ptr().cast::<c_void>(),
            port::RPM_HEADER.len() as c_uint,
            header_check_rpm_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_rpm_impl, register_header_check_rpm_impl,
    file_hint_rpm, rust_anything_file_hint_rpm_obj,
    rust_anything_header_check_rpm, rust_anything_register_header_check_rpm,
    c"rpm", c"RPM package", port::HINT_RPM
);

/// Getter harness de `file_rename_rpm`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_rename_rpm() -> FileRenameFn {
    file_rename_rpm_impl
}

// ---------------------------------------------------------------------------
// rvl
// ---------------------------------------------------------------------------

/// `header_check_rvl` (`src/file_rvl.c:53`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 12 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_rvl_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(12)) };
    if !port::rvl_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"rvl".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_MIN_FILESIZE) as *mut u64,
            port::RVL_MIN,
        );
    }
    1
}

/// `register_header_check_rvl` (`src/file_rvl.c:68`).
pub unsafe extern "C" fn register_header_check_rvl_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::RVL_HEADER.as_ptr().cast::<c_void>(),
            port::RVL_HEADER.len() as c_uint,
            header_check_rvl_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_rvl_impl, register_header_check_rvl_impl,
    file_hint_rvl, rust_anything_file_hint_rvl_obj,
    rust_anything_header_check_rvl, rust_anything_register_header_check_rvl,
    c"rvl", c"Revelation password", port::HINT_RVL
);

// ---------------------------------------------------------------------------
// rw2
// ---------------------------------------------------------------------------

/// `header_check_rw2` (`src/file_rw2.c:55`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 8 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_rw2_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(port::TIFF_HEADER_SIZE))
    };
    if !port::rw2_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"rw2".as_ptr());
        let t = get_date_from_tiff_header(buffer, buffer_size);
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_TIME) as *mut i64, t);
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_tiff_le,
        );
    }
    1
}

/// `register_header_check_rw2` (`src/file_rw2.c:70`).
pub unsafe extern "C" fn register_header_check_rw2_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::RW2_HEADER.as_ptr().cast::<c_void>(),
            port::RW2_HEADER.len() as c_uint,
            header_check_rw2_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_rw2_impl, register_header_check_rw2_impl,
    file_hint_rw2, rust_anything_file_hint_rw2_obj,
    rust_anything_header_check_rw2, rust_anything_register_header_check_rw2,
    c"rw2", c"Panasonic/Leica RAW", port::HINT_RW2
);
