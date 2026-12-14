//! C ABI de `src/file_xz.c`, `src/file_z2d.c`, `src/file_zcode.c`
//! y `src/file_zpr.c`, escrita a mano (mismo patron que
//! `batch70-rs`: el bridge dejo las unidades keep-in-C por
//! ownership del callback `header_check` y de `file_recovery_t`).
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `xz`: sin chequeo previo; min=9; footer propio "YZ".
//! - `z2d`: cinco pares antes del reset; firma en 0x28.
//! - `zcode`: simple sin chequeo.
//! - `zpr`: "RPZ" en 0x4c antes del reset.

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

// ---------------------------------------------------------------------------
// xz (+ file_check_xz via file_search_footer)
// ---------------------------------------------------------------------------

/// `file_check_xz` (`src/file_xz.c:53`).
///
/// # Safety (C ABI)
/// `rec` valido con `handle` abierto, como en C.
pub unsafe extern "C" fn file_check_xz_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        file_search_footer(
            rec,
            port::XZ_FOOTER.as_ptr().cast::<c_void>(),
            port::XZ_FOOTER.len() as c_uint,
            0,
        );
    }
}

/// `header_check_xz` (`src/file_xz.c:65`): sin chequeo previo.
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_xz_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"xz".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_xz_impl,
        );
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, port::XZ_MIN);
    }
    1
}

/// `register_header_check_xz` (`src/file_xz.c:76`).
pub unsafe extern "C" fn register_header_check_xz_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::XZ_HEADER.as_ptr().cast::<c_void>(),
            port::XZ_HEADER.len() as c_uint,
            header_check_xz_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_xz_impl, register_header_check_xz_impl,
    file_hint_xz, rust_anything_file_hint_xz_obj,
    rust_anything_header_check_xz, rust_anything_register_header_check_xz,
    c"xz", c"xz Archive", port::HINT_XZ
);

/// Getter harness de `file_check_xz`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_xz() -> FileCheckFn {
    file_check_xz_impl
}

// ---------------------------------------------------------------------------
// z2d
// ---------------------------------------------------------------------------

/// `header_check_z2d` (`src/file_z2d.c:53`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 0x4a bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_z2d_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(0x4a)) };
    if !port::z2d_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"z2d".as_ptr()) };
    1
}

/// `register_header_check_z2d` (`src/file_z2d.c:66`).
pub unsafe extern "C" fn register_header_check_z2d_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0x28,
            port::Z2D_HEADER.as_ptr().cast::<c_void>(),
            port::Z2D_HEADER.len() as c_uint,
            header_check_z2d_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_z2d_impl, register_header_check_z2d_impl,
    file_hint_z2d, rust_anything_file_hint_z2d_obj,
    rust_anything_header_check_z2d, rust_anything_register_header_check_z2d,
    c"z2d", c"ZeroCad", port::HINT_Z2D
);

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
    header_check_zcode_impl, register_header_check_zcode_impl,
    file_hint_zcode, rust_anything_file_hint_zcode_obj,
    rust_anything_header_check_zcode, rust_anything_register_header_check_zcode,
    c"zcode", c"Zortrax 3D printing", port::HINT_ZCODE, port::ZCODE_HEADER.as_slice()
);

// ---------------------------------------------------------------------------
// zpr
// ---------------------------------------------------------------------------

/// `header_check_zpr` (`src/file_zpr.c:53`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 0x4f bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_zpr_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(0x4f)) };
    if !port::zpr_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"zpr".as_ptr()) };
    1
}

/// `register_header_check_zpr` (`src/file_zpr.c:64`).
pub unsafe extern "C" fn register_header_check_zpr_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            b"ZBrush File.".as_ptr().cast::<c_void>(),
            12,
            header_check_zpr_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_zpr_impl, register_header_check_zpr_impl,
    file_hint_zpr, rust_anything_file_hint_zpr_obj,
    rust_anything_header_check_zpr, rust_anything_register_header_check_zpr,
    c"zpr", c"ZBrush", port::HINT_ZPR
);
