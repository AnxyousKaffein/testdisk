//! C ABI de `src/file_vmdk.c`, `src/file_wad.c`,
//! `src/file_wallet.c` y `src/file_wdp.c`, escrita a mano
//! (mismo patron que `batch63-rs`: el bridge dejo las unidades
//! keep-in-C por ownership del callback `header_check` y de
//! `file_recovery_t`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `vmdk`: dos checks (3/4); 4 firmas (COWD + 3xKDMV).
//! - `wad`: dos firmas (PWAD/IWAD); min=infotableofs.
//! - `wallet`: simple; tres firmas.
//! - `wdp`: diroff>=8; time TIFF externa;
//!   file_check = file_check_tiff_le externa (como el C).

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
    fn get_date_from_tiff_header(buffer: *const u8, buffer_size: c_uint) -> i64;
    fn file_check_tiff_le(rec: *mut FileRecovery);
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
// vmdk (3 y 4)
// ---------------------------------------------------------------------------

/// Fija extension+min tras el reset (como el C; sin DJGPP aqui).
///
/// # Safety (C ABI)
/// `rec` valido (2216 bytes).
unsafe fn vmdk_finish(rec: *mut FileRecovery, min: u64) {
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(rec, c"vmdk".as_ptr());
        std::ptr::write_unaligned((rec as *mut u8).add(REC_MIN_FILESIZE) as *mut u64, min);
    }
}

/// `header_check_vmdk3` (`src/file_vmdk.c:88`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 44 bytes legibles y `file_recovery_new`
/// valido (2216 bytes).
pub unsafe extern "C" fn header_check_vmdk3_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(port::VMDK3_SIZE))
    };
    let Some(min) = port::vmdk3_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe { vmdk_finish(file_recovery_new, min) };
    1
}

/// `header_check_vmdk4` (`src/file_vmdk.c:113`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 77 bytes legibles y `file_recovery_new`
/// valido (2216 bytes).
pub unsafe extern "C" fn header_check_vmdk4_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(port::VMDK4_SIZE))
    };
    let Some(min) = port::vmdk4_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe { vmdk_finish(file_recovery_new, min) };
    1
}

/// `register_header_check_vmdk` (`src/file_vmdk.c:136`): 4 firmas.
pub unsafe extern "C" fn register_header_check_vmdk_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::VMDK3_HEADER.as_ptr().cast::<c_void>(),
            port::VMDK3_HEADER.len() as c_uint,
            header_check_vmdk3_impl,
            file_stat,
        );
        register_header_check(
            0,
            port::VMDK4_HEADER.as_ptr().cast::<c_void>(),
            port::VMDK4_HEADER.len() as c_uint,
            header_check_vmdk4_impl,
            file_stat,
        );
        let h2: [u8; 8] = [b'K', b'D', b'M', b'V', 0x02, 0x00, 0x00, 0x00];
        let h3: [u8; 8] = [b'K', b'D', b'M', b'V', 0x03, 0x00, 0x00, 0x00];
        register_header_check(
            0,
            h2.as_ptr().cast::<c_void>(),
            h2.len() as c_uint,
            header_check_vmdk4_impl,
            file_stat,
        );
        register_header_check(
            0,
            h3.as_ptr().cast::<c_void>(),
            h3.len() as c_uint,
            header_check_vmdk4_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_vmdk4_impl, register_header_check_vmdk_impl,
    file_hint_vmdk, rust_anything_file_hint_vmdk_obj,
    rust_anything_header_check_vmdk, rust_anything_register_header_check_vmdk,
    c"vmdk", c"VMWare", port::HINT_VMDK
);

/// Getter harness de `header_check_vmdk3`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_vmdk3() -> HeaderCheckFn {
    header_check_vmdk3_impl
}

// ---------------------------------------------------------------------------
// wad
// ---------------------------------------------------------------------------

