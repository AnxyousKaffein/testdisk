//! C ABI de `src/file_cab.c`, `src/file_caf.c`,
//! `src/file_catdrawing.c` y `src/file_cdt.c`, escrita a mano (mismo
//! patron que `batch4-rs`: el bridge dejo las unidades keep-in-C por
//! ownership del callback `header_check` y de `file_recovery_t`).
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y `header_check_*` fiel:
//! - `cab`: valida version/tamano antes del reset; si acepta fija
//!   `calculated_file_size` (offset 2160) y los callbacks compartidos
//!   `data_check_size`/`file_check_size` de `filegen.c` (externas).
//! - `caf`: valida `chunk_size < MAX` antes del reset; fija
//!   `min_filesize=20` (2128) y, si `blocksize>=12` (offset 2204),
//!   `data_check=&data_check_caf` (propio, transliterado),
//!   `file_check=&file_check_size`, `calculated_file_size=8`.
//! - `catdrawing`: reset+extension+1.
//! - `cdt`: reset + extension segun `buffer[0]`.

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
const REC_FILE_SIZE: usize = 2112;
const REC_BLOCKSIZE: usize = 2204;

// SAFETY: `FileHint` solo se usa en los estaticos `file_hint_*` (const
// en C, nunca escritos tras la inicializacion estatica); los punteros
// apuntan a literales inmutables. Compartirlos entre hilos es seguro.
unsafe impl Sync for FileHint {}

/// reset + extension (+ campos extra opcionales), como en C.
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

/// Genera check simple (reset+extension+1), registro, estatico y
/// getters harness para los formatos sin validacion previa.
macro_rules! define_simple {
    (
        $check_impl:ident, $reg_impl:ident,
        $hint_name:ident, $shadow_name:ident,
        $getter_check:ident, $getter_reg:ident,
        $ext_c:expr, $desc_c:expr, $hint:expr, $sig_expr:expr
    ) => {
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

define_simple!(
    header_check_catdrawing_impl, register_header_check_catdrawing_impl,
    file_hint_catdrawing, rust_anything_file_hint_catdrawing_obj,
    rust_anything_header_check_catdrawing, rust_anything_register_header_check_catdrawing,
    c"catdrawing", c"CATIA", port::HINT_CATDRAWING, port::CATDRAWING_HEADER.as_slice()
);

// ---------------------------------------------------------------------------
// cab
// ---------------------------------------------------------------------------

/// `header_check_cab` (`src/file_cab.c:56`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 36 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_cab_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= 36); sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(36))
    };
    let Some(calc) = port::cab_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"cab".as_ptr());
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

/// `register_header_check_cab` (`src/file_cab.c:72`): firma `"MSCF"`.
pub unsafe extern "C" fn register_header_check_cab_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            c"MSCF".as_ptr().cast::<c_void>(),
            4,
            header_check_cab_impl,
            file_stat,
        );
    }
}

/// `file_hint_cab` (`src/file_cab.c:37`).
#[cfg(not(feature = "shadow"))]
#[unsafe(no_mangle)]
pub static file_hint_cab: FileHint = FileHint {
    extension: c"cab".as_ptr(),
    description: c"Microsoft Cabinet archive".as_ptr(),
    max_filesize: port::PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    register_header_check: Some(register_header_check_cab_impl),
};

/// `file_hint_cab` como `rust_anything_file_hint_cab_obj` (shadow).
#[cfg(feature = "shadow")]
#[unsafe(no_mangle)]
pub static rust_anything_file_hint_cab_obj: FileHint = FileHint {
    extension: c"cab".as_ptr(),
    description: c"Microsoft Cabinet archive".as_ptr(),
    max_filesize: port::PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    register_header_check: Some(register_header_check_cab_impl),
};

/// Getter harness del puntero `header_check_cab`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_cab() -> HeaderCheckFn {
    header_check_cab_impl
}

/// Getter harness del registro cab.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_register_header_check_cab(f: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe { register_header_check_cab_impl(f) };
}

/// Trazas para el harness: identidad de los callbacks compartidos.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_size() -> DataCheckFn {
    data_check_size
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_size() -> FileCheckFn {
    file_check_size
}

// ---------------------------------------------------------------------------
// caf (+ data_check_caf transliterado)
// ---------------------------------------------------------------------------

/// `data_check_caf` (`src/file_caf.c:64`): bucle de chunks BE.
/// Devuelve `DC_CONTINUE`(1)/`DC_STOP`(2) como `data_check_t` en C.
///
/// # Safety (C ABI)
/// `file_recovery` valido con `calculated_file_size`/`file_size`
/// coherentes y `buffer` legible con `buffer_size` bytes, como en C.
pub unsafe extern "C" fn data_check_caf_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    let base = rec as *mut u8;
    // SAFETY: contrato C; offsets medidos en `file_recovery_t`.
    unsafe {
        let buf = std::slice::from_raw_parts(buffer, buffer_size as usize);
        let mut calc = (base.add(REC_CALC) as *const u64).read_unaligned();
        let file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let half = buffer_size as u64 / 2;
        while calc + half >= file_size && calc + 12 < file_size + half {
            let i = (calc + half - file_size) as usize;
            if i + 12 > buf.len() {
                break;
            }
            let chunk_size = u64::from_be_bytes([
                buf[i + 4], buf[i + 5], buf[i + 6],
                buf[i + 7], buf[i + 8], buf[i + 9], buf[i + 10], buf[i + 11],
            ]);
            if buf[i] == 0 {
                if calc > 0 {
                    calc -= 1;
                    std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                }
                return port::DC_STOP;
            }
            if chunk_size > port::PHOTOREC_MAX_FILE_SIZE {
                std::ptr::write_unaligned(
                    base.add(REC_DATA_CHECK) as *mut usize,
                    std::ptr::null::<u8>() as usize,
                );
                std::ptr::write_unaligned(
                    base.add(REC_FILE_CHECK) as *mut usize,
                    std::ptr::null::<u8>() as usize,
                );
                std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                return port::DC_STOP;
            }
            calc += 12 + chunk_size;
            // El C actualiza `calculated_file_size` en memoria en cada
            // iteracion y la condicion del while lo relee; hay que
            // escribirlo aqui, no solo al final (si no, el decremento
            // de la rama buffer[i]==0 partiria del valor inicial).
            std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
    }
    port::DC_CONTINUE
}

