//! C ABI de `src/file_pcx.c`, `src/file_pdb.c`, `src/file_pds.c`
//! y `src/file_pf.c`, escrita a mano (mismo patron que
//! `batch43-rs`: el bridge dejo las unidades keep-in-C por
//! ownership del callback `header_check` y de `file_recovery_t`).
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `pcx`: validacion completa de cabecera; sin calc.
//! - `pdb`: fecha/espacios; data_check propio segun fin de linea
//!   (81 '\n' o 82 '\r\n'), transliterados.
//! - `pds`: simple sin chequeo.
//! - `pf`: calc=size; rename unicode propio (`file_rename_unicode`
//!   con el nombre UTF-16 en offset 16, ext "pf", force=0).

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
/// Firma de `file_rename` (`void (*)(file_recovery_t*)` en C).
pub type FileRenameFn = unsafe extern "C" fn(*mut FileRecovery);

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
    fn file_rename_unicode(
        rec: *mut FileRecovery,
        buffer: *const c_void,
        buffer_size: c_int,
        offset: c_int,
        new_ext: *const c_char,
        force_ext: c_int,
    ) -> c_int;
    fn fopen(path: *const c_char, mode: *const c_char) -> *mut c_void;
    fn fread(ptr: *mut c_void, size: usize, nmemb: usize, stream: *mut c_void) -> usize;
    fn fclose(stream: *mut c_void) -> c_int;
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

const REC_FILENAME: usize = 0;
const REC_FILE_SIZE: usize = 2112;
const REC_EXTENSION: usize = 2120;
const REC_MIN_FILESIZE: usize = 2128;
const REC_CALC: usize = 2160;
const REC_DATA_CHECK: usize = 2168;
const REC_FILE_CHECK: usize = 2176;
const REC_FILE_RENAME: usize = 2184;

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
// pcx
// ---------------------------------------------------------------------------

/// `header_check_pcx` (`src/file_pcx.c:87`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 128 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_pcx_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(port::PCX_HEADER_SIZE))
    };
    if !port::pcx_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"pcx".as_ptr()) };
    1
}

/// `register_header_check_pcx` (`src/file_pcx.c:118`).
pub unsafe extern "C" fn register_header_check_pcx_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            b"\x0a".as_ptr().cast::<c_void>(),
            1,
            header_check_pcx_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_pcx_impl, register_header_check_pcx_impl,
    file_hint_pcx, rust_anything_file_hint_pcx_obj,
    rust_anything_header_check_pcx, rust_anything_register_header_check_pcx,
    c"pcx", c"PCX bitmap image", port::HINT_PCX
);

// ---------------------------------------------------------------------------
// pdb (+ data_check_pdb81/82 transliterados)
// ---------------------------------------------------------------------------

/// `data_check_pdb81` (`src/file_pdb.c:53`): lineas de 81B con
/// '\n' en el ultimo byte.
///
/// # Safety (C ABI)
/// `buffer` legible con `buffer_size` bytes y `rec` valido.
pub unsafe extern "C" fn data_check_pdb81_impl(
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
        while calc + half >= file_size && calc + 81 <= file_size + half {
            let i = (calc + half - file_size) as usize;
            if *buffer.add(i + 80) != b'\n' {
                std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                return DC_STOP;
            }
            calc += 81;
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
    }
    DC_CONTINUE
}

/// `data_check_pdb82` (`src/file_pdb.c:83`): lineas de 82B con
/// '\r\n' en los dos ultimos bytes.
///
/// # Safety (C ABI)
/// `buffer` legible con `buffer_size` bytes y `rec` valido.
pub unsafe extern "C" fn data_check_pdb82_impl(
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
        while calc + half >= file_size && calc + 82 <= file_size + half {
            let i = (calc + half - file_size) as usize;
            if *buffer.add(i + 80) != b'\r' || *buffer.add(i + 81) != b'\n' {
                std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                return DC_STOP;
            }
            calc += 82;
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
    }
    DC_CONTINUE
}

