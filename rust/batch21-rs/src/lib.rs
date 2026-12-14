//! C ABI de `src/file_filevault.c`, `src/file_fit.c`,
//! `src/file_fits.c` y `src/file_flac.c`, escrita a mano (mismo
//! patron que `batch20-rs`: el bridge dejo las unidades keep-in-C
//! por ownership del callback `header_check` y de `file_recovery_t`).
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma(s)
//! exacta(s), y checks fieles:
//! - `filevault`: reset+extension+1 (sin chequeo).
//! - `fit`: exige header_size>=12; calc + Size compartidos.
//! - `fits`: fits_info transliterado (con time via externa en
//!   CREA_DAT); calc por bloques de 2880 o solo min si naxis==0.
//! - `flac`: min=4+size; metadata iterativa si bs>=4 (transliterada).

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
    fn get_time_from_YYYY_MM_DD_HH_MM_SS(date_asc: *const u8) -> i64;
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

const REC_TIME: usize = 2104;
const REC_FILE_SIZE: usize = 2112;
const REC_EXTENSION: usize = 2120;
const REC_MIN_FILESIZE: usize = 2128;
const REC_CALC: usize = 2160;
const REC_DATA_CHECK: usize = 2168;
const REC_FILE_CHECK: usize = 2176;
const REC_BLOCKSIZE: usize = 2204;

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
    header_check_filevault_impl, register_header_check_filevault_impl,
    file_hint_filevault, rust_anything_file_hint_filevault_obj,
    rust_anything_header_check_filevault, rust_anything_register_header_check_filevault,
    c"sparseimage", c"Filevault", port::HINT_FILEVAULT, port::FILEVAULT_HEADER.as_slice()
);

// ---------------------------------------------------------------------------
// fit
// ---------------------------------------------------------------------------

/// `header_check_fit` (`src/file_fit.c:64`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 12 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_fit_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= sizeof(fits_header)=12).
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(12))
    };
    let Some(calc) = port::fit_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"fit".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, 12);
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

/// `register_header_check_fit` (`src/file_fit.c:82`): firma en 8.
pub unsafe extern "C" fn register_header_check_fit_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            8,
            c".FIT".as_ptr().cast::<c_void>(),
            4,
            header_check_fit_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_fit_impl, register_header_check_fit_impl,
    file_hint_fit, rust_anything_file_hint_fit_obj,
    rust_anything_header_check_fit, rust_anything_register_header_check_fit,
    c"fit", c"Flexible & Interoperable Data Transfer / Garmin track file", port::HINT_FIT
);

// ---------------------------------------------------------------------------
// fits (+ data_check_fits transliterado)
// ---------------------------------------------------------------------------

/// `data_check_fits` (`src/file_fits.c:177`): bucle XTENSION.
///
/// # Safety (C ABI)
/// `rec` valido con calc/file_size coherentes y buffer legible.
pub unsafe extern "C" fn data_check_fits_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    let base = rec as *mut u8;
    // SAFETY: contrato C.
    unsafe {
        let buf = std::slice::from_raw_parts(buffer, buffer_size as usize);
        loop {
            let calc = (base.add(REC_CALC) as *const u64).read_unaligned();
            let file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
            let half = u64::from(buffer_size / 2);
            if !(calc + half >= file_size && calc + 8 < file_size + half) {
                break;
            }
            let i = (calc + half - file_size) as usize;
            if i + 8 > buf.len() {
                break;
            }
            if &buf[i..i + 8] != b"XTENSION" {
                break;
            }
            let (tmp, end_i, crea) = port::fits_info_pure(buf, i);
            if let Some(off) = crea {
                let t = get_time_from_YYYY_MM_DD_HH_MM_SS(buf.as_ptr().add(off));
                std::ptr::write_unaligned(base.add(REC_TIME) as *mut i64, t);
            }
            let diff = (end_i - i) as u64;
            if tmp == 0 {
                std::ptr::write_unaligned(
                    base.add(REC_DATA_CHECK) as *mut usize,
                    std::ptr::null::<u8>() as usize,
                );
                std::ptr::write_unaligned(
                    base.add(REC_FILE_CHECK) as *mut usize,
                    std::ptr::null::<u8>() as usize,
                );
                return port::DC_CONTINUE;
            }
            let new_calc = calc
                + (diff + 2880 - 1) / 2880 * 2880
                + (tmp + 2880 - 1) / 2880 * 2880;
            std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, new_calc);
        }
        let calc = (base.add(REC_CALC) as *const u64).read_unaligned();
        let file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        if file_size + u64::from(buffer_size / 2) >= calc {
            return port::DC_STOP;
        }
    }
    port::DC_CONTINUE
}

