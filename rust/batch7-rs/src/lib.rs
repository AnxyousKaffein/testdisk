//! C ABI de `src/file_compress.c`, `src/file_cow.c`, `src/file_crw.c`
//! y `src/file_csh.c`, escrita a mano (mismo patron que `batch6-rs`:
//! el bridge dejo las unidades keep-in-C por ownership del callback
//! `header_check` y de `file_recovery_t`). Todo el `unsafe` vive en
//! este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma(s)
//! exacta(s), y checks fieles:
//! - `compress`/`csh`: reset+extension+1 (sin chequeo previo).
//! - `cow`: qcow1 fija `time`+`min`; qcow2 fija `min` (max de offsets).
//! - `crw`: valida endian+HEAPCCDR antes del reset; fija
//!   `file_check_crw` (footer via `file_search_footer` externa).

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
    header_check_compress_impl, register_header_check_compress_impl,
    file_hint_compress, rust_anything_file_hint_compress_obj,
    rust_anything_header_check_compress, rust_anything_register_header_check_compress,
    c"cp_", c"MS compress file (SZDD)", port::HINT_COMPRESS, port::COMPRESS_HEADER.as_slice()
);
define_simple!(
    header_check_csh_impl, register_header_check_csh_impl,
    file_hint_csh, rust_anything_file_hint_csh_obj,
    rust_anything_header_check_csh, rust_anything_register_header_check_csh,
    c"csh", c"Adobe Custom shapes", port::HINT_CSH, port::CSH_HEADER.as_slice()
);

// ---------------------------------------------------------------------------
// cow (qcow1 + qcow2)
// ---------------------------------------------------------------------------

/// `header_check_qcow1` (`src/file_cow.c:92`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 46 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_qcow1_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= sizeof(QCowHeader_t)=46).
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(46))
    };
    let Some((mtime, min_size)) = port::qcow1_info(slice) else {
        // En C esto seria UB (buffer corto); aqui rechazo sin tocar.
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"cow".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_TIME) as *mut i64, i64::from(mtime));
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, min_size);
    }
    1
}

/// `header_check_qcow2` (`src/file_cow.c:116`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 72 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_qcow2_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= sizeof(QCowHeader2_t)=72).
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(72))
    };
    let Some(min_size) = port::qcow2_min_size(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"cow".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, min_size);
    }
    1
}

/// `register_header_check_cow` (`src/file_cow.c:142`): tres firmas.
pub unsafe extern "C" fn register_header_check_cow_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C; v2 y v3 comparten check, como en el C.
    unsafe {
        register_header_check(
            0,
            port::COW_SIG_V1.as_ptr().cast::<c_void>(),
            8,
            header_check_qcow1_impl,
            file_stat,
        );
        register_header_check(
            0,
            port::COW_SIG_V2.as_ptr().cast::<c_void>(),
            8,
            header_check_qcow2_impl,
            file_stat,
        );
        register_header_check(
            0,
            port::COW_SIG_V3.as_ptr().cast::<c_void>(),
            8,
            header_check_qcow2_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_qcow1_impl, register_header_check_cow_impl,
    file_hint_cow, rust_anything_file_hint_cow_obj,
    rust_anything_header_check_cow, rust_anything_register_header_check_cow,
    c"cow", c"Qemu Image", port::HINT_COW
);

/// Getter harness de `header_check_qcow2`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_qcow2() -> HeaderCheckFn {
    header_check_qcow2_impl
}

// ---------------------------------------------------------------------------
// crw (+ file_check_crw via file_search_footer)
// ---------------------------------------------------------------------------

/// `file_check_crw` (`src/file_crw.c:45`).
///
/// # Safety (C ABI)
/// `rec` valido con `handle` abierto, como en C.
pub unsafe extern "C" fn file_check_crw_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        file_search_footer(
            rec,
            port::CRW_FOOTER.as_ptr().cast::<c_void>(),
            port::CRW_FOOTER.len() as c_uint,
            port::CRW_FOOTER_EXTRA,
        );
    }
}

/// `header_check_crw` (`src/file_crw.c:56`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 14 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_crw_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= 14); sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(14))
    };
    if !port::crw_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"crw".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_crw_impl,
        );
    }
    1
}

/// `register_header_check_crw` (`src/file_crw.c:66`): II + MM.
pub unsafe extern "C" fn register_header_check_crw_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C (en este build, MM siempre: sin FRAMAC).
    unsafe {
        register_header_check(
            0,
            c"II".as_ptr().cast::<c_void>(),
            2,
            header_check_crw_impl,
            file_stat,
        );
        register_header_check(
            0,
            c"MM".as_ptr().cast::<c_void>(),
            2,
            header_check_crw_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_crw_impl, register_header_check_crw_impl,
    file_hint_crw, rust_anything_file_hint_crw_obj,
    rust_anything_header_check_crw, rust_anything_register_header_check_crw,
    c"crw", c"Canon Raw picture", port::HINT_CRW
);

/// Getter harness de `file_check_crw`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_crw() -> FileCheckFn {
    file_check_crw_impl
}
