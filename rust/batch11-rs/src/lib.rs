//! C ABI de `src/file_dir.c`, `src/file_dmp.c`,
//! `src/file_dovecot.c` y `src/file_dpx.c`, escrita a mano (mismo
//! patron que `batch10-rs`: el bridge dejo las unidades keep-in-C por
//! ownership del callback `header_check` y de `file_recovery_t`).
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma(s)
//! exacta(s), y checks fieles:
//! - `dir`: valida directorio FAT antes del reset; fija
//!   data/file/rename propios + `time` via `date_dos2unix` externa.
//! - `dmp`: valida digito en buffer[11] antes del reset.
//! - `dovecot`: rechaza si ya viene de su data_check; fija min y el
//!   doble data_check con transicion (transliterados).
//! - `dpx`: valida version/tamano antes del reset; fija calc +
//!   Size + time via `get_time_from_YYYY_MM_DD_HH_MM_SS` externa.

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
    fn date_dos2unix(f_time: u16, f_date: u16) -> i64;
    fn get_time_from_YYYY_MM_DD_HH_MM_SS(date_asc: *const u8) -> i64;
    fn file_rename(
        rec: *mut FileRecovery,
        buffer: *const c_void,
        buffer_size: c_int,
        offset: c_int,
        new_ext: *const c_char,
        force_ext: c_int,
    ) -> c_int;
    fn fopen(pathname: *const c_char, mode: *const c_char) -> *mut c_void;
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
const REC_TIME: usize = 2104;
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

// ---------------------------------------------------------------------------
// dir (+ data_check_fatdir y file_rename_fatdir transliterados)
// ---------------------------------------------------------------------------

/// `data_check_fatdir` (`src/file_dir.c:87`): calc=buffer_size/2, STOP.
///
/// # Safety (C ABI)
/// `rec` valido; `buffer_size` es el del llamante, como en C.
pub unsafe extern "C" fn data_check_fatdir_impl(
    _buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        std::ptr::write_unaligned(
            (rec as *mut u8).add(REC_CALC) as *mut u64,
            u64::from(buffer_size / 2),
        );
    }
    port::DC_STOP
}

/// `file_rename_fatdir` (`src/file_dir.c:56`): lee 512B, cluster+"cluster_%u".
///
/// # Safety (C ABI)
/// `rec` valido con `filename` C-string, como en C.
pub unsafe extern "C" fn file_rename_fatdir_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C; filename es char[2048] en offset 0.
    unsafe {
        let filename = (rec as *const u8).add(REC_FILENAME) as *const c_char;
        let file = fopen(filename, c"rb".as_ptr());
        if file.is_null() {
            return;
        }
        let mut buffer = [0u8; 512];
        let n = fread(buffer.as_mut_ptr().cast::<c_void>(), 1, 512, file);
        fclose(file);
        if n < 32 {
            return;
        }
        let cluster = port::fat_cluster(&buffer).unwrap_or(0);
        let name = format!("cluster_{cluster}");
        file_rename(
            rec,
            name.as_ptr().cast::<c_void>(),
            name.len() as c_int,
            0,
            std::ptr::null(),
            1,
        );
    }
}

/// `header_check_dir` (`src/file_dir.c:101`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 64 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_dir_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si no es directorio FAT.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(64))
    };
    if !port::is_fat_directory(slice) {
        return 0;
    }
    // SAFETY: contrato C. time/date le16 en 0x16/0x18 (starts).
    unsafe {
        reset_and_ext(file_recovery_new, c"fat".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(
            base.add(REC_DATA_CHECK) as *mut DataCheckFn,
            data_check_fatdir_impl,
        );
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_size,
        );
        std::ptr::write_unaligned(
            base.add(REC_FILE_RENAME) as *mut FileRenameFn,
            file_rename_fatdir_impl,
        );
        let t = u16::from_le_bytes([slice[0x16], slice[0x17]]);
        let d = u16::from_le_bytes([slice[0x18], slice[0x19]]);
        let time = date_dos2unix(t, d);
        std::ptr::write_unaligned(base.add(REC_TIME) as *mut i64, time);
    }
    1
}

/// `register_header_check_dir` (`src/file_dir.c:116`).
pub unsafe extern "C" fn register_header_check_dir_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            c".          ".as_ptr().cast::<c_void>(),
            11,
            header_check_dir_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_dir_impl, register_header_check_dir_impl,
    file_hint_dir, rust_anything_file_hint_dir_obj,
    rust_anything_header_check_dir, rust_anything_register_header_check_dir,
    c"fat", c"FAT subdirectory", port::HINT_DIR
);

/// Getter harness de `data_check_fatdir`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_fatdir() -> DataCheckFn {
    data_check_fatdir_impl
}

/// Getter harness de `file_rename_fatdir`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_rename_fatdir() -> FileRenameFn {
    file_rename_fatdir_impl
}

// ---------------------------------------------------------------------------
// dmp
// ---------------------------------------------------------------------------

/// `header_check_dmp` (`src/file_dmp.c:53`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 12 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_dmp_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= 12); sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(12))
    };
    if !port::dmp_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"dmp".as_ptr()) };
    1
}

/// `register_header_check_dmp` (`src/file_dmp.c:63`).
pub unsafe extern "C" fn register_header_check_dmp_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::DMP_HEADER.as_ptr().cast::<c_void>(),
            port::DMP_HEADER.len() as c_uint,
            header_check_dmp_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_dmp_impl, register_header_check_dmp_impl,
    file_hint_dmp, rust_anything_file_hint_dmp_obj,
    rust_anything_header_check_dmp, rust_anything_register_header_check_dmp,
    c"dmp", c"Oracle Dump (export)", port::HINT_DMP
);

