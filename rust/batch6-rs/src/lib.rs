//! C ABI de `src/file_che.c`, `src/file_chm.c`, `src/file_class.c` y
//! `src/file_clip.c`, escrita a mano (mismo patron que `batch5-rs`:
//! el bridge dejo las unidades keep-in-C por ownership del callback
//! `header_check` y de `file_recovery_t`). Todo el `unsafe` vive en
//! este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `che`: reset + `min_filesize=0x19` + `file_check=&file_check_che`
//!   (propio: re-lee el fichero con `fseeko`/`fread` como el C).
//! - `chm`: valida size>=108 antes del reset; fija calc + callbacks
//!   compartidos `data_check_size`/`file_check_size`.
//! - `class`: valida magic/version/count antes del reset.
//! - `clip`: valida size antes del reset; fija calc=0x18, min=size y
//!   su `data_check_clip` (bucle CHNK transliterado) + file_check_size.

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

// ---------------------------------------------------------------------------
// che (+ file_check_che transliterado con fseeko/fread)
// ---------------------------------------------------------------------------

/// `file_check_che` (`src/file_che.c:56`): do-while sobre el fichero.
///
/// # Safety (C ABI)
/// `rec` valido con `handle` FILE* abierto y `file_size` puesto,
/// como exige el contrato del C.
pub unsafe extern "C" fn file_check_che_impl(rec: *mut FileRecovery) {
    let base = rec as *mut u8;
    // SAFETY: contrato C; offsets medidos en `file_recovery_t`.
    unsafe {
        let handle = (base.add(REC_HANDLE) as *const *mut c_void).read_unaligned();
        let file_size_org = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, 0u64);
        let mut new_offset: u64 = port::CHE_OFFSET_INIT;
        let mut offset: u64 = 0;
        loop {
            offset = new_offset;
            let mut block = [0u8; port::CHE_BLOCK_SIZE as usize];
            if fseeko(handle, offset as i64, SEEK_SET) < 0
                || fread(
                    block.as_mut_ptr().cast::<c_void>(),
                    port::CHE_BLOCK_SIZE as usize,
                    1,
                    handle,
                ) != 1
            {
                std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, offset);
                return;
            }
            let size = u32::from_le_bytes([block[16], block[17], block[18], block[19]]) as u64;
            new_offset = offset + port::CHE_BLOCK_SIZE + size;
            if &block[..14] == port::CHE_END_NAME {
                std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, new_offset);
                return;
            }
            if !(new_offset <= file_size_org && size != 0) {
                std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, offset);
                return;
            }
        }
    }
}

/// `header_check_che` (`src/file_che.c:88`).
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado, como en C.
pub unsafe extern "C" fn header_check_che_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"che".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, port::CHE_OFFSET_INIT);
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_che_impl,
        );
    }
    1
}

/// `register_header_check_che` (`src/file_che.c:100`).
pub unsafe extern "C" fn register_header_check_che_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            c"Compucon EOS Design File".as_ptr().cast::<c_void>(),
            24,
            header_check_che_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_che_impl, register_header_check_che_impl,
    file_hint_che, rust_anything_file_hint_che_obj,
    rust_anything_header_check_che, rust_anything_register_header_check_che,
    c"che", c"Compucon EOS Design File", port::HINT_CHE
);

/// Getter harness de `file_check_che`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_che() -> FileCheckFn {
    file_check_che_impl
}

// ---------------------------------------------------------------------------
// chm
// ---------------------------------------------------------------------------

/// `header_check_chm` (`src/file_chm.c:52`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 108 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_chm_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= 108); sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(108))
    };
    let Some(size) = port::chm_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"chm".as_ptr());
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
    }
    1
}

/// `register_header_check_chm` (`src/file_chm.c:63`).
pub unsafe extern "C" fn register_header_check_chm_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::CHM_HEADER.as_ptr().cast::<c_void>(),
            port::CHM_HEADER.len() as c_uint,
            header_check_chm_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_chm_impl, register_header_check_chm_impl,
    file_hint_chm, rust_anything_file_hint_chm_obj,
    rust_anything_header_check_chm, rust_anything_register_header_check_chm,
    c"chm", c"MS Windows HtmlHelp Data", port::HINT_CHM
);

// ---------------------------------------------------------------------------
// class
// ---------------------------------------------------------------------------

/// `header_check_class` (`src/file_class.c:52`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 10 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_class_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= sizeof(class_header)=10).
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(10))
    };
    if !port::class_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"class".as_ptr()) };
    1
}

/// `register_header_check_class` (`src/file_class.c:72`).
pub unsafe extern "C" fn register_header_check_class_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::HINT_CLASS.signature.as_ptr().cast::<c_void>(),
            4,
            header_check_class_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_class_impl, register_header_check_class_impl,
    file_hint_class, rust_anything_file_hint_class_obj,
    rust_anything_header_check_class, rust_anything_register_header_check_class,
    c"class", c"Java Class", port::HINT_CLASS
);

// ---------------------------------------------------------------------------
// clip (+ data_check_clip transliterado)
// ---------------------------------------------------------------------------

/// `data_check_clip` (`src/file_clip.c:64`): bucle de chunks CHNK.
///
/// # Safety (C ABI)
/// `rec` valido con `calculated_file_size`/`file_size` coherentes y
/// `buffer` legible con `buffer_size` bytes, como en C.
pub unsafe extern "C" fn data_check_clip_impl(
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
        while calc + half >= file_size && calc + 16 <= file_size + half {
            let i = (calc + half - file_size) as usize;
            if i + 16 > buf.len() {
                break;
            }
            let length = u64::from_be_bytes([
                buf[i + 8], buf[i + 9], buf[i + 10], buf[i + 11],
                buf[i + 12], buf[i + 13], buf[i + 14], buf[i + 15],
            ]);
            if length >= 0x100000000 || &buf[i..i + 4] != b"CHNK" {
                std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                return port::DC_ERROR;
            }
            calc += 16 + length;
            // Como en caf: el C escribe calc en memoria cada vuelta.
            std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
            if length == 0 {
                return port::DC_STOP;
            }
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
    }
    port::DC_CONTINUE
}

/// `header_check_clip` (`src/file_clip.c:95`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 16 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_clip_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza (size fuera de rango).
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(16))
    };
    let Some(size) = port::clip_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"clip".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(
            base.add(REC_DATA_CHECK) as *mut DataCheckFn,
            data_check_clip_impl,
        );
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_size,
        );
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, port::CLIP_CALC_INIT);
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, size);
    }
    1
}

/// `register_header_check_clip` (`src/file_clip.c:112`).
pub unsafe extern "C" fn register_header_check_clip_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            c"CSFCHUNK".as_ptr().cast::<c_void>(),
            8,
            header_check_clip_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_clip_impl, register_header_check_clip_impl,
    file_hint_clip, rust_anything_file_hint_clip_obj,
    rust_anything_header_check_clip, rust_anything_register_header_check_clip,
    c"clip", c"Clip Studio Paint", port::HINT_CLIP
);

/// Getter harness de `data_check_clip`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_clip() -> DataCheckFn {
    data_check_clip_impl
}
