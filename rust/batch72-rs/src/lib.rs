//! C ABI de `src/file_psd.c` y `src/file_psb.c`, escrita a mano
//! (mismo patron que `batch71-rs`: el bridge dejo las unidades
//! keep-in-C por ownership del callback `header_check` y de
//! `file_recovery_t`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - Ambos: validacion de cabecera; min=70; si blocksize>=16,
//!   calc=0x1a y cadena data (color_mode -> image_resources
//!   -> layer_info -> image_data), file_check_size_min externa.
//! - PSD: longitudes be32, max dim 30000. PSB: layer be64,
//!   max dim 300000, STOP si layer > MAX.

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

/// `DC_CONTINUE`/`DC_STOP`/`DC_ERROR` (`src/filegen.h:45`).
const DC_CONTINUE: c_int = 1;
const DC_STOP: c_int = 2;
const DC_ERROR: c_int = 3;

unsafe extern "C" {
    fn register_header_check(
        offset: c_uint,
        value: *const c_void,
        length: c_uint,
        header_check: HeaderCheckFn,
        file_stat: *mut FileStat,
    );
    fn reset_file_recovery(file_recovery: *mut FileRecovery);
    fn file_check_size_min(rec: *mut FileRecovery);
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

/// Lee (calc, file_size) del rec.
/// # Safety (C ABI): `rec` valido.
unsafe fn read_calc_fs(rec: *mut FileRecovery) -> (u64, u64, *mut u8) {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        let calc = (base.add(REC_CALC) as *const u64).read_unaligned();
        let fs = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        (calc, fs, base)
    }
}

// ---------------------------------------------------------------------------
// CADENA PSD (be32 en todos los saltos)
// ---------------------------------------------------------------------------

/// `psd_skip_image_data` (`src/file_psd.c:83`).
///
/// # Safety (C ABI)
/// `rec` valido; buffer ignorado.
pub unsafe extern "C" fn psd_skip_image_data_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        let (calc, _, _) = read_calc_fs(rec);
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc + 2);
        std::ptr::write_unaligned(
            base.add(REC_DATA_CHECK) as *mut usize,
            0usize,
        );
    }
    DC_CONTINUE
}

/// `psd_skip_layer_info` (`src/file_psd.c:101`).
///
/// # Safety (C ABI)
/// `buffer` legible con `buffer_size` bytes y `rec` valido.
pub unsafe extern "C" fn psd_skip_layer_info_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let (calc, file_size, base) = read_calc_fs(rec);
        let half = u64::from(buffer_size / 2);
        let slice = std::slice::from_raw_parts(buffer, buffer_size as usize);
        if let Some(l) = port::ps_skip_len(slice, calc, file_size, half, false) {
            std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc + l + 4);
            std::ptr::write_unaligned(
                base.add(REC_DATA_CHECK) as *mut DataCheckFn,
                psd_skip_image_data_impl,
            );
            return psd_skip_image_data_impl(buffer, buffer_size, rec);
        }
    }
    DC_CONTINUE
}

/// `psd_skip_image_resources` (`src/file_psd.c:133`).
///
/// # Safety (C ABI) como psd_skip_layer_info.
pub unsafe extern "C" fn psd_skip_image_resources_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let (calc, file_size, base) = read_calc_fs(rec);
        let half = u64::from(buffer_size / 2);
        let slice = std::slice::from_raw_parts(buffer, buffer_size as usize);
        if let Some(l) = port::ps_skip_len(slice, calc, file_size, half, false) {
            std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc + l + 4);
            std::ptr::write_unaligned(
                base.add(REC_DATA_CHECK) as *mut DataCheckFn,
                psd_skip_layer_info_impl,
            );
            return psd_skip_layer_info_impl(buffer, buffer_size, rec);
        }
    }
    DC_CONTINUE
}

/// `psd_skip_color_mode` (`src/file_psd.c:165`).
///
/// # Safety (C ABI)
/// `buffer` con al menos buffer_size/2+26 bytes (el C lee la
/// cabecera en la segunda mitad) y `rec` valido.
pub unsafe extern "C" fn psd_skip_color_mode_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C. La cabecera se relee en buffer[half..half+26].
    unsafe {
        let half = (buffer_size / 2) as usize;
        let hdr = std::slice::from_raw_parts(buffer.add(half), port::PSD_HEADER_SIZE);
        if !port::ps_header_ok(hdr, 30000) {
            return DC_ERROR;
        }
        let (calc, file_size, base) = read_calc_fs(rec);
        let slice = std::slice::from_raw_parts(buffer, buffer_size as usize);
        if let Some(l) = port::ps_skip_len(slice, calc, file_size, half as u64, false) {
            if l != 0 && l < 4 {
                return DC_ERROR;
            }
            std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc + l + 4);
            std::ptr::write_unaligned(
                base.add(REC_DATA_CHECK) as *mut DataCheckFn,
                psd_skip_image_resources_impl,
            );
            return psd_skip_image_resources_impl(buffer, buffer_size, rec);
        }
    }
    DC_CONTINUE
}

/// `header_check_psd` (`src/file_psd.c:205`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 26 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_psd_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(port::PSD_HEADER_SIZE))
    };
    if !port::ps_header_ok(slice, 30000) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"psd".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, port::PSD_MIN);
        let blocksize = (base.add(REC_BLOCKSIZE) as *const c_uint).read_unaligned();
        if blocksize >= 16 {
            std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, port::PSD_INIT_CALC);
            std::ptr::write_unaligned(
                base.add(REC_DATA_CHECK) as *mut DataCheckFn,
                psd_skip_color_mode_impl,
            );
            std::ptr::write_unaligned(
                base.add(REC_FILE_CHECK) as *mut FileCheckFn,
                file_check_size_min,
            );
        }
    }
    1
}

