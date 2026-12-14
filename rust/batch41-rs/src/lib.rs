//! C ABI de `src/file_nk2.c`, `src/file_oci.c`, `src/file_one.c` y
//! `src/file_orf.c`, escrita a mano (mismo patron que `batch40-rs`:
//! el bridge dejo las unidades keep-in-C por ownership del callback
//! `header_check` y de `file_recovery_t`). Todo el `unsafe` vive en
//! este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `nk2`: file_check propio transliterado (items/entradas con
//!   offset_error; log_info en tipo desconocido, como el C).
//! - `oci`: bifurca por blocksize<8; data_check propio.
//! - `one`: size@196; calc+Size+min=200.
//! - `orf`: dos checks (IIRS simple; IIRO con fecha TIFF y
//!   file_check_tiff_le externa compartida).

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
    fn fseeko(stream: *mut c_void, offset: i64, whence: c_int) -> c_int;
    fn fread(ptr: *mut c_void, size: usize, nmemb: usize, stream: *mut c_void) -> usize;
    fn log_redirect(level: c_uint, fmt: *const c_char, ...);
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

const REC_HANDLE: usize = 2096;
const REC_TIME: usize = 2104;
const REC_FILE_SIZE: usize = 2112;
const REC_EXTENSION: usize = 2120;
const REC_MIN_FILESIZE: usize = 2128;
const REC_OFFSET_OK: usize = 2136;
const REC_OFFSET_ERROR: usize = 2144;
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
// nk2 (+ file_check_nk2 transliterado)
// ---------------------------------------------------------------------------

/// `file_check_nk2_aux` (`src/file_nk2.c:101`).
///
/// # Safety (C ABI)
/// `rec` valido con `handle` abierto; devuelve false si el C
/// dejaria `file_size==0` (error), true si continuo.
unsafe fn file_check_nk2_aux_impl(rec: *mut FileRecovery, entries_count: u32) -> bool {
    let base = rec as *mut u8;
    // SAFETY: contrato C.
    unsafe {
        let handle = (base.add(REC_HANDLE) as *const *mut c_void).read_unaligned();
        let set_err = |base: *mut u8, fs: u64| {
            std::ptr::write_unaligned(base.add(REC_OFFSET_ERROR) as *mut u64, fs);
            std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, 0);
        };
        for _j in 0..entries_count {
            let mut fs = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
            let mut hdr = [0u8; port::NK2_ENTRY_SIZE];
            if fread(hdr.as_mut_ptr().cast::<c_void>(), port::NK2_ENTRY_SIZE, 1, handle) != 1 {
                set_err(base, fs);
                return false;
            }
            let vt = u16::from_le_bytes([hdr[0], hdr[1]]);
            let size: u64 = match vt {
                port::PT_LONG | port::PT_BOOLEAN | port::PT_ERROR | port::PT_NULL => 0,
                port::PT_UNICODE | port::PT_BINARY => {
                    let mut szb = [0u8; 4];
                    if fread(szb.as_mut_ptr().cast::<c_void>(), 4, 1, handle) != 1 {
                        set_err(base, fs);
                        return false;
                    }
                    4 + u64::from(u32::from_le_bytes(szb))
                }
                other => {
                    // log_info en C == log_redirect(LOG_LEVEL_INFO=1<<3, ...)
                    log_redirect(
                        1 << 3,
                        c"nk2   entry %04x size=? at 0x%llx\n".as_ptr(),
                        u32::from(other),
                        fs,
                    );
                    set_err(base, fs);
                    return false;
                }
            };
            fs += port::NK2_ENTRY_SIZE as u64;
            std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, fs);
            if fs >= port::NK2_MAX_FILESIZE {
                std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, 0);
                return false;
            }
            if fseeko(handle, (fs + size) as i64, SEEK_SET) < 0 {
                set_err(base, fs);
                return false;
            }
            fs += size;
            std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, fs);
        }
    }
    true
}

