//! C ABI de `src/file_dcm.c`, `src/file_ddf.c`, `src/file_dex.c` y
//! `src/file_djv.c`, escrita a mano (mismo patron que `batch9-rs`:
//! el bridge dejo las unidades keep-in-C por ownership del callback
//! `header_check` y de `file_recovery_t`). Todo el `unsafe` vive en
//! este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma(s)
//! exacta(s), y checks fieles:
//! - `dcm`: reset+extension+1 (firma en 0x80).
//! - `ddf`: tres checks por version; el aux fija `time` via la
//!   externa `get_time_from_YYYY_MM_DD_HHMMSS` si hay separadores.
//! - `dex`/`djv`: validan tamanos antes del reset; fijan calc +
//!   callbacks Size compartidos.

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
    fn get_time_from_YYYY_MM_DD_HHMMSS(date_asc: *const c_char) -> i64;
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

define_simple!(
    header_check_dcm_impl, register_header_check_dcm_impl,
    file_hint_dcm, rust_anything_file_hint_dcm_obj,
    rust_anything_header_check_dcm, rust_anything_register_header_check_dcm,
    c"dcm", c"Digital Imaging and Communications in Medicine (DICOM)", port::HINT_DCM, port::DCM_HEADER.as_slice()
);

// ---------------------------------------------------------------------------
// ddf (tres checks + aux con fecha)
// ---------------------------------------------------------------------------

/// `header_check_aux` (`src/file_ddf.c:92`): reset + extension +
/// time si los separadores de fecha casan.
///
/// # Safety (C ABI)
/// `buffer` con al menos 512 bytes legibles y `rec` valido.
unsafe fn header_check_ddf_aux(buffer: *const u8, rec: *mut FileRecovery) -> c_int {
    // SAFETY: contrato C (buffer de 512B del motor).
    let slice = unsafe { std::slice::from_raw_parts(buffer, port::DDF_HEADER_SIZE) };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(rec, c"ddf".as_ptr());
        if port::ddf_date_ok(slice) {
            let date_ptr = buffer.add(port::DDF_DATE_OFF) as *const c_char;
            let t = get_time_from_YYYY_MM_DD_HHMMSS(date_ptr);
            std::ptr::write_unaligned((rec as *mut u8).add(REC_TIME) as *mut i64, t);
        }
    }
    1
}

/// Macro para los tres checks ddf (misma forma, predicado distinto).
macro_rules! define_ddf_check {
    ($name:ident, $pred:expr) => {
        /// `header_check_ddf*` (`src/file_ddf.c`).
        ///
        /// # Safety (C ABI)
        /// `buffer` con al menos 512 bytes legibles y `rec` valido.
        pub unsafe extern "C" fn $name(
            buffer: *const u8,
            buffer_size: c_uint,
            _safe_header_only: c_uint,
            _file_recovery: *const FileRecovery,
            file_recovery_new: *mut FileRecovery,
        ) -> c_int {
            // SAFETY: contrato C (buffer_size >= sizeof(MasterHeader)).
            let slice = unsafe {
                std::slice::from_raw_parts(
                    buffer,
                    (buffer_size as usize).min(port::DDF_HEADER_SIZE),
                )
            };
            if !$pred(slice) {
                return 0;
            }
            // SAFETY: contrato C.
            unsafe { header_check_ddf_aux(buffer, file_recovery_new) }
        }
    };
}

define_ddf_check!(header_check_ddf3_impl, port::ddf34_accept);
define_ddf_check!(header_check_ddf4_impl, port::ddf34_accept);
define_ddf_check!(header_check_ddf5_impl, port::ddf5_accept);

/// `register_header_check_ddf` (`src/file_ddf.c:147`): tres firmas.
pub unsafe extern "C" fn register_header_check_ddf_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::DDF3_SIG.as_ptr().cast::<c_void>(),
            4,
            header_check_ddf3_impl,
            file_stat,
        );
        register_header_check(
            0,
            port::DDF4_SIG.as_ptr().cast::<c_void>(),
            4,
            header_check_ddf4_impl,
            file_stat,
        );
        register_header_check(
            0,
            port::DDF5_SIG.as_ptr().cast::<c_void>(),
            4,
            header_check_ddf5_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_ddf3_impl, register_header_check_ddf_impl,
    file_hint_ddf, rust_anything_file_hint_ddf_obj,
    rust_anything_header_check_ddf, rust_anything_register_header_check_ddf,
    c"ddf", c"Didson Data File", port::HINT_DDF
);

/// Getter harness de `header_check_ddf4`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_ddf4() -> HeaderCheckFn {
    header_check_ddf4_impl
}

/// Getter harness de `header_check_ddf5`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_ddf5() -> HeaderCheckFn {
    header_check_ddf5_impl
}

// ---------------------------------------------------------------------------
// dex
// ---------------------------------------------------------------------------

/// `header_check_dex` (`src/file_dex.c:68`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 112 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_dex_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= sizeof(dex_header)).
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(112))
    };
    let Some(size) = port::dex_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"dex".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, size);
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

/// `register_header_check_dex` (`src/file_dex.c:87`).
pub unsafe extern "C" fn register_header_check_dex_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            c"dex\n".as_ptr().cast::<c_void>(),
            4,
            header_check_dex_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_dex_impl, register_header_check_dex_impl,
    file_hint_dex, rust_anything_file_hint_dex_obj,
    rust_anything_header_check_dex, rust_anything_register_header_check_dex,
    c"dex", c"Dalvik", port::HINT_DEX
);

// ---------------------------------------------------------------------------
// djv
// ---------------------------------------------------------------------------

/// `header_check_djv` (`src/file_djv.c:52`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 12 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_djv_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= sizeof(djv_header)=12).
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(12))
    };
    let Some(calc) = port::djv_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"djv".as_ptr());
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
    1
}

/// `register_header_check_djv` (`src/file_djv.c:66`).
pub unsafe extern "C" fn register_header_check_djv_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            c"AT&TFORM".as_ptr().cast::<c_void>(),
            8,
            header_check_djv_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_djv_impl, register_header_check_djv_impl,
    file_hint_djv, rust_anything_file_hint_djv_obj,
    rust_anything_header_check_djv, rust_anything_register_header_check_djv,
    c"djv", c"DjVu", port::HINT_DJV
);
