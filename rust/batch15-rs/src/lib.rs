//! C ABI de `src/file_dwg.c`, `src/file_dxf.c`, `src/file_e01.c` y
//! `src/file_ess.c`, escrita a mano (mismo patron que `batch14-rs`:
//! el bridge dejo las unidades keep-in-C por ownership del callback
//! `header_check` y de `file_recovery_t`). Todo el `unsafe` vive en
//! este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma(s)
//! exacta(s), y checks fieles:
//! - `dwg`: nueve firmas, sin chequeo.
//! - `dxf`: cuatro firmas; fija file_check propio (footer +\n allow)
//!   y data_check si blocksize>=3 (ambos transliterados).
//! - `e01`: extension dinamica en estatico `ext[10]` (como el C);
//!   file_check con doble footer next/done transliterado.
//! - `ess`: reset+extension+1, sin chequeo.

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
    fn file_search_footer(
        rec: *mut FileRecovery,
        footer: *const c_void,
        footer_length: c_uint,
        extra_length: c_uint,
    );
    fn file_allow_nl(rec: *mut FileRecovery, nl_allowed: c_uint);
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
const REC_CALC: usize = 2160;
const REC_DATA_CHECK: usize = 2168;
const REC_FILE_CHECK: usize = 2176;
const REC_BLOCKSIZE: usize = 2204;
/// `NL_BARENL|NL_CRLF` (`src/filegen.h:136`).
const NL_BARENL: c_uint = 1 << 0;
const NL_CRLF: c_uint = 1 << 1;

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
    header_check_ess_impl, register_header_check_ess_impl,
    file_hint_ess, rust_anything_file_hint_ess_obj,
    rust_anything_header_check_ess, rust_anything_register_header_check_ess,
    c"ess", c"Skyrim Savegame", port::HINT_ESS, &b"TESV_SAVEGAME"[..]
);

// ---------------------------------------------------------------------------
// dwg (nueve firmas, check simple)
// ---------------------------------------------------------------------------

/// `header_check_dwg` (`src/file_dwg.c:52`): reset+extension+1.
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_dwg_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"dwg".as_ptr()) };
    1
}

/// `register_header_check_dwg` (`src/file_dwg.c:60`): nueve firmas.
pub unsafe extern "C" fn register_header_check_dwg_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C (todas salvo FRAMAC; aqui siempre).
    unsafe {
        for sig in port::DWG_SIGS.iter() {
            register_header_check(
                0,
                sig.as_ptr().cast::<c_void>(),
                11,
                header_check_dwg_impl,
                file_stat,
            );
        }
    }
}

define_hint!(
    header_check_dwg_impl, register_header_check_dwg_impl,
    file_hint_dwg, rust_anything_file_hint_dwg_obj,
    rust_anything_header_check_dwg, rust_anything_register_header_check_dwg,
    c"dwg", c"AutoCAD", port::HINT_DWG
);

// ---------------------------------------------------------------------------
// dxf (+ data_check_dxf y file_check_dxf transliterados)
// ---------------------------------------------------------------------------

/// `data_check_dxf` (`src/file_dxf.c:55`): busca `\nEOF` en la
/// segunda mitad; fija calc y devuelve STOP si lo encuentra.
///
/// # Safety (C ABI)
/// `rec` valido con calc/file_size coherentes y buffer legible.
pub unsafe extern "C" fn data_check_dxf_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    let base = rec as *mut u8;
    // SAFETY: contrato C.
    unsafe {
        let buf = std::slice::from_raw_parts(buffer, buffer_size as usize);
        let file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let half = u64::from(buffer_size / 2);
        let mut i = (buffer_size / 2).saturating_sub(3) as usize;
        while i + 4 < buf.len() {
            if buf[i] == b'\n' && buf[i + 1] == b'E' && buf[i + 2] == b'O' && buf[i + 3] == b'F' {
                std::ptr::write_unaligned(
                    base.add(REC_CALC) as *mut u64,
                    file_size + i as u64 + 4 - half,
                );
                return port::DC_STOP;
            }
            i += 1;
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, file_size + half);
    }
    port::DC_CONTINUE
}

