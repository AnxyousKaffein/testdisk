//! C ABI de `src/file_xcf.c`, `src/file_xfi.c`, `src/file_xfs.c`
//! y `src/file_xm.c`, escrita a mano (mismo patron que
//! `batch68-rs`: el bridge dejo las unidades keep-in-C por
//! ownership del callback `header_check` y de `file_recovery_t`).
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `xcf`: validacion completa; TRES firmas; sin Size.
//! - `xfi`: simple; firma en offset 0x10.
//! - `xfs`: TRES checks (sb calc+Size; save/inode con
//!   data_check_stopasap y safe_header_only>0 rechaza).
//! - `xm`: sin chequeo previo; min=365; file_check propio
//!   con parse_patterns/parse_instruments transliterados.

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

/// `DC_STOP` (`src/filegen.h:45`).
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
    fn data_check_size(buffer: *const u8, buffer_size: c_uint, rec: *mut FileRecovery) -> c_int;
    fn file_check_size(rec: *mut FileRecovery);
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
const REC_MIN_FILESIZE: usize = 2128;
const REC_OFFSET_ERROR: usize = 2144;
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
// xcf (tres firmas)
// ---------------------------------------------------------------------------

/// `header_check_xcf` (`src/file_xcf.c:65`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 26 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_xcf_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(port::XCF_HEADER_SIZE))
    };
    if !port::xcf_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"xcf".as_ptr()) };
    1
}

/// `register_header_check_xcf` (`src/file_xcf.c:81`): 3 firmas.
pub unsafe extern "C" fn register_header_check_xcf_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            b"gimp xcf file".as_ptr().cast::<c_void>(),
            13,
            header_check_xcf_impl,
            file_stat,
        );
        register_header_check(
            0,
            b"gimp xcf v00".as_ptr().cast::<c_void>(),
            12,
            header_check_xcf_impl,
            file_stat,
        );
        register_header_check(
            0,
            b"gimp xcf v01".as_ptr().cast::<c_void>(),
            12,
            header_check_xcf_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_xcf_impl, register_header_check_xcf_impl,
    file_hint_xcf, rust_anything_file_hint_xcf_obj,
    rust_anything_header_check_xcf, rust_anything_register_header_check_xcf,
    c"xcf", c"Gimp XCF File", port::HINT_XCF
);

// ---------------------------------------------------------------------------
// xfi (simple, firma en 0x10)
// ---------------------------------------------------------------------------

/// `header_check_xfi` (`src/file_xfi.c:52`): simple.
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_xfi_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"xfi".as_ptr()) };
    1
}

/// `register_header_check_xfi` (`src/file_xfi.c:61`).
pub unsafe extern "C" fn register_header_check_xfi_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0x10,
            port::XFI_HEADER.as_ptr().cast::<c_void>(),
            port::XFI_HEADER.len() as c_uint,
            header_check_xfi_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_xfi_impl, register_header_check_xfi_impl,
    file_hint_xfi, rust_anything_file_hint_xfi_obj,
    rust_anything_header_check_xfi, rust_anything_register_header_check_xfi,
    c"xfi", c"XFI Electronic Fuel Injection Systems", port::HINT_XFI
);

// ---------------------------------------------------------------------------
// xfs (tres checks + data_check_stopasap)
// ---------------------------------------------------------------------------

/// `data_check_stopasap` (`src/file_xfs.c:78`): siempre STOP.
///
/// # Safety (C ABI)
/// Firma de `data_check`; argumentos ignorados.
pub unsafe extern "C" fn data_check_stopasap_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _rec: *mut FileRecovery,
) -> c_int {
    DC_STOP
}

/// `header_check_xfs_sb` (`src/file_xfs.c:55`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 204 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_xfs_sb_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(port::XFS_SB_SIZE))
    };
    let Some(calc) = port::xfs_sb_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"xfs".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
        std::ptr::write_unaligned(base.add(REC_DATA_CHECK) as *mut DataCheckFn, data_check_size);
        std::ptr::write_unaligned(base.add(REC_FILE_CHECK) as *mut FileCheckFn, file_check_size);
    }
    1
}

/// `header_save_xfs` (`src/file_xfs.c:89`).
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_save_xfs_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    if safe_header_only > 0 {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"xfs".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(
            base.add(REC_DATA_CHECK) as *mut DataCheckFn,
            data_check_stopasap_impl,
        );
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, 512);
    }
    1
}

/// `header_check_xfs_inode` (`src/file_xfs.c:148`).
///
/// # Safety (C ABI)
/// `buffer` legible (core inode) y `file_recovery_new` valido.
pub unsafe extern "C" fn header_check_xfs_inode_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    if safe_header_only > 0 {
        return 0;
    }
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    if !port::xfs_inode_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"xfs".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_DATA_CHECK) as *mut DataCheckFn,
            data_check_stopasap_impl,
        );
    }
    1
}

/// `register_header_check_xfs` (`src/file_xfs.c:163`): 7 firmas.
pub unsafe extern "C" fn register_header_check_xfs_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            b"XFSB".as_ptr().cast::<c_void>(),
            4,
            header_check_xfs_sb_impl,
            file_stat,
        );
        for sig in &port::XFS_SAVE_SIGS {
            register_header_check(
                0,
                sig.as_ptr().cast::<c_void>(),
                8,
                header_save_xfs_impl,
                file_stat,
            );
        }
        register_header_check(
            0,
            b"IN".as_ptr().cast::<c_void>(),
            2,
            header_check_xfs_inode_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_xfs_sb_impl, register_header_check_xfs_impl,
    file_hint_xfs, rust_anything_file_hint_xfs_obj,
    rust_anything_header_check_xfs_sb, rust_anything_register_header_check_xfs,
    c"xfs", c"xfs structure", port::HINT_XFS
);

