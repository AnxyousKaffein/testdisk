//! C ABI de `src/file_snag.c`, `src/file_sp3.c`, `src/file_spf.c`
//! y `src/file_spss.c`, escrita a mano (mismo patron que
//! `batch56-rs`: el bridge dejo las unidades keep-in-C por
//! ownership del callback `header_check` y de `file_recovery_t`).
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `snag`: file_check delega en `file_check_doc_aux(rec, 24)`
//!   externo (de `file_doc.c`, diferida).
//! - `sp3`: fecha vía mktime libc (struct tm construida como
//!   el C); calc por pares POS/LEN (puro en port.rs).
//! - `spf`: file_check propio (escaneo por sectores de 512B:
//!   para en el primer sector con cabecera de 8B no-cera y
//!   resto todo ceros; lectura parcial/no multiplo -> 0).
//! - `spss`: simple; extension de la hint "sav".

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

const SEEK_SET: c_int = 0;

/// `struct tm` de libc (x86_64 Linux, 56 bytes): los campos que
/// usa `get_time_from_sp3` del C en su orden.
#[repr(C)]
struct CTm {
    tm_sec: c_int,
    tm_min: c_int,
    tm_hour: c_int,
    tm_mday: c_int,
    tm_mon: c_int,
    tm_year: c_int,
    tm_wday: c_int,
    tm_yday: c_int,
    tm_isdst: c_int,
    tm_gmtoff: i64,
    tm_zone: *const c_char,
}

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
    fn file_check_doc_aux(rec: *mut FileRecovery, offset: c_uint);
    fn mktime(tm: *mut CTm) -> i64;
    fn fseeko(stream: *mut c_void, offset: i64, whence: c_int) -> c_int;
    fn fread(ptr: *mut c_void, size: usize, nmemb: usize, stream: *mut c_void) -> usize;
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

const REC_HANDLE: usize = 2096;
const REC_TIME: usize = 2104;
const REC_FILE_SIZE: usize = 2112;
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

// ---------------------------------------------------------------------------
// snag (+ file_check_snag delegando en file_check_doc_aux)
// ---------------------------------------------------------------------------

/// `file_check_snag` (`src/file_snag.c:52`).
///
/// # Safety (C ABI)
/// `rec` valido con `handle` abierto, como en C.
pub unsafe extern "C" fn file_check_snag_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe { file_check_doc_aux(rec, port::SNAG_DOC_OFF) };
}

/// `header_check_snag` (`src/file_snag.c:63`): min=24+512.
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_snag_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"snag".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_snag_impl,
        );
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, port::SNAG_MIN);
    }
    1
}

/// `register_header_check_snag` (`src/file_snag.c:74`).
pub unsafe extern "C" fn register_header_check_snag_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::SNAG_HEADER.as_ptr().cast::<c_void>(),
            port::SNAG_HEADER.len() as c_uint,
            header_check_snag_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_snag_impl, register_header_check_snag_impl,
    file_hint_snag, rust_anything_file_hint_snag_obj,
    rust_anything_header_check_snag, rust_anything_register_header_check_snag,
    c"snag", c"Snagit", port::HINT_SNAG
);

/// Getter harness de `file_check_snag`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_snag() -> FileCheckFn {
    file_check_snag_impl
}

// ---------------------------------------------------------------------------
// sp3 (fecha vía mktime; calc por pares)
// ---------------------------------------------------------------------------

/// `get_time_from_sp3` (`src/file_sp3.c:61`) sobre el buffer:
/// construye el `struct tm` como el C y llama a mktime.
/// Devuelve 0 si la fecha no es valida (equivale a rechazar).
unsafe fn sp3_time(buffer: &[u8]) -> i64 {
    if !port::sp3_date_valid(buffer) {
        return 0;
    }
    let ano = u16::from_le_bytes([buffer[port::SP3_ANO], buffer[port::SP3_ANO + 1]]);
    // SAFETY: campos dentro del buffer (<=14) y CTm en pila.
    unsafe {
        let mut tm = CTm {
            tm_sec: c_int::from(buffer[port::SP3_SEG]),
            tm_min: c_int::from(buffer[port::SP3_MIN_DES]),
            tm_hour: c_int::from(buffer[port::SP3_HORA]),
            tm_mday: c_int::from(buffer[port::SP3_DIA]) - 1,
            tm_mon: c_int::from(buffer[port::SP3_MES]) - 1,
            tm_year: c_int::from(ano) - 1900,
            tm_wday: 0,
            tm_yday: 0,
            tm_isdst: -1,
            tm_gmtoff: 0,
            tm_zone: std::ptr::null(),
        };
        mktime(&mut tm)
    }
}