/// `register_header_check_psd` (`src/file_psd.c:240`).
pub unsafe extern "C" fn register_header_check_psd_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::PSD_HEADER.as_ptr().cast::<c_void>(),
            port::PSD_HEADER.len() as c_uint,
            header_check_psd_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_psd_impl, register_header_check_psd_impl,
    file_hint_psd, rust_anything_file_hint_psd_obj,
    rust_anything_header_check_psd, rust_anything_register_header_check_psd,
    c"psd", c"Adobe Photoshop Image", port::HINT_PSD
);

// ---------------------------------------------------------------------------
// CADENA PSB (layer_info be64; resto be32)
// ---------------------------------------------------------------------------

/// `psb_skip_image_data` (`src/file_psb.c:93`).
///
/// # Safety (C ABI) como psd_skip_image_data.
pub unsafe extern "C" fn psb_skip_image_data_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        let (calc, _, _) = read_calc_fs(rec);
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc + 2);
        std::ptr::write_unaligned(base.add(REC_DATA_CHECK) as *mut usize, 0usize);
    }
    DC_CONTINUE
}

/// `psb_skip_layer_info` (`src/file_psb.c:111`): be64, STOP si > MAX.
///
/// # Safety (C ABI) como psd_skip_layer_info.
pub unsafe extern "C" fn psb_skip_layer_info_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let (calc, file_size, base) = read_calc_fs(rec);
        let half = u64::from(buffer_size / 2);
        let slice = std::slice::from_raw_parts(buffer, buffer_size as usize);
        if let Some(l) = port::ps_skip_len(slice, calc, file_size, half, true) {
            if l > port::PHOTOREC_MAX_FILE_SIZE {
                return DC_STOP;
            }
            std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc + l + 8);
            std::ptr::write_unaligned(
                base.add(REC_DATA_CHECK) as *mut DataCheckFn,
                psb_skip_image_data_impl,
            );
            return psb_skip_image_data_impl(buffer, buffer_size, rec);
        }
    }
    DC_CONTINUE
}

/// `psb_skip_image_resources` (`src/file_psb.c:144`).
///
/// # Safety (C ABI) como psd_skip_layer_info.
pub unsafe extern "C" fn psb_skip_image_resources_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let (calc, file_size, base) = read_calc_fs(rec);
        let half = u64::from(buffer_size / 2);
        let slice = std::slice::from_raw_parts(buffer, buffer_size as usize);
        if let Some(l) = port::ps_skip_len(slice, calc, file_size, half, false) {
            std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc + l + 4);
            std::ptr::write_unaligned(
                base.add(REC_DATA_CHECK) as *mut DataCheckFn,
                psb_skip_layer_info_impl,
            );
            return psb_skip_layer_info_impl(buffer, buffer_size, rec);
        }
    }
    DC_CONTINUE
}

/// `psb_skip_color_mode` (`src/file_psb.c:176`).
///
/// # Safety (C ABI) como psd_skip_color_mode (max 300000).
pub unsafe extern "C" fn psb_skip_color_mode_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let half = (buffer_size / 2) as usize;
        let hdr = std::slice::from_raw_parts(buffer.add(half), port::PSD_HEADER_SIZE);
        if !port::ps_header_ok(hdr, 300000) {
            return DC_ERROR;
        }
        let (calc, file_size, base) = read_calc_fs(rec);
        let slice = std::slice::from_raw_parts(buffer, buffer_size as usize);
        if let Some(l) = port::ps_skip_len(slice, calc, file_size, half as u64, false) {
            if l != 0 && l < 4 {
                return DC_ERROR;
            }
            std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc + l + 4);
            std::ptr::write_unaligned(
                base.add(REC_DATA_CHECK) as *mut DataCheckFn,
                psb_skip_image_resources_impl,
            );
            return psb_skip_image_resources_impl(buffer, buffer_size, rec);
        }
    }
    DC_CONTINUE
}

/// `header_check_psb` (`src/file_psb.c:216`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 26 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_psb_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(port::PSD_HEADER_SIZE))
    };
    if !port::ps_header_ok(slice, 300000) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"psb".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, port::PSD_MIN);
        let blocksize = (base.add(REC_BLOCKSIZE) as *const c_uint).read_unaligned();
        if blocksize >= 16 {
            std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, port::PSD_INIT_CALC);
            std::ptr::write_unaligned(
                base.add(REC_DATA_CHECK) as *mut DataCheckFn,
                psb_skip_color_mode_impl,
            );
            std::ptr::write_unaligned(
                base.add(REC_FILE_CHECK) as *mut FileCheckFn,
                file_check_size_min,
            );
        }
    }
    1
}

/// `register_header_check_psb` (`src/file_psb.c:251`).
pub unsafe extern "C" fn register_header_check_psb_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::PSB_HEADER.as_ptr().cast::<c_void>(),
            port::PSB_HEADER.len() as c_uint,
            header_check_psb_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_psb_impl, register_header_check_psb_impl,
    file_hint_psb, rust_anything_file_hint_psb_obj,
    rust_anything_header_check_psb, rust_anything_register_header_check_psb,
    c"psb", c"Adobe Photoshop Image", port::HINT_PSB
);

/// Getter harness de `psd_skip_color_mode`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_psd_color() -> DataCheckFn {
    psd_skip_color_mode_impl
}

/// Getter harness de `psb_skip_color_mode`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_psb_color() -> DataCheckFn {
    psb_skip_color_mode_impl
}
