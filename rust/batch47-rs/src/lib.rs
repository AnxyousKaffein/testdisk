//! C ABI de `src/file_prt.c`, `src/file_psf.c`, `src/file_psp.c`
//! y `src/file_ptb.c`, escrita a mano (mismo patron que
//! `batch46-rs`: el bridge dejo las unidades keep-in-C por
//! ownership del callback `header_check` y de `file_recovery_t`).
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `prt`: fija file_check propio (footer + 1 extra).
//! - `psf`: guarda adv si ya es psf; calc=be32+272; Size.
//! - `psp`: bifurca por ver>=4 && blocksize>=16 tras el reset;
//!   data_check propio transliterado.
//! - `ptb`: version 1..=4 antes del reset.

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
    fn header_ignored_adv(old: *const FileRecovery, new: *mut FileRecovery) -> c_int;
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

const REC_FILE_STAT: usize = 2088;
const REC_FILE_SIZE: usize = 2112;
const REC_EXTENSION: usize = 2120;
const REC_CALC: usize = 2160;
const REC_DATA_CHECK: usize = 2168;
const REC_FILE_CHECK: usize = 2176;
const REC_BLOCKSIZE: usize = 2204;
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

/// Direccion del propio hint psf segun la feature (para la guarda).
#[cfg(feature = "shadow")]
fn psf_hint_addr() -> *const u8 {
    std::ptr::addr_of!(rust_anything_file_hint_psf_obj) as *const u8
}
#[cfg(not(feature = "shadow"))]
fn psf_hint_addr() -> *const u8 {
    std::ptr::addr_of!(file_hint_psf) as *const u8
}

// ---------------------------------------------------------------------------
// prt (+ file_check_prt via file_search_footer)
// ---------------------------------------------------------------------------

/// `file_check_prt` (`src/file_prt.c:53`).
///
/// # Safety (C ABI)
/// `rec` valido con `handle` abierto, como en C.
pub unsafe extern "C" fn file_check_prt_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        file_search_footer(
            rec,
            port::PRT_FOOTER.as_ptr().cast::<c_void>(),
            port::PRT_FOOTER.len() as c_uint,
            port::PRT_FOOTER_EXTRA,
        );
    }
}

/// `header_check_prt` (`src/file_prt.c:68`).
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_prt_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"prt".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_prt_impl,
        );
    }
    1
}

/// `register_header_check_prt` (`src/file_prt.c:78`).
pub unsafe extern "C" fn register_header_check_prt_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::PRT_HEADER.as_ptr().cast::<c_void>(),
            port::PRT_HEADER.len() as c_uint,
            header_check_prt_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_prt_impl, register_header_check_prt_impl,
    file_hint_prt, rust_anything_file_hint_prt_obj,
    rust_anything_header_check_prt, rust_anything_register_header_check_prt,
    c"prt", c"Pro/ENGINEER Model", port::HINT_PRT
);

/// Getter harness de `file_check_prt`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_prt() -> FileCheckFn {
    file_check_prt_impl
}

// ---------------------------------------------------------------------------
// psf (guarda adv si ya es psf)
// ---------------------------------------------------------------------------

/// `header_check_psf` (`src/file_psf.c:52`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 32 bytes legibles, `file_recovery`
/// valido (su file_stat se lee) y `file_recovery_new` valido.
pub unsafe extern "C" fn header_check_psf_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= 32).
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(32)) };
    let Some(calc) = port::psf_calc(slice) else {
        return 0;
    };
    // SAFETY: contrato C. Guarda: ya es psf -> adv o rechaza.
    unsafe {
        if !file_recovery.is_null() {
            let base_old = file_recovery as *const u8;
            let fstat = (base_old.add(REC_FILE_STAT) as *const *const u8).read_unaligned();
            if !fstat.is_null() {
                let hint = (fstat.add(FSTAT_HINT) as *const *const u8).read_unaligned();
                if hint == psf_hint_addr()
                    && header_ignored_adv(file_recovery, file_recovery_new) == 0
                {
                    return 0;
                }
            }
        }
        reset_and_ext(file_recovery_new, c"psf".as_ptr());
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

/// `register_header_check_psf` (`src/file_psf.c:71`).
pub unsafe extern "C" fn register_header_check_psf_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            12,
            b"PSD5RDOC".as_ptr().cast::<c_void>(),
            8,
            header_check_psf_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_psf_impl, register_header_check_psf_impl,
    file_hint_psf, rust_anything_file_hint_psf_obj,
    rust_anything_header_check_psf, rust_anything_register_header_check_psf,
    c"psf", c"Print Shop", port::HINT_PSF
);

