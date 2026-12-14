//! C ABI de `src/file_tar.c`, `src/file_tg.c`, `src/file_tivo.c`
//! y `src/file_torrent.c`, escrita a mano (mismo patron que
//! `batch59-rs`: el bridge dejo las unidades keep-in-C por
//! ownership del callback `header_check` y de `file_recovery_t`).
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `tar`: DOS firmas en 0x101 (gnu/posix); guarda: si el
//!   recovery viejo ya es tar -> rechaza sin header_ignored
//!   (el C lo comenta como inutil, fiel); min=512.
//! - `tg`: simple sin chequeo.
//! - `tivo`: "<?xml " en 0x1c; footer propio.
//! - `torrent`: digito en 11 antes del reset.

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
    fn file_search_footer(
        rec: *mut FileRecovery,
        footer: *const c_void,
        footer_length: c_uint,
        extra_length: c_uint,
    );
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

/// Direccion del propio hint tar segun la feature (para la guarda).
#[cfg(feature = "shadow")]
fn tar_hint_addr() -> *const u8 {
    std::ptr::addr_of!(rust_anything_file_hint_tar_obj) as *const u8
}
#[cfg(not(feature = "shadow"))]
fn tar_hint_addr() -> *const u8 {
    std::ptr::addr_of!(file_hint_tar) as *const u8
}

// ---------------------------------------------------------------------------
// tar
// ---------------------------------------------------------------------------

/// `header_check_tar` (`src/file_tar.c:117`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 512 bytes legibles, `file_recovery`
/// valido (su file_stat se lee) y `file_recovery_new` valido.
pub unsafe extern "C" fn header_check_tar_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(port::TAR_HEADER_SIZE))
    };
    if !port::tar_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C. Guarda: recovery viejo tar -> rechaza
    // (sin header_ignored: el C lo documenta como inutil).
    unsafe {
        if !file_recovery.is_null() {
            let base_old = file_recovery as *const u8;
            let fstat = (base_old.add(REC_FILE_STAT) as *const *const u8).read_unaligned();
            if !fstat.is_null() {
                let hint = (fstat.add(FSTAT_HINT) as *const *const u8).read_unaligned();
                if hint == tar_hint_addr() {
                    return 0;
                }
            }
        }
        reset_and_ext(file_recovery_new, c"tar".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_MIN_FILESIZE) as *mut u64,
            port::TAR_MIN,
        );
    }
    1
}

/// `register_header_check_tar` (`src/file_tar.c:139`): dos firmas.
pub unsafe extern "C" fn register_header_check_tar_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0x101,
            port::TAR_GNU.as_ptr().cast::<c_void>(),
            port::TAR_GNU.len() as c_uint,
            header_check_tar_impl,
            file_stat,
        );
        register_header_check(
            0x101,
            port::TAR_POSIX.as_ptr().cast::<c_void>(),
            port::TAR_POSIX.len() as c_uint,
            header_check_tar_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_tar_impl, register_header_check_tar_impl,
    file_hint_tar, rust_anything_file_hint_tar_obj,
    rust_anything_header_check_tar, rust_anything_register_header_check_tar,
    c"tar", c"tar archive", port::HINT_TAR
);

define_simple!(
    header_check_tg_impl, register_header_check_tg_impl,
    file_hint_tg, rust_anything_file_hint_tg_obj,
    rust_anything_header_check_tg, rust_anything_register_header_check_tg,
    c"tg", c"Tux Guitar 1.2", port::HINT_TG, port::TG_HEADER.as_slice()
);

// ---------------------------------------------------------------------------
// tivo (+ file_check_tivo via file_search_footer)
// ---------------------------------------------------------------------------

/// `file_check_tivo` (`src/file_tivo.c:53`).
///
/// # Safety (C ABI)
/// `rec` valido con `handle` abierto, como en C.
pub unsafe extern "C" fn file_check_tivo_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        file_search_footer(
            rec,
            port::TIVO_FOOTER.as_ptr().cast::<c_void>(),
            port::TIVO_FOOTER.len() as c_uint,
            0,
        );
    }
}

/// `header_check_tivo` (`src/file_tivo.c:68`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 0x22 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_tivo_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(0x22)) };
    if !port::tivo_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"TiVo".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_tivo_impl,
        );
    }
    1
}

/// `register_header_check_tivo` (`src/file_tivo.c:78`).
pub unsafe extern "C" fn register_header_check_tivo_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::TIVO_HEADER.as_ptr().cast::<c_void>(),
            port::TIVO_HEADER.len() as c_uint,
            header_check_tivo_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_tivo_impl, register_header_check_tivo_impl,
    file_hint_tivo, rust_anything_file_hint_tivo_obj,
    rust_anything_header_check_tivo, rust_anything_register_header_check_tivo,
    c"TiVo", c"TiVo video record", port::HINT_TIVO
);

/// Getter harness de `file_check_tivo`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_tivo() -> FileCheckFn {
    file_check_tivo_impl
}

// ---------------------------------------------------------------------------
// torrent
// ---------------------------------------------------------------------------

/// `header_check_torrent` (`src/file_torrent.c:53`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 12 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_torrent_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(12)) };
    if !port::torrent_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"torrent".as_ptr()) };
    1
}

/// `register_header_check_torrent` (`src/file_torrent.c:62`).
pub unsafe extern "C" fn register_header_check_torrent_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            b"d8:announce".as_ptr().cast::<c_void>(),
            11,
            header_check_torrent_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_torrent_impl, register_header_check_torrent_impl,
    file_hint_torrent, rust_anything_file_hint_torrent_obj,
    rust_anything_header_check_torrent, rust_anything_register_header_check_torrent,
    c"torrent", c"Torrent", port::HINT_TORRENT
);
