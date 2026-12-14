//! C ABI de `src/file_stu.c` (stuffit), `src/file_studio.c`,
//! `src/file_tax.c` y `src/file_template.c`, escrita a mano
//! (mismo patron que `batch58-rs`: el bridge dejo las unidades
//! keep-in-C por ownership del callback `header_check` y de
//! `file_recovery_t`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `stuffit`: sin chequeo.
//! - `studio`: calc le32@14+77 sin chequeo; min=77; Size.
//! - `tax`: sin chequeo; max propio 100MiB en la hint.
//! - `template`: plantilla sin compilar en el arbol (macros
//!   sin definir): se porta el check transliterado con
//!   file_check vía `file_search_footer`; la firma/footer
//!   reales son parametros de la plantilla (cero en este
//!   puerto) y el harness la verifica solo por su tabla.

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
    header_check_stuffit_impl, register_header_check_stuffit_impl,
    file_hint_stuffit, rust_anything_file_hint_stuffit_obj,
    rust_anything_header_check_stuffit, rust_anything_register_header_check_stuffit,
    c"sit", c"StuffIt Archive", port::HINT_STUFFIT, port::STUFFIT_HEADER.as_slice()
);

// ---------------------------------------------------------------------------
// studio
// ---------------------------------------------------------------------------

/// `header_check_studio` (`src/file_studio.c:61`): calc sin chequeo.
///
/// # Safety (C ABI)
/// `buffer` con al menos 18 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_studio_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= sizeof(silhouette_header)=18).
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(port::STUDIO_HEADER_SIZE))
    };
    let Some(calc) = port::studio_calc(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"studio".as_ptr());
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
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, port::STUDIO_ADD);
    }
    1
}

/// `register_header_check_studio` (`src/file_studio.c:75`).
pub unsafe extern "C" fn register_header_check_studio_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            b"silhouette04;".as_ptr().cast::<c_void>(),
            13,
            header_check_studio_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_studio_impl, register_header_check_studio_impl,
    file_hint_studio, rust_anything_file_hint_studio_obj,
    rust_anything_header_check_studio, rust_anything_register_header_check_studio,
    c"studio", c"Silhouette Cameo cutting machine", port::HINT_STUDIO
);

define_simple!(
    header_check_tax_impl, register_header_check_tax_impl,
    file_hint_tax, rust_anything_file_hint_tax_obj,
    rust_anything_header_check_tax, rust_anything_register_header_check_tax,
    c"tax", c"Turbo Tax", port::HINT_TAX, port::TAX_HEADER.as_slice()
);

// ---------------------------------------------------------------------------
// template (plantilla sin compilar: check transliterado)
// ---------------------------------------------------------------------------

/// `file_check_EXTENSION` (`src/file_template.c:51`): plantilla.
/// Los bytes/extra reales son parametros de la plantilla
/// (FOOTER_MAGIC/FOOTER_EXTRA sin definir en el arbol); aqui
/// se transliteran con longitud 0 (sin footer efectivo).
///
/// # Safety (C ABI)
/// `rec` valido con `handle` abierto, como en C.
pub unsafe extern "C" fn file_check_template_impl(rec: *mut FileRecovery) {
    static FOOTER: [u8; 0] = [];
    // SAFETY: contrato C (plantilla: footer vacio).
    unsafe {
        file_search_footer(
            rec,
            FOOTER.as_ptr().cast::<c_void>(),
            0,
            0,
        );
    }
}

/// `header_check_EXTENSION` (`src/file_template.c:63`): plantilla.
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_template_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (plantilla).
    unsafe {
        reset_and_ext(file_recovery_new, c"EXTENSION".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_template_impl,
        );
    }
    1
}

/// `register_header_check_EXTENSION` (`src/file_template.c:71`):
/// plantilla (HEADER_LOC/HEADER_MAGIC sin definir en el arbol;
/// en este puerto no registra firma efectiva).
pub unsafe extern "C" fn register_header_check_template_impl(_file_stat: *mut FileStat) {}

define_hint!(
    header_check_template_impl, register_header_check_template_impl,
    file_hint_extension, rust_anything_file_hint_extension_obj,
    rust_anything_header_check_extension, rust_anything_register_header_check_extension,
    c"EXTENSION", c"EXTENSION", port::HINT_TEMPLATE
);

/// Getter harness de `file_check_EXTENSION` (plantilla).
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_extension() -> FileCheckFn {
    file_check_template_impl
}