// ---------------------------------------------------------------------------
// dovecot (+ data_check_dovecot / dovecot2 transliterados)
// ---------------------------------------------------------------------------

/// `data_check_dovecot2` (`src/file_dovecot.c:54`).
///
/// # Safety (C ABI)
/// `rec` valido con calc/file_size coherentes y `buffer` legible.
pub unsafe extern "C" fn data_check_dovecot2_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    let base = rec as *mut u8;
    // SAFETY: contrato C; offsets medidos en `file_recovery_t`.
    unsafe {
        let buf = std::slice::from_raw_parts(buffer, buffer_size as usize);
        let calc = (base.add(REC_CALC) as *const u64).read_unaligned();
        let file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let half = u64::from(buffer_size / 2);
        if calc + half >= file_size && calc + 2 <= file_size + half {
            let i = (calc + half - file_size) as usize;
            if buf.get(i) == Some(&0) && buf.get(i + 1) == Some(&0) {
                return port::DC_ERROR;
            }
            std::ptr::write_unaligned(
                base.add(REC_DATA_CHECK) as *mut usize,
                std::ptr::null::<u8>() as usize,
            );
        }
    }
    port::DC_CONTINUE
}

/// `data_check_dovecot` (`src/file_dovecot.c:79`) con transicion.
///
/// # Safety (C ABI)
/// Igual que `data_check_dovecot2_impl`.
pub unsafe extern "C" fn data_check_dovecot_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    let base = rec as *mut u8;
    // SAFETY: contrato C.
    unsafe {
        let buf = std::slice::from_raw_parts(buffer, buffer_size as usize);
        let mut calc = (base.add(REC_CALC) as *const u64).read_unaligned();
        let half = u64::from(buffer_size / 2);
        let mut i = half as usize;
        while (i as u64) < u64::from(buffer_size) && calc + i as u64 <= port::DOVECOT_LIMIT {
            if buf[i] != 0 {
                std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                return port::DC_ERROR;
            }
            i += 1;
        }
        if calc + half < port::DOVECOT_LIMIT {
            calc += half;
            std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
            return port::DC_CONTINUE;
        }
        calc = port::DOVECOT_LIMIT;
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
        std::ptr::write_unaligned(
            base.add(REC_DATA_CHECK) as *mut DataCheckFn,
            data_check_dovecot2_impl,
        );
        return data_check_dovecot2_impl(buffer, buffer_size, rec);
    }
}

/// `header_check_dovecot` (`src/file_dovecot.c:108`).
///
/// # Safety (C ABI)
/// `file_recovery` valido (su `data_check` se lee) y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_dovecot_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; comparar identidad de funcion como el C.
    unsafe {
        let dc = (file_recovery as *const u8).add(REC_DATA_CHECK) as *const DataCheckFn;
        if dc.read_unaligned() == data_check_dovecot_impl {
            return 0;
        }
        reset_and_ext(file_recovery_new, c"dovecot".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(
            base.add(REC_DATA_CHECK) as *mut DataCheckFn,
            data_check_dovecot_impl,
        );
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, port::DOVECOT_LIMIT);
    }
    1
}

/// `register_header_check_dovecot` (`src/file_dovecot.c:120`).
pub unsafe extern "C" fn register_header_check_dovecot_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::DOVECOT_HEADER.as_ptr().cast::<c_void>(),
            port::DOVECOT_HEADER.len() as c_uint,
            header_check_dovecot_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_dovecot_impl, register_header_check_dovecot_impl,
    file_hint_dovecot, rust_anything_file_hint_dovecot_obj,
    rust_anything_header_check_dovecot, rust_anything_register_header_check_dovecot,
    c"dovecot", c"dovecot encrypted files", port::HINT_DOVECOT
);

/// Getter harness de `data_check_dovecot`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_dovecot() -> DataCheckFn {
    data_check_dovecot_impl
}

/// Getter harness de `data_check_dovecot2`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_dovecot2() -> DataCheckFn {
    data_check_dovecot2_impl
}

// ---------------------------------------------------------------------------
// dpx
// ---------------------------------------------------------------------------

/// `header_check_dpx` (`src/file_dpx.c:77`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 768 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_dpx_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= sizeof(header_dpx)=768).
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(768))
    };
    let Some(size) = port::dpx_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"dpx".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, size);
        std::ptr::write_unaligned(
            base.add(REC_DATA_CHECK) as *mut DataCheckFn,
            data_check_size,
        );
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_size,
        );
        let t = get_time_from_YYYY_MM_DD_HH_MM_SS(buffer.add(port::DPX_CREATE_TIME_OFF));
        std::ptr::write_unaligned(base.add(REC_TIME) as *mut i64, t);
    }
    1
}

/// `register_header_check_dpx` (`src/file_dpx.c:98`): SDPX + XPDS.
pub unsafe extern "C" fn register_header_check_dpx_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C (en este build, XPDS siempre: sin FRAMAC).
    unsafe {
        register_header_check(
            0,
            c"SDPX".as_ptr().cast::<c_void>(),
            4,
            header_check_dpx_impl,
            file_stat,
        );
        register_header_check(
            0,
            c"XPDS".as_ptr().cast::<c_void>(),
            4,
            header_check_dpx_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_dpx_impl, register_header_check_dpx_impl,
    file_hint_dpx, rust_anything_file_hint_dpx_obj,
    rust_anything_header_check_dpx, rust_anything_register_header_check_dpx,
    c"dpx", c"Cineon image file/SMTPE DPX", port::HINT_DPX
);