/// `file_check_dxf` (`src/file_dxf.c:82`): footer + allow_nl.
///
/// # Safety (C ABI)
/// `rec` valido con `handle` abierto, como en C.
pub unsafe extern "C" fn file_check_dxf_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        file_search_footer(
            rec,
            port::DXF_FOOTER.as_ptr().cast::<c_void>(),
            port::DXF_FOOTER.len() as c_uint,
            0,
        );
        file_allow_nl(rec, NL_BARENL | NL_CRLF);
    }
}

/// `header_check_dxf` (`src/file_dxf.c:96`).
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_dxf_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"dxf".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_dxf_impl,
        );
        let blocksize = (base.add(REC_BLOCKSIZE) as *const c_uint).read_unaligned();
        if blocksize >= 3 {
            std::ptr::write_unaligned(
                base.add(REC_DATA_CHECK) as *mut DataCheckFn,
                data_check_dxf_impl,
            );
        }
    }
    1
}

/// `register_header_check_dxf` (`src/file_dxf.c:109`): cuatro firmas.
pub unsafe extern "C" fn register_header_check_dxf_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C (todas salvo FRAMAC; aqui siempre).
    unsafe {
        for sig in port::DXF_SIGS.iter() {
            register_header_check(
                0,
                sig.as_ptr().cast::<c_void>(),
                sig.len() as c_uint,
                header_check_dxf_impl,
                file_stat,
            );
        }
    }
}

define_hint!(
    header_check_dxf_impl, register_header_check_dxf_impl,
    file_hint_dxf, rust_anything_file_hint_dxf_obj,
    rust_anything_header_check_dxf, rust_anything_register_header_check_dxf,
    c"dxf", c"Drawing Interchange File", port::HINT_DXF
);

/// Getter harness de `data_check_dxf`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_dxf() -> DataCheckFn {
    data_check_dxf_impl
}

/// Getter harness de `file_check_dxf`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_dxf() -> FileCheckFn {
    file_check_dxf_impl
}

// ---------------------------------------------------------------------------
// e01 (+ ext estatico y file_check_e01 transliterado)
// ---------------------------------------------------------------------------

/// Buffer estatico de extension de `file_e01.c` (`static char ext[10]`).
static mut EXT: [u8; 10] = [0; 10];

/// `file_check_e01` (`src/file_e01.c:79`): next primero, done si 0.
///
/// # Safety (C ABI)
/// `rec` valido con `handle` abierto, como en C.
pub unsafe extern "C" fn file_check_e01_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        let tmp = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        file_search_footer(
            rec,
            port::E01_NEXT.as_ptr().cast::<c_void>(),
            16,
            port::E01_FOOTER_EXTRA,
        );
        let after = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        if after != 0 {
            return;
        }
        std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, tmp);
        file_search_footer(
            rec,
            port::E01_DONE.as_ptr().cast::<c_void>(),
            16,
            port::E01_FOOTER_EXTRA,
        );
    }
}

/// `header_check_e01` (`src/file_e01.c:104`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 13 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_e01_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= sizeof(ewf_file_header)=13).
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(13))
    };
    let segment = port::e01_segment(slice).unwrap_or(0);
    let ext_str = port::e01_extension(segment);
    // SAFETY: contrato C. Como el original, `extension` apunta al
    // estatico `ext` (compartido; el llamante lo copia al usarlo).
    unsafe {
        reset_file_recovery(file_recovery_new);
        let ext_ptr = std::ptr::addr_of_mut!(EXT);
        let bytes = ext_str.as_bytes();
        let n = bytes.len().min(9);
        (&mut (*ext_ptr))[..n].copy_from_slice(&bytes[..n]);
        (*ext_ptr)[n] = 0;
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(
            base.add(REC_EXTENSION) as *mut *const c_char,
            (*ext_ptr).as_ptr().cast::<c_char>(),
        );
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_e01_impl,
        );
    }
    1
}

/// `register_header_check_e01` (`src/file_e01.c:136`).
pub unsafe extern "C" fn register_header_check_e01_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::E01_HEADER.as_ptr().cast::<c_void>(),
            port::E01_HEADER.len() as c_uint,
            header_check_e01_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_e01_impl, register_header_check_e01_impl,
    file_hint_e01, rust_anything_file_hint_e01_obj,
    rust_anything_header_check_e01, rust_anything_register_header_check_e01,
    c"e01", c"Encase", port::HINT_E01
);

/// Getter harness de `file_check_e01`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_e01() -> FileCheckFn {
    file_check_e01_impl
}
