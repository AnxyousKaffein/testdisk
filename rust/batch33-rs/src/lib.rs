//! C ABI de `src/file_lxo.c`, `src/file_lz.c`, `src/file_lzh.c` y
//! `src/file_lzo.c`, escrita a mano (mismo patron que `batch32-rs`:
//! el bridge dejo las unidades keep-in-C por ownership del callback
//! `header_check` y de `file_recovery_t`). Todo el `unsafe` vive en
//! este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `lxo`: bifurca extension lxo/lwo segun type@8; calc + Size.
//! - `lz`: reset+extension+1, sin chequeo.
//! - `lzh`: check por nivel buffer[20]; nivel 0 fija
//!   `file_rename_level0` transliterado (fopen/fread del nombre).
//! - `lzo`: reset+extension+1, sin chequeo.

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

/// Genera check simple (reset+extension+1) + registro de una firma.
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
macro_rules! define_simple {
    ($check_impl:ident, $reg_impl:ident,
     $hint_name:ident, $shadow_name:ident,
     $getter_check:ident, $getter_reg:ident,
     $ext_c:expr, $desc_c:expr, $hint:expr, $sig_expr:expr) => {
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
// lxo
// ---------------------------------------------------------------------------

/// `header_check_lxo` (`src/file_lxo.c:61`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 11 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_lxo_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice =
        unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(11)) };
    let Some((ext, calc)) = port::lxo_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        let ext_c: *const c_char = if ext == "lwo" {
            c"lwo".as_ptr()
        } else {
            c"lxo".as_ptr()
        };
        reset_and_ext(file_recovery_new, ext_c);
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

/// `register_header_check_lxo` (`src/file_lxo.c:92`).
pub unsafe extern "C" fn register_header_check_lxo_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            b"FORM".as_ptr().cast::<c_void>(),
            4,
            header_check_lxo_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_lxo_impl, register_header_check_lxo_impl,
    file_hint_lxo, rust_anything_file_hint_lxo_obj,
    rust_anything_header_check_lxo, rust_anything_register_header_check_lxo,
    c"lxo", c"lxo/lwo 3d model", port::HINT_LXO
);

define_simple!(
    header_check_lz_impl, register_header_check_lz_impl,
    file_hint_lz, rust_anything_file_hint_lz_obj,
    rust_anything_header_check_lz, rust_anything_register_header_check_lz,
    c"lz", c"lzip compressed file", port::HINT_LZ, port::LZ_HEADER.as_slice()
);

define_simple!(
    header_check_lzo_impl, register_header_check_lzo_impl,
    file_hint_lzo, rust_anything_file_hint_lzo_obj,
    rust_anything_header_check_lzo, rust_anything_register_header_check_lzo,
    c"lzo", c"lzo archive", port::HINT_LZO, port::LZO_HEADER.as_slice()
);

// ---------------------------------------------------------------------------
// lzh (+ file_rename_level0 transliterado)
// ---------------------------------------------------------------------------

/// `file_rename_level0` (`src/file_lzh.c:100`).
///
/// # Safety (C ABI)
/// `rec` valido con `filename` C-string en offset 0, como en C.
pub unsafe extern "C" fn file_rename_level0_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let filename = (rec as *const u8).add(REC_FILENAME) as *const c_char;
        let file = fopen(filename, c"rb".as_ptr());
        if file.is_null() {
            return;
        }
        let mut buffer = [0u8; 512];
        let buffer_size = fread(
            buffer.as_mut_ptr().cast::<c_void>(),
            1,
            buffer.len(),
            file,
        );
        fclose(file);
        if buffer_size < port::LZH_LEVEL0_SIZE {
            return;
        }
        let filename_len = usize::from(buffer[port::LZH_FN_LEN_OFF]);
        if buffer_size < port::LZH_LEVEL0_SIZE + filename_len {
            return;
        }
        let fn_ptr = buffer.as_ptr().add(port::LZH_LEVEL0_SIZE);
        let mut i = 0usize;
        while i < filename_len {
            let byte = *fn_ptr.add(i);
            if byte == 0 || byte == b'.' {
                break;
            }
            i += 1;
        }
        file_rename(rec, fn_ptr.cast::<c_void>(), i as c_int, 0, std::ptr::null(), 1);
    }
}

/// `header_check_lzh` (`src/file_lzh.c:136`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 22 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_lzh_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(port::LZH_LEVEL0_SIZE))
    };
    let Some(level) = port::lzh_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"lzh".as_ptr());
        if level == 0 {
            std::ptr::write_unaligned(
                (file_recovery_new as *mut u8).add(REC_FILE_RENAME) as *mut FileRenameFn,
                file_rename_level0_impl,
            );
        }
    }
    1
}

/// `register_header_check_lzh` (`src/file_lzh.c:179`): once metodos en 2.
pub unsafe extern "C" fn register_header_check_lzh_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        for method in port::LZH_METHODS {
            register_header_check(
                2,
                method.as_ptr().cast::<c_void>(),
                method.len() as c_uint,
                header_check_lzh_impl,
                file_stat,
            );
        }
    }
}

define_hint!(
    header_check_lzh_impl, register_header_check_lzh_impl,
    file_hint_lzh, rust_anything_file_hint_lzh_obj,
    rust_anything_header_check_lzh, rust_anything_register_header_check_lzh,
    c"lzh", c"lzh/LArc archive", port::HINT_LZH
);

/// Getter harness de `file_rename_level0`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_rename_level0() -> FileRenameFn {
    file_rename_level0_impl
}
