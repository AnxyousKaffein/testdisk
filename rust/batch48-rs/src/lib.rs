//! C ABI de `src/file_ps.c`, `src/file_pst.c`, `src/file_ptf.c`
//! y `src/file_pyc.c`, escrita a mano (mismo patron que
//! `batch47-rs`: el bridge dejo las unidades keep-in-C por
//! ownership del callback `header_check` y de
//! `file_recovery_t`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `ps`: extension dinamica ps/eps segun la version; min=11;
//!   file_check y data_check propios transliterados.
//! - `pst`: TRES checks (pst/dbx/wab); calc segun indexType.
//! - `ptf`: extension dinamica ptf/ptx segun buffer[0x12].
//! - `pyc`: CATORCE firmas de version; time=modtime.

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

/// `DC_CONTINUE`/`DC_STOP` (`src/filegen.h`).
const DC_CONTINUE: c_int = 0;
const DC_STOP: c_int = 1;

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

// ---------------------------------------------------------------------------
// ps (+ file_check_ps / data_check_ps transliterados)
// ---------------------------------------------------------------------------

/// `file_check_ps` (`src/file_ps.c:56`).
///
/// # Safety (C ABI)
/// `rec` valido con `handle` abierto, como en C.
pub unsafe extern "C" fn file_check_ps_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        file_search_footer(
            rec,
            port::PS_FOOTER.as_ptr().cast::<c_void>(),
            port::PS_FOOTER.len() as c_uint,
            port::PS_FOOTER_EXTRA,
        );
    }
}

/// `data_check_ps` (`src/file_ps.c:70`): busca "%%EOF" desde
/// buffer_size/2-4; fija calc al fin del marcador.
///
/// # Safety (C ABI)
/// `buffer` legible con `buffer_size` bytes y `rec` valido.
pub unsafe extern "C" fn data_check_ps_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    let base = rec as *mut u8;
    // SAFETY: contrato C.
    unsafe {
        let file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let half = (buffer_size / 2) as usize;
        let slice = std::slice::from_raw_parts(buffer, buffer_size as usize);
        let mut i = half.saturating_sub(4);
        while i + 4 < buffer_size as usize {
            if slice[i..i + 5] == port::PS_FOOTER {
                let calc = file_size + i as u64 + 5 - half as u64;
                std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                return DC_STOP;
            }
            i += 1;
        }
        let calc = file_size + half as u64;
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
    }
    DC_CONTINUE
}

/// `header_check_ps` (`src/file_ps.c:97`): extension dinamica.
pub unsafe extern "C" fn header_check_ps_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size > 8 en la practica del caller;
    // la decision lee hasta 20 o buffer_size, como el C con su
    // guarda i+5<=buffer_size solo para EPSF).
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let (ext, with_dc) = port::ps_decide(slice);
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(file_recovery_new);
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, port::PS_MIN);
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_ps_impl,
        );
        let ext_c: *const c_char = if ext == "eps" {
            c"eps".as_ptr()
        } else {
            c"ps".as_ptr()
        };
        std::ptr::write_unaligned(base.add(REC_EXTENSION) as *mut *const c_char, ext_c);
        let blocksize = (base.add(REC_BLOCKSIZE) as *const c_uint).read_unaligned();
        if with_dc && blocksize > 8 {
            std::ptr::write_unaligned(
                base.add(REC_DATA_CHECK) as *mut DataCheckFn,
                data_check_ps_impl,
            );
        }
    }
    1
}

/// `register_header_check_ps` (`src/file_ps.c:138`).
pub unsafe extern "C" fn register_header_check_ps_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::PS_HEADER.as_ptr().cast::<c_void>(),
            port::PS_HEADER.len() as c_uint,
            header_check_ps_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_ps_impl, register_header_check_ps_impl,
    file_hint_ps, rust_anything_file_hint_ps_obj,
    rust_anything_header_check_ps, rust_anything_register_header_check_ps,
    c"ps", c"PostScript or Encapsulated PostScript document", port::HINT_PS
);

/// Getter harness de `data_check_ps`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_ps() -> DataCheckFn {
    data_check_ps_impl
}

