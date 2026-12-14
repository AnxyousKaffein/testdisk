//! C ABI de `src/file_d2s.c`, `src/file_dad.c`, `src/file_dbf.c` y
//! `src/file_dbn.c`, escrita a mano (mismo patron que `batch8-rs`:
//! el bridge dejo las unidades keep-in-C por ownership del callback
//! `header_check` y de `file_recovery_t`). Todo el `unsafe` vive en
//! este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `d2s`: valida size antes del reset; fija calc + Size +
//!   `file_rename_d2s` propio (transliterado con fopen/fread).
//! - `dad`: valida size + guarda de continuacion (header_ignored);
//!   fija min y si blocksize>=16 su `data_check_dad` (bucle DHAV
//!   transliterado) + `file_check_size_max` compartido.
//! - `dbf`: valida fecha/ceros antes del reset.
//! - `dbn`: busca [HEADER] en 512B antes del reset.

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
    fn file_check_size_max(rec: *mut FileRecovery);
    fn header_ignored(rec_new: *const FileRecovery);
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
const REC_FILE_STAT: usize = 2088;
const REC_FILE_SIZE: usize = 2112;
const REC_EXTENSION: usize = 2120;
const REC_MIN_FILESIZE: usize = 2128;
const REC_CALC: usize = 2160;
const REC_DATA_CHECK: usize = 2168;
const REC_FILE_CHECK: usize = 2176;
const REC_FILE_RENAME: usize = 2184;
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
// d2s (+ file_rename_d2s transliterado)
// ---------------------------------------------------------------------------

/// `file_rename_d2s` (`src/file_d2s.c:56`): abre el fichero, lee 512B
/// y llama a `file_rename(rec, buf, n, 0x14, NULL, 1)`.
///
/// # Safety (C ABI)
/// `rec` valido con `filename` C-string, como en C.
pub unsafe extern "C" fn file_rename_d2s_impl(rec: *mut FileRecovery) {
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
        file_rename(
            rec,
            buffer.as_ptr().cast::<c_void>(),
            n as c_int,
            0x14,
            std::ptr::null(),
            1,
        );
    }
}

/// `header_check_d2s` (`src/file_d2s.c:70`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 20 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_d2s_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= sizeof(d2s_header)=20).
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(20))
    };
    let Some(size) = port::d2s_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"d2s".as_ptr());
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
        std::ptr::write_unaligned(
            base.add(REC_FILE_RENAME) as *mut FileRenameFn,
            file_rename_d2s_impl,
        );
    }
    1
}

/// `register_header_check_d2s` (`src/file_d2s.c:84`).
pub unsafe extern "C" fn register_header_check_d2s_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::D2S_HEADER.as_ptr().cast::<c_void>(),
            port::D2S_HEADER.len() as c_uint,
            header_check_d2s_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_d2s_impl, register_header_check_d2s_impl,
    file_hint_d2s, rust_anything_file_hint_d2s_obj,
    rust_anything_header_check_d2s, rust_anything_register_header_check_d2s,
    c"d2s", c"Diablo II", port::HINT_D2S
);

/// Getter harness de `file_rename_d2s`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_rename_d2s() -> FileRenameFn {
    file_rename_d2s_impl
}

// ---------------------------------------------------------------------------
// dad (+ data_check_dad transliterado)
// ---------------------------------------------------------------------------

/// `data_check_dad` (`src/file_dad.c:64`): bucle de bloques DHAV.
///
/// # Safety (C ABI)
/// `rec` valido con `calculated_file_size`/`file_size` coherentes y
/// `buffer` legible con `buffer_size` bytes, como en C.
pub unsafe extern "C" fn data_check_dad_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    let base = rec as *mut u8;
    // SAFETY: contrato C; offsets medidos en `file_recovery_t`.
    unsafe {
        let buf = std::slice::from_raw_parts(buffer, buffer_size as usize);
        let mut calc = (base.add(REC_CALC) as *const u64).read_unaligned();
        let file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let half = buffer_size as u64 / 2;
        while calc + half >= file_size && calc + 16 < file_size + half {
            let i = (calc + half - file_size) as usize;
            if i + 16 > buf.len() {
                break;
            }
            let magic = u32::from_le_bytes([buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]);
            let size = u32::from_le_bytes([
                buf[i + 12], buf[i + 13], buf[i + 14], buf[i + 15],
            ]);
            if magic != port::DAD_BLOCK_MAGIC || size < 16 {
                std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                return port::DC_STOP;
            }
            calc += u64::from(size);
            // Como en caf/clip: el C escribe calc en memoria cada vuelta.
            std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
    }
    port::DC_CONTINUE
}

