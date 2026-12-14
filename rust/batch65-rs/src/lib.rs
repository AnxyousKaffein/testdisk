//! C ABI de `src/file_wee.c`, `src/file_wim.c`, `src/file_win.c`
//! y `src/file_wks.c`, escrita a mano (mismo patron que
//! `batch64-rs`: el bridge dejo las unidades keep-in-C por
//! ownership del callback `header_check` y de `file_recovery_t`).
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `wee`: marca secundaria en 0x1a/0x1b; footer propio
//!   (extra 17).
//! - `wim`: calc por wim_max sobre 4 reshdr; calc+Size.
//! - `win`: sin chequeo previo; data_check propio con
//!   UTFsize transliterado (externo en C: `utfsize.c`).
//! - `wks`: dos checks/firmas (wks/wk4).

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

/// `DC_CONTINUE`/`DC_STOP` (`src/filegen.h:45`).
const DC_CONTINUE: c_int = 1;
const DC_STOP: c_int = 2;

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
    fn UTFsize(buffer: *const u8, buf_len: c_uint) -> c_int;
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

// ---------------------------------------------------------------------------
// wee (+ file_check_wee via file_search_footer)
// ---------------------------------------------------------------------------

/// `file_check_wee` (`src/file_wee.c:53`).
///
/// # Safety (C ABI)
/// `rec` valido con `handle` abierto, como en C.
pub unsafe extern "C" fn file_check_wee_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        file_search_footer(
            rec,
            port::WEE_HEADER.as_ptr().cast::<c_void>(),
            port::WEE_HEADER.len() as c_uint,
            port::WEE_FOOTER_EXTRA,
        );
    }
}

/// `header_check_wee` (`src/file_wee.c:68`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 0x25 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_wee_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(0x25)) };
    if !port::wee_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"wee".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_wee_impl,
        );
    }
    1
}

/// `register_header_check_wee` (`src/file_wee.c:80`).
pub unsafe extern "C" fn register_header_check_wee_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::WEE_HEADER.as_ptr().cast::<c_void>(),
            port::WEE_HEADER.len() as c_uint,
            header_check_wee_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_wee_impl, register_header_check_wee_impl,
    file_hint_wee, rust_anything_file_hint_wee_obj,
    rust_anything_header_check_wee, rust_anything_register_header_check_wee,
    c"wee", c"weecast", port::HINT_WEE
);

/// Getter harness de `file_check_wee`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_wee() -> FileCheckFn {
    file_check_wee_impl
}

// ---------------------------------------------------------------------------
// wim
// ---------------------------------------------------------------------------

/// `header_check_wim` (`src/file_wim.c:105`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 208 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_wim_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(port::WIM_HEADER_SIZE))
    };
    let Some(calc) = port::wim_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"wim".as_ptr());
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

/// `register_header_check_wim` (`src/file_wim.c:154`).
pub unsafe extern "C" fn register_header_check_wim_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::WIM_HEADER.as_ptr().cast::<c_void>(),
            port::WIM_HEADER.len() as c_uint,
            header_check_wim_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_wim_impl, register_header_check_wim_impl,
    file_hint_wim, rust_anything_file_hint_wim_obj,
    rust_anything_header_check_wim, rust_anything_register_header_check_wim,
    c"wim", c"Windows imaging (WIM) image", port::HINT_WIM
);

// ---------------------------------------------------------------------------
// win (+ data_check_win transliterado; UTFsize externa como el C)
// ---------------------------------------------------------------------------

/// `data_check_win` (`src/file_win.c:57`): usa la `UTFsize`
/// externa (compartida con txt), como el C.
///
/// # Safety (C ABI)
/// `buffer` legible con `buffer_size` bytes y `rec` valido.
pub unsafe extern "C" fn data_check_win_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    let base = rec as *mut u8;
    // SAFETY: contrato C.
    unsafe {
        let calc0 = (base.add(REC_CALC) as *const u64).read_unaligned();
        let file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let offset: usize = if calc0 == 0 { 3 } else { 0 };
        let half = (buffer_size / 2) as usize;
        let len = half - offset;
        let i = UTFsize(buffer.add(half + offset), len as c_uint) as usize;
        if i < len {
            if i >= 10 {
                std::ptr::write_unaligned(
                    base.add(REC_CALC) as *mut u64,
                    file_size + offset as u64 + i as u64,
                );
            }
            return DC_STOP;
        }
        std::ptr::write_unaligned(
            base.add(REC_CALC) as *mut u64,
            file_size + half as u64,
        );
    }
    DC_CONTINUE
}

/// `header_check_win` (`src/file_win.c:80`): sin chequeo previo.
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_win_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"win".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(
            base.add(REC_DATA_CHECK) as *mut DataCheckFn,
            data_check_win_impl,
        );
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_size,
        );
    }
    1
}

/// `register_header_check_win` (`src/file_win.c:91`).
pub unsafe extern "C" fn register_header_check_win_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::WIN_HEADER.as_ptr().cast::<c_void>(),
            port::WIN_HEADER.len() as c_uint,
            header_check_win_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_win_impl, register_header_check_win_impl,
    file_hint_win, rust_anything_file_hint_win_obj,
    rust_anything_header_check_win, rust_anything_register_header_check_win,
    c"win", c"Opera preferences", port::HINT_WIN
);

/// Getter harness de `data_check_win`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_win() -> DataCheckFn {
    data_check_win_impl
}

// ---------------------------------------------------------------------------
// wks (dos checks: wks / wk4)
// ---------------------------------------------------------------------------

/// `header_check_wk4` (`src/file_wks.c:63`): simple, ext "wk4".
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_wk4_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"wk4".as_ptr()) };
    1
}

/// `header_check_wks` (`src/file_wks.c:78`): simple.
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_wks_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"wks".as_ptr()) };
    1
}

/// `register_header_check_wks` (`src/file_wks.c:87`): dos firmas.
pub unsafe extern "C" fn register_header_check_wks_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::WKS_HEADER.as_ptr().cast::<c_void>(),
            port::WKS_HEADER.len() as c_uint,
            header_check_wks_impl,
            file_stat,
        );
        register_header_check(
            0,
            port::WK4_HEADER.as_ptr().cast::<c_void>(),
            port::WK4_HEADER.len() as c_uint,
            header_check_wk4_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_wks_impl, register_header_check_wks_impl,
    file_hint_wks, rust_anything_file_hint_wks_obj,
    rust_anything_header_check_wks, rust_anything_register_header_check_wks,
    c"wks", c"Lotus 1-2-3", port::HINT_WKS
);

/// Getter harness de `header_check_wk4`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_wk4() -> HeaderCheckFn {
    header_check_wk4_impl
}