/// `header_check_pdb` (`src/file_pdb.c:114`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 82 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_pdb_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(82)) };
    let Some(branch) = port::pdb_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"pdb".as_ptr());
        let base = file_recovery_new as *mut u8;
        match branch {
            port::PdbBranch::Crlf82 => {
                std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, 82);
                std::ptr::write_unaligned(
                    base.add(REC_DATA_CHECK) as *mut DataCheckFn,
                    data_check_pdb82_impl,
                );
            }
            port::PdbBranch::Lf81 => {
                std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, 81);
                std::ptr::write_unaligned(
                    base.add(REC_DATA_CHECK) as *mut DataCheckFn,
                    data_check_pdb81_impl,
                );
            }
        }
    }
    1
}

/// `register_header_check_pdb` (`src/file_pdb.c:153`).
pub unsafe extern "C" fn register_header_check_pdb_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            b"HEADER    ".as_ptr().cast::<c_void>(),
            10,
            header_check_pdb_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_pdb_impl, register_header_check_pdb_impl,
    file_hint_pdb, rust_anything_file_hint_pdb_obj,
    rust_anything_header_check_pdb, rust_anything_register_header_check_pdb,
    c"pdb", c"Protein Data Bank data", port::HINT_PDB
);

/// Getter harness de `data_check_pdb81`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_pdb81() -> DataCheckFn {
    data_check_pdb81_impl
}

/// Getter harness de `data_check_pdb82`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_pdb82() -> DataCheckFn {
    data_check_pdb82_impl
}

define_simple!(
    header_check_pds_impl, register_header_check_pds_impl,
    file_hint_pds, rust_anything_file_hint_pds_obj,
    rust_anything_header_check_pds, rust_anything_register_header_check_pds,
    c"pds", c"Reson - Sonar Data", port::HINT_PDS, port::PDS_HEADER.as_slice()
);

// ---------------------------------------------------------------------------
// pf (+ file_rename_pf transliterado)
// ---------------------------------------------------------------------------

/// `file_rename_pf` (`src/file_pf.c:67`).
///
/// # Safety (C ABI)
/// `rec` valido con `filename` C-string en offset 0, como en C.
pub unsafe extern "C" fn file_rename_pf_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let filename = (rec as *const u8).add(REC_FILENAME) as *const c_char;
        let file = fopen(filename, c"rb".as_ptr());
        if file.is_null() {
            return;
        }
        let mut buffer = [0u8; port::PF_HEADER_SIZE];
        if fread(buffer.as_mut_ptr().cast::<c_void>(), port::PF_HEADER_SIZE, 1, file) != 1 {
            fclose(file);
            return;
        }
        fclose(file);
        file_rename_unicode(
            rec,
            buffer.as_ptr().add(port::PF_NAME_OFF).cast::<c_void>(),
            port::PF_NAME_SIZE as c_int,
            0,
            c"pf".as_ptr(),
            0,
        );
    }
}

/// `header_check_pf` (`src/file_pf.c:103`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 84 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_pf_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(port::PF_HEADER_SIZE))
    };
    let Some(calc) = port::pf_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"pf".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
        std::ptr::write_unaligned(
            base.add(REC_FILE_RENAME) as *mut FileRenameFn,
            file_rename_pf_impl,
        );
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

/// `register_header_check_pf` (`src/file_pf.c:120`).
pub unsafe extern "C" fn register_header_check_pf_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            1,
            port::PF_HEADER.as_ptr().cast::<c_void>(),
            port::PF_HEADER.len() as c_uint,
            header_check_pf_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_pf_impl, register_header_check_pf_impl,
    file_hint_pf, rust_anything_file_hint_pf_obj,
    rust_anything_header_check_pf, rust_anything_register_header_check_pf,
    c"pf", c"Windows prefetch file", port::HINT_PF
);

/// Getter harness de `file_rename_pf`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_rename_pf() -> FileRenameFn {
    file_rename_pf_impl
}
