//! C ABI de `src/file_wld.c`, `src/file_wmf.c`, `src/file_wnk.c`
//! y `src/file_woff.c`, escrita a mano (mismo patron que
//! `batch65-rs`: el bridge dejo las unidades keep-in-C por
//! ownership del callback `header_check` y de `file_recovery_t`).
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `wld`: extension dinamica map/wld/plr por byte@0xb;
//!   file_rename_wld transliterado (fseek plano + file_rename).
//! - `wmf`: dos checks; calc+Size (placeable suma 0x16).
//! - `wnk`: simple sin chequeo.
//! - `woff`: calc+Size con validacion completa.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};
use std::io::{Read, Seek, SeekFrom};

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
    fn file_rename(
        file_recovery: *mut FileRecovery,
        buffer: *const c_char,
        buffer_size: c_int,
        force_ext: c_int,
        extension: *const c_char,
        use_filename: c_int,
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

const REC_FILENAME: usize = 0;
const REC_EXTENSION: usize = 2120;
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
// wld (+ file_rename_wld transliterado)
// ---------------------------------------------------------------------------

/// `file_rename_wld` (`src/file_wld.c:54`): lee el offset le32
/// en 0x1a, busca+lee 256B y renombra con buffer+1 / len=buffer[0].
///
/// # Safety (C ABI)
/// `rec` valido con `filename` NUL-terminated, como en C.
pub unsafe extern "C" fn file_rename_wld_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let name_ptr = (rec as *const u8).add(REC_FILENAME) as *const c_char;
        let Ok(name) = std::ffi::CStr::from_ptr(name_ptr).to_str() else {
            return;
        };
        let Ok(mut file) = std::fs::File::open(name) else {
            return;
        };
        let mut off_bytes = [0u8; 4];
        if file.seek(SeekFrom::Start(0x1a)).is_err()
            || file.read_exact(&mut off_bytes).is_err()
        {
            return;
        }
        let target = u32::from_le_bytes(off_bytes) as u64;
        let mut buffer = [0u8; 256];
        if file.seek(SeekFrom::Start(target)).is_err()
            || file.read_exact(&mut buffer).is_err()
        {
            return;
        }
        let len = buffer[0] as c_int;
        file_rename(
            rec,
            buffer.as_ptr().add(1) as *const c_char,
            len,
            0,
            std::ptr::null(),
            1,
        );
    }
}

/// `header_check_wld` (`src/file_wld.c:77`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 12 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_wld_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(0xc)) };
    let Some(ext) = port::wld_extension(slice) else {
        return 0;
    };
    let kind = slice[port::WLD_TYPE_OFF];
    // SAFETY: contrato C.
    unsafe {
        let ext_c: &[u8] = match kind {
            1 => b"map\0",
            2 => b"wld\0",
            _ => b"plr\0",
        };
        reset_and_ext(file_recovery_new, ext_c.as_ptr() as *const c_char);
        if kind == 2 {
            std::ptr::write_unaligned(
                (file_recovery_new as *mut u8).add(REC_FILE_RENAME) as *mut FileCheckFn,
                file_rename_wld_impl,
            );
        }
    }
    1
}

/// `register_header_check_wld` (`src/file_wld.c:100`).
pub unsafe extern "C" fn register_header_check_wld_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            1,
            port::WLD_HEADER.as_ptr().cast::<c_void>(),
            port::WLD_HEADER.len() as c_uint,
            header_check_wld_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_wld_impl, register_header_check_wld_impl,
    file_hint_wld, rust_anything_file_hint_wld_obj,
    rust_anything_header_check_wld, rust_anything_register_header_check_wld,
    c"wld", c"Terraria world", port::HINT_WLD
);

/// Getter harness de `file_rename_wld`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_rename_wld() -> FileCheckFn {
    file_rename_wld_impl
}

// ---------------------------------------------------------------------------
// wmf (dos checks)
// ---------------------------------------------------------------------------