/// Getter harness de `file_check_ps`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_ps() -> FileCheckFn {
    file_check_ps_impl
}

// ---------------------------------------------------------------------------
// pst (+ dbx/wab)
// ---------------------------------------------------------------------------

/// `header_check_pst` (`src/file_pst.c:125`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 0xc0 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_pst_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(0xc0)) };
    let Some(calc) = port::pst_calc(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"pst".as_ptr());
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

/// `header_check_dbx` (`src/file_pst.c:59`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 0x80 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_dbx_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(0x80)) };
    let Some(calc) = port::dbx_calc(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"dbx".as_ptr());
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

/// `header_check_wab` (`src/file_pst.c:108`): simple.
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_wab_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"wab".as_ptr()) };
    1
}

/// `register_header_check_pst` (`src/file_pst.c:170`): tres firmas.
pub unsafe extern "C" fn register_header_check_pst_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            b"!BDN".as_ptr().cast::<c_void>(),
            4,
            header_check_pst_impl,
            file_stat,
        );
        register_header_check(
            0,
            port::DBX_HEADER.as_ptr().cast::<c_void>(),
            port::DBX_HEADER.len() as c_uint,
            header_check_dbx_impl,
            file_stat,
        );
        register_header_check(
            0,
            port::WAB_HEADER.as_ptr().cast::<c_void>(),
            port::WAB_HEADER.len() as c_uint,
            header_check_wab_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_pst_impl, register_header_check_pst_impl,
    file_hint_pst, rust_anything_file_hint_pst_obj,
    rust_anything_header_check_pst, rust_anything_register_header_check_pst,
    c"pst", c"Outlook (pst/wab/dbx)", port::HINT_PST
);

/// Getter harness de `header_check_dbx`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_dbx() -> HeaderCheckFn {
    header_check_dbx_impl
}

/// Getter harness de `header_check_wab`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_wab() -> HeaderCheckFn {
    header_check_wab_impl
}

// ---------------------------------------------------------------------------
// ptf (extension dinamica)
// ---------------------------------------------------------------------------

/// `header_check_ptf` (`src/file_ptf.c:53`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 0x13 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_ptf_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(0x13)) };
    let Some(ext) = port::ptf_extension(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        let ext_c: *const c_char = if ext == "ptx" {
            c"ptx".as_ptr()
        } else {
            c"ptf".as_ptr()
        };
        reset_and_ext(file_recovery_new, ext_c);
    }
    1
}

/// `register_header_check_ptf` (`src/file_ptf.c:74`).
pub unsafe extern "C" fn register_header_check_ptf_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::PTF_HEADER.as_ptr().cast::<c_void>(),
            port::PTF_HEADER.len() as c_uint,
            header_check_ptf_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_ptf_impl, register_header_check_ptf_impl,
    file_hint_ptf, rust_anything_file_hint_ptf_obj,
    rust_anything_header_check_ptf, rust_anything_register_header_check_ptf,
    c"ptf", c"Pro Tools session File", port::HINT_PTF
);

// ---------------------------------------------------------------------------
// pyc (catorce firmas)
// ---------------------------------------------------------------------------

/// `header_check_pyc` (`src/file_pyc.c:62`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 12 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_pyc_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(12)) };
    let Some(modtime) = port::pyc_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"pyc".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_TIME) as *mut i64,
            i64::from(modtime),
        );
    }
    1
}

/// `register_header_check_pyc` (`src/file_pyc.c:76`): 14 firmas.
pub unsafe extern "C" fn register_header_check_pyc_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        for magic in port::PYC_MAGICS {
            register_header_check(
                0,
                magic.as_ptr().cast::<c_void>(),
                magic.len() as c_uint,
                header_check_pyc_impl,
                file_stat,
            );
        }
    }
}

define_hint!(
    header_check_pyc_impl, register_header_check_pyc_impl,
    file_hint_pyc, rust_anything_file_hint_pyc_obj,
    rust_anything_header_check_pyc, rust_anything_register_header_check_pyc,
    c"pyc", c"Python Compiled Script", port::HINT_PYC
);
