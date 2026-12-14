//! C ABI de `src/file_x3f.c`, `src/file_x3i.c`, `src/file_x4a.c`
//! (internamente ysfc100) y `src/file_xar.c`, escrita a mano
//! (mismo patron que `batch67-rs`: el bridge dejo las unidades
//! keep-in-C por ownership del callback `header_check` y de
//! `file_recovery_t`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `x3f`: rows/columns/rotation; guarda x3i con
//!   safe_header_only==0 (hint externa enlazada en el harness
//!   como hace el C con file_hint_x3i).
//! - `x3i`: simple con min=1024.
//! - `x4a`: extension dinamica; file_check propio sobre el
//!   handle (catalogos).
//! - `xar`: validacion completa; solo min.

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
    #[link_name = "fseek"]
    fn libc_fseek(stream: *mut c_void, offset: std::ffi::c_long, whence: c_int) -> c_int;
    #[link_name = "fread"]
    fn libc_fread(
        ptr: *mut c_void,
        size: usize,
        nmemb: usize,
        stream: *mut c_void,
    ) -> usize;
}

/// Hint x3i externa (como en el C): solo en shadow se enlaza la
/// del C; en build normal es el propio estatico del crate.
#[cfg(feature = "shadow")]
unsafe extern "C" {
    static file_hint_x3i: FileHint;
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
const REC_FILE_STAT: usize = 2088;
const REC_FILE_SIZE: usize = 2112;
const REC_EXTENSION: usize = 2120;
const REC_MIN_FILESIZE: usize = 2128;
const REC_FILE_CHECK: usize = 2176;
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
// x3f (con guarda x3i externa, como en el C)
// ---------------------------------------------------------------------------

/// `header_check_x3f` (`src/file_x3f.c:70`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 40 bytes legibles, `file_recovery`
/// valido (su file_stat se lee) y `file_recovery_new` valido.
pub unsafe extern "C" fn header_check_x3f_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    safe_header_only: c_uint,
    file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(port::X3F_HEADER_SIZE))
    };
    if !port::x3f_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C. Guarda: viejo x3i y !safe -> rechaza.
    unsafe {
        if !file_recovery.is_null() && safe_header_only == 0 {
            let base_old = file_recovery as *const u8;
            let fstat = (base_old.add(REC_FILE_STAT) as *const *const u8).read_unaligned();
            if !fstat.is_null() {
                let hint = (fstat.add(FSTAT_HINT) as *const *const u8).read_unaligned();
                #[cfg(feature = "shadow")]
                let x3i_addr = std::ptr::addr_of!(rust_anything_file_hint_x3i_obj) as *const u8;
                #[cfg(not(feature = "shadow"))]
                let x3i_addr = std::ptr::addr_of!(file_hint_x3i) as *const u8;
                if hint == x3i_addr {
                    return 0;
                }
            }
        }
        reset_and_ext(file_recovery_new, c"x3f".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_MIN_FILESIZE) as *mut u64,
            port::X3_MIN,
        );
    }
    1
}

/// `register_header_check_x3f` (`src/file_x3f.c:90`).
pub unsafe extern "C" fn register_header_check_x3f_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::X3F_HEADER.as_ptr().cast::<c_void>(),
            port::X3F_HEADER.len() as c_uint,
            header_check_x3f_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_x3f_impl, register_header_check_x3f_impl,
    file_hint_x3f, rust_anything_file_hint_x3f_obj,
    rust_anything_header_check_x3f, rust_anything_register_header_check_x3f,
    c"x3f", c"Sigma/Foveon X3 raw picture", port::HINT_X3F
);

// ---------------------------------------------------------------------------
// x3i (simple con min=1024)
// ---------------------------------------------------------------------------

/// `header_check_x3i` (`src/file_x3i.c:52`).
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_x3i_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"x3i".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_MIN_FILESIZE) as *mut u64,
            port::X3_MIN,
        );
    }
    1
}

