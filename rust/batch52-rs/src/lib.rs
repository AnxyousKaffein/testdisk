//! C ABI de `src/file_reg.c`, `src/file_res.c`, `src/file_rfp.c`
//! y `src/file_rm.c`, escrita a mano (mismo patron que
//! `batch51-rs`: el bridge dejo las unidades keep-in-C por
//! ownership del callback `header_check` y de `file_recovery_t`).
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `reg`: DOS checks (NT con fecha vía `td_ntfs2utc` externa;
//!   9x con bloque RGDB). min=0x1000 en ambos.
//! - `res`/`rfp`: simples sin chequeo.
//! - `rm`: header_nbr be32@14 >= 3 antes del reset.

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
    fn td_ntfs2utc(ntfstime: i64) -> i64;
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
// reg (dos checks)
// ---------------------------------------------------------------------------

/// `header_check_reg_9x` (`src/file_reg.c:81`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 0x10 bytes legibles (en la practica un
/// bloque entero) y `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_reg_9x_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    if !port::reg9x_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"reg".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_MIN_FILESIZE) as *mut u64,
            port::REG_MIN,
        );
    }
    1
}

/// `header_check_reg_nt` (`src/file_reg.c:124`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 512 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_reg_nt_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(port::REGF_HEADER_SIZE))
    };
    if !port::regnt_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"reg".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, port::REG_MIN);
        let bytes = std::slice::from_raw_parts(buffer, (buffer_size as usize).min(20));
        let raw = i64::from_le_bytes([
            bytes[port::REGF_MODTIME_OFF],
            bytes[port::REGF_MODTIME_OFF + 1],
            bytes[port::REGF_MODTIME_OFF + 2],
            bytes[port::REGF_MODTIME_OFF + 3],
            bytes[port::REGF_MODTIME_OFF + 4],
            bytes[port::REGF_MODTIME_OFF + 5],
            bytes[port::REGF_MODTIME_OFF + 6],
            bytes[port::REGF_MODTIME_OFF + 7],
        ]);
        let t = td_ntfs2utc(raw);
        std::ptr::write_unaligned(base.add(REC_TIME) as *mut i64, t);
    }
    1
}

/// `register_header_check_reg` (`src/file_reg.c:141`): dos firmas.
pub unsafe extern "C" fn register_header_check_reg_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::REG_NT_HEADER.as_ptr().cast::<c_void>(),
            port::REG_NT_HEADER.len() as c_uint,
            header_check_reg_nt_impl,
            file_stat,
        );
        register_header_check(
            0,
            port::REG_9X_HEADER.as_ptr().cast::<c_void>(),
            port::REG_9X_HEADER.len() as c_uint,
            header_check_reg_9x_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_reg_nt_impl, register_header_check_reg_impl,
    file_hint_reg, rust_anything_file_hint_reg_obj,
    rust_anything_header_check_reg_nt, rust_anything_register_header_check_reg,
    c"reg", c"Windows Registry", port::HINT_REG
);

/// Getter harness de `header_check_reg_9x`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_reg_9x() -> HeaderCheckFn {
    header_check_reg_9x_impl
}

define_simple!(
    header_check_res_impl, register_header_check_res_impl,
    file_hint_res, rust_anything_file_hint_res_obj,
    rust_anything_header_check_res, rust_anything_register_header_check_res,
    c"res", c"Microsoft Visual Studio Resource file", port::HINT_RES, port::RES_HEADER.as_slice()
);

define_simple!(
    header_check_rfp_impl, register_header_check_rfp_impl,
    file_hint_rfp, rust_anything_file_hint_rfp_obj,
    rust_anything_header_check_rfp, rust_anything_register_header_check_rfp,
    c"rfp", c"RoboForm", port::HINT_RFP, port::RFP_HEADER.as_slice()
);

// ---------------------------------------------------------------------------
// rm
// ---------------------------------------------------------------------------

/// `header_check_rm` (`src/file_rm.c:63`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 18 bytes legibles y
/// `file_recovery_new` valido (2216 bytes), como exige el C.
pub unsafe extern "C" fn header_check_rm_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(port::RM_HEADER_SIZE))
    };
    if !port::rm_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"rm".as_ptr()) };
    1
}

/// `register_header_check_rm` (`src/file_rm.c:75`).
pub unsafe extern "C" fn register_header_check_rm_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::RM_HEADER.as_ptr().cast::<c_void>(),
            port::RM_HEADER.len() as c_uint,
            header_check_rm_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_rm_impl, register_header_check_rm_impl,
    file_hint_rm, rust_anything_file_hint_rm_obj,
    rust_anything_header_check_rm, rust_anything_register_header_check_rm,
    c"rm", c"Real Audio", port::HINT_RM
);
