//! C ABI de `src/file_ctg.c`, `src/file_cwk.c`, `src/file_dar.c` y
//! `src/file_dat.c`, escrita a mano (mismo patron que `batch7-rs`:
//! el bridge dejo las unidades keep-in-C por ownership del callback
//! `header_check` y de `file_recovery_t`). Todo el `unsafe` vive en
//! este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma(s)
//! exacta(s), y checks fieles:
//! - `ctg`: reset+extension+1 (hint recover=0, firma en offset 1).
//! - `cwk`: valida reserved0/reserved1 antes del reset; fija
//!   `file_check_cwk` (footer f0f1f2f3+4 via file_search_footer).
//! - `dar`: valida bytes 14/15 antes del reset.
//! - `dat`: CUATRO registros (dat/datIE/history4/history10) con
//!   checks distintos; datIE fija calc + callbacks Size compartidos.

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
    header_check_ctg_impl, register_header_check_ctg_impl,
    file_hint_ctg, rust_anything_file_hint_ctg_obj,
    rust_anything_header_check_ctg, rust_anything_register_header_check_ctg,
    c"ctg", c"Canon catalog", port::HINT_CTG, port::CTG_HEADER.as_slice()
);

// ---------------------------------------------------------------------------
// cwk (+ file_check_cwk via file_search_footer)
// ---------------------------------------------------------------------------

/// `file_check_cwk` (`src/file_cwk.c:56`).
///
/// # Safety (C ABI)
/// `rec` valido con `handle` abierto, como en C.
pub unsafe extern "C" fn file_check_cwk_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        file_search_footer(
            rec,
            port::CWK_FOOTER.as_ptr().cast::<c_void>(),
            port::CWK_FOOTER.len() as c_uint,
            port::CWK_FOOTER_EXTRA,
        );
    }
}

/// `header_check_cwk` (`src/file_cwk.c:68`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 50 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_cwk_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= sizeof(cwk_header)=50).
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(50))
    };
    if !port::cwk_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"cwk".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_cwk_impl,
        );
    }
    1
}

/// `register_header_check_cwk` (`src/file_cwk.c:82`): firma en 4.
pub unsafe extern "C" fn register_header_check_cwk_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            4,
            c"BOBO".as_ptr().cast::<c_void>(),
            4,
            header_check_cwk_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_cwk_impl, register_header_check_cwk_impl,
    file_hint_cwk, rust_anything_file_hint_cwk_obj,
    rust_anything_header_check_cwk, rust_anything_register_header_check_cwk,
    c"cwk", c"AppleWorks", port::HINT_CWK
);

/// Getter harness de `file_check_cwk`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_cwk() -> FileCheckFn {
    file_check_cwk_impl
}

// ---------------------------------------------------------------------------
// dar
// ---------------------------------------------------------------------------

/// `header_check_dar` (`src/file_dar.c:52`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 16 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_dar_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= 0x10); sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(16))
    };
    if !port::dar_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"dar".as_ptr()) };
    1
}

/// `register_header_check_dar` (`src/file_dar.c:63`).
pub unsafe extern "C" fn register_header_check_dar_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::DAR_HEADER.as_ptr().cast::<c_void>(),
            port::DAR_HEADER.len() as c_uint,
            header_check_dar_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_dar_impl, register_header_check_dar_impl,
    file_hint_dar, rust_anything_file_hint_dar_obj,
    rust_anything_header_check_dar, rust_anything_register_header_check_dar,
    c"dar", c"dar archive", port::HINT_DAR
);

// ---------------------------------------------------------------------------
// dat (cuatro registros, tres checks)
// ---------------------------------------------------------------------------

/// `header_check_dat` (`src/file_dat.c:52`): min=8, sin chequeo.
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_dat_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"dat".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, port::DAT_MIN);
    }
    1
}

/// `header_check_datIE` (`src/file_dat.c:68`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 0x20 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_datie_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= 0x20); sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(0x20))
    };
    let Some(size) = port::datie_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"dat".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, port::DATIE_MIN);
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

/// `header_check_dat_history4` (`src/file_dat.c:90`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 0x30+12 bytes legibles.
pub unsafe extern "C" fn header_check_dat_history4_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(0x30 + 12))
    };
    if !port::dat_history_ok(slice, 0x30) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"dat".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, port::DAT_HISTORY4_MIN);
    }
    1
}

/// `header_check_dat_history10` (`src/file_dat.c:106`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 0x36+12 bytes legibles.
pub unsafe extern "C" fn header_check_dat_history10_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(0x36 + 12))
    };
    if !port::dat_history_ok(slice, 0x36) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"dat".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, port::DAT_HISTORY10_MIN);
    }
    1
}

/// Firma corta de `header_check_dat` (`src/file_dat.c:121`).
pub const DAT_HEADER: [u8; 8] = [0x30, 0x7e, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];

/// `register_header_check_dat` (`src/file_dat.c:119`): cuatro firmas.
pub unsafe extern "C" fn register_header_check_dat_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            DAT_HEADER.as_ptr().cast::<c_void>(),
            DAT_HEADER.len() as c_uint,
            header_check_dat_impl,
            file_stat,
        );
        register_header_check(
            0,
            c"Client UrlCache MMF Ver 5.2".as_ptr().cast::<c_void>(),
            0x1c,
            header_check_datie_impl,
            file_stat,
        );
        register_header_check(
            4,
            port::DAT_HISTORY_SIG.as_ptr().cast::<c_void>(),
            8,
            header_check_dat_history4_impl,
            file_stat,
        );
        register_header_check(
            10,
            port::DAT_HISTORY_SIG.as_ptr().cast::<c_void>(),
            8,
            header_check_dat_history10_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_dat_impl, register_header_check_dat_impl,
    file_hint_dat, rust_anything_file_hint_dat_obj,
    rust_anything_header_check_dat, rust_anything_register_header_check_dat,
    c"dat", c"IE History, Glavna Knjiga account data", port::HINT_DAT
);

/// Getter harness de `header_check_datIE`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_datie() -> HeaderCheckFn {
    header_check_datie_impl
}

/// Getter harness de `header_check_dat_history4`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_dat_history4() -> HeaderCheckFn {
    header_check_dat_history4_impl
}

/// Getter harness de `header_check_dat_history10`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_dat_history10() -> HeaderCheckFn {
    header_check_dat_history10_impl
}