/// `header_check_wmf` (`src/file_wmf.c:93`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 18 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_wmf_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(port::WMF_HEADER_SIZE))
    };
    let Some(calc) = port::wmf_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe { wmf_finish(file_recovery_new, calc) };
    1
}

/// `header_check_wmf_placeable` (`src/file_wmf.c:115`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 0x16+18 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_wmf_placeable_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let total = port::WMF_PLACEABLE_SIZE + port::WMF_HEADER_SIZE;
    if (buffer_size as usize) < total {
        return 0;
    }
    let slice = unsafe { std::slice::from_raw_parts(buffer, total) };
    let Some(calc) = port::wmf_placeable_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe { wmf_finish(file_recovery_new, calc) };
    1
}

/// reset + extension + calc + Size, como en C.
///
/// # Safety (C ABI)
/// `rec` valido (2216 bytes).
unsafe fn wmf_finish(rec: *mut FileRecovery, calc: u64) {
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(rec, c"wmf".as_ptr());
        let base = rec as *mut u8;
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
        std::ptr::write_unaligned(base.add(REC_DATA_CHECK) as *mut DataCheckFn, data_check_size);
        std::ptr::write_unaligned(base.add(REC_FILE_CHECK) as *mut FileCheckFn, file_check_size);
    }
}

/// `register_header_check_wmf` (`src/file_wmf.c:136`): 2 firmas.
pub unsafe extern "C" fn register_header_check_wmf_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::WMF_PLACEABLE_HEADER.as_ptr().cast::<c_void>(),
            port::WMF_PLACEABLE_HEADER.len() as c_uint,
            header_check_wmf_placeable_impl,
            file_stat,
        );
        register_header_check(
            0,
            port::WMF_HEADER.as_ptr().cast::<c_void>(),
            port::WMF_HEADER.len() as c_uint,
            header_check_wmf_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_wmf_impl, register_header_check_wmf_impl,
    file_hint_wmf, rust_anything_file_hint_wmf_obj,
    rust_anything_header_check_wmf, rust_anything_register_header_check_wmf,
    c"wmf", c"Microsoft Windows Metafile", port::HINT_WMF
);

/// Getter harness de `header_check_wmf_placeable`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_wmf_placeable() -> HeaderCheckFn {
    header_check_wmf_placeable_impl
}

// ---------------------------------------------------------------------------
// wnk (simple)
// ---------------------------------------------------------------------------

/// `header_check_wnk` (`src/file_wnk.c:52`): simple.
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_wnk_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"wnk".as_ptr()) };
    1
}

/// `register_header_check_wnk` (`src/file_wnk.c:61`).
pub unsafe extern "C" fn register_header_check_wnk_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::WNK_HEADER.as_ptr().cast::<c_void>(),
            port::WNK_HEADER.len() as c_uint,
            header_check_wnk_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_wnk_impl, register_header_check_wnk_impl,
    file_hint_wnk, rust_anything_file_hint_wnk_obj,
    rust_anything_header_check_wnk, rust_anything_register_header_check_wnk,
    c"wnk", c"Wink", port::HINT_WNK
);

// ---------------------------------------------------------------------------
// woff
// ---------------------------------------------------------------------------

/// `header_check_woff` (`src/file_woff.c:71`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 44 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_woff_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(port::WOFF_HEADER_SIZE))
    };
    let Some(calc) = port::woff_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"woff".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
        std::ptr::write_unaligned(base.add(REC_DATA_CHECK) as *mut DataCheckFn, data_check_size);
        std::ptr::write_unaligned(base.add(REC_FILE_CHECK) as *mut FileCheckFn, file_check_size);
    }
    1
}

/// `register_header_check_woff` (`src/file_woff.c:99`).
pub unsafe extern "C" fn register_header_check_woff_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            b"wOFF".as_ptr().cast::<c_void>(),
            4,
            header_check_woff_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_woff_impl, register_header_check_woff_impl,
    file_hint_woff, rust_anything_file_hint_woff_obj,
    rust_anything_header_check_woff, rust_anything_register_header_check_woff,
    c"woff", c"Web Open Font Format", port::HINT_WOFF
);
