//! C ABI de `src/file_xml.c`, `src/file_xpt.c`, `src/file_xsv.c`
//! y `src/file_xv.c`, escrita a mano (mismo patron que
//! `batch69-rs`: el bridge dejo las unidades keep-in-C por
//! ownership del callback `header_check` y de `file_recovery_t`).
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `xml`: sin chequeo previo; min=512; rename propio con
//!   file_rename_unicode externa (compartida con otros formatos).
//! - `xpt`: file_length>=65; calc+Size con min=65.
//! - `xsv`: calc fijo 202772 + Size; firma en offset 20.
//! - `xv`: isprint en 7,8,9 antes del reset.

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
    fn file_rename_unicode(
        file_recovery: *mut FileRecovery,
        buffer: *const c_void,
        buffer_size: c_int,
        offset: c_int,
        new_ext: *const c_char,
        force_ext: c_int,
    ) -> c_int;
    #[link_name = "fopen"]
    fn libc_fopen(path: *const c_char, mode: *const c_char) -> *mut c_void;
    #[link_name = "fread"]
    fn libc_fread(ptr: *mut c_void, size: usize, nmemb: usize, stream: *mut c_void) -> usize;
    #[link_name = "fclose"]
    fn libc_fclose(stream: *mut c_void) -> c_int;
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
// xml (+ file_rename_xml transliterado)
// ---------------------------------------------------------------------------

/// `file_rename_xml_aux` (`src/file_xml.c:53`).
///
/// # Safety (C ABI)
/// `title` legible con `size` bytes, como en C.
pub unsafe extern "C" fn file_rename_xml_aux_impl(
    rec: *mut FileRecovery,
    title: *const c_char,
    size: c_uint,
) {
    // SAFETY: contrato C.
    unsafe {
        if size < 2 {
            return;
        }
        let slice = std::slice::from_raw_parts(title as *const u8, size as usize);
        let j = port::xml_title_len(slice);
        file_rename_unicode(
            rec,
            title.cast::<c_void>(),
            j as c_int,
            0,
            std::ptr::null(),
            1,
        );
    }
}

/// `file_rename_xml` (`src/file_xml.c:80`): lee 4094B, busca
/// `<filename>` UTF-16 en pasos de 2 y delega en aux.
///
/// # Safety (C ABI)
/// `rec` valido con `filename` NUL-terminated, como en C.
pub unsafe extern "C" fn file_rename_xml_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let name_ptr = (rec as *const u8).add(REC_FILENAME) as *const c_char;
        let file = libc_fopen(name_ptr, b"rb\0".as_ptr() as *const c_char);
        if file.is_null() {
            return;
        }
        let mut buffer = vec![0u8; 4096];
        let lu = libc_fread(buffer.as_mut_ptr().cast::<c_void>(), 1, 4094, file);
        libc_fclose(file);
        if lu == 0 || lu <= 20 {
            return;
        }
        buffer[lu] = 0;
        buffer[lu + 1] = 0;
        if let Some(i) = port::xml_find_filename(&buffer, lu) {
            let title_ptr = buffer.as_ptr().add(i + 20) as *const c_char;
            let title_size = (lu + 1 - 20 - i) as c_uint;
            file_rename_xml_aux_impl(rec, title_ptr, title_size);
        }
    }
}

/// `header_check_xml` (`src/file_xml.c:125`): sin chequeo previo.
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_xml_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"xml".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, port::XML_MIN);
        std::ptr::write_unaligned(
            base.add(REC_FILE_RENAME) as *mut FileCheckFn,
            file_rename_xml_impl,
        );
    }
    1
}

/// `register_header_check_xml` (`src/file_xml.c:136`).
pub unsafe extern "C" fn register_header_check_xml_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::XML_HEADER.as_ptr().cast::<c_void>(),
            port::XML_HEADER.len() as c_uint,
            header_check_xml_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_xml_impl, register_header_check_xml_impl,
    file_hint_xml, rust_anything_file_hint_xml_obj,
    rust_anything_header_check_xml, rust_anything_register_header_check_xml,
    c"xml", c"Symantec encrypted xml files", port::HINT_XML
);

/// Getter harness de `file_rename_xml`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_rename_xml() -> FileCheckFn {
    file_rename_xml_impl
}

// ---------------------------------------------------------------------------
// xpt
// ---------------------------------------------------------------------------

/// `header_check_xpt` (`src/file_xpt.c:65`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 24 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_xpt_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(port::XPT_HEADER_SIZE))
    };
    let Some(calc) = port::xpt_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"xpt".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, port::XPT_MIN);
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
        std::ptr::write_unaligned(base.add(REC_DATA_CHECK) as *mut DataCheckFn, data_check_size);
        std::ptr::write_unaligned(base.add(REC_FILE_CHECK) as *mut FileCheckFn, file_check_size);
    }
    1
}

/// `register_header_check_xpt` (`src/file_xpt.c:82`).
pub unsafe extern "C" fn register_header_check_xpt_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::XPT_HEADER.as_ptr().cast::<c_void>(),
            port::XPT_HEADER.len() as c_uint,
            header_check_xpt_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_xpt_impl, register_header_check_xpt_impl,
    file_hint_xpt, rust_anything_file_hint_xpt_obj,
    rust_anything_header_check_xpt, rust_anything_register_header_check_xpt,
    c"xpt", c"Mozilla XPCOM Type Library", port::HINT_XPT
);

// ---------------------------------------------------------------------------
// xsv (calc fijo; sin chequeo previo)
// ---------------------------------------------------------------------------

/// `header_check_xsv` (`src/file_xsv.c:53`).
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_xsv_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"xsv".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, port::XSV_CALC);
        std::ptr::write_unaligned(base.add(REC_DATA_CHECK) as *mut DataCheckFn, data_check_size);
        std::ptr::write_unaligned(base.add(REC_FILE_CHECK) as *mut FileCheckFn, file_check_size);
    }
    1
}

/// `register_header_check_xsv` (`src/file_xsv.c:65`).
pub unsafe extern "C" fn register_header_check_xsv_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            20,
            port::XSV_HEADER.as_ptr().cast::<c_void>(),
            port::XSV_HEADER.len() as c_uint,
            header_check_xsv_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_xsv_impl, register_header_check_xsv_impl,
    file_hint_xsv, rust_anything_file_hint_xsv_obj,
    rust_anything_header_check_xsv, rust_anything_register_header_check_xsv,
    c"xsv", c"XBOX GTA San Andreas Save File", port::HINT_XSV
);

// ---------------------------------------------------------------------------
// xv (isprint en 7,8,9)
// ---------------------------------------------------------------------------

/// `header_check_xv` (`src/file_xv.c:55`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 10 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_xv_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(10)) };
    if !port::xv_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"xv".as_ptr()) };
    1
}

/// `register_header_check_xv` (`src/file_xv.c:66`).
pub unsafe extern "C" fn register_header_check_xv_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::XV_HEADER.as_ptr().cast::<c_void>(),
            port::XV_HEADER.len() as c_uint,
            header_check_xv_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_xv_impl, register_header_check_xv_impl,
    file_hint_xv, rust_anything_file_hint_xv_obj,
    rust_anything_header_check_xv, rust_anything_register_header_check_xv,
    c"xv", c"XV thumbnail image", port::HINT_XV
);
