//! C ABI de `src/file_raf.c`, `src/file_rar.c`, `src/file_raw.c`
//! y `src/file_rdc.c`, escrita a mano (mismo patron que
//! `batch50-rs`: el bridge dejo las unidades keep-in-C por
//! ownership del callback `header_check` y de `file_recovery_t`).
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `raf`: calc=maximo de tramos; file_check_size_min externo.
//! - `rar`: DOS checks (1.5/5.0) con file_check propios salvo
//!   con contrasena (bit 0x80 en buffer[0xa]).
//! - `raw`/`rdc`: simples sin chequeo.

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
    fn file_check_size_min(rec: *mut FileRecovery);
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
// raf
// ---------------------------------------------------------------------------

/// `header_check_raf` (`src/file_raf.c:71`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 108 bytes legibles y
/// `file_recovery_new` valido (2216 bytes), como exige el C.
pub unsafe extern "C" fn header_check_raf_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(port::RAF_HEADER_SIZE))
    };
    let Some(calc) = port::raf_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"raf".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_size_min,
        );
    }
    1
}

/// `register_header_check_raf` (`src/file_raf.c:119`).
pub unsafe extern "C" fn register_header_check_raf_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::RAF_HEADER.as_ptr().cast::<c_void>(),
            port::RAF_HEADER.len() as c_uint,
            header_check_raf_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_raf_impl, register_header_check_raf_impl,
    file_hint_raf, rust_anything_file_hint_raf_obj,
    rust_anything_header_check_raf, rust_anything_register_header_check_raf,
    c"raf", c"Raw Fujifilm picture", port::HINT_RAF
);

// ---------------------------------------------------------------------------
// rar (dos checks con footers propios)
// ---------------------------------------------------------------------------

/// `file_check_rar15fmt` (`src/file_rar.c:56`).
///
/// # Safety (C ABI)
/// `rec` valido con `handle` abierto, como en C.
pub unsafe extern "C" fn file_check_rar15fmt_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        file_search_footer(
            rec,
            port::RAR15_FOOTER.as_ptr().cast::<c_void>(),
            port::RAR15_FOOTER.len() as c_uint,
            0,
        );
    }
}

/// `file_check_rar50fmt` (`src/file_rar.c:88`).
///
/// # Safety (C ABI)
/// `rec` valido con `handle` abierto, como en C.
pub unsafe extern "C" fn file_check_rar50fmt_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        file_search_footer(
            rec,
            port::RAR50_FOOTER.as_ptr().cast::<c_void>(),
            port::RAR50_FOOTER.len() as c_uint,
            0,
        );
    }
}

/// Genera un check RAR (min + file_check salvo contrasena).
macro_rules! define_rar_check {
    ($check_impl:ident, $fc_impl:ident, $min:expr) => {
        /// `header_check_rar*fmt` (`src/file_rar.c`).
        ///
        /// # Safety (C ABI)
        /// `buffer` con al menos 11 bytes legibles y
        /// `file_recovery_new` valido (2216 bytes).
        pub unsafe extern "C" fn $check_impl(
            buffer: *const u8,
            buffer_size: c_uint,
            _safe_header_only: c_uint,
            _file_recovery: *const FileRecovery,
            file_recovery_new: *mut FileRecovery,
        ) -> c_int {
            // SAFETY: contrato C.
            let flags = unsafe { *buffer.add(0xa) };
            unsafe {
                reset_and_ext(file_recovery_new, c"rar".as_ptr());
                let base = file_recovery_new as *mut u8;
                std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, $min);
                if flags & port::RAR_PASSWORD_FLAG == 0 {
                    std::ptr::write_unaligned(
                        base.add(REC_FILE_CHECK) as *mut FileCheckFn,
                        $fc_impl,
                    );
                }
            }
            let _ = buffer_size;
            1
        }
    };
}

define_rar_check!(header_check_rar15fmt_impl, file_check_rar15fmt_impl, port::RAR15_MIN);
define_rar_check!(header_check_rar50fmt_impl, file_check_rar50fmt_impl, port::RAR50_MIN);

/// `register_header_check_rar` (`src/file_rar.c:113`): dos firmas.
pub unsafe extern "C" fn register_header_check_rar_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::RAR15_HEADER.as_ptr().cast::<c_void>(),
            port::RAR15_HEADER.len() as c_uint,
            header_check_rar15fmt_impl,
            file_stat,
        );
        register_header_check(
            0,
            port::RAR50_HEADER.as_ptr().cast::<c_void>(),
            port::RAR50_HEADER.len() as c_uint,
            header_check_rar50fmt_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_rar15fmt_impl, register_header_check_rar_impl,
    file_hint_rar, rust_anything_file_hint_rar_obj,
    rust_anything_header_check_rar15fmt, rust_anything_register_header_check_rar,
    c"rar", c"Rar archive", port::HINT_RAR
);

/// Getter harness de `header_check_rar50fmt`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_rar50fmt() -> HeaderCheckFn {
    header_check_rar50fmt_impl
}

/// Getter harness de `file_check_rar15fmt`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_rar15fmt() -> FileCheckFn {
    file_check_rar15fmt_impl
}

/// Getter harness de `file_check_rar50fmt`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_rar50fmt() -> FileCheckFn {
    file_check_rar50fmt_impl
}

define_simple!(
    header_check_raw_impl, register_header_check_raw_impl,
    file_hint_raw, rust_anything_file_hint_raw_obj,
    rust_anything_header_check_raw, rust_anything_register_header_check_raw,
    c"raw", c"Contax picture RAW", port::HINT_RAW, port::RAW_HEADER.as_slice()
);

define_simple!(
    header_check_rdc_impl, register_header_check_rdc_impl,
    file_hint_rdc, rust_anything_file_hint_rdc_obj,
    rust_anything_header_check_rdc, rust_anything_register_header_check_rdc,
    c"rdc", c"Rollei picture", port::HINT_RDC, port::RDC_HEADER.as_slice()
);