/// `file_check_nk2` (`src/file_nk2.c:202`).
///
/// # Safety (C ABI)
/// `rec` valido con `handle` abierto, como en C.
pub unsafe extern "C" fn file_check_nk2_impl(rec: *mut FileRecovery) {
    let base = rec as *mut u8;
    // SAFETY: contrato C.
    unsafe {
        let handle = (base.add(REC_HANDLE) as *const *mut c_void).read_unaligned();
        std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, 0);
        std::ptr::write_unaligned(base.add(REC_OFFSET_ERROR) as *mut u64, 0);
        std::ptr::write_unaligned(base.add(REC_OFFSET_OK) as *mut u64, 0);
        if fseeko(handle, 0, SEEK_SET) < 0 {
            return;
        }
        let mut nk2h = [0u8; port::NK2_HEADER_SIZE];
        if fread(nk2h.as_mut_ptr().cast::<c_void>(), port::NK2_HEADER_SIZE, 1, handle) != 1 {
            return;
        }
        let items_count = u32::from_le_bytes([
            nk2h[port::NK2_ITEMS_COUNT_OFF],
            nk2h[port::NK2_ITEMS_COUNT_OFF + 1],
            nk2h[port::NK2_ITEMS_COUNT_OFF + 2],
            nk2h[port::NK2_ITEMS_COUNT_OFF + 3],
        ]);
        let mut fs = port::NK2_HEADER_SIZE as u64;
        std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, fs);
        for _i in 0..items_count {
            if fs >= port::NK2_MAX_FILESIZE {
                std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, 0);
                return;
            }
            let mut itemh = [0u8; port::NK2_ITEM_SIZE];
            if fread(itemh.as_mut_ptr().cast::<c_void>(), port::NK2_ITEM_SIZE, 1, handle) != 1 {
                std::ptr::write_unaligned(base.add(REC_OFFSET_ERROR) as *mut u64, fs);
                std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, 0);
                return;
            }
            let entries_count = u32::from_le_bytes(itemh);
            fs += port::NK2_ITEM_SIZE as u64;
            std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, fs);
            if !file_check_nk2_aux_impl(rec, entries_count) {
                return;
            }
            fs = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        }
        std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, fs + 12);
    }
}

/// `header_check_nk2` (`src/file_nk2.c:268`): sin chequeo.
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_nk2_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"nk2".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_nk2_impl,
        );
    }
    1
}

/// `register_header_check_nk2` (`src/file_nk2.c:278`).
pub unsafe extern "C" fn register_header_check_nk2_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::NK2_HEADER.as_ptr().cast::<c_void>(),
            port::NK2_HEADER.len() as c_uint,
            header_check_nk2_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_nk2_impl, register_header_check_nk2_impl,
    file_hint_nk2, rust_anything_file_hint_nk2_obj,
    rust_anything_header_check_nk2, rust_anything_register_header_check_nk2,
    c"nk2", c"Outlook Nickfile", port::HINT_NK2
);

/// Getter harness de `file_check_nk2`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_nk2() -> FileCheckFn {
    file_check_nk2_impl
}

// ---------------------------------------------------------------------------
// oci (+ data_check_oci transliterado)
// ---------------------------------------------------------------------------

/// `data_check_oci` (`src/file_oci.c:60`).
///
/// # Safety (C ABI)
/// `buffer` legible con `buffer_size` bytes y `rec` valido.
pub unsafe extern "C" fn data_check_oci_impl(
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
        while calc + half >= file_size && calc + 8 < file_size + half {
            let i = (calc + half - file_size) as usize;
            let hdr = std::slice::from_raw_parts(buffer.add(i), 8);
            if port::oci_atom_type_ok(&hdr[..4]) {
                let atom_size = u64::from(u32::from_le_bytes([hdr[4], hdr[5], hdr[6], hdr[7]]));
                calc += 8 + atom_size;
            } else {
                std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                return DC_STOP;
            }
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
    }
    DC_CONTINUE
}