/// `header_check_sp3` (`src/file_sp3.c:131`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 1400 bytes legibles (30 pares) y
/// `file_recovery_new` valido (2216 bytes), como exige el C.
pub unsafe extern "C" fn header_check_sp3_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza (fecha 0 o -1).
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let t = unsafe { sp3_time(slice) };
    if t == 0 || t == -1 {
        return 0;
    }
    let calc = port::sp3_calc(slice);
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"sp3".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, port::SP3_MIN);
        std::ptr::write_unaligned(base.add(REC_TIME) as *mut i64, t);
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

/// `register_header_check_sp3` (`src/file_sp3.c:150`): dos firmas.
pub unsafe extern "C" fn register_header_check_sp3_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::SP31_HEADER.as_ptr().cast::<c_void>(),
            port::SP31_HEADER.len() as c_uint,
            header_check_sp3_impl,
            file_stat,
        );
        register_header_check(
            0,
            port::SP32_HEADER.as_ptr().cast::<c_void>(),
            port::SP32_HEADER.len() as c_uint,
            header_check_sp3_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_sp3_impl, register_header_check_sp3_impl,
    file_hint_sp3, rust_anything_file_hint_sp3_obj,
    rust_anything_header_check_sp3, rust_anything_register_header_check_sp3,
    c"sp3", c"Sisporto SP3/SPM", port::HINT_SP3
);

// ---------------------------------------------------------------------------
// spf (+ file_check_spf transliterado por sectores)
// ---------------------------------------------------------------------------

/// `file_check_spf` (`src/file_spf.c:56`): recorre el fichero
/// por bloques de 32 sectores; para en el primer sector con
/// los primeros 8 bytes no-cero y el resto todo ceros.
///
/// # Safety (C ABI)
/// `rec` valido con `handle` abierto, como en C.
pub unsafe extern "C" fn file_check_spf_impl(rec: *mut FileRecovery) {
    let base = rec as *mut u8;
    // SAFETY: contrato C.
    unsafe {
        let handle = (base.add(REC_HANDLE) as *const *mut c_void).read_unaligned();
        std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, 0);
        if fseeko(handle, 0, SEEK_SET) < 0 {
            return;
        }
        let mut buffer = vec![0u8; 32 * 512];
        loop {
            let n = fread(buffer.as_mut_ptr().cast::<c_void>(), 1, buffer.len(), handle);
            if n < 512 || n % 512 != 0 {
                std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, 0);
                return;
            }
            let mut i = 0usize;
            while i < n {
                let mut fs = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
                fs += 512;
                std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, fs);
                if fs >= port::PHOTOREC_MAX_FILE_SIZE {
                    return;
                }
                let sector = &buffer[i..i + 512];
                let head_nonzero = sector[..8].iter().any(|&b| b != 0);
                let rest_zero = sector[8..].iter().all(|&b| b == 0);
                if head_nonzero && rest_zero {
                    return;
                }
                i += 512;
            }
        }
    }
}

/// `header_check_spf` (`src/file_spf.c:122`).
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_spf_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"spf".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_spf_impl,
        );
    }
    1
}

/// `register_header_check_spf` (`src/file_spf.c:132`).
pub unsafe extern "C" fn register_header_check_spf_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::SPF_HEADER.as_ptr().cast::<c_void>(),
            port::SPF_HEADER.len() as c_uint,
            header_check_spf_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_spf_impl, register_header_check_spf_impl,
    file_hint_spf, rust_anything_file_hint_spf_obj,
    rust_anything_header_check_spf, rust_anything_register_header_check_spf,
    c"spf", c"ShadowProtect", port::HINT_SPF
);

/// Getter harness de `file_check_spf`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_spf() -> FileCheckFn {
    file_check_spf_impl
}

define_simple!(
    header_check_spss_impl, register_header_check_spss_impl,
    file_hint_spss, rust_anything_file_hint_spss_obj,
    rust_anything_header_check_spss, rust_anything_register_header_check_spss,
    c"sav", c"SPSS (Statistical Package for the Social Sciences) saved data", port::HINT_SPSS, b"$FL2@(#) SPSS DATA FILE".as_slice()
);
