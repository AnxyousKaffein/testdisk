//! C ABI de `src/file_tib.c` y `src/file_tiff.c`, escrita a mano
//! (mismo patron que `batch72-rs`: el bridge dejo las unidades
//! keep-in-C por ownership del callback `header_check` y de
//! `file_recovery_t`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `tib`: DOS checks; tib2 con data/file_check propios si
//!   blocksize>=512 (sectores de 512B, footer de 7B).
//! - `tiff`: hint SIN registro en build normal (los checks
//!   `header_check_tiff_le/be` viven en los ficheros grandes
//!   diferidos); se exportan `tiff_type2size`,
//!   `find_tag_from_tiff_header` y `get_date_from_tiff_header`
//!   transliterados (con `get_time_from_...` externa).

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
    fn get_time_from_YYYY_MM_DD_HH_MM_SS(date_asc: *const u8) -> i64;
    #[link_name = "fseek"]
    fn libc_fseek(stream: *mut c_void, offset: std::ffi::c_long, whence: c_int) -> c_int;
    #[link_name = "fread"]
    fn libc_fread(ptr: *mut c_void, size: usize, nmemb: usize, stream: *mut c_void) -> usize;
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
const REC_FILE_SIZE: usize = 2112;
const REC_EXTENSION: usize = 2120;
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
// tib (+ data_check_tib2 / file_check_tib2 transliterados)
// ---------------------------------------------------------------------------

/// `data_check_tib2` (`src/file_tib.c:58`).
///
/// # Safety (C ABI)
/// `buffer` legible con `buffer_size` bytes y `rec` valido.
pub unsafe extern "C" fn data_check_tib2_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        let mut calc = (base.add(REC_CALC) as *const u64).read_unaligned();
        let file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let half = u64::from(buffer_size / 2);
        let slice = std::slice::from_raw_parts(buffer, buffer_size as usize);
        while let Some((new_calc, found)) = port::tib2_step(slice, calc, file_size, half) {
            calc = new_calc;
            std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
            if found {
                return DC_STOP;
            }
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
    }
    DC_CONTINUE
}

/// `file_check_tib2` (`src/file_tib.c:85`): recorta ceros finales
/// por sectores de 512B desde calc-512.
///
/// # Safety (C ABI)
/// `rec` valido con `handle` FILE* abierto posicionable.
pub unsafe extern "C" fn file_check_tib2_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        let calc = (base.add(REC_CALC) as *const u64).read_unaligned();
        if calc < 512 {
            std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, 0);
            return;
        }
        let mut file_size = calc - 512;
        std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, calc);
        let handle = (base.add(REC_HANDLE) as *const *mut c_void).read_unaligned();
        if handle.is_null() {
            std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, 0);
            return;
        }
        let mut buffer = [0u8; 512];
        if libc_fseek(handle, file_size as std::ffi::c_long, 0) != 0
            || libc_fread(buffer.as_mut_ptr().cast::<c_void>(), 1, 512, handle) != 512
        {
            std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, 0);
            return;
        }
        if buffer[512 - port::TIB2_FOOTER.len()..] == port::TIB2_FOOTER[..] {
            return;
        }
        while file_size > 0 {
            if libc_fseek(handle, file_size as std::ffi::c_long, 0) != 0
                || libc_fread(buffer.as_mut_ptr().cast::<c_void>(), 1, 512, handle) != 512
            {
                std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, 0);
                return;
            }
            if buffer.iter().any(|&b| b != 0) {
                std::ptr::write_unaligned(
                    base.add(REC_FILE_SIZE) as *mut u64,
                    file_size + 512,
                );
                return;
            }
            file_size -= 512;
        }
    }
}

/// `header_check_tib` (`src/file_tib.c:147`): simple.
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_tib_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"tib".as_ptr()) };
    1
}

/// `header_check_tib2` (`src/file_tib.c:161`).
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_tib2_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"tib".as_ptr());
        let base = file_recovery_new as *mut u8;
        let blocksize = (base.add(REC_BLOCKSIZE) as *const c_uint).read_unaligned();
        if blocksize >= 512 {
            std::ptr::write_unaligned(
                base.add(REC_FILE_CHECK) as *mut FileCheckFn,
                file_check_tib2_impl,
            );
            std::ptr::write_unaligned(
                base.add(REC_DATA_CHECK) as *mut DataCheckFn,
                data_check_tib2_impl,
            );
        }
    }
    1
}

