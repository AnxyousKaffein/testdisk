//! C ABI de `src/file_wpb.c`, `src/file_wpd.c`, `src/file_wtv.c`
//! y `src/file_wv.c`, escrita a mano (mismo patron que
//! `batch66-rs`: el bridge dejo las unidades keep-in-C por
//! ownership del callback `header_check` y de `file_recovery_t`).
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `wpb`: simple sin chequeo.
//! - `wpd`: tres ramas (WP6/WP6.1+/WP5-MAC).
//! - `wtv`: block le32@0x5c; calc+Size; guarda con
//!   header_ignored_adv si el viejo es wtv y file_size<=0x3000.
//! - `wv`: min=ckSize+8; data propio si blocksize>=8 tras reset.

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

/// `DC_CONTINUE`/`DC_STOP` (`src/filegen.h:45`).
const DC_CONTINUE: c_int = 1;
const DC_STOP: c_int = 2;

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
    fn header_ignored_adv(
        file_recovery: *const FileRecovery,
        file_recovery_new: *mut FileRecovery,
    ) -> c_int;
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
const REC_MIN_FILESIZE: usize = 2128;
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

// ---------------------------------------------------------------------------
// wpb (simple)
// ---------------------------------------------------------------------------

/// `header_check_wpb` (`src/file_wpb.c:52`): simple.
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_wpb_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"wpb".as_ptr()) };
    1
}

/// `register_header_check_wpb` (`src/file_wpb.c:61`).
pub unsafe extern "C" fn register_header_check_wpb_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::WPB_HEADER.as_ptr().cast::<c_void>(),
            port::WPB_HEADER.len() as c_uint,
            header_check_wpb_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_wpb_impl, register_header_check_wpb_impl,
    file_hint_wpb, rust_anything_file_hint_wpb_obj,
    rust_anything_header_check_wpb, rust_anything_register_header_check_wpb,
    c"wpb", c"OpenCanvas", port::HINT_WPB
);

// ---------------------------------------------------------------------------
// wpd (tres ramas)
// ---------------------------------------------------------------------------

/// `header_check_wpd` (`src/file_wpd.c:68`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 24 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_wpd_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(port::WPD_HEADER_SIZE))
    };
    let Some(accept) = port::wpd_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"wpd".as_ptr());
        let base = file_recovery_new as *mut u8;
        match accept {
            port::WpdAccept::MinOnly(min) => {
                std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, min);
            }
            port::WpdAccept::Calc(calc) => {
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
        }
    }
    1
}

/// `register_header_check_wpd` (`src/file_wpd.c:115`).
pub unsafe extern "C" fn register_header_check_wpd_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::WPD_HEADER.as_ptr().cast::<c_void>(),
            port::WPD_HEADER.len() as c_uint,
            header_check_wpd_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_wpd_impl, register_header_check_wpd_impl,
    file_hint_wpd, rust_anything_file_hint_wpd_obj,
    rust_anything_header_check_wpd, rust_anything_register_header_check_wpd,
    c"wpd", c"Corel Documents", port::HINT_WPD
);

// ---------------------------------------------------------------------------
// wtv (con guarda header_ignored_adv)
// ---------------------------------------------------------------------------

/// Direccion del propio hint wtv segun la feature (para la guarda).
#[cfg(feature = "shadow")]
fn wtv_hint_addr() -> *const u8 {
    std::ptr::addr_of!(rust_anything_file_hint_wtv_obj) as *const u8
}
#[cfg(not(feature = "shadow"))]
fn wtv_hint_addr() -> *const u8 {
    std::ptr::addr_of!(file_hint_wtv) as *const u8
}

