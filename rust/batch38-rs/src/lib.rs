//! C ABI de `src/file_mlv.c`, `src/file_mrw.c`, `src/file_msa.c` y
//! `src/file_mus.c`, escrita a mano (mismo patron que `batch37-rs`:
//! el bridge dejo las unidades keep-in-C por ownership del callback
//! `header_check` y de `file_recovery_t`). Todo el `unsafe` vive en
//! este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `mlv`: dos ramas (Size+rename "M%02u" vs cadena); file_check
//!   y data_check transliterados sobre el handle/buffer.
//! - `mrw`: PRD@8; calc con geometria CCD; Size compartidos.
//! - `msa`: 0x40@0x13 + size>0x13; dos firmas; Size.
//! - `mus`: footer "-^end" propio + min=18.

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
    fn fseeko(stream: *mut c_void, offset: i64, whence: c_int) -> c_int;
    fn fread(ptr: *mut c_void, size: usize, nmemb: usize, stream: *mut c_void) -> usize;
    fn fopen(path: *const c_char, mode: *const c_char) -> *mut c_void;
    fn fclose(stream: *mut c_void) -> c_int;
    fn snprintf(buf: *mut c_char, size: usize, fmt: *const c_char, ...) -> c_int;
    fn file_rename(
        rec: *mut FileRecovery,
        buffer: *const c_void,
        buffer_size: c_int,
        offset: c_int,
        new_ext: *const c_char,
        force_ext: c_int,
    ) -> c_int;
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
const REC_MIN_FILESIZE: usize = 2128;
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

// ---------------------------------------------------------------------------
// mlv (+ file_check_mlv / data_check_mlv / file_rename_mlv)
// ---------------------------------------------------------------------------

/// `file_check_mlv` (`src/file_mlv.c:132`).
///
/// # Safety (C ABI)
/// `rec` valido con `handle` abierto, como en C.
pub unsafe extern "C" fn file_check_mlv_impl(rec: *mut FileRecovery) {
    let base = rec as *mut u8;
    // SAFETY: contrato C.
    unsafe {
        let handle = (base.add(REC_HANDLE) as *const *mut c_void).read_unaligned();
        let file_size_org = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let blocksize = u64::from((base.add(REC_BLOCKSIZE) as *const c_uint).read_unaligned());
        let mut fs: u64 = 0;
        while fs < 0x8000_0000_0000_0000 {
            if fseeko(handle, fs as i64, SEEK_SET) < 0 {
                std::ptr::write_unaligned(
                    base.add(REC_FILE_SIZE) as *mut u64,
                    if fs <= blocksize { 0 } else { fs },
                );
                return;
            }
            let mut hdr = [0u8; port::MLV_HDR_SIZE];
            if fread(hdr.as_mut_ptr().cast::<c_void>(), port::MLV_HDR_SIZE, 1, handle) != 1 {
                std::ptr::write_unaligned(
                    base.add(REC_FILE_SIZE) as *mut u64,
                    if fs <= blocksize { 0 } else { fs },
                );
                return;
            }
            let block_size = u64::from(u32::from_le_bytes([hdr[4], hdr[5], hdr[6], hdr[7]]));
            if block_size < 0x10
                || !port::mlv_valid_type(&hdr[..4])
                || fs + block_size > file_size_org
            {
                std::ptr::write_unaligned(
                    base.add(REC_FILE_SIZE) as *mut u64,
                    if fs <= blocksize { 0 } else { fs },
                );
                return;
            }
            fs += block_size;
        }
        std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, 0);
    }
}

/// `data_check_mlv` (`src/file_mlv.c:102`).
///
/// # Safety (C ABI)
/// `buffer` legible con `buffer_size` bytes y `rec` valido.
pub unsafe extern "C" fn data_check_mlv_impl(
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
            let hdr = std::slice::from_raw_parts(buffer.add(i), port::MLV_HDR_SIZE);
            let block_size = u64::from(u32::from_le_bytes([hdr[4], hdr[5], hdr[6], hdr[7]]));
            if block_size < 0x10 || !port::mlv_valid_type(&hdr[..4]) {
                std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                return DC_STOP;
            }
            calc += block_size;
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
        if calc >= port::PHOTOREC_MAX_FILE_SIZE {
            return DC_STOP;
        }
    }
    DC_CONTINUE
}

/// `file_rename_mlv` (`src/file_mlv.c:170`).
///
/// # Safety (C ABI)
/// `rec` valido con `filename` C-string en offset 0, como en C.
pub unsafe extern "C" fn file_rename_mlv_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let filename = (rec as *const u8).add(REC_FILENAME) as *const c_char;
        let file = fopen(filename, c"rb".as_ptr());
        if file.is_null() {
            return;
        }
        if fseeko(file, 0, SEEK_SET) < 0 {
            fclose(file);
            return;
        }
        let mut buffer = [0u8; port::MLV_FILE_HDR_SIZE];
        if fread(buffer.as_mut_ptr().cast::<c_void>(), port::MLV_FILE_HDR_SIZE, 1, file) != 1 {
            fclose(file);
            return;
        }
        fclose(file);
        let file_num = port::mlv_file_num(&buffer);
        let mut ext = [0u8; 16];
        snprintf(
            ext.as_mut_ptr().cast::<c_char>(),
            ext.len(),
            c"M%02u".as_ptr(),
            u32::from(file_num),
        );
        file_rename(
            rec,
            std::ptr::null(),
            0,
            0,
            ext.as_ptr().cast::<c_char>(),
            1,
        );
    }
}