/// `header_check_caf` (`src/file_caf.c:118`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 20 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_caf_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza (>= MAX).
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(20))
    };
    if port::caf_accept(slice).is_none() {
        return 0;
    }
    // SAFETY: contrato C. `blocksize` se lee tras el reset (el reset
    // del stub real no lo toca; en el C, `reset_file_recovery` no
    // escribe `blocksize`, asi que vale el del llamante).
    unsafe {
        reset_and_ext(file_recovery_new, c"caf".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, port::CAF_MIN_FILESIZE);
        let blocksize = (base.add(REC_BLOCKSIZE) as *const c_uint).read_unaligned();
        if blocksize >= 12 {
            std::ptr::write_unaligned(
                base.add(REC_DATA_CHECK) as *mut DataCheckFn,
                data_check_caf_impl,
            );
            std::ptr::write_unaligned(
                base.add(REC_FILE_CHECK) as *mut FileCheckFn,
                file_check_size,
            );
            std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, port::CAF_CALC_INIT);
        }
    }
    1
}

/// `register_header_check_caf` (`src/file_caf.c:139`).
pub unsafe extern "C" fn register_header_check_caf_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::CAF_HEADER.as_ptr().cast::<c_void>(),
            port::CAF_HEADER.len() as c_uint,
            header_check_caf_impl,
            file_stat,
        );
    }
}

/// `file_hint_caf` (`src/file_caf.c:37`).
#[cfg(not(feature = "shadow"))]
#[unsafe(no_mangle)]
pub static file_hint_caf: FileHint = FileHint {
    extension: c"caf".as_ptr(),
    description: c"Core Audio Format".as_ptr(),
    max_filesize: port::PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    register_header_check: Some(register_header_check_caf_impl),
};

/// `file_hint_caf` como `rust_anything_file_hint_caf_obj` (shadow).
#[cfg(feature = "shadow")]
#[unsafe(no_mangle)]
pub static rust_anything_file_hint_caf_obj: FileHint = FileHint {
    extension: c"caf".as_ptr(),
    description: c"Core Audio Format".as_ptr(),
    max_filesize: port::PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    register_header_check: Some(register_header_check_caf_impl),
};

/// Getter harness del puntero `header_check_caf`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_caf() -> HeaderCheckFn {
    header_check_caf_impl
}

/// Getter harness del registro caf.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_register_header_check_caf(f: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe { register_header_check_caf_impl(f) };
}

/// Getter harness de `data_check_caf`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_caf() -> DataCheckFn {
    data_check_caf_impl
}

// ---------------------------------------------------------------------------
// cdt (extension por primer byte)
// ---------------------------------------------------------------------------

/// `header_check_cdt` (`src/file_cdt.c:52`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 1 byte legible y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_cdt_impl(
    buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    let first = unsafe { *buffer };
    let ext: *const c_char = match port::cdt_extension(first) {
        "cdl" => c"cdl".as_ptr(),
        "cdd" => c"cdd".as_ptr(),
        _ => c"cdt".as_ptr(),
    };
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, ext) };
    1
}

/// `register_header_check_cdt` (`src/file_cdt.c:63`): firma en 12.
pub unsafe extern "C" fn register_header_check_cdt_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            12,
            c"CONCEPT".as_ptr().cast::<c_void>(),
            7,
            header_check_cdt_impl,
            file_stat,
        );
    }
}

/// `file_hint_cdt` (`src/file_cdt.c:37`).
#[cfg(not(feature = "shadow"))]
#[unsafe(no_mangle)]
pub static file_hint_cdt: FileHint = FileHint {
    extension: c"cdt".as_ptr(),
    description: c"cdl/cdt/cdd Concept Draw".as_ptr(),
    max_filesize: port::PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    register_header_check: Some(register_header_check_cdt_impl),
};

/// `file_hint_cdt` como `rust_anything_file_hint_cdt_obj` (shadow).
#[cfg(feature = "shadow")]
#[unsafe(no_mangle)]
pub static rust_anything_file_hint_cdt_obj: FileHint = FileHint {
    extension: c"cdt".as_ptr(),
    description: c"cdl/cdt/cdd Concept Draw".as_ptr(),
    max_filesize: port::PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    register_header_check: Some(register_header_check_cdt_impl),
};

/// Getter harness del puntero `header_check_cdt`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_cdt() -> HeaderCheckFn {
    header_check_cdt_impl
}

/// Getter harness del registro cdt.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_register_header_check_cdt(f: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe { register_header_check_cdt_impl(f) };
}
