//! C ABI de `src/file_mxf.c`, `src/file_myo.c`, `src/file_mysql.c`
//! y `src/file_nd2.c`, escrita a mano (mismo patron que `batch38-rs`:
//! el bridge dejo las unidades keep-in-C por ownership del callback
//! `header_check` y de `file_recovery_t`). Todo el `unsafe` vive en
//! este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `mxf`: calc=be64(footer) segun BER; data_check propio
//!   transliterado (cadena de cabeceras de particion).
//! - `myo`: guarda header_ignored si ya es myo; calc+Size.
//! - `mysql`: DOS checks (myisam simple ext MYI, frm ext frm);
//!   max_filesize=0 en la hint.
//! - `nd2`: digito tras la firma larga.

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
    fn header_ignored(file_recovery_new: *mut FileRecovery);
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
const REC_EXTENSION: usize = 2120;
const REC_CALC: usize = 2160;
const REC_DATA_CHECK: usize = 2168;
const REC_FILE_CHECK: usize = 2176;
const REC_FILE_SIZE: usize = 2112;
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

/// Direccion del propio hint myo segun la feature (para la guarda).
#[cfg(feature = "shadow")]
fn myo_hint_addr() -> *const u8 {
    std::ptr::addr_of!(rust_anything_file_hint_myo_obj) as *const u8
}
#[cfg(not(feature = "shadow"))]
fn myo_hint_addr() -> *const u8 {
    std::ptr::addr_of!(file_hint_myo) as *const u8
}

// ---------------------------------------------------------------------------
// mxf (+ data_check_mxf transliterado)
// ---------------------------------------------------------------------------

/// `data_check_mxf` (`src/file_mxf.c:106`).
///
/// # Safety (C ABI)
/// `buffer` legible con `buffer_size` bytes y `rec` valido.
pub unsafe extern "C" fn data_check_mxf_impl(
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
        while calc + half >= file_size && calc + 0x14 < file_size + half {
            let i = (calc + half - file_size) as usize;
            let hdr = std::slice::from_raw_parts(buffer.add(i), 4);
            if hdr != port::MXF_PART_HEADER.as_slice() {
                std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                return DC_STOP;
            }
            let slice =
                std::slice::from_raw_parts(buffer.add(i), (buffer_size as usize - i).min(0x15));
            calc += port::mxf_klv_size(slice, 0);
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
    }
    DC_CONTINUE
}

/// `header_check_mxf` (`src/file_mxf.c:139`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 0x26 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_mxf_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza. Ojo: con BER 0x84
    // el footer cae en 0x15+24+8=53 > 0x26 (el contrato declara
    // >=0x26 pero en la practica PhotoRec pasa un bloque entero);
    // se lee del buffer completo y `mxf_accept` rechaza si falta.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let Some(calc) = port::mxf_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"mxf".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
        std::ptr::write_unaligned(
            base.add(REC_DATA_CHECK) as *mut DataCheckFn,
            data_check_mxf_impl,
        );
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_size,
        );
    }
    1
}

/// `register_header_check_mxf` (`src/file_mxf.c:171`).
pub unsafe extern "C" fn register_header_check_mxf_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::MXF_HEADER.as_ptr().cast::<c_void>(),
            port::MXF_HEADER.len() as c_uint,
            header_check_mxf_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_mxf_impl, register_header_check_mxf_impl,
    file_hint_mxf, rust_anything_file_hint_mxf_obj,
    rust_anything_header_check_mxf, rust_anything_register_header_check_mxf,
    c"mxf", c"Material Exchange Format", port::HINT_MXF
);

/// Getter harness de `data_check_mxf`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_mxf() -> DataCheckFn {
    data_check_mxf_impl
}

// ---------------------------------------------------------------------------
// myo (guarda header_ignored)
// ---------------------------------------------------------------------------

/// `header_check_myo` (`src/file_myo.c:52`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 4 bytes legibles, `file_recovery` valido
/// (su file_stat/file_check se leen) y `file_recovery_new` valido.
pub unsafe extern "C" fn header_check_myo_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(4)) };
    let Some(calc) = port::myo_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C. Guarda: ya es myo con file_check -> ignora.
    unsafe {
        let base_old = file_recovery as *const u8;
        if !base_old.is_null() {
            let fstat = (base_old.add(REC_FILE_STAT) as *const *const u8).read_unaligned();
            let fcheck = (base_old.add(REC_FILE_CHECK) as *const *const u8).read_unaligned();
            if !fstat.is_null() && !fcheck.is_null() {
                let hint = (fstat.add(FSTAT_HINT) as *const *const u8).read_unaligned();
                if hint == myo_hint_addr() {
                    header_ignored(file_recovery_new);
                    return 0;
                }
            }
        }
        reset_and_ext(file_recovery_new, c"myo".as_ptr());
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

/// `register_header_check_myo` (`src/file_myo.c:73`).
pub unsafe extern "C" fn register_header_check_myo_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0x9ce,
            b"FC!DEF".as_ptr().cast::<c_void>(),
            6,
            header_check_myo_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_myo_impl, register_header_check_myo_impl,
    file_hint_myo, rust_anything_file_hint_myo_obj,
    rust_anything_header_check_myo, rust_anything_register_header_check_myo,
    c"myo", c"Mind Your Own Business", port::HINT_MYO
);

// ---------------------------------------------------------------------------
// mysql (dos checks: myisam + frm)
// ---------------------------------------------------------------------------

/// `header_check_myisam` (`src/file_mysql.c:54`): simple, ext MYI.
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_myisam_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"MYI".as_ptr()) };
    1
}

/// `header_check_mysql` (`src/file_mysql.c:70`): frm versionado.
///
/// # Safety (C ABI)
/// `buffer` con al menos 6 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_mysql_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(6)) };
    if !port::mysql_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"frm".as_ptr()) };
    1
}

/// `register_header_check_mysql` (`src/file_mysql.c:83`): dos firmas.
pub unsafe extern "C" fn register_header_check_mysql_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::MYSQL_HEADER.as_ptr().cast::<c_void>(),
            port::MYSQL_HEADER.len() as c_uint,
            header_check_myisam_impl,
            file_stat,
        );
        register_header_check(
            0,
            port::MYSQL_HEADER_DEF.as_ptr().cast::<c_void>(),
            port::MYSQL_HEADER_DEF.len() as c_uint,
            header_check_mysql_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_myisam_impl, register_header_check_mysql_impl,
    file_hint_mysql, rust_anything_file_hint_mysql_obj,
    rust_anything_header_check_myisam, rust_anything_register_header_check_mysql,
    c"MYI", c"MySQL (myi/frm)", port::HINT_MYSQL
);

/// Getter harness de `header_check_mysql`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_mysql() -> HeaderCheckFn {
    header_check_mysql_impl
}

// ---------------------------------------------------------------------------
// nd2
// ---------------------------------------------------------------------------

/// `header_check_nd2` (`src/file_nd2.c:54`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 0x34 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_nd2_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(0x34)) };
    if !port::nd2_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"nd2".as_ptr()) };
    1
}

/// `register_header_check_nd2` (`src/file_nd2.c:65`).
pub unsafe extern "C" fn register_header_check_nd2_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0x10,
            port::ND2_SIGNATURE.as_ptr().cast::<c_void>(),
            port::ND2_SIGNATURE.len() as c_uint,
            header_check_nd2_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_nd2_impl, register_header_check_nd2_impl,
    file_hint_nd2, rust_anything_file_hint_nd2_obj,
    rust_anything_header_check_nd2, rust_anything_register_header_check_nd2,
    c"nd2", c"NIS-Elements", port::HINT_ND2
);