// ---------------------------------------------------------------------------
// psp (+ data_check_psp transliterado)
// ---------------------------------------------------------------------------

/// `data_check_psp` (`src/file_psp.c:59`).
///
/// # Safety (C ABI)
/// `buffer` legible con `buffer_size` bytes y `rec` valido.
pub unsafe extern "C" fn data_check_psp_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    let base = rec as *mut u8;
    // SAFETY: contrato C.
    unsafe {
        let mut calc = (base.add(REC_CALC) as *const u64).read_unaligned();
        let file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let half = u64::from(buffer_size / 2);
        while calc + half >= file_size && calc + 10 < file_size + half {
            let i = (calc + half - file_size) as usize;
            let slice =
                std::slice::from_raw_parts(buffer.add(i), (buffer_size as usize - i).min(10));
            match port::psp_chunk_size(slice, 0) {
                Some(step) => {
                    calc += step;
                }
                None => {
                    std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                    return DC_STOP;
                }
            }
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
    }
    DC_CONTINUE
}

/// `header_check_psp` (`src/file_psp.c:89`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 0x28 bytes legibles y
/// `file_recovery_new` valido (2216 bytes), como exige el
/// contrato del C.
pub unsafe extern "C" fn header_check_psp_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(0x28)) };
    let Some(ver_major) = port::psp_major(slice) else {
        return 0;
    };
    // SAFETY: contrato C. Bifurca tras el reset (blocksize previo).
    unsafe {
        reset_and_ext(file_recovery_new, c"psp".as_ptr());
        let base = file_recovery_new as *mut u8;
        let blocksize = (base.add(REC_BLOCKSIZE) as *const c_uint).read_unaligned();
        if ver_major >= 4 && blocksize >= 16 {
            std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, port::PSP_CHUNK_OFF as u64);
            std::ptr::write_unaligned(
                base.add(REC_DATA_CHECK) as *mut DataCheckFn,
                data_check_psp_impl,
            );
            std::ptr::write_unaligned(
                base.add(REC_FILE_CHECK) as *mut FileCheckFn,
                file_check_size,
            );
        }
    }
    1
}

/// `register_header_check_psp` (`src/file_psp.c:107`).
pub unsafe extern "C" fn register_header_check_psp_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::PSP_HEADER.as_ptr().cast::<c_void>(),
            port::PSP_HEADER.len() as c_uint,
            header_check_psp_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_psp_impl, register_header_check_psp_impl,
    file_hint_psp, rust_anything_file_hint_psp_obj,
    rust_anything_header_check_psp, rust_anything_register_header_check_psp,
    c"psp", c"Paint Shop Pro Image File", port::HINT_PSP
);

/// Getter harness de `data_check_psp`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_psp() -> DataCheckFn {
    data_check_psp_impl
}

// ---------------------------------------------------------------------------
// ptb
// ---------------------------------------------------------------------------

/// `header_check_ptb` (`src/file_ptb.c:53`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 6 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_ptb_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(6)) };
    if !port::ptb_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"ptb".as_ptr()) };
    1
}

/// `register_header_check_ptb` (`src/file_ptb.c:67`).
pub unsafe extern "C" fn register_header_check_ptb_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            b"ptab".as_ptr().cast::<c_void>(),
            4,
            header_check_ptb_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_ptb_impl, register_header_check_ptb_impl,
    file_hint_ptb, rust_anything_file_hint_ptb_obj,
    rust_anything_header_check_ptb, rust_anything_register_header_check_ptb,
    c"ptb", c"PowerTab", port::HINT_PTB
);