/// `header_check_mlv` (`src/file_mlv.c:203`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 52 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_mlv_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(port::MLV_FILE_HDR_SIZE))
    };
    match port::mlv_branch(slice) {
        port::MlvBranch::Reject => 0,
        port::MlvBranch::SizeBranch(calc) => {
            // SAFETY: contrato C.
            unsafe {
                reset_and_ext(file_recovery_new, c"mlv".as_ptr());
                let base = file_recovery_new as *mut u8;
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
                    file_rename_mlv_impl,
                );
            }
            1
        }
        port::MlvBranch::ChainBranch => {
            // SAFETY: contrato C. blocksize se lee tras el reset
            // (el reset real no lo escribe; queda el previo).
            unsafe {
                reset_and_ext(file_recovery_new, c"mlv".as_ptr());
                let base = file_recovery_new as *mut u8;
                std::ptr::write_unaligned(
                    base.add(REC_FILE_CHECK) as *mut FileCheckFn,
                    file_check_mlv_impl,
                );
                let blocksize = (base.add(REC_BLOCKSIZE) as *const c_uint).read_unaligned();
                if blocksize > 0x10 {
                    std::ptr::write_unaligned(
                        base.add(REC_DATA_CHECK) as *mut DataCheckFn,
                        data_check_mlv_impl,
                    );
                }
            }
            1
        }
    }
}

/// `register_header_check_mlv` (`src/file_mlv.c:237`).
pub unsafe extern "C" fn register_header_check_mlv_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            b"MLVI".as_ptr().cast::<c_void>(),
            4,
            header_check_mlv_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_mlv_impl, register_header_check_mlv_impl,
    file_hint_mlv, rust_anything_file_hint_mlv_obj,
    rust_anything_header_check_mlv, rust_anything_register_header_check_mlv,
    c"mlv", c"Magic Lantern Video", port::HINT_MLV
);

/// Getter harness de `file_check_mlv`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_mlv() -> FileCheckFn {
    file_check_mlv_impl
}

/// Getter harness de `data_check_mlv`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_mlv() -> DataCheckFn {
    data_check_mlv_impl
}

/// Getter harness de `file_rename_mlv`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_rename_mlv() -> FileRenameFn {
    file_rename_mlv_impl
}

// ---------------------------------------------------------------------------
// mrw
// ---------------------------------------------------------------------------

/// `header_check_mrw` (`src/file_mrw.c:82`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 40 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_mrw_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(40)) };
    let Some(calc) = port::mrw_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"mrw".as_ptr());
        let base = file_recovery_new as *mut u8;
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

/// `register_header_check_mrw` (`src/file_mrw.c:106`).
pub unsafe extern "C" fn register_header_check_mrw_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::MRW_HEADER.as_ptr().cast::<c_void>(),
            port::MRW_HEADER.len() as c_uint,
            header_check_mrw_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_mrw_impl, register_header_check_mrw_impl,
    file_hint_mrw, rust_anything_file_hint_mrw_obj,
    rust_anything_header_check_mrw, rust_anything_register_header_check_mrw,
    c"mrw", c"Minolta Raw picture", port::HINT_MRW
);

// ---------------------------------------------------------------------------
// msa (dos firmas)
// ---------------------------------------------------------------------------

/// `header_check_msa` (`src/file_msa.c:60`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 0x14 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_msa_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(0x14)) };
    let Some(calc) = port::msa_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"msa".as_ptr());
        let base = file_recovery_new as *mut u8;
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

/// `register_header_check_msa` (`src/file_msa.c:80`): dos firmas.
pub unsafe extern "C" fn register_header_check_msa_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::MSA_HEADER_FB.as_ptr().cast::<c_void>(),
            port::MSA_HEADER_FB.len() as c_uint,
            header_check_msa_impl,
            file_stat,
        );
        register_header_check(
            0,
            port::MSA_HEADER_FC.as_ptr().cast::<c_void>(),
            port::MSA_HEADER_FC.len() as c_uint,
            header_check_msa_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_msa_impl, register_header_check_msa_impl,
    file_hint_msa, rust_anything_file_hint_msa_obj,
    rust_anything_header_check_msa, rust_anything_register_header_check_msa,
    c"msa", c"Mensura", port::HINT_MSA
);

// ---------------------------------------------------------------------------
// mus (+ file_check_mus via file_search_footer)
// ---------------------------------------------------------------------------

/// `file_check_mus` (`src/file_mus.c:53`).
///
/// # Safety (C ABI)
/// `rec` valido con `handle` abierto, como en C.
pub unsafe extern "C" fn file_check_mus_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        file_search_footer(
            rec,
            port::MUS_FOOTER.as_ptr().cast::<c_void>(),
            port::MUS_FOOTER.len() as c_uint,
            0,
        );
    }
}

/// `header_check_mus` (`src/file_mus.c:65`).
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_mus_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"mus".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, port::MUS_MIN);
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_mus_impl,
        );
    }
    1
}

/// `register_header_check_mus` (`src/file_mus.c:75`).
pub unsafe extern "C" fn register_header_check_mus_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::MUS_HEADER.as_ptr().cast::<c_void>(),
            port::MUS_HEADER.len() as c_uint,
            header_check_mus_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_mus_impl, register_header_check_mus_impl,
    file_hint_mus, rust_anything_file_hint_mus_obj,
    rust_anything_header_check_mus, rust_anything_register_header_check_mus,
    c"mus", c"Finale Music Score", port::HINT_MUS
);

/// Getter harness de `file_check_mus`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_mus() -> FileCheckFn {
    file_check_mus_impl
}