/// Direccion del propio `file_hint_dad` segun la feature (para la
/// guarda de continuacion del check dad).
#[cfg(feature = "shadow")]
fn dad_hint_addr() -> *const u8 {
    std::ptr::addr_of!(rust_anything_file_hint_dad_obj) as *const u8
}
#[cfg(not(feature = "shadow"))]
fn dad_hint_addr() -> *const u8 {
    std::ptr::addr_of!(file_hint_dad) as *const u8
}

/// `header_check_dad` (`src/file_dad.c:88`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 16 bytes legibles, `file_recovery` valido
/// (SU `file_stat`/`file_check`/`calculated_file_size`/`file_size`
/// se leen) y `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_dad_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= 16); sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(16))
    };
    let Some(size) = port::dad_accept(slice) else {
        return 0;
    };
    // Guarda de continuacion (como el C): mismo formato + calc==file_size.
    // SAFETY: `file_recovery` valido segun contrato.
    unsafe {
        let base_old = file_recovery as *const u8;
        let fstat = (base_old.add(REC_FILE_STAT) as *const *const u8).read_unaligned();
        let fcheck = (base_old.add(REC_FILE_CHECK) as *const usize).read_unaligned();
        if !fstat.is_null() && fcheck != 0 {
            let hint = (fstat.add(FSTAT_HINT) as *const *const u8).read_unaligned();
            let my_hint = dad_hint_addr();
            let calc_old = (base_old.add(REC_CALC) as *const u64).read_unaligned();
            let fsize_old = (base_old.add(REC_FILE_SIZE) as *const u64).read_unaligned();
            if hint == my_hint && calc_old == fsize_old {
                header_ignored(file_recovery_new);
                return 0;
            }
        }
    }
    // SAFETY: contrato C. `blocksize` se lee tras el reset (el reset
    // no lo escribe; vale el del llamante, como en C).
    unsafe {
        reset_and_ext(file_recovery_new, c"dad".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, size);
        let blocksize = (base.add(REC_BLOCKSIZE) as *const c_uint).read_unaligned();
        if blocksize >= 16 {
            std::ptr::write_unaligned(
                base.add(REC_DATA_CHECK) as *mut DataCheckFn,
                data_check_dad_impl,
            );
            std::ptr::write_unaligned(
                base.add(REC_FILE_CHECK) as *mut FileCheckFn,
                file_check_size_max,
            );
        }
    }
    1
}

/// `register_header_check_dad` (`src/file_dad.c:112`): firma `"DHAV"`.
pub unsafe extern "C" fn register_header_check_dad_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            c"DHAV".as_ptr().cast::<c_void>(),
            4,
            header_check_dad_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_dad_impl, register_header_check_dad_impl,
    file_hint_dad, rust_anything_file_hint_dad_obj,
    rust_anything_header_check_dad, rust_anything_register_header_check_dad,
    c"dad", c"Micae DVR", port::HINT_DAD
);

/// Getter harness de `data_check_dad`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_dad() -> DataCheckFn {
    data_check_dad_impl
}

// ---------------------------------------------------------------------------
// dbf
// ---------------------------------------------------------------------------

/// `header_check_dbf` (`src/file_dbf.c:52`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 32 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_dbf_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= 32); sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(32))
    };
    if !port::dbf_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"dbf".as_ptr()) };
    1
}

/// `register_header_check_dbf` (`src/file_dbf.c:66`): firma de 1B.
pub unsafe extern "C" fn register_header_check_dbf_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::HINT_DBF.signature.as_ptr().cast::<c_void>(),
            1,
            header_check_dbf_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_dbf_impl, register_header_check_dbf_impl,
    file_hint_dbf, rust_anything_file_hint_dbf_obj,
    rust_anything_header_check_dbf, rust_anything_register_header_check_dbf,
    c"dbf", c"DBase 3, prone to false positive", port::HINT_DBF
);

// ---------------------------------------------------------------------------
// dbn
// ---------------------------------------------------------------------------

/// `header_check_dbn` (`src/file_dbn.c:52`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 512 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_dbn_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= 512); sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(512))
    };
    if !port::dbn_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"dbn".as_ptr()) };
    1
}

/// `register_header_check_dbn` (`src/file_dbn.c:63`).
pub unsafe extern "C" fn register_header_check_dbn_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            c"File created on ".as_ptr().cast::<c_void>(),
            16,
            header_check_dbn_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_dbn_impl, register_header_check_dbn_impl,
    file_hint_dbn, rust_anything_file_hint_dbn_obj,
    rust_anything_header_check_dbn, rust_anything_register_header_check_dbn,
    c"dbn", c"DriftBox", port::HINT_DBN
);
