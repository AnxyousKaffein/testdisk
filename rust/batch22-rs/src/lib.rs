//! C ABI de `src/file_flp.c`, `src/file_flv.c`, `src/file_fm.c` y
//! `src/file_fob.c`, escrita a mano (mismo patron que `batch21-rs`:
//! el bridge dejo las unidades keep-in-C por ownership del callback
//! `header_check` y de `file_recovery_t`). Todo el `unsafe` vive en
//! este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma(s)
//! exacta(s), y checks fieles:
//! - `flp`: FLdt+len2 antes del reset; calc=len2+0x16 + Size.
//! - `flv`: flags/offset antes del reset; data_check con cadena de
//!   tags transliterado (data_check_tmp en offset medido).
//! - `fm`: size<=MAX antes del reset; calc=size+12833 + Size.
//! - `fob`: siete registros; min = max-offset NAVNL/NAVW.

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

const REC_FILE_SIZE: usize = 2112;
const REC_EXTENSION: usize = 2120;
const REC_MIN_FILESIZE: usize = 2128;
const REC_CALC: usize = 2160;
const REC_DATA_CHECK: usize = 2168;
const REC_FILE_CHECK: usize = 2176;
const REC_BLOCKSIZE: usize = 2204;
const REC_DATA_CHECK_TMP: usize = 2212;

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
// flp
// ---------------------------------------------------------------------------

/// `header_check_flp` (`src/file_flp.c:65`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 22 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_flp_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= sizeof(flp_header)=22).
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(22))
    };
    let Some(calc) = port::flp_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"flp".as_ptr());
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

/// `register_header_check_flp` (`src/file_flp.c:85`).
pub unsafe extern "C" fn register_header_check_flp_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::FLP_HEADER.as_ptr().cast::<c_void>(),
            port::FLP_HEADER.len() as c_uint,
            header_check_flp_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_flp_impl, register_header_check_flp_impl,
    file_hint_flp, rust_anything_file_hint_flp_obj,
    rust_anything_header_check_flp, rust_anything_register_header_check_flp,
    c"flp", c"Fruity Loop", port::HINT_FLP
);

// ---------------------------------------------------------------------------
// flv (+ data_check_flv transliterado)
// ---------------------------------------------------------------------------

/// `data_check_flv` (`src/file_flv.c:72`): cadena de tags FLV.
///
/// # Safety (C ABI)
/// `rec` valido con calc/file_size/data_check_tmp coherentes.
pub unsafe extern "C" fn data_check_flv_impl(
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
        let mut tmp = (base.add(REC_DATA_CHECK_TMP) as *const c_uint).read_unaligned();
        let half = u64::from(buffer_size / 2);
        while calc + half >= file_size && calc + 15 < file_size + half {
            let i = (calc + half - file_size) as usize;
            if i + 15 > buf.len() {
                break;
            }
            let prev = u32::from_be_bytes([buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]);
            if (prev == 0 && calc < half) || prev == 11 + tmp {
                tmp = (u32::from(buf[i + 5]) << 16)
                    | (u32::from(buf[i + 6]) << 8)
                    | u32::from(buf[i + 7]);
                std::ptr::write_unaligned(
                    base.add(REC_DATA_CHECK_TMP) as *mut c_uint,
                    tmp,
                );
                if (buf[i + 4] & 0xc0) != 0
                    || tmp == 0
                    || buf[i + 12] != 0
                    || buf[i + 13] != 0
                    || buf[i + 14] != 0
                {
                    calc += 4;
                    std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                    return port::DC_STOP;
                }
                calc += 15 + u64::from(tmp);
                std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
            } else {
                // El C deja data_check_tmp con el valor del tag anterior.
                std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                std::ptr::write_unaligned(
                    base.add(REC_DATA_CHECK_TMP) as *mut c_uint,
                    tmp,
                );
                return port::DC_ERROR;
            }
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
        std::ptr::write_unaligned(base.add(REC_DATA_CHECK_TMP) as *mut c_uint, tmp);
    }
    port::DC_CONTINUE
}

/// `header_check_flv` (`src/file_flv.c:121`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 9 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_flv_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= sizeof(flv_header)=9).
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(9))
    };
    let Some(data_offset) = port::flv_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C (return 1 temprano si blocksize<15).
    unsafe {
        reset_and_ext(file_recovery_new, c"flv".as_ptr());
        let base = file_recovery_new as *mut u8;
        let blocksize = (base.add(REC_BLOCKSIZE) as *const c_uint).read_unaligned();
        if blocksize < 15 {
            return 1;
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, data_offset);
        std::ptr::write_unaligned(
            base.add(REC_DATA_CHECK) as *mut DataCheckFn,
            data_check_flv_impl,
        );
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_size,
        );
    }
    1
}

/// `register_header_check_flv` (`src/file_flv.c:142`).
pub unsafe extern "C" fn register_header_check_flv_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::FLV_HEADER.as_ptr().cast::<c_void>(),
            port::FLV_HEADER.len() as c_uint,
            header_check_flv_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_flv_impl, register_header_check_flv_impl,
    file_hint_flv, rust_anything_file_hint_flv_obj,
    rust_anything_header_check_flv, rust_anything_register_header_check_flv,
    c"flv", c"Macromedia", port::HINT_FLV
);

/// Getter harness de `data_check_flv`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_flv() -> DataCheckFn {
    data_check_flv_impl
}

// ---------------------------------------------------------------------------
// fm
// ---------------------------------------------------------------------------

/// `header_check_fm` (`src/file_fm.c:60`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 17 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_fm_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= sizeof(fm_header)=17).
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(17))
    };
    let Some(calc) = port::fm_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"fm".as_ptr());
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

/// `register_header_check_fm` (`src/file_fm.c:76`).
pub unsafe extern "C" fn register_header_check_fm_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::FM_HEADER.as_ptr().cast::<c_void>(),
            port::FM_HEADER.len() as c_uint,
            header_check_fm_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_fm_impl, register_header_check_fm_impl,
    file_hint_fm, rust_anything_file_hint_fm_obj,
    rust_anything_header_check_fm, rust_anything_register_header_check_fm,
    c"fm", c"Football Manager", port::HINT_FM
);

// ---------------------------------------------------------------------------
// fob
// ---------------------------------------------------------------------------

/// `header_check_fob` (`src/file_fob.c:53`).
///
/// # Safety (C ABI)
/// `buffer` legible con `buffer_size` bytes y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_fob_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let Some(min_fs) = port::fob_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"fob".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_MIN_FILESIZE) as *mut u64,
            min_fs,
        );
    }
    1
}

/// `register_header_check_fob` (`src/file_fob.c:75`): siete firmas.
pub unsafe extern "C" fn register_header_check_fob_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C (todas salvo FRAMAC; aqui siempre).
    unsafe {
        for sig in port::FOB_SIGS.iter() {
            register_header_check(
                0,
                sig.as_ptr().cast::<c_void>(),
                sig.len() as c_uint,
                header_check_fob_impl,
                file_stat,
            );
        }
    }
}

define_hint!(
    header_check_fob_impl, register_header_check_fob_impl,
    file_hint_fob, rust_anything_file_hint_fob_obj,
    rust_anything_header_check_fob, rust_anything_register_header_check_fob,
    c"fob", c"Microsoft Dynamics NAV (MS Navision)", port::HINT_FOB
);
