//! C ABI de `src/file_mfa.c`, `src/file_mfg.c`, `src/file_mft.c` y
//! `src/file_mid.c`, escrita a mano (mismo patron que `batch35-rs`:
//! el bridge dejo las unidades keep-in-C por ownership del callback
//! `header_check` y de `file_recovery_t`). Todo el `unsafe` vive en
//! este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `mfa`/`mfg`: footer propio via file_search_footer.
//! - `mft`: check NTFS (puro en port.rs); calc=max(blocksize,
//!   alloc) + Size + rename "record_%u" (le32@44).
//! - `mid`: bifurca por blocksize<8; file_check_midi y
//!   data_check_midi transliterados sobre el handle.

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
    fn file_search_footer(
        rec: *mut FileRecovery,
        footer: *const c_void,
        footer_length: c_uint,
        extra_length: c_uint,
    );
    fn file_rename(
        rec: *mut FileRecovery,
        buffer: *const c_void,
        buffer_size: c_int,
        offset: c_int,
        new_ext: *const c_char,
        force_ext: c_int,
    ) -> c_int;
    fn fopen(path: *const c_char, mode: *const c_char) -> *mut c_void;
    fn fread(ptr: *mut c_void, size: usize, nmemb: usize, stream: *mut c_void) -> usize;
    fn fclose(stream: *mut c_void) -> c_int;
    fn fseeko(stream: *mut c_void, offset: i64, whence: c_int) -> c_int;
    fn snprintf(buf: *mut c_char, size: usize, fmt: *const c_char, ...) -> c_int;
    fn strlen(s: *const c_char) -> usize;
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
const REC_HANDLE: usize = 2096;
const REC_FILE_SIZE: usize = 2112;
const REC_EXTENSION: usize = 2120;
const REC_CALC: usize = 2160;
const REC_DATA_CHECK: usize = 2168;
const REC_FILE_CHECK: usize = 2176;
const REC_FILE_RENAME: usize = 2184;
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

/// Genera check simple (reset+extension+1) + registro de una firma.
// (No usado en este lote: los cuatro formatos fijan callbacks.)
#[allow(unused_macros)]
macro_rules! define_simple {
    ($check_impl:ident, $reg_impl:ident,
     $hint_name:ident, $shadow_name:ident,
     $getter_check:ident, $getter_reg:ident,
     $ext_c:expr, $desc_c:expr, $hint:expr, $sig_expr:expr) => {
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

// ---------------------------------------------------------------------------
// mfa / mfg (footer propio)
// ---------------------------------------------------------------------------

/// `file_check_mfa` (`src/file_mfa.c:52`).
///
/// # Safety (C ABI)
/// `rec` valido con `handle` abierto, como en C.
pub unsafe extern "C" fn file_check_mfa_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        file_search_footer(
            rec,
            port::MFA_FOOTER.as_ptr().cast::<c_void>(),
            port::MFA_FOOTER.len() as c_uint,
            port::MFA_FOOTER_EXTRA,
        );
    }
}

/// `header_check_mfa` (`src/file_mfa.c:64`).
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_mfa_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"mfa".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_mfa_impl,
        );
    }
    1
}

/// `register_header_check_mfa` (`src/file_mfa.c:74`).
pub unsafe extern "C" fn register_header_check_mfa_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::MFA_HEADER.as_ptr().cast::<c_void>(),
            port::MFA_HEADER.len() as c_uint,
            header_check_mfa_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_mfa_impl, register_header_check_mfa_impl,
    file_hint_mfa, rust_anything_file_hint_mfa_obj,
    rust_anything_header_check_mfa, rust_anything_register_header_check_mfa,
    c"mfa", c"The Games Factory Multimedia Fusion Files", port::HINT_MFA
);

/// Getter harness de `file_check_mfa`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_mfa() -> FileCheckFn {
    file_check_mfa_impl
}

/// `file_check_mfg` (`src/file_mfg.c:54`).
///
/// # Safety (C ABI)
/// `rec` valido con `handle` abierto, como en C.
pub unsafe extern "C" fn file_check_mfg_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        file_search_footer(
            rec,
            port::MFG_FOOTER.as_ptr().cast::<c_void>(),
            port::MFG_FOOTER.len() as c_uint,
            port::MFG_FOOTER_EXTRA,
        );
    }
}

/// `header_check_mfg` (`src/file_mfg.c:68`).
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_mfg_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"mfg".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_mfg_impl,
        );
    }
    1
}

/// `register_header_check_mfg` (`src/file_mfg.c:78`).
pub unsafe extern "C" fn register_header_check_mfg_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::MFG_HEADER.as_ptr().cast::<c_void>(),
            port::MFG_HEADER.len() as c_uint,
            header_check_mfg_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_mfg_impl, register_header_check_mfg_impl,
    file_hint_mfg, rust_anything_file_hint_mfg_obj,
    rust_anything_header_check_mfg, rust_anything_register_header_check_mfg,
    c"mfg", c"Pro/ENGINEER Manufacturing", port::HINT_MFG
);

/// Getter harness de `file_check_mfg`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_mfg() -> FileCheckFn {
    file_check_mfg_impl
}

// ---------------------------------------------------------------------------
// mft (+ file_rename_mft)
// ---------------------------------------------------------------------------