/// Getter harness de `header_save_xfs`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_save_xfs() -> HeaderCheckFn {
    header_save_xfs_impl
}

/// Getter harness de `header_check_xfs_inode`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_xfs_inode() -> HeaderCheckFn {
    header_check_xfs_inode_impl
}

// ---------------------------------------------------------------------------
// xm (+ file_check_xm transliterado con fseek/fread libc)
// ---------------------------------------------------------------------------

unsafe fn read_u32le(handle: *mut c_void) -> Option<u32> {
    // SAFETY: contrato C (handle FILE* valido).
    unsafe {
        let mut b = [0u8; 4];
        if libc_fread(b.as_mut_ptr().cast::<c_void>(), 4, 1, handle) != 1 {
            return None;
        }
        Some(u32::from_le_bytes(b))
    }
}
unsafe fn read_u16le(handle: *mut c_void) -> Option<u16> {
    // SAFETY: contrato C.
    unsafe {
        let mut b = [0u8; 2];
        if libc_fread(b.as_mut_ptr().cast::<c_void>(), 2, 1, handle) != 1 {
            return None;
        }
        Some(u16::from_le_bytes(b))
    }
}

/// `parse_patterns` (`src/file_xm.c:63`): -1 en error, 0 ok.
///
/// # Safety (C ABI)
/// `handle` FILE* valido y `base` rec valido.
unsafe fn parse_patterns_impl(handle: *mut c_void, base: *mut u8, mut patterns: u16) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        while patterns != 0 {
            patterns -= 1;
            let Some(header_size) = read_u32le(handle) else {
                return -1;
            };
            if header_size != 9 {
                return -1;
            }
            if libc_fseek(handle, 3, 1) == -1 {
                return -1;
            }
            let Some(data_size) = read_u16le(handle) else {
                return -1;
            };
            if libc_fseek(handle, data_size as std::ffi::c_long, 1) == -1 {
                return -1;
            }
            let mut fs = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
            fs += u64::from(header_size) + u64::from(data_size);
            std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, fs);
            if fs > port::PHOTOREC_MAX_FILE_SIZE {
                return -1;
            }
        }
    }
    0
}

/// `parse_instruments` (`src/file_xm.c:122`).
///
/// # Safety (C ABI)
/// `handle` FILE* valido y `base` rec valido.
unsafe fn parse_instruments_impl(handle: *mut c_void, base: *mut u8, mut instrs: u16) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        while instrs != 0 {
            instrs -= 1;
            let Some(mut size) = read_u32le(handle) else {
                return -1;
            };
            if size < 29 {
                return -1;
            }
            if libc_fseek(handle, 23, 1) == -1 {
                return -1;
            }
            let Some(mut samples) = read_u16le(handle) else {
                return -1;
            };
            let mut fs = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
            fs += u64::from(size);
            std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, fs);
            if fs > port::PHOTOREC_MAX_FILE_SIZE {
                return -1;
            }
            if samples > 0 {
                if size != 263 {
                    return -1;
                }
                if libc_fseek(handle, 234, 1) == -1 {
                    return -1;
                }
                while samples != 0 {
                    samples -= 1;
                    let Some(s) = read_u32le(handle) else {
                        return -1;
                    };
                    size = s;
                    if libc_fseek(handle, 36 + size as std::ffi::c_long, 1) == -1 {
                        return -1;
                    }
                    let mut fs2 = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
                    fs2 += 40 + u64::from(size);
                    std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, fs2);
                    if fs2 > port::PHOTOREC_MAX_FILE_SIZE {
                        return -1;
                    }
                }
            } else if libc_fseek(handle, (size - 29) as std::ffi::c_long, 1) == -1 {
                return -1;
            }
        }
    }
    0
}

/// `file_check_xm` (`src/file_xm.c:227`).
///
/// # Safety (C ABI)
/// `rec` valido con `handle` FILE* abierto posicionable.
pub unsafe extern "C" fn file_check_xm_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, 0);
        std::ptr::write_unaligned(base.add(REC_OFFSET_ERROR) as *mut u64, 0);
        let handle = (base.add(REC_HANDLE) as *const *mut c_void).read_unaligned();
        if handle.is_null() {
            return;
        }
        if libc_fseek(handle, 70, 0) == -1 {
            return;
        }
        let Some(hdr) = read_u32le(handle) else {
            return;
        };
        let instrs = (hdr & 0xffff) as u16;
        let patterns = (hdr >> 16) as u16;
        if libc_fseek(handle, 262, 1) == -1 {
            return;
        }
        std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, 336);
        if parse_patterns_impl(handle, base, patterns) < 0
            || parse_instruments_impl(handle, base, instrs) < 0
        {
            let fs = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
            std::ptr::write_unaligned(base.add(REC_OFFSET_ERROR) as *mut u64, fs);
            std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, 0);
        }
    }
}

/// `header_check_xm` (`src/file_xm.c:275`): sin chequeo previo.
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_xm_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"xm".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, port::XM_MIN);
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_xm_impl,
        );
    }
    1
}

/// `register_header_check_xm` (`src/file_xm.c:286`).
pub unsafe extern "C" fn register_header_check_xm_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::XM_HEADER.as_ptr().cast::<c_void>(),
            port::XM_HEADER.len() as c_uint,
            header_check_xm_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_xm_impl, register_header_check_xm_impl,
    file_hint_xm, rust_anything_file_hint_xm_obj,
    rust_anything_header_check_xm, rust_anything_register_header_check_xm,
    c"xm", c"FastTrackerII Extended Module", port::HINT_XM
);

/// Getter harness de `file_check_xm`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_xm() -> FileCheckFn {
    file_check_xm_impl
}
