//! C ABI de `src/file_plt.c`, `src/file_pnm.c`, `src/file_prc.c`
//! y `src/file_prd.c`, escrita a mano (mismo patron que
//! `batch45-rs`: el bridge dejo las unidades keep-in-C por
//! ownership del callback `header_check` y de `file_recovery_t`).
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `plt`: sin chequeo; firma larga en offset 2.
//! - `pnm`: TRES checks (pbm/pgm/ppm) con isprint en 5,6,7 y
//!   SEIS firmas registradas en orden.
//! - `prc`: seed==0; time=modificationDate (be32@38).
//! - `prd`: marcas db e4 40 en dos posiciones.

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

const REC_TIME: usize = 2104;
const REC_EXTENSION: usize = 2120;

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
    header_check_plt_impl, register_header_check_plt_impl,
    file_hint_plt, rust_anything_file_hint_plt_obj,
    rust_anything_header_check_plt, rust_anything_register_header_check_plt,
    c"plt", c"Gerber Graphix Advantage", port::HINT_PLT, port::PLT_HEADER.as_slice()
);

// ---------------------------------------------------------------------------
// pnm (tres checks, seis firmas)
// ---------------------------------------------------------------------------

/// Genera un check Netpbm con extension fija (isprint en 5,6,7).
macro_rules! define_pnm_check {
    ($check_impl:ident, $ext_c:expr) => {
        /// `header_check_pb*` (`src/file_pnm.c`).
        ///
        /// # Safety (C ABI)
        /// `buffer` con al menos 8 bytes legibles y
        /// `file_recovery_new` valido (2216 bytes).
        pub unsafe extern "C" fn $check_impl(
            buffer: *const u8,
            buffer_size: c_uint,
            _safe_header_only: c_uint,
            _file_recovery: *const FileRecovery,
            file_recovery_new: *mut FileRecovery,
        ) -> c_int {
            // SAFETY: contrato C; sin tocar si rechaza.
            let slice =
                unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(8)) };
            if !port::pnm_accept(slice) {
                return 0;
            }
            // SAFETY: contrato C.
            unsafe { reset_and_ext(file_recovery_new, $ext_c.as_ptr()) };
            1
        }
    };
}

define_pnm_check!(header_check_pbm_impl, c"pbm");
define_pnm_check!(header_check_pgm_impl, c"pgm");
define_pnm_check!(header_check_ppm_impl, c"ppm");

/// `register_header_check_pnm` (`src/file_pnm.c:101`): seis firmas
/// en el orden P1..P6 con su check correspondiente.
pub unsafe extern "C" fn register_header_check_pnm_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        for (sig, ext) in port::PNM_SIGNATURES {
            let check: HeaderCheckFn = match ext {
                "pgm" => header_check_pgm_impl,
                "ppm" => header_check_ppm_impl,
                _ => header_check_pbm_impl,
            };
            register_header_check(
                0,
                sig.as_ptr().cast::<c_void>(),
                sig.len() as c_uint,
                check,
                file_stat,
            );
        }
    }
}

define_hint!(
    header_check_pbm_impl, register_header_check_pnm_impl,
    file_hint_pnm, rust_anything_file_hint_pnm_obj,
    rust_anything_header_check_pbm, rust_anything_register_header_check_pnm,
    c"pnm", c"Netpbm (PBM/PGM/PPM)", port::HINT_PNM
);

/// Getter harness de `header_check_pgm`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_pgm() -> HeaderCheckFn {
    header_check_pgm_impl
}

/// Getter harness de `header_check_ppm`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_ppm() -> HeaderCheckFn {
    header_check_ppm_impl
}

// ---------------------------------------------------------------------------
// prc
// ---------------------------------------------------------------------------

/// `header_check_prc` (`src/file_prc.c:70`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 72 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_prc_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(port::PRC_HEADER_SIZE))
    };
    let Some(mod_date) = port::prc_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C. time es time_t (i64 en LP64).
    unsafe {
        reset_and_ext(file_recovery_new, c"prc".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_TIME) as *mut i64,
            i64::from(mod_date),
        );
    }
    1
}

/// `register_header_check_prc` (`src/file_prc.c:83`).
pub unsafe extern "C" fn register_header_check_prc_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0x30,
            port::PRC_HEADER.as_ptr().cast::<c_void>(),
            port::PRC_HEADER.len() as c_uint,
            header_check_prc_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_prc_impl, register_header_check_prc_impl,
    file_hint_prc, rust_anything_file_hint_prc_obj,
    rust_anything_header_check_prc, rust_anything_register_header_check_prc,
    c"prc", c"PalmOS application", port::HINT_PRC
);

// ---------------------------------------------------------------------------
// prd
// ---------------------------------------------------------------------------

/// `header_check_prd` (`src/file_prd.c:53`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 0x18 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_prd_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(0x18)) };
    if !port::prd_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"prd".as_ptr()) };
    1
}

/// `register_header_check_prd` (`src/file_prd.c:64`).
pub unsafe extern "C" fn register_header_check_prd_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::PRD_HEADER.as_ptr().cast::<c_void>(),
            port::PRD_HEADER.len() as c_uint,
            header_check_prd_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_prd_impl, register_header_check_prd_impl,
    file_hint_prd, rust_anything_file_hint_prd_obj,
    rust_anything_header_check_prd, rust_anything_register_header_check_prd,
    c"prd", c"Paessler PRTG", port::HINT_PRD
);