/// `file_rename_mft` (`src/file_mft.c:52`).
///
/// # Safety (C ABI)
/// `rec` valido con `filename` C-string en offset 0, como en C.
pub unsafe extern "C" fn file_rename_mft_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let filename = (rec as *const u8).add(REC_FILENAME) as *const c_char;
        let file = fopen(filename, c"rb".as_ptr());
        if file.is_null() {
            return;
        }
        let mut buffer = [0u8; 512];
        let buffer_size = fread(buffer.as_mut_ptr().cast::<c_void>(), 1, buffer.len(), file);
        fclose(file);
        if buffer_size < 54 {
            return;
        }
        let record_number = port::mft_record_number(&buffer);
        let mut buffer_cluster = [0u8; 32];
        let len = snprintf(
            buffer_cluster.as_mut_ptr().cast::<c_char>(),
            buffer_cluster.len(),
            c"record_%u".as_ptr(),
            record_number,
        );
        let name_len = if len < 0 { 0 } else { strlen(buffer_cluster.as_ptr().cast::<c_char>()) };
        file_rename(
            rec,
            buffer_cluster.as_ptr().cast::<c_void>(),
            name_len as c_int,
            0,
            std::ptr::null(),
            1,
        );
    }
}

/// `header_check_mft` (`src/file_mft.c:88`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 48 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_mft_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(48)) };
    let Some(alloc) = port::mft_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"mft".as_ptr());
        let base = file_recovery_new as *mut u8;
        let blocksize = (base.add(REC_BLOCKSIZE) as *const c_uint).read_unaligned();
        let calc = u64::from(blocksize).max(u64::from(alloc));
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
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
            file_rename_mft_impl,
        );
    }
    1
}

/// `register_header_check_mft` (`src/file_mft.c:114`).
pub unsafe extern "C" fn register_header_check_mft_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            b"FILE".as_ptr().cast::<c_void>(),
            4,
            header_check_mft_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_mft_impl, register_header_check_mft_impl,
    file_hint_mft, rust_anything_file_hint_mft_obj,
    rust_anything_header_check_mft, rust_anything_register_header_check_mft,
    c"mft", c"NTFS MFT record", port::HINT_MFT
);

/// Getter harness de `file_rename_mft`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_rename_mft() -> FileRenameFn {
    file_rename_mft_impl
}

// ---------------------------------------------------------------------------
// mid (+ file_check_midi / data_check_midi)
// ---------------------------------------------------------------------------

/// `file_check_midi` (`src/file_mid.c:71`).
///
/// # Safety (C ABI)
/// `rec` valido con `handle` abierto, como en C.
pub unsafe extern "C" fn file_check_midi_impl(rec: *mut FileRecovery) {
    let base = rec as *mut u8;
    // SAFETY: contrato C.
    unsafe {
        let handle = (base.add(REC_HANDLE) as *const *mut c_void).read_unaligned();
        let fs_org = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, 0);
        if fseeko(handle, 0, SEEK_SET) < 0 {
            return;
        }
        let mut hdr = [0u8; 14];
        if fread(hdr.as_mut_ptr().cast::<c_void>(), 14, 1, handle) != 1 {
            return;
        }
        let tracks = u16::from_be_bytes([hdr[10], hdr[11]]) as u64;
        let mut fs: u64 = 14;
        for _ in 0..tracks {
            if fseeko(handle, fs as i64, SEEK_SET) < 0 {
                return;
            }
            let mut track = [0u8; 8];
            if fread(track.as_mut_ptr().cast::<c_void>(), 8, 1, handle) != 1 {
                return;
            }
            if track[..4] != *b"MTrk" {
                return;
            }
            let len = u32::from_be_bytes([track[4], track[5], track[6], track[7]]);
            fs += 8 + u64::from(len);
        }
        if fs_org < fs {
            return;
        }
        std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, fs);
    }
}

/// `data_check_midi` (`src/file_mid.c:114`).
///
/// # Safety (C ABI)
/// `buffer` legible con `buffer_size` bytes par y `rec` valido.
pub unsafe extern "C" fn data_check_midi_impl(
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
            let magic_ok = std::slice::from_raw_parts(buffer.add(i), 4) == *b"MTrk";
            if !magic_ok {
                std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                return DC_STOP;
            }
            let len_bytes = std::slice::from_raw_parts(buffer.add(i + 4), 4);
            let len = u32::from_be_bytes([len_bytes[0], len_bytes[1], len_bytes[2], len_bytes[3]]);
            calc += 8 + u64::from(len);
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
    }
    DC_CONTINUE
}

/// `header_check_mid` (`src/file_mid.c:147`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 14 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_mid_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(14)) };
    if !port::mid_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C. Bifurca por blocksize<8 tras el reset:
    // el C lee file_recovery_new->blocksize DESPUES de reset, que
    // no lo escribe (queda el valor previo del registro).
    unsafe {
        reset_and_ext(file_recovery_new, c"mid".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_midi_impl,
        );
        let blocksize = (base.add(REC_BLOCKSIZE) as *const c_uint).read_unaligned();
        if blocksize < 8 {
            return 1;
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, port::MID_HEADER_SIZE);
        std::ptr::write_unaligned(
            base.add(REC_DATA_CHECK) as *mut DataCheckFn,
            data_check_midi_impl,
        );
    }
    1
}

/// `register_header_check_mid` (`src/file_mid.c:168`).
pub unsafe extern "C" fn register_header_check_mid_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::MID_HEADER.as_ptr().cast::<c_void>(),
            port::MID_HEADER.len() as c_uint,
            header_check_mid_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_mid_impl, register_header_check_mid_impl,
    file_hint_mid, rust_anything_file_hint_mid_obj,
    rust_anything_header_check_mid, rust_anything_register_header_check_mid,
    c"mid", c"MIDI Musical Instrument Digital Interface", port::HINT_MID
);

/// Getter harness de `file_check_midi`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_midi() -> FileCheckFn {
    file_check_midi_impl
}

/// Getter harness de `data_check_midi`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_midi() -> DataCheckFn {
    data_check_midi_impl
}
