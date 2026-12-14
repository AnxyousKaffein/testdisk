//! C ABI de `src/file_sql.c`, `src/file_sqm.c`,
//! `src/file_steuer2014.c` y `src/file_stl.c`, escrita a mano
//! (mismo patron que `batch57-rs`: el bridge dejo las unidades
//! keep-in-C por ownership del callback `header_check` y de
//! `file_recovery_t`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `sqlite`: pagesize potencia de dos; calc solo con
//!   contadores iguales y paginas != 0 (Size).
//! - `sqm`: simple; max propio 100MiB en la hint.
//! - `steuer2014`: extension dinamica por version; fecha con
//!   strptime/mktime de libc (como el C con HAVE_STRPTIME).
//! - `stl`: calc=84+50*ntri; Size.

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

/// `struct tm` de libc (x86_64 Linux, 56 bytes): los campos que
/// usa `strptime`/`mktime` como el C.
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
    fn strptime(s: *const c_char, fmt: *const c_char, tm: *mut CTm) -> *mut c_char;
    fn mktime(tm: *mut CTm) -> i64;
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
// sqlite
// ---------------------------------------------------------------------------

/// `header_check_sqlite` (`src/file_sql.c:82`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 100 bytes legibles y
/// `file_recovery_new` valido (2216 bytes), como exige el C.
pub unsafe extern "C" fn header_check_sqlite_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(port::DB_HEADER_SIZE))
    };
    let Some(calc) = port::sqlite_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"sqlite".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(
            base.add(REC_MIN_FILESIZE) as *mut u64,
            port::DB_HEADER_SIZE as u64,
        );
        if let Some(calc) = calc {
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
    1
}

/// `register_header_check_sqlite` (`src/file_sql.c:110`).
pub unsafe extern "C" fn register_header_check_sqlite_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::SQLITE_HEADER.as_ptr().cast::<c_void>(),
            port::SQLITE_HEADER.len() as c_uint,
            header_check_sqlite_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_sqlite_impl, register_header_check_sqlite_impl,
    file_hint_sqlite, rust_anything_file_hint_sqlite_obj,
    rust_anything_header_check_sqlite, rust_anything_register_header_check_sqlite,
    c"sqlite", c"SQLite", port::HINT_SQLITE
);

define_simple!(
    header_check_sqm_impl, register_header_check_sqm_impl,
    file_hint_sqm, rust_anything_file_hint_sqm_obj,
    rust_anything_header_check_sqm, rust_anything_register_header_check_sqm,
    c"sqm", c"Windows Live Messenger Log File", port::HINT_SQM, port::SQM_HEADER.as_slice()
);

// ---------------------------------------------------------------------------
// steuer2014 (extension dinamica + fecha strptime)
// ---------------------------------------------------------------------------

/// `header_check_steuer` (`src/file_steuer2014.c:74`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 40 bytes legibles (en la practica un
/// bloque entero: `date_string` es texto NUL-terminado) y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_steuer_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(port::STEUER_HEADER_SIZE))
    };
    let Some(ext) = port::steuer_extension(slice) else {
        return 0;
    };
    // SAFETY: contrato C. strptime lee la cadena NUL-terminada
    // en buffer+16 (contrato: bloque completo del caller).
    unsafe {
        let ext_c: *const c_char = match ext {
            "steuer2014" => c"steuer2014".as_ptr(),
            "steuer2015" => c"steuer2015".as_ptr(),
            "steuer2016" => c"steuer2016".as_ptr(),
            "steuer2017" => c"steuer2017".as_ptr(),
            "steuer2018" => c"steuer2018".as_ptr(),
            "steuer2019" => c"steuer2019".as_ptr(),
            _ => c"steuer2020".as_ptr(),
        };
        reset_and_ext(file_recovery_new, ext_c);
        let mut tm = CTm {
            tm_sec: 0,
            tm_min: 0,
            tm_hour: 0,
            tm_mday: 0,
            tm_mon: 0,
            tm_year: 0,
            tm_wday: 0,
            tm_yday: 0,
            tm_isdst: 0,
            tm_gmtoff: 0,
            tm_zone: std::ptr::null(),
        };
        strptime(
            buffer.add(port::STEUER_DATE_OFF).cast::<c_char>(),
            c"%b %d %Y %H:%M:%S".as_ptr(),
            &mut tm,
        );
        let t = mktime(&mut tm);
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_TIME) as *mut i64,
            t,
        );
    }
    1
}

/// `register_header_check_steuer` (`src/file_steuer2014.c:114`).
pub unsafe extern "C" fn register_header_check_steuer_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::STEUER_HEADER.as_ptr().cast::<c_void>(),
            port::STEUER_HEADER.len() as c_uint,
            header_check_steuer_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_steuer_impl, register_header_check_steuer_impl,
    file_hint_steuer2014, rust_anything_file_hint_steuer2014_obj,
    rust_anything_header_check_steuer, rust_anything_register_header_check_steuer,
    c"steuer2014", c"Steuer 2014/...", port::HINT_STEUER
);

// ---------------------------------------------------------------------------
// stl
// ---------------------------------------------------------------------------

/// `header_check_stl` (`src/file_stl.c:55`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 84 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_stl_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(84)) };
    let Some(calc) = port::stl_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"stl".as_ptr());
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

/// `register_header_check_stl` (`src/file_stl.c:87`).
pub unsafe extern "C" fn register_header_check_stl_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            b"solid ".as_ptr().cast::<c_void>(),
            6,
            header_check_stl_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_stl_impl, register_header_check_stl_impl,
    file_hint_stl, rust_anything_file_hint_stl_obj,
    rust_anything_header_check_stl, rust_anything_register_header_check_stl,
    c"stl", c"Stereolithography CAD (Binary format)", port::HINT_STL
);