/// `register_header_check_tib` (`src/file_tib.c:172`): 2 firmas.
pub unsafe extern "C" fn register_header_check_tib_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::TIB_HEADER.as_ptr().cast::<c_void>(),
            port::TIB_HEADER.len() as c_uint,
            header_check_tib_impl,
            file_stat,
        );
        register_header_check(
            0,
            port::TIB2_HEADER.as_ptr().cast::<c_void>(),
            port::TIB2_HEADER.len() as c_uint,
            header_check_tib2_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_tib_impl, register_header_check_tib_impl,
    file_hint_tib, rust_anything_file_hint_tib_obj,
    rust_anything_header_check_tib, rust_anything_register_header_check_tib,
    c"tib", c"Acronis True Image", port::HINT_TIB
);

/// Getter harness de `header_check_tib2`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_tib2() -> HeaderCheckFn {
    header_check_tib2_impl
}

/// Getter harness de `data_check_tib2`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_tib2() -> DataCheckFn {
    data_check_tib2_impl
}

/// Getter harness de `file_check_tib2`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_tib2() -> FileCheckFn {
    file_check_tib2_impl
}

// ---------------------------------------------------------------------------
// tiff (hint sin registro en build normal; helpers compartidos)
// ---------------------------------------------------------------------------

/// `tiff_type2size` (`src/file_tiff.c:58`) exportado como el C.
#[unsafe(no_mangle)]
pub extern "C" fn tiff_type2size(ty: c_uint) -> c_uint {
    port::tiff_type2size(ty)
}

/// `find_tag_from_tiff_header` (`src/file_tiff.c:140`): escribe
/// en `*potential_error` la direccion del primer type>18 (como
/// el C) si el puntero no es nulo.
///
/// # Safety (C ABI)
/// `buffer` legible con `buffer_size` bytes;
/// `potential_error` nulo o valido para escribir un puntero.
#[unsafe(no_mangle)]
pub extern "C" fn find_tag_from_tiff_header(
    buffer: *const u8,
    buffer_size: c_uint,
    tag: c_uint,
    potential_error: *mut *const u8,
) -> c_uint {
    // SAFETY: contrato C.
    unsafe {
        let slice = std::slice::from_raw_parts(buffer, buffer_size as usize);
        let (value, err) = port::find_tag(slice, tag as u16);
        if !potential_error.is_null() {
            if let Some(off) = err {
                *potential_error = buffer.add(off);
            }
        }
        value
    }
}

/// `get_date_from_tiff_header` (`src/file_tiff.c:160`).
///
/// # Safety (C ABI)
/// `buffer` legible con `buffer_size` bytes.
#[unsafe(no_mangle)]
pub extern "C" fn get_date_from_tiff_header(buffer: *const u8, buffer_size: c_uint) -> i64 {
    // SAFETY: contrato C.
    unsafe {
        let slice = std::slice::from_raw_parts(buffer, buffer_size as usize);
        let off = port::tiff_date_offset(slice);
        if off == 0 {
            return 0;
        }
        get_time_from_YYYY_MM_DD_HH_MM_SS(buffer.add(off as usize))
    }
}

unsafe extern "C" {
    fn header_check_tiff_be(
        buffer: *const u8,
        buffer_size: c_uint,
        safe_header_only: c_uint,
        file_recovery: *const FileRecovery,
        file_recovery_new: *mut FileRecovery,
    ) -> c_int;
    fn header_check_tiff_le(
        buffer: *const u8,
        buffer_size: c_uint,
        safe_header_only: c_uint,
        file_recovery: *const FileRecovery,
        file_recovery_new: *mut FileRecovery,
    ) -> c_int;
}

/// `register_header_check_tiff` (`src/file_tiff.c:185`): en build
/// normal registra los checks le/be de los ficheros diferidos
/// (file_tiff_le/be.c), enlazados como externos aqui.
pub unsafe extern "C" fn register_header_check_tiff_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C (checks externos de file_tiff_le/be.c).
    unsafe {
        let be: [u8; 4] = [b'M', b'M', 0x00, 0x2a];
        let le: [u8; 4] = [b'I', b'I', 0x2a, 0x00];
        register_header_check(
            0,
            be.as_ptr().cast::<c_void>(),
            be.len() as c_uint,
            header_check_tiff_be,
            file_stat,
        );
        register_header_check(
            0,
            le.as_ptr().cast::<c_void>(),
            le.len() as c_uint,
            header_check_tiff_le,
            file_stat,
        );
    }
}

define_hint!(
    header_check_tib_impl, register_header_check_tiff_impl,
    file_hint_tiff, rust_anything_file_hint_tiff_obj,
    rust_anything_header_check_tiff, rust_anything_register_header_check_tiff,
    c"tif",
    c"Tag Image File Format and some raw file formats (pef/nef/dcr/sr2/cr2)",
    port::HINT_TIFF
);
