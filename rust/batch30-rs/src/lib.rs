//! C ABI de `src/file_indd.c`, `src/file_iso.c`, `src/file_it.c` y
//! `src/file_itu.c`, escrita a mano (mismo patron que `batch29-rs`:
//! el bridge dejo las unidades keep-in-C por ownership del callback
//! `header_check` y de `file_recovery_t`). Todo el `unsafe` vive en
//! este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma(s)
//! exacta(s), y checks fieles:
//! - `indd`: dos MasterPages + guarda adv; file_check con escaneo
//!   de objetos contiguos transliterado sobre el handle.
//! - `iso`: siempre acepta si buffer>=0x8200 (con/sin descriptor).
//! - `it`: Reserved==0 antes del reset.
//! - `itu`: size>=0x68 antes del reset; calc=size + Size.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

/// `file_stat_t` opaco (solo se pasa/asigna como puntero).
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
    fn header_ignored_adv(old: *const FileRecovery, new: *mut FileRecovery) -> c_int;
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
const REC_FILE_STAT: usize = 2088;
const REC_EXTENSION: usize = 2120;
const REC_MIN_FILESIZE: usize = 2128;
const REC_CALC: usize = 2160;
const REC_DATA_CHECK: usize = 2168;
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

/// Direccion del propio hint indd segun la feature (para la guarda).
#[cfg(feature = "shadow")]
fn indd_hint_addr() -> *const u8 {
    std::ptr::addr_of!(rust_anything_file_hint_indd_obj) as *const u8
}
#[cfg(not(feature = "shadow"))]
fn indd_hint_addr() -> *const u8 {
    std::ptr::addr_of!(file_hint_indd) as *const u8
}

// ---------------------------------------------------------------------------
// indd (+ file_check_indd transliterado)
// ---------------------------------------------------------------------------

/// `file_check_indd` (`src/file_indd.c:84`): escaneo de objetos.
///
/// # Safety (C ABI)
/// `rec` valido con `handle` abierto y calc/file_size puestos.
pub unsafe extern "C" fn file_check_indd_impl(rec: *mut FileRecovery) {
    let base = rec as *mut u8;
    // SAFETY: contrato C.
    unsafe {
        let handle = (base.add(REC_HANDLE) as *const *mut c_void).read_unaligned();
        let org = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let calc = (base.add(REC_CALC) as *const u64).read_unaligned();
        if org < calc {
            std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, 0);
            return;
        }
        let mut offset = calc;
        loop {
            let mut marker = [0u8; port::INDD_MARKER_SIZE];
            if fseeko(handle, offset as i64, SEEK_SET) < 0 {
                std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, 0);
                return;
            }
            if fread(marker.as_mut_ptr().cast::<c_void>(), port::INDD_MARKER_SIZE, 1, handle) != 1 {
                let end = (offset + 4096 - 1) / 4096 * 4096;
                std::ptr::write_unaligned(
                    base.add(REC_FILE_SIZE) as *mut u64,
                    if end > org { 0 } else { end },
                );
                return;
            }
            if marker[..16] != port::INDD_CONTIG_GUID {
                let end = (offset + 4096 - 1) / 4096 * 4096;
                std::ptr::write_unaligned(
                    base.add(REC_FILE_SIZE) as *mut u64,
                    if end > org { 0 } else { end },
                );
                return;
            }
            let stream_len =
                u32::from_le_bytes([marker[24], marker[25], marker[26], marker[27]]);
            offset += u64::from(stream_len) + 2 * port::INDD_MARKER_SIZE as u64;
            if offset >= org {
                break;
            }
        }
        let end = (offset + 4096 - 1) / 4096 * 4096;
        std::ptr::write_unaligned(
            base.add(REC_FILE_SIZE) as *mut u64,
            if end > org { 0 } else { end },
        );
    }
}