/// `header_check_wad` (`src/file_wad.c:61`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 12 bytes legibles y `file_recovery_new`
/// valido (2216 bytes).
pub unsafe extern "C" fn header_check_wad_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(port::WAD_HEADER_SIZE))
    };
    let Some(min) = port::wad_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"wad".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_MIN_FILESIZE) as *mut u64,
            min,
        );
    }
    1
}

/// `register_header_check_wad` (`src/file_wad.c:77`): 2 firmas.
pub unsafe extern "C" fn register_header_check_wad_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            b"PWAD".as_ptr().cast::<c_void>(),
            4,
            header_check_wad_impl,
            file_stat,
        );
        register_header_check(
            0,
            b"IWAD".as_ptr().cast::<c_void>(),
            4,
            header_check_wad_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_wad_impl, register_header_check_wad_impl,
    file_hint_wad, rust_anything_file_hint_wad_obj,
    rust_anything_header_check_wad, rust_anything_register_header_check_wad,
    c"wad", c"Doom", port::HINT_WAD
);

// ---------------------------------------------------------------------------
// wallet (simple, 3 firmas)
// ---------------------------------------------------------------------------

/// `header_check_wallet` (`src/file_wallet.c:52`): simple.
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_wallet_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"wallet".as_ptr()) };
    1
}

/// `register_header_check_wallet` (`src/file_wallet.c:61`): 3 firmas.
pub unsafe extern "C" fn register_header_check_wallet_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::WALLET_HEADER.as_ptr().cast::<c_void>(),
            port::WALLET_HEADER.len() as c_uint,
            header_check_wallet_impl,
            file_stat,
        );
        let btc: [u8; 24] = [
            0x0a, 0x16, b'o', b'r', b'g', b'.', b'b', b'i', b't', b'c', b'o', b'i',
            b'n', b'.', b'p', b'r', b'o', b'd', b'u', b'c', b't', b'i', b'o', b'n',
        ];
        let dgc: [u8; 25] = [
            0x0a, 0x17, b'o', b'r', b'g', b'.', b'd', b'o', b'g', b'e', b'c', b'o',
            b'i', b'n', b'.', b'p', b'r', b'o', b'd', b'u', b'c', b't', b'i', b'o',
            b'n',
        ];
        register_header_check(
            0,
            btc.as_ptr().cast::<c_void>(),
            btc.len() as c_uint,
            header_check_wallet_impl,
            file_stat,
        );
        register_header_check(
            0,
            dgc.as_ptr().cast::<c_void>(),
            dgc.len() as c_uint,
            header_check_wallet_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_wallet_impl, register_header_check_wallet_impl,
    file_hint_wallet, rust_anything_file_hint_wallet_obj,
    rust_anything_header_check_wallet, rust_anything_register_header_check_wallet,
    c"wallet", c"Armory and multibit wallets", port::HINT_WALLET
);

// ---------------------------------------------------------------------------
// wdp (+ time/file_check TIFF externos, como en batch41/53)
// ---------------------------------------------------------------------------

/// `header_check_wdp` (`src/file_wdp.c:55`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 8 bytes legibles y `file_recovery_new`
/// valido (2216 bytes).
pub unsafe extern "C" fn header_check_wdp_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(port::TIFF_HEADER_SIZE))
    };
    if !port::wdp_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"wdp".as_ptr());
        let time = get_date_from_tiff_header(buffer, buffer_size);
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_TIME) as *mut i64, time);
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_tiff_le,
        );
    }
    1
}

/// `register_header_check_wdp` (`src/file_wdp.c:69`).
pub unsafe extern "C" fn register_header_check_wdp_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::WDP_HEADER.as_ptr().cast::<c_void>(),
            port::WDP_HEADER.len() as c_uint,
            header_check_wdp_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_wdp_impl, register_header_check_wdp_impl,
    file_hint_wdp, rust_anything_file_hint_wdp_obj,
    rust_anything_header_check_wdp, rust_anything_register_header_check_wdp,
    c"wdp", c"JPEG XR", port::HINT_WDP
);
