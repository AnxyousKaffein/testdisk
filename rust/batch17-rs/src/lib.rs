//! C ABI de `src/file_evt.c`, `src/file_evtx.c`, `src/file_exr.c` y
//! `src/file_exs.c`, escrita a mano (mismo patron que `batch16-rs`:
//! el bridge dejo las unidades keep-in-C por ownership del callback
//! `header_check` y de `file_recovery_t`). Todo el `unsafe` vive en
//! este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `evt`: valida dos chunks antes del reset; fija calc + Size si
//!   bs>=8. `data_check_evt` transliterado (tags LfLe/11/22/33/44).
//! - `evtx`: valida campos del header; calc + Size compartidos.
//! - `exr`: reset+extension+min=0x20.
//! - `exs`: TBOS@0x10 antes del reset; fija file_rename propio
//!   transliterado (fopen/fread + file_rename(...,0x14,"exs",0)).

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
    fn fopen(pathname: *const c_char, mode: *const c_char) -> *mut c_void;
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
const REC_BLOCKSIZE: usize = 2204;
const REC_FILE_SIZE: usize = 2112;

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
// evt (+ data_check_evt transliterado)
// ---------------------------------------------------------------------------

/// `data_check_evt` (`src/file_evt.c:60`): bucle de chunks con tags.
///
/// # Safety (C ABI)
/// `rec` valido con calc/file_size coherentes y buffer legible.
pub unsafe extern "C" fn data_check_evt_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    let base = rec as *mut u8;
    // SAFETY: contrato C.
    unsafe {
        let buf = std::slice::from_raw_parts(buffer, buffer_size as usize);
        let mut calc = (base.add(REC_CALC) as *const u64).read_unaligned();
        let file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let half = u64::from(buffer_size / 2);
        while calc + half >= file_size && calc + 8 < file_size + half {
            let i = (calc + half - file_size) as usize;
            if i + 8 > buf.len() {
                break;
            }
            let tag = &buf[i + 4..i + 8];
            if port::EVT_TAGS.iter().any(|t| t == tag) {
                let length = u32::from_le_bytes([buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]);
                if length < 8 {
                    std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                    return port::DC_STOP;
                }
                calc += u64::from(length);
                // Como en caf/dad/emf: el C escribe calc cada vuelta.
                std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
            } else {
                std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                return port::DC_STOP;
            }
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
    }
    port::DC_CONTINUE
}

/// `header_check_evt` (`src/file_evt.c:106`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 0x38 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_evt_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(0x38))
    };
    if !port::evt_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"evt".as_ptr());
        let base = file_recovery_new as *mut u8;
        let blocksize = (base.add(REC_BLOCKSIZE) as *const c_uint).read_unaligned();
        if blocksize >= 8 {
            std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, 0x30);
            std::ptr::write_unaligned(
                base.add(REC_DATA_CHECK) as *mut DataCheckFn,
                data_check_evt_impl,
            );
            std::ptr::write_unaligned(
                base.add(REC_FILE_CHECK) as *mut FileCheckFn,
                file_check_size,
            );
        }
    }
    1
}

/// `register_header_check_evt` (`src/file_evt.c:128`).
pub unsafe extern "C" fn register_header_check_evt_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::EVT_HEADER.as_ptr().cast::<c_void>(),
            port::EVT_HEADER.len() as c_uint,
            header_check_evt_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_evt_impl, register_header_check_evt_impl,
    file_hint_evt, rust_anything_file_hint_evt_obj,
    rust_anything_header_check_evt, rust_anything_register_header_check_evt,
    c"evt", c"Windows Event Log", port::HINT_EVT
);

/// Getter harness de `data_check_evt`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_evt() -> DataCheckFn {
    data_check_evt_impl
}

// ---------------------------------------------------------------------------
// evtx
// ---------------------------------------------------------------------------

/// `header_check_evtx` (`src/file_evtx.c:70`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 128 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_evtx_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= sizeof(evtx_header)=128).
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(128))
    };
    let Some(calc) = port::evtx_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"evtx".as_ptr());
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

/// `register_header_check_evtx` (`src/file_evtx.c:88`).
pub unsafe extern "C" fn register_header_check_evtx_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::HINT_EVTX.signature.as_ptr().cast::<c_void>(),
            8,
            header_check_evtx_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_evtx_impl, register_header_check_evtx_impl,
    file_hint_evtx, rust_anything_file_hint_evtx_obj,
    rust_anything_header_check_evtx, rust_anything_register_header_check_evtx,
    c"evtx", c"Microsoft Event Log", port::HINT_EVTX
);

// ---------------------------------------------------------------------------
// exr
// ---------------------------------------------------------------------------

/// `header_check_exr` (`src/file_exr.c:53`): reset + min=0x20.
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_exr_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"exr".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_MIN_FILESIZE) as *mut u64,
            port::EXR_MIN,
        );
    }
    1
}

/// `register_header_check_exr` (`src/file_exr.c:63`).
pub unsafe extern "C" fn register_header_check_exr_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::EXR_HEADER.as_ptr().cast::<c_void>(),
            port::EXR_HEADER.len() as c_uint,
            header_check_exr_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_exr_impl, register_header_check_exr_impl,
    file_hint_exr, rust_anything_file_hint_exr_obj,
    rust_anything_header_check_exr, rust_anything_register_header_check_exr,
    c"exr", c"OpenEXR", port::HINT_EXR
);

// ---------------------------------------------------------------------------
// exs (+ file_rename_exs transliterado)
// ---------------------------------------------------------------------------

/// `file_rename_exs` (`src/file_exs.c:51`): lee 512B, renombra en 0x14.
///
/// # Safety (C ABI)
/// `rec` valido con `filename` C-string, como en C.
pub unsafe extern "C" fn file_rename_exs_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C; filename es char[2048] en offset 0.
    unsafe {
        let filename = (rec as *const u8).add(REC_FILENAME) as *const c_char;
        let file = fopen(filename, c"rb".as_ptr());
        if file.is_null() {
            return;
        }
        let mut buffer = [0u8; 512];
        let n = fread(buffer.as_mut_ptr().cast::<c_void>(), 1, 512, file);
        fclose(file);
        file_rename(
            rec,
            buffer.as_ptr().cast::<c_void>(),
            n as c_int,
            0x14,
            c"exs".as_ptr(),
            0,
        );
    }
}

/// `header_check_exs` (`src/file_exs.c:72`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 0x14 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_exs_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= 0x14); sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(0x14))
    };
    if !port::exs_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"exs".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_FILE_RENAME) as *mut FileRenameFn,
            file_rename_exs_impl,
        );
    }
    1
}

/// `register_header_check_exs` (`src/file_exs.c:84`).
pub unsafe extern "C" fn register_header_check_exs_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::EXS_HEADER.as_ptr().cast::<c_void>(),
            port::EXS_HEADER.len() as c_uint,
            header_check_exs_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_exs_impl, register_header_check_exs_impl,
    file_hint_exs, rust_anything_file_hint_exs_obj,
    rust_anything_header_check_exs, rust_anything_register_header_check_exs,
    c"exs", c"Apple Logic", port::HINT_EXS
);

/// Getter harness de `file_rename_exs`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_rename_exs() -> FileRenameFn {
    file_rename_exs_impl
}