/// `header_check_indd` (`src/file_indd.c:144`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 8192+280 bytes legibles, `file_recovery`
/// valido (su file_stat se lee) y `file_recovery_new` valido.
pub unsafe extern "C" fn header_check_indd_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(8192))
    };
    let Some(calc) = port::indd_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C. Guarda: mismo hint -> adv; 0 rechaza.
    unsafe {
        let base_old = file_recovery as *const u8;
        let fstat = (base_old.add(REC_FILE_STAT) as *const *const u8).read_unaligned();
        if !fstat.is_null() {
            let hint = (fstat.add(FSTAT_HINT) as *const *const u8).read_unaligned();
            if hint == indd_hint_addr()
                && header_ignored_adv(file_recovery, file_recovery_new) == 0
            {
                return 0;
            }
        }
        reset_and_ext(file_recovery_new, c"indd".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_indd_impl,
        );
    }
    1
}

/// `register_header_check_indd` (`src/file_indd.c:177`).
pub unsafe extern "C" fn register_header_check_indd_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::INDD_HEADER.as_ptr().cast::<c_void>(),
            port::INDD_HEADER.len() as c_uint,
            header_check_indd_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_indd_impl, register_header_check_indd_impl,
    file_hint_indd, rust_anything_file_hint_indd_obj,
    rust_anything_header_check_indd, rust_anything_register_header_check_indd,
    c"indd", c"InDesign File", port::HINT_INDD
);

/// Getter harness de `file_check_indd`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_indd() -> FileCheckFn {
    file_check_indd_impl
}

// ---------------------------------------------------------------------------
// iso
// ---------------------------------------------------------------------------

/// `header_check_iso` (`src/file_iso.c:54`).
///
/// # Safety (C ABI)
/// `buffer` legible con `buffer_size` bytes y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_iso_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= 0x8000+512).
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let verdict = port::iso_accept(slice);
    if verdict == port::IsoAccept::Reject {
        return 0;
    }
    // SAFETY: contrato C. Ambas ramas resetean y fijan min.
    unsafe {
        reset_and_ext(file_recovery_new, c"iso".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, port::ISO_MIN);
        if let port::IsoAccept::WithCalc(calc) = verdict {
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
    }
    1
}

/// `register_header_check_iso` (`src/file_iso.c:88`): firma en 0x8000.
pub unsafe extern "C" fn register_header_check_iso_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0x8000,
            port::ISO_HEADER.as_ptr().cast::<c_void>(),
            port::ISO_HEADER.len() as c_uint,
            header_check_iso_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_iso_impl, register_header_check_iso_impl,
    file_hint_iso, rust_anything_file_hint_iso_obj,
    rust_anything_header_check_iso, rust_anything_register_header_check_iso,
    c"iso", c"ISO", port::HINT_ISO
);

// ---------------------------------------------------------------------------
// it
// ---------------------------------------------------------------------------

/// `header_check_it` (`src/file_it.c:80`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 192 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_it_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= sizeof(impulse_header)=192).
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(port::IT_HEADER_SIZE))
    };
    if !port::it_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"it".as_ptr()) };
    1
}

/// `register_header_check_it` (`src/file_it.c:92`).
pub unsafe extern "C" fn register_header_check_it_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            c"IMPM".as_ptr().cast::<c_void>(),
            4,
            header_check_it_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_it_impl, register_header_check_it_impl,
    file_hint_it, rust_anything_file_hint_it_obj,
    rust_anything_header_check_it, rust_anything_register_header_check_it,
    c"it", c"Impulse Tracker", port::HINT_IT
);

// ---------------------------------------------------------------------------
// itu (itunes)
// ---------------------------------------------------------------------------

/// `header_check_itunes` (`src/file_itu.c:53`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 12 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_itunes_impl(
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
    let Some(calc) = port::itu_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"itu".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, 0x68);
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

/// `register_header_check_itunes` (`src/file_itu.c:71`).
pub unsafe extern "C" fn register_header_check_itunes_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::ITU_HEADER.as_ptr().cast::<c_void>(),
            port::ITU_HEADER.len() as c_uint,
            header_check_itunes_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_itunes_impl, register_header_check_itunes_impl,
    file_hint_itunes, rust_anything_file_hint_itunes_obj,
    rust_anything_header_check_itunes, rust_anything_register_header_check_itunes,
    c"itu", c"iTunes", port::HINT_ITU
);