/// `header_check_oci` (`src/file_oci.c:110`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 8 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_oci_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    if !port::oci_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C. Bifurca tras el reset (blocksize previo).
    unsafe {
        reset_and_ext(file_recovery_new, c"oci".as_ptr());
        let base = file_recovery_new as *mut u8;
        let blocksize = (base.add(REC_BLOCKSIZE) as *const c_uint).read_unaligned();
        if blocksize < 8 {
            return 1;
        }
        std::ptr::write_unaligned(
            base.add(REC_DATA_CHECK) as *mut DataCheckFn,
            data_check_oci_impl,
        );
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_size,
        );
    }
    1
}

/// `register_header_check_oci` (`src/file_oci.c:137`).
pub unsafe extern "C" fn register_header_check_oci_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::OCI_HEADER.as_ptr().cast::<c_void>(),
            port::OCI_HEADER.len() as c_uint,
            header_check_oci_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_oci_impl, register_header_check_oci_impl,
    file_hint_oci, rust_anything_file_hint_oci_obj,
    rust_anything_header_check_oci, rust_anything_register_header_check_oci,
    c"oci", c"OpenCanvas Image", port::HINT_OCI
);

/// Getter harness de `data_check_oci`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_oci() -> DataCheckFn {
    data_check_oci_impl
}

// ---------------------------------------------------------------------------
// one
// ---------------------------------------------------------------------------

/// `header_check_one` (`src/file_one.c:53`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 200 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_one_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(200)) };
    let Some(calc) = port::one_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"one".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, port::ONE_MIN);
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

/// `register_header_check_one` (`src/file_one.c:69`).
pub unsafe extern "C" fn register_header_check_one_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::ONE_HEADER.as_ptr().cast::<c_void>(),
            port::ONE_HEADER.len() as c_uint,
            header_check_one_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_one_impl, register_header_check_one_impl,
    file_hint_one, rust_anything_file_hint_one_obj,
    rust_anything_header_check_one, rust_anything_register_header_check_one,
    c"one", c"Microsoft OneNote", port::HINT_ONE
);

// ---------------------------------------------------------------------------
// orf (dos checks)
// ---------------------------------------------------------------------------

/// `header_check_orf_IIRS` (`src/file_orf.c:53`): simple.
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_orf_iirs_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"orf".as_ptr()) };
    1
}

/// `header_check_orf_IIRO` (`src/file_orf.c:68`): fecha + tiff_le.
///
/// # Safety (C ABI)
/// `buffer` legible con `buffer_size` bytes y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_orf_iiro_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"orf".as_ptr());
        let t = get_date_from_tiff_header(buffer, buffer_size);
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_TIME) as *mut i64, t);
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_tiff_le,
        );
    }
    1
}

/// `register_header_check_orf` (`src/file_orf.c:79`): dos firmas.
pub unsafe extern "C" fn register_header_check_orf_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::ORF_HEADER_IIRS.as_ptr().cast::<c_void>(),
            port::ORF_HEADER_IIRS.len() as c_uint,
            header_check_orf_iirs_impl,
            file_stat,
        );
        register_header_check(
            0,
            port::ORF_HEADER_IIRO.as_ptr().cast::<c_void>(),
            port::ORF_HEADER_IIRO.len() as c_uint,
            header_check_orf_iiro_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_orf_iirs_impl, register_header_check_orf_impl,
    file_hint_orf, rust_anything_file_hint_orf_obj,
    rust_anything_header_check_orf_iirs, rust_anything_register_header_check_orf,
    c"orf", c"Olympus Raw Format picture", port::HINT_ORF
);

/// Getter harness de `header_check_orf_IIRO`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_orf_iiro() -> HeaderCheckFn {
    header_check_orf_iiro_impl
}
