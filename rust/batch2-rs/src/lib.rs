//! C ABI de los hints firma-only `src/file_c4d.c`, `src/file_cpi.c`,
//! `src/file_dim.c` y `src/file_mpl.c`, escrita a mano (mismo patron
//! que `cam-rs`: el bridge dejo las cuatro unidades keep-in-C por
//! ownership del callback `header_check`). Todo el `unsafe` vive en
//! este fichero; `port.rs` es safe Rust (tabla + decision constante).
//!
//! Por formato: objeto `file_hint_*` con layout `#[repr(C)]` real
//! (40 bytes), `register_header_check_*` que llama a la externa de
//! `filegen.c` con (offset, firma, longitud) exactos del C, y
//! `header_check_*` que resetea y fija `extension` (offset 2120) y
//! devuelve 1. Los `header_check_*` son static en C: aqui solo se
//! exportan como `rust_anything_*` para el harness.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

/// `file_stat_t` opaco (solo se pasa a `register_header_check`).
pub type FileStat = c_void;
/// `file_recovery_t` opaco (solo se resetea y se fija `extension`).
pub type FileRecovery = c_void;

/// Firma del callback C de `header_check`.
pub type HeaderCheckFn = unsafe extern "C" fn(
    *const u8,
    c_uint,
    c_uint,
    *const FileRecovery,
    *mut FileRecovery,
) -> c_int;

unsafe extern "C" {
    fn register_header_check(
        offset: c_uint,
        value: *const c_void,
        length: c_uint,
        header_check: HeaderCheckFn,
        file_stat: *mut FileStat,
    );
    fn reset_file_recovery(file_recovery: *mut FileRecovery);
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

// SAFETY: `FileHint` solo se usa en los estaticos `file_hint_*` (const
// en C, nunca escritos tras la inicializacion estatica); los punteros
// apuntan a literales inmutables. Compartirlos entre hilos es seguro.
unsafe impl Sync for FileHint {}

/// Genera por formato: `header_check_*_impl`, `register_*_impl`, el
/// estatico `file_hint_*` (+ variante shadow) y los getters harness.
macro_rules! define_format {
    (
        $check_impl:ident, $reg_impl:ident,
        $hint_name:ident, $shadow_name:ident,
        $getter_check:ident, $getter_reg:ident,
        $ext_c:expr, $desc_c:expr, $hint:expr, $sig_ptr:expr
    ) => {
        /// `header_check_*` de este formato: reset + extension + 1.
        ///
        /// # Safety (C ABI)
        /// `file_recovery_new` valido (2216 bytes); buffer ignorado, como en C.
        pub unsafe extern "C" fn $check_impl(
            _buffer: *const u8,
            _buffer_size: c_uint,
            _safe_header_only: c_uint,
            _file_recovery: *const FileRecovery,
            file_recovery_new: *mut FileRecovery,
        ) -> c_int {
            // SAFETY: contrato C.
            unsafe {
                reset_file_recovery(file_recovery_new);
                std::ptr::write_unaligned(
                    (file_recovery_new as *mut u8).add(REC_EXTENSION) as *mut *const c_char,
                    $ext_c.as_ptr(),
                );
            }
            1
        }

        /// `register_header_check_*` de este formato.
        pub unsafe extern "C" fn $reg_impl(file_stat: *mut FileStat) {
            // SAFETY: contrato C; offset/firma/longitud de `port`.
            unsafe {
                register_header_check(
                    $hint.sig_offset,
                    $sig_ptr.cast::<c_void>(),
                    $hint.signature.len() as c_uint,
                    $check_impl,
                    file_stat,
                );
            }
        }

        #[cfg(not(feature = "shadow"))]
        #[unsafe(no_mangle)]
        pub static $hint_name: FileHint = FileHint {
            extension: $ext_c.as_ptr(),
            description: $desc_c.as_ptr(),
            max_filesize: $hint.max_filesize,
            recover: $hint.recover,
            enable_by_default: $hint.enable_by_default,
            register_header_check: Some($reg_impl),
        };

        #[cfg(feature = "shadow")]
        #[unsafe(no_mangle)]
        pub static $shadow_name: FileHint = FileHint {
            extension: $ext_c.as_ptr(),
            description: $desc_c.as_ptr(),
            max_filesize: $hint.max_filesize,
            recover: $hint.recover,
            enable_by_default: $hint.enable_by_default,
            register_header_check: Some($reg_impl),
        };

        /// Getter harness del puntero `header_check_*`.
        #[unsafe(no_mangle)]
        pub extern "C" fn $getter_check() -> HeaderCheckFn {
            $check_impl
        }

        /// Getter harness del registro.
        #[unsafe(no_mangle)]
        pub extern "C" fn $getter_reg(f: *mut FileStat) {
            // SAFETY: contrato C.
            unsafe { $reg_impl(f) };
        }
    };
}

define_format!(
    header_check_c4d_impl, register_header_check_c4d_impl,
    file_hint_c4d, rust_anything_file_hint_c4d_obj,
    rust_anything_header_check_c4d, rust_anything_register_header_check_c4d,
    c"c4d", c"Cinema 4d", port::HINT_C4D, c"QC4DC4D6".as_ptr()
);
define_format!(
    header_check_cpi_impl, register_header_check_cpi_impl,
    file_hint_cpi, rust_anything_file_hint_cpi_obj,
    rust_anything_header_check_cpi, rust_anything_register_header_check_cpi,
    c"cpi", c"AVCHD Clip Information", port::HINT_CPI, c"HDMV0100".as_ptr()
);
define_format!(
    header_check_dim_impl, register_header_check_dim_impl,
    file_hint_dim, rust_anything_file_hint_dim_obj,
    rust_anything_header_check_dim, rust_anything_register_header_check_dim,
    c"diskimage", c"SunPCI Disk Image", port::HINT_DIM, port::HINT_DIM.signature.as_ptr()
);
define_format!(
    header_check_mpl_impl, register_header_check_mpl_impl,
    file_hint_mpl, rust_anything_file_hint_mpl_obj,
    rust_anything_header_check_mpl, rust_anything_register_header_check_mpl,
    c"mpl", c"AVHCD playlist", port::HINT_MPL, c"MPLS0100".as_ptr()
);