/// `register_header_check_x3i` (`src/file_x3i.c:62`).
pub unsafe extern "C" fn register_header_check_x3i_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::X3I_HEADER.as_ptr().cast::<c_void>(),
            port::X3I_HEADER.len() as c_uint,
            header_check_x3i_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_x3i_impl, register_header_check_x3i_impl,
    file_hint_x3i, rust_anything_file_hint_x3i_obj,
    rust_anything_header_check_x3i, rust_anything_register_header_check_x3i,
    c"x3i", c"Sigma/Foveon X3 raw picture", port::HINT_X3I
);

// ---------------------------------------------------------------------------
// x4a (ysfc100) (+ file_check_x4a sobre el handle)
// ---------------------------------------------------------------------------

/// `file_check_x4a` (`src/file_x4a.c:60`): lee 0x200B desde 0,
/// maximo de catalogos be32@+4 desde 0x80, luego size en fs.
///
/// # Safety (C ABI)
/// `rec` valido con `handle` FILE* abierto posicionable.
pub unsafe extern "C" fn file_check_x4a_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C. El handle es FILE* de libc (como en C):
    // se usa fseek/fread de libc, no std::fs::File.
    unsafe {
        let base = rec as *mut u8;
        std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, 0);
        let handle = (base.add(REC_HANDLE) as *const *mut std::ffi::c_void).read_unaligned();
        if handle.is_null() {
            return;
        }
        let mut buffer = [0u8; 0x200];
        if libc_fseek(handle, 0, 0) != 0
            || libc_fread(buffer.as_mut_ptr().cast::<c_void>(), 0x200, 1, handle) != 1
        {
            return;
        }
        let fs = port::x4a_catalog_max(&buffer);
        let mut cat = [0u8; 8];
        if libc_fseek(handle, fs as std::ffi::c_long, 0) != 0
            || libc_fread(cat.as_mut_ptr().cast::<c_void>(), 8, 1, handle) != 1
        {
            return;
        }
        let tmp = u32::from_be_bytes([cat[4], cat[5], cat[6], cat[7]]);
        std::ptr::write_unaligned(
            base.add(REC_FILE_SIZE) as *mut u64,
            u64::from(fs) + u64::from(tmp),
        );
    }
}

/// `header_check_ysfc100` (`src/file_x4a.c:99`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 0x34 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_x4a_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(0x34)) };
    if !port::x4a_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        let ext = port::x4a_extension(slice);
        let ext_c: &[u8] = match ext {
            "x4s" => b"x4s\0",
            "x4p" => b"x4p\0",
            "x4g" => b"x4g\0",
            _ => b"x4a\0",
        };
        reset_and_ext(file_recovery_new, ext_c.as_ptr() as *const c_char);
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, port::X4A_MIN);
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_x4a_impl,
        );
    }
    1
}

/// `register_header_check_ysfc100` (`src/file_x4a.c:121`).
pub unsafe extern "C" fn register_header_check_x4a_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0x30,
            port::X4A_HEADER.as_ptr().cast::<c_void>(),
            port::X4A_HEADER.len() as c_uint,
            header_check_x4a_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_x4a_impl, register_header_check_x4a_impl,
    file_hint_x4a, rust_anything_file_hint_x4a_obj,
    rust_anything_header_check_x4a, rust_anything_register_header_check_x4a,
    c"x4a", c"Yamaha-YSFC", port::HINT_X4A
);

/// Getter harness de `file_check_x4a`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_x4a() -> FileCheckFn {
    file_check_x4a_impl
}

// ---------------------------------------------------------------------------
// xar
// ---------------------------------------------------------------------------

/// `header_check_xar` (`src/file_xar.c:67`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 32 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_xar_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(port::XAR_HEADER_SIZE))
    };
    let Some(min) = port::xar_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"xar".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_MIN_FILESIZE) as *mut u64,
            min,
        );
    }
    1
}

/// `register_header_check_xar` (`src/file_xar.c:91`).
pub unsafe extern "C" fn register_header_check_xar_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            b"xar!".as_ptr().cast::<c_void>(),
            4,
            header_check_xar_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_xar_impl, register_header_check_xar_impl,
    file_hint_xar, rust_anything_file_hint_xar_obj,
    rust_anything_header_check_xar, rust_anything_register_header_check_xar,
    c"xar", c"xar archive", port::HINT_XAR
);