/// `header_check_fits` (`src/file_fits.c:228`).
///
/// # Safety (C ABI)
/// `buffer` legible con `buffer_size` bytes y `file_recovery_new`
/// valido (2216 bytes); su `blocksize` se lee tras el "reset
/// parcial" del C (fits_info escribe time ANTES del reset real).
pub unsafe extern "C" fn header_check_fits_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C. Como el original, fits_info corre sobre
    // file_recovery_new ANTES del reset (fija time si hay CREA_DAT)
    // y solo si blocksize>=80.
    unsafe {
        let buf = std::slice::from_raw_parts(buffer, buffer_size as usize);
        let base0 = file_recovery_new as *mut u8;
        let blocksize = (base0.add(REC_BLOCKSIZE) as *const c_uint).read_unaligned();
        let mut naxis_max: u64 = 0;
        let mut end_i: usize = 0;
        if blocksize >= 80 {
            let (sz, ei, cr) = port::fits_info_pure(buf, 0);
            naxis_max = sz;
            end_i = ei;
            if let Some(off) = cr {
                let t = get_time_from_YYYY_MM_DD_HH_MM_SS(buf.as_ptr().add(off));
                std::ptr::write_unaligned(base0.add(REC_TIME) as *mut i64, t);
            }
        }
        if naxis_max > port::PHOTOREC_MAX_FILE_SIZE {
            return 0;
        }
        if naxis_max != 0 && naxis_max < 2880 {
            return 0;
        }
        // reset real (sobrescribe time, como el C): por eso la fecha
        // de CREA_DAT no sobrevive ni en C; se reproduce tal cual.
        reset_and_ext(file_recovery_new, c"fits".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, port::FITS_MIN);
        if naxis_max == 0 {
            return 1;
        }
        std::ptr::write_unaligned(
            base.add(REC_DATA_CHECK) as *mut DataCheckFn,
            data_check_fits_impl,
        );
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_size,
        );
        let calc = ((end_i as u64) + 2880 - 1) / 2880 * 2880
            + (naxis_max + 2880 - 1) / 2880 * 2880;
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
    }
    1
}

/// `register_header_check_fits` (`src/file_fits.c:258`).
pub unsafe extern "C" fn register_header_check_fits_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            c"SIMPLE  =".as_ptr().cast::<c_void>(),
            9,
            header_check_fits_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_fits_impl, register_header_check_fits_impl,
    file_hint_fits, rust_anything_file_hint_fits_obj,
    rust_anything_header_check_fits, rust_anything_register_header_check_fits,
    c"fits", c"Flexible Image Transport System", port::HINT_FITS
);

/// Getter harness de `data_check_fits`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_fits() -> DataCheckFn {
    data_check_fits_impl
}

// ---------------------------------------------------------------------------
// flac (+ data_check_flac_metadata transliterado)
// ---------------------------------------------------------------------------

/// `data_check_flac_metadata` (`src/file_flac.c:57`): bucle de bloques.
///
/// # Safety (C ABI)
/// `rec` valido con calc/file_size coherentes y buffer legible.
pub unsafe extern "C" fn data_check_flac_metadata_impl(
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
        while calc + half >= file_size && calc + 4 < file_size + half {
            let i = (calc + half - file_size) as usize;
            if i + 4 > buf.len() {
                break;
            }
            let size = u32::from_be_bytes([buf[i], buf[i + 1], buf[i + 2], buf[i + 3]])
                & 0x00ff_ffff;
            if (buf[i] & 0x7f) == 0x7f {
                std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                return port::DC_ERROR;
            }
            calc += 4 + u64::from(size);
            std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
            if (buf[i] & 0x80) == 0x80 {
                std::ptr::write_unaligned(
                    base.add(REC_DATA_CHECK) as *mut usize,
                    std::ptr::null::<u8>() as usize,
                );
                return port::DC_CONTINUE;
            }
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
    }
    port::DC_CONTINUE
}

/// `header_check_flac` (`src/file_flac.c:96`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 8 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_flac_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= 8); sin chequeo de contenido.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(8))
    };
    let size = port::flac_first_size(slice).unwrap_or(0);
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"flac".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, 4 + size);
        let blocksize = (base.add(REC_BLOCKSIZE) as *const c_uint).read_unaligned();
        if blocksize >= 4 {
            std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, 4);
            std::ptr::write_unaligned(
                base.add(REC_DATA_CHECK) as *mut DataCheckFn,
                data_check_flac_metadata_impl,
            );
        }
    }
    1
}

/// `register_header_check_flac` (`src/file_flac.c:117`): dos firmas.
pub unsafe extern "C" fn register_header_check_flac_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C (la segunda siempre en este build).
    unsafe {
        register_header_check(
            0,
            port::HINT_FLAC.signature.as_ptr().cast::<c_void>(),
            5,
            header_check_flac_impl,
            file_stat,
        );
        register_header_check(
            0,
            b"fLaC\x80".as_ptr().cast::<c_void>(),
            5,
            header_check_flac_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_flac_impl, register_header_check_flac_impl,
    file_hint_flac, rust_anything_file_hint_flac_obj,
    rust_anything_header_check_flac, rust_anything_register_header_check_flac,
    c"flac", c"FLAC audio", port::HINT_FLAC
);

/// Getter harness de `data_check_flac_metadata`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_flac_metadata() -> DataCheckFn {
    data_check_flac_metadata_impl
}
