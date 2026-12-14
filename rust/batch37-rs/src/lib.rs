//! C ABI de `src/file_mig.c`, `src/file_mk5.c`, `src/file_mkv.c` y
//! `src/file_mobi.c`, escrita a mano (mismo patron que `batch36-rs`:
//! el bridge dejo las unidades keep-in-C por ownership del callback
//! `header_check` y de `file_recovery_t`). Todo el `unsafe` vive en
//! este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `mig`: "MRTS"@0x34 antes del reset; file_check propio con
//!   cadena de bloques sobre el handle (fseek/fread por bloque).
//! - `mk5`: marca@0x1c antes del reset.
//! - `mkv`: check EBML completo (puro en port.rs); extension
//!   dinamica mkv/webm/ebml; calc+Size solo con segmento conocido.
//! - `mobi`: check simple; footer FLIS/FCIS propio + 26.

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

const SEEK_SET: c_int = 0;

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
    fn fseeko(stream: *mut c_void, offset: i64, whence: c_int) -> c_int;
    fn fread(ptr: *mut c_void, size: usize, nmemb: usize, stream: *mut c_void) -> usize;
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

const REC_HANDLE: usize = 2096;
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
// mig (+ file_check_mig transliterado)
// ---------------------------------------------------------------------------

/// `file_check_mig` (`src/file_mig.c:71`).
///
/// # Safety (C ABI)
/// `rec` valido con `handle` abierto, como en C.
pub unsafe extern "C" fn file_check_mig_impl(rec: *mut FileRecovery) {
    let base = rec as *mut u8;
    // SAFETY: contrato C.
    unsafe {
        let handle = (base.add(REC_HANDLE) as *const *mut c_void).read_unaligned();
        let mut offset: u64 = port::MIG_FIRST_BLOCK;
        std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, 0);
        loop {
            if fseeko(handle, offset as i64, SEEK_SET) < 0 {
                return;
            }
            let mut buffer = [0u8; port::MIG_HDR_SIZE];
            let res = fread(buffer.as_mut_ptr().cast::<c_void>(), 1, buffer.len(), handle);
            if res < 8 {
                return;
            }
            let magic = u32::from_le_bytes([buffer[0], buffer[1], buffer[2], buffer[3]]);
            if res < port::MIG_HDR_SIZE || magic != port::MIG_BLOCK_MAGIC
                || offset >= port::PHOTOREC_MAX_FILE_SIZE
            {
                std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, offset + 8);
                return;
            }
            let s_size =
                u32::from_le_bytes([buffer[8], buffer[9], buffer[10], buffer[11]]);
            offset += port::MIG_HDR_SIZE as u64 + u64::from(s_size);
        }
    }
}

/// `header_check_mig` (`src/file_mig.c:124`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 0x38 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_mig_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(0x38)) };
    if !port::mig_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"mig".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_mig_impl,
        );
    }
    1
}

/// `register_header_check_mig` (`src/file_mig.c:136`).
pub unsafe extern "C" fn register_header_check_mig_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::MIG_HEADER.as_ptr().cast::<c_void>(),
            port::MIG_HEADER.len() as c_uint,
            header_check_mig_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_mig_impl, register_header_check_mig_impl,
    file_hint_mig, rust_anything_file_hint_mig_obj,
    rust_anything_header_check_mig, rust_anything_register_header_check_mig,
    c"mig", c"Windows Migration Backup", port::HINT_MIG
);

/// Getter harness de `file_check_mig`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_mig() -> FileCheckFn {
    file_check_mig_impl
}

// ---------------------------------------------------------------------------
// mk5
// ---------------------------------------------------------------------------

/// `header_check_mk5` (`src/file_mk5.c:52`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 0x20 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_mk5_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(0x20)) };
    if !port::mk5_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"mk5".as_ptr()) };
    1
}

/// `register_header_check_mk5` (`src/file_mk5.c:64`).
pub unsafe extern "C" fn register_header_check_mk5_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::MK5_HEADER.as_ptr().cast::<c_void>(),
            port::MK5_HEADER.len() as c_uint,
            header_check_mk5_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_mk5_impl, register_header_check_mk5_impl,
    file_hint_mk5, rust_anything_file_hint_mk5_obj,
    rust_anything_header_check_mk5, rust_anything_register_header_check_mk5,
    c"mk5", c"Custom CAD-CAM", port::HINT_MK5
);

// ---------------------------------------------------------------------------
// mkv (check EBML completo; extension dinamica)
// ---------------------------------------------------------------------------

/// `header_check_mkv` (`src/file_mkv.c:209`).
///
/// # Safety (C ABI)
/// `buffer` legible con `buffer_size` bytes y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_mkv_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let Some(acc) = port::mkv_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        let ext_c: *const c_char = match acc.extension {
            "webm" => c"webm".as_ptr(),
            "ebml" => c"ebml".as_ptr(),
            _ => c"mkv".as_ptr(),
        };
        reset_and_ext(file_recovery_new, ext_c);
        if let Some(calc) = acc.calc {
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
    }
    1
}

/// `register_header_check_mkv` (`src/file_mkv.c:289`).
pub unsafe extern "C" fn register_header_check_mkv_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::EBML_MAGIC.as_ptr().cast::<c_void>(),
            port::EBML_MAGIC.len() as c_uint,
            header_check_mkv_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_mkv_impl, register_header_check_mkv_impl,
    file_hint_mkv, rust_anything_file_hint_mkv_obj,
    rust_anything_header_check_mkv, rust_anything_register_header_check_mkv,
    c"mkv", c"Matroska", port::HINT_MKV
);

// ---------------------------------------------------------------------------
// mobi (+ file_check_mobi via file_search_footer)
// ---------------------------------------------------------------------------

/// `file_check_mobi` (`src/file_mobi.c:53`).
///
/// # Safety (C ABI)
/// `rec` valido con `handle` abierto, como en C.
pub unsafe extern "C" fn file_check_mobi_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        file_search_footer(
            rec,
            port::MOBI_FOOTER.as_ptr().cast::<c_void>(),
            port::MOBI_FOOTER.len() as c_uint,
            port::MOBI_FOOTER_EXTRA,
        );
    }
}

/// `header_check_mobi` (`src/file_mobi.c:74`).
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_mobi_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"mobi".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_mobi_impl,
        );
    }
    1
}

/// `register_header_check_mobi` (`src/file_mobi.c:84`).
pub unsafe extern "C" fn register_header_check_mobi_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0x3c,
            b"BOOKMOBI".as_ptr().cast::<c_void>(),
            8,
            header_check_mobi_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_mobi_impl, register_header_check_mobi_impl,
    file_hint_mobi, rust_anything_file_hint_mobi_obj,
    rust_anything_header_check_mobi, rust_anything_register_header_check_mobi,
    c"mobi", c"Mobi e-book", port::HINT_MOBI
);

/// Getter harness de `file_check_mobi`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_mobi() -> FileCheckFn {
    file_check_mobi_impl
}
