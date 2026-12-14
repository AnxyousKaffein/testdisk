//! C ABI de `src/file_tph.c`, `src/file_tpl.c`, `src/file_ttf.c`
//! y `src/file_tz.c`, escrita a mano (mismo patron que
//! `batch60-rs`: el bridge dejo las unidades keep-in-C por
//! ownership del callback `header_check` y de `file_recovery_t`).
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `tph`: isprint en 20..24 antes del reset; footer propio.
//! - `tpl`: simple sin chequeo.
//! - `ttf`: validacion completa de offset table; calc+Size
//!   solo si el directorio cabe en el buffer.
//! - `tz`: simple; DOS firmas (v1/v2).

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
// tph (+ file_check_tph via file_search_footer)
// ---------------------------------------------------------------------------

/// `file_check_tph` (`src/file_tph.c:54`).
///
/// # Safety (C ABI)
/// `rec` valido con `handle` abierto, como en C.
pub unsafe extern "C" fn file_check_tph_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        file_search_footer(
            rec,
            port::TPH_FOOTER.as_ptr().cast::<c_void>(),
            port::TPH_FOOTER.len() as c_uint,
            port::TPH_FOOTER_EXTRA,
        );
    }
}

/// `header_check_tph` (`src/file_tph.c:70`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 24 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_tph_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(24)) };
    if !port::tph_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"tph".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_tph_impl,
        );
    }
    1
}

/// `register_header_check_tph` (`src/file_tph.c:80`).
pub unsafe extern "C" fn register_header_check_tph_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::TPH_HEADER.as_ptr().cast::<c_void>(),
            port::TPH_HEADER.len() as c_uint,
            header_check_tph_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_tph_impl, register_header_check_tph_impl,
    file_hint_tph, rust_anything_file_hint_tph_obj,
    rust_anything_header_check_tph, rust_anything_register_header_check_tph,
    c"tph", c"Pro/ENGINEER ToolPath", port::HINT_TPH
);

/// Getter harness de `file_check_tph`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_tph() -> FileCheckFn {
    file_check_tph_impl
}

define_simple!(
    header_check_tpl_impl, register_header_check_tpl_impl,
    file_hint_tpl, rust_anything_file_hint_tpl_obj,
    rust_anything_header_check_tpl, rust_anything_register_header_check_tpl,
    c"tpl", c"Adobe Tool Preset", port::HINT_TPL, port::TPL_HEADER.as_slice()
);

// ---------------------------------------------------------------------------
// ttf
// ---------------------------------------------------------------------------

/// `header_check_ttf` (`src/file_ttf.c:93`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 12 bytes legibles (en la practica un
/// bloque entero) y `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_ttf_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let Some(calc) = port::ttf_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"ttf".as_ptr());
        if let Some(calc) = calc {
            let base = file_recovery_new as *mut u8;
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
    }
    1
}

/// `register_header_check_ttf` (`src/file_ttf.c:146`).
pub unsafe extern "C" fn register_header_check_ttf_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::TTF_HEADER.as_ptr().cast::<c_void>(),
            port::TTF_HEADER.len() as c_uint,
            header_check_ttf_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_ttf_impl, register_header_check_ttf_impl,
    file_hint_ttf, rust_anything_file_hint_ttf_obj,
    rust_anything_header_check_ttf, rust_anything_register_header_check_ttf,
    c"ttf", c"TrueType Font", port::HINT_TTF
);

// ---------------------------------------------------------------------------
// tz (dos firmas, check simple)
// ---------------------------------------------------------------------------

/// `header_check_tz` (`src/file_tz.c:56`): simple.
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_tz_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"tz".as_ptr()) };
    1
}

/// `register_header_check_tz` (`src/file_tz.c:63`): dos firmas.
pub unsafe extern "C" fn register_header_check_tz_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::TZ_HEADER.as_ptr().cast::<c_void>(),
            port::TZ_HEADER.len() as c_uint,
            header_check_tz_impl,
            file_stat,
        );
        register_header_check(
            0,
            port::TZ2_HEADER.as_ptr().cast::<c_void>(),
            port::TZ2_HEADER.len() as c_uint,
            header_check_tz_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_tz_impl, register_header_check_tz_impl,
    file_hint_tz, rust_anything_file_hint_tz_obj,
    rust_anything_header_check_tz, rust_anything_register_header_check_tz,
    c"tz", c"Timezone info", port::HINT_TZ
);