/// `header_check_wtv` (`src/file_wtv.c:53`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 0x60 bytes legibles, `file_recovery`
/// valido (su file_stat/file_size se leen) y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_wtv_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(0x60)) };
    let Some(calc) = port::wtv_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C. Guarda: viejo wtv con file_size<=0x3000
    // -> header_ignored_adv (0 rechaza antes del reset).
    unsafe {
        if !file_recovery.is_null() {
            let base_old = file_recovery as *const u8;
            let fstat = (base_old.add(REC_FILE_STAT) as *const *const u8).read_unaligned();
            if !fstat.is_null() {
                let hint = (fstat.add(FSTAT_HINT) as *const *const u8).read_unaligned();
                let fsize = (base_old.add(REC_FILE_SIZE) as *const u64).read_unaligned();
                if hint == wtv_hint_addr() && fsize <= 0x3000 {
                    if header_ignored_adv(file_recovery, file_recovery_new) == 0 {
                        return 0;
                    }
                }
            }
        }
        reset_and_ext(file_recovery_new, c"wtv".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
        std::ptr::write_unaligned(base.add(REC_DATA_CHECK) as *mut DataCheckFn, data_check_size);
        std::ptr::write_unaligned(base.add(REC_FILE_CHECK) as *mut FileCheckFn, file_check_size);
    }
    1
}

/// `register_header_check_wtv` (`src/file_wtv.c:74`).
pub unsafe extern "C" fn register_header_check_wtv_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::WTV_HEADER.as_ptr().cast::<c_void>(),
            port::WTV_HEADER.len() as c_uint,
            header_check_wtv_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_wtv_impl, register_header_check_wtv_impl,
    file_hint_wtv, rust_anything_file_hint_wtv_obj,
    rust_anything_header_check_wtv, rust_anything_register_header_check_wtv,
    c"wtv", c"Windows Media Center TV", port::HINT_WTV
);

// ---------------------------------------------------------------------------
// wv (+ data_check_wv transliterado)
// ---------------------------------------------------------------------------

/// `data_check_wv` (`src/file_wv.c:74`): cadena de bloques
/// wvpk/APE/TAG desde file_size; STOP en bloque desconocido
/// (CONTINUE si ya paso file_size), CONTINUE al salir del bucle.
///
/// # Safety (C ABI)
/// `buffer` legible con `buffer_size` bytes y `rec` valido.
pub unsafe extern "C" fn data_check_wv_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    let base = rec as *mut u8;
    // SAFETY: contrato C.
    unsafe {
        let mut calc = (base.add(REC_CALC) as *const u64).read_unaligned();
        let file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let half = (buffer_size / 2) as u64;
        let slice = std::slice::from_raw_parts(buffer, buffer_size as usize);
        while calc + half >= file_size && calc + 16 <= file_size + half {
            let i = (calc + half - file_size) as usize;
            match port::wv_block_add(slice, i) {
                Some(add) => {
                    calc += add;
                }
                None => {
                    std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                    if calc > file_size {
                        return DC_CONTINUE;
                    }
                    return DC_STOP;
                }
            }
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
    }
    DC_CONTINUE
}

/// `header_check_wv` (`src/file_wv.c:121`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 32 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_wv_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(port::WV_HEADER_SIZE))
    };
    let Some(min) = port::wv_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C. Bifurca tras el reset por blocksize.
    unsafe {
        reset_and_ext(file_recovery_new, c"wv".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, min);
        let blocksize = (base.add(REC_BLOCKSIZE) as *const c_uint).read_unaligned();
        if blocksize >= 8 {
            std::ptr::write_unaligned(
                base.add(REC_DATA_CHECK) as *mut DataCheckFn,
                data_check_wv_impl,
            );
            std::ptr::write_unaligned(
                base.add(REC_FILE_CHECK) as *mut FileCheckFn,
                file_check_size,
            );
        }
    }
    1
}

/// `register_header_check_wv` (`src/file_wv.c:143`).
pub unsafe extern "C" fn register_header_check_wv_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::WV_HEADER.as_ptr().cast::<c_void>(),
            port::WV_HEADER.len() as c_uint,
            header_check_wv_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_wv_impl, register_header_check_wv_impl,
    file_hint_wv, rust_anything_file_hint_wv_obj,
    rust_anything_header_check_wv, rust_anything_register_header_check_wv,
    c"wv", c"WavPack, Hybrid Lossless Wavefile Compressor", port::HINT_WV
);

/// Getter harness de `data_check_wv`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_wv() -> DataCheckFn {
    data_check_wv_impl
}
