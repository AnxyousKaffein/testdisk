//! C ABI de `src/file_nds.c`, `src/file_nes.c`, `src/file_njx.c` y
//! `src/file_nsf.c`, escrita a mano (mismo patron que `batch39-rs`:
//! el bridge dejo las unidades keep-in-C por ownership del callback
//! `header_check` y de `file_recovery_t`). Todo el `unsafe` vive en
//! este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `nds`: rechaza "NTRJ"@0x0c; min=0x180; rename propio
//!   (12 primeros bytes, force_ext=0).
//! - `nes`: calc sin chequeo; enable=0 en la hint; Size.
//! - `njx`: patron completo; footer propio.
//! - `nsf`: 25 85 en 0x10/0x11.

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
    fn data_check_size(buffer: *const u8, buffer_size: c_uint, rec: *mut FileRecovery) -> c_int;
    fn file_check_size(rec: *mut FileRecovery);
    fn file_search_footer(
        rec: *mut FileRecovery,
        footer: *const c_void,
        footer_length: c_uint,
        extra_length: c_uint,
    );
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
const REC_EXTENSION: usize = 2120;
const REC_MIN_FILESIZE: usize = 2128;
const REC_CALC: usize = 2160;
const REC_DATA_CHECK: usize = 2168;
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

// ---------------------------------------------------------------------------
// nds (+ file_rename_nds transliterado)
// ---------------------------------------------------------------------------

/// `file_rename_nds` (`src/file_nds.c:51`).
///
/// # Safety (C ABI)
/// `rec` valido con `filename` C-string en offset 0, como en C.
pub unsafe extern "C" fn file_rename_nds_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let filename = (rec as *const u8).add(REC_FILENAME) as *const c_char;
        let file = fopen(filename, c"rb".as_ptr());
        if file.is_null() {
            return;
        }
        let mut buffer = [0u8; 12];
        if fread(buffer.as_mut_ptr().cast::<c_void>(), 12, 1, file) != 1 {
            fclose(file);
            return;
        }
        fclose(file);
        file_rename(
            rec,
            buffer.as_ptr().cast::<c_void>(),
            12,
            0,
            c"nds".as_ptr(),
            0,
        );
    }
}

/// `header_check_nds` (`src/file_nds.c:73`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 0x10 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_nds_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(0x10)) };
    if !port::nds_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"nds".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, port::NDS_MIN);
        std::ptr::write_unaligned(
            base.add(REC_FILE_RENAME) as *mut FileRenameFn,
            file_rename_nds_impl,
        );
    }
    1
}

/// `register_header_check_nds` (`src/file_nds.c:86`).
pub unsafe extern "C" fn register_header_check_nds_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0xc0,
            port::NDS_HEADER.as_ptr().cast::<c_void>(),
            port::NDS_HEADER.len() as c_uint,
            header_check_nds_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_nds_impl, register_header_check_nds_impl,
    file_hint_nds, rust_anything_file_hint_nds_obj,
    rust_anything_header_check_nds, rust_anything_register_header_check_nds,
    c"nds", c"Nintendo DS Game ROM Image", port::HINT_NDS
);

/// Getter harness de `file_rename_nds`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_rename_nds() -> FileRenameFn {
    file_rename_nds_impl
}

// ---------------------------------------------------------------------------
// nes (calc sin chequeo)
// ---------------------------------------------------------------------------

/// `header_check_nes` (`src/file_nes.c:61`): calc sin chequeo.
///
/// # Safety (C ABI)
/// `buffer` con al menos 6 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_nes_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= sizeof(nes_header)=6).
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(port::NES_HEADER_SIZE))
    };
    let Some(calc) = port::nes_calc(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"nes".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, port::NES_MIN);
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

/// `register_header_check_nes` (`src/file_nes.c:76`).
pub unsafe extern "C" fn register_header_check_nes_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::NES_HEADER.as_ptr().cast::<c_void>(),
            port::NES_HEADER.len() as c_uint,
            header_check_nes_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_nes_impl, register_header_check_nes_impl,
    file_hint_nes, rust_anything_file_hint_nes_obj,
    rust_anything_header_check_nes, rust_anything_register_header_check_nes,
    c"nes", c"iNES/iNES 2.0 ROM image", port::HINT_NES
);

// ---------------------------------------------------------------------------
// njx (+ file_check_njx via file_search_footer)
// ---------------------------------------------------------------------------

/// `file_check_njx` (`src/file_njx.c:53`).
///
/// # Safety (C ABI)
/// `rec` valido con `handle` abierto, como en C.
pub unsafe extern "C" fn file_check_njx_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        file_search_footer(
            rec,
            port::NJX_FOOTER.as_ptr().cast::<c_void>(),
            port::NJX_FOOTER.len() as c_uint,
            0,
        );
    }
}

/// `header_check_njx` (`src/file_njx.c:66`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 12 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_njx_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(12)) };
    if !port::njx_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"njx".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_njx_impl,
        );
    }
    1
}

/// `register_header_check_njx` (`src/file_njx.c:81`).
pub unsafe extern "C" fn register_header_check_njx_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::NJX_HEADER.as_ptr().cast::<c_void>(),
            port::NJX_HEADER.len() as c_uint,
            header_check_njx_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_njx_impl, register_header_check_njx_impl,
    file_hint_njx, rust_anything_file_hint_njx_obj,
    rust_anything_header_check_njx, rust_anything_register_header_check_njx,
    c"njx", c"NJStar Document", port::HINT_NJX
);

/// Getter harness de `file_check_njx`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_njx() -> FileCheckFn {
    file_check_njx_impl
}

// ---------------------------------------------------------------------------
// nsf
// ---------------------------------------------------------------------------

/// `header_check_nsf` (`src/file_nsf.c:53`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 0x12 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_nsf_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(0x12)) };
    if !port::nsf_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"nsf".as_ptr()) };
    1
}

/// `register_header_check_nsf` (`src/file_nsf.c:65`).
pub unsafe extern "C" fn register_header_check_nsf_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::NSF_HEADER.as_ptr().cast::<c_void>(),
            port::NSF_HEADER.len() as c_uint,
            header_check_nsf_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_nsf_impl, register_header_check_nsf_impl,
    file_hint_nsf, rust_anything_file_hint_nsf_obj,
    rust_anything_header_check_nsf, rust_anything_register_header_check_nsf,
    c"nsf", c"Lotus Notes", port::HINT_NSF
);
