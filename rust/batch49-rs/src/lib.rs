//! C ABI de `src/file_pzf.c`, `src/file_pzh.c`, `src/file_qdf.c`
//! y `src/file_qkt.c`, escrita a mano (mismo patron que
//! `batch48-rs`: el bridge dejo las unidades keep-in-C por
//! ownership del callback `header_check` y de `file_recovery_t`).
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `pzf`: footer propio.
//! - `pzh`: rename propio (fseek plano a 0x9ce + file_rename).
//! - `qdf`: guarda adv solo si el recovery viejo es DOC
//!   (`file_hint_doc` externa, como el C).
//! - `qkt`: simple sin chequeo.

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
/// Firma de `file_check` (`void (*)(file_recovery_t*)` en C).
pub type FileCheckFn = unsafe extern "C" fn(*mut FileRecovery);
/// Firma de `file_rename` (`void (*)(file_recovery_t*)` en C).
pub type FileRenameFn = unsafe extern "C" fn(*mut FileRecovery);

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
    fn header_ignored_adv(old: *const FileRecovery, new: *mut FileRecovery) -> c_int;
    fn fopen(path: *const c_char, mode: *const c_char) -> *mut c_void;
    fn fread(ptr: *mut c_void, size: usize, nmemb: usize, stream: *mut c_void) -> usize;
    fn fclose(stream: *mut c_void) -> c_int;
    fn fseek(stream: *mut c_void, offset: i64, whence: c_int) -> c_int;
    /// `file_hint_doc` real (cruce entre unidades, como el C).
    #[link_name = "file_hint_doc"]
    static FILE_HINT_DOC_EXT: FileHint;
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
const REC_FILE_STAT: usize = 2088;
const REC_EXTENSION: usize = 2120;
const REC_MIN_FILESIZE: usize = 2128;
const REC_FILE_CHECK: usize = 2176;
const REC_FILE_RENAME: usize = 2184;
const FSTAT_HINT: usize = 8;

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
// pzf (+ file_check_pzf via file_search_footer)
// ---------------------------------------------------------------------------

/// `file_check_pzf` (`src/file_pzf.c:53`).
///
/// # Safety (C ABI)
/// `rec` valido con `handle` abierto, como en C.
pub unsafe extern "C" fn file_check_pzf_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        file_search_footer(
            rec,
            port::PZF_FOOTER.as_ptr().cast::<c_void>(),
            port::PZF_FOOTER.len() as c_uint,
            port::PZF_FOOTER_EXTRA,
        );
    }
}

/// `header_check_pzf` (`src/file_pzf.c:69`).
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_pzf_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"pzf".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_pzf_impl,
        );
    }
    1
}

/// `register_header_check_pzf` (`src/file_pzf.c:79`).
pub unsafe extern "C" fn register_header_check_pzf_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::PZF_HEADER.as_ptr().cast::<c_void>(),
            port::PZF_HEADER.len() as c_uint,
            header_check_pzf_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_pzf_impl, register_header_check_pzf_impl,
    file_hint_pzf, rust_anything_file_hint_pzf_obj,
    rust_anything_header_check_pzf, rust_anything_register_header_check_pzf,
    c"pzf", c"GraphPrism 4", port::HINT_PZF
);

/// Getter harness de `file_check_pzf`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_pzf() -> FileCheckFn {
    file_check_pzf_impl
}

// ---------------------------------------------------------------------------
// pzh (+ file_rename_pzh transliterado)
// ---------------------------------------------------------------------------

/// `file_rename_pzh` (`src/file_pzh.c:58`): lee 512B desde 0x9ce.
///
/// # Safety (C ABI)
/// `rec` valido con `filename` C-string en offset 0, como en C.
pub unsafe extern "C" fn file_rename_pzh_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let filename = (rec as *const u8).add(REC_FILENAME) as *const c_char;
        let file = fopen(filename, c"rb".as_ptr());
        if file.is_null() {
            return;
        }
        if fseek(file, port::PZH_NAME_OFF as i64, SEEK_SET) < 0 {
            fclose(file);
            return;
        }
        let mut buffer = [0u8; 512];
        let n = fread(buffer.as_mut_ptr().cast::<c_void>(), 1, buffer.len(), file);
        fclose(file);
        if n > 0 {
            file_rename(
                rec,
                buffer.as_ptr().cast::<c_void>(),
                n as c_int,
                0,
                c"pzh".as_ptr(),
                0,
            );
        }
    }
}

/// `header_check_pzh` (`src/file_pzh.c:82`).
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_pzh_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"pzh".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, port::PZH_MIN);
        std::ptr::write_unaligned(
            base.add(REC_FILE_RENAME) as *mut FileRenameFn,
            file_rename_pzh_impl,
        );
    }
    1
}

/// `register_header_check_pzh` (`src/file_pzh.c:93`).
pub unsafe extern "C" fn register_header_check_pzh_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0x9c4,
            port::PZH_HEADER.as_ptr().cast::<c_void>(),
            port::PZH_HEADER.len() as c_uint,
            header_check_pzh_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_pzh_impl, register_header_check_pzh_impl,
    file_hint_pzh, rust_anything_file_hint_pzh_obj,
    rust_anything_header_check_pzh, rust_anything_register_header_check_pzh,
    c"pzh", c"Presto", port::HINT_PZH
);

/// Getter harness de `file_rename_pzh`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_rename_pzh() -> FileRenameFn {
    file_rename_pzh_impl
}

// ---------------------------------------------------------------------------
// qdf (guarda DOC)
// ---------------------------------------------------------------------------

/// `header_check_qdf` (`src/file_qdf.c:55`).
///
/// # Safety (C ABI)
/// `file_recovery` valido (su file_stat se lee) y
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_qdf_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C. Guarda: recovery viejo DOC -> adv.
    unsafe {
        if !file_recovery.is_null() {
            let base_old = file_recovery as *const u8;
            let fstat = (base_old.add(REC_FILE_STAT) as *const *const u8).read_unaligned();
            if !fstat.is_null() {
                let hint = (fstat.add(FSTAT_HINT) as *const *const u8).read_unaligned();
                let is_doc = hint == std::ptr::addr_of!(FILE_HINT_DOC_EXT) as *const u8;
                if is_doc && header_ignored_adv(file_recovery, file_recovery_new) == 0 {
                    return 0;
                }
            }
        }
        reset_and_ext(file_recovery_new, c"qdf".as_ptr());
    }
    1
}

/// `register_header_check_qdf` (`src/file_qdf.c:73`).
pub unsafe extern "C" fn register_header_check_qdf_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::QDF_HEADER.as_ptr().cast::<c_void>(),
            port::QDF_HEADER.len() as c_uint,
            header_check_qdf_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_qdf_impl, register_header_check_qdf_impl,
    file_hint_qdf, rust_anything_file_hint_qdf_obj,
    rust_anything_header_check_qdf, rust_anything_register_header_check_qdf,
    c"qdf", c"Quicken", port::HINT_QDF
);

define_simple!(
    header_check_qkt_impl, register_header_check_qkt_impl,
    file_hint_qkt, rust_anything_file_hint_qkt_obj,
    rust_anything_header_check_qkt, rust_anything_register_header_check_qkt,
    c"qkt", c"Apple QuickTake 100", port::HINT_QKT, port::QKT_HEADER.as_slice()
);
