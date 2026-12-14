//! C ABI de `src/file_qbb.c`, `src/file_qxd.c`, `src/file_ra.c`
//! y `src/file_r3d.c`, escrita a mano (mismo patron que
//! `batch49-rs`: el bridge dejo las unidades keep-in-C por
//! ownership del callback `header_check` y de `file_recovery_t`).
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `qbb`: TRES checks (qbb/qbmb/qbw/qbw2) con extensiones
//!   dinamicas; rename propio transliterado.
//! - `qxd`: DOS checks (qxd/qxp) con min 4/8.
//! - `ra`: V3/V4 con calc segun rama; Size compartidos.
//! - `r3d`: DOS checks (v1 con data_check+rename, v2 simple);
//!   data_check propio transliterado (REO final deja
//!   data_check=NULL, como el C).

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
// qbb (+ file_rename_qbb transliterado)
// ---------------------------------------------------------------------------

/// `file_rename_qbb` (`src/file_qbb.c:81`).
///
/// # Safety (C ABI)
/// `rec` valido con `filename` C-string en offset 0, como en C.
pub unsafe extern "C" fn file_rename_qbb_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let filename = (rec as *const u8).add(REC_FILENAME) as *const c_char;
        let file = fopen(filename, c"rb".as_ptr());
        if file.is_null() {
            return;
        }
        let mut buffer = [0u8; 4096];
        let lu = fread(buffer.as_mut_ptr().cast::<c_void>(), 1, buffer.len(), file);
        fclose(file);
        if lu == 0 {
            return;
        }
        let mut i: usize = 0;
        while i + port::QBB_HDR02_SIZE <= lu {
            let hdr = &buffer[i..i + port::QBB_HDR_SIZE];
            let magic = u16::from_le_bytes([hdr[0], hdr[1]]);
            if magic != port::QBB_MAGIC {
                return;
            }
            let typ = u16::from_le_bytes([hdr[2], hdr[3]]);
            let data_len = u16::from_le_bytes([hdr[4], hdr[5]]) as usize;
            if typ == port::QBB_TYPE2 {
                if i + port::QBB_HDR_SIZE + data_len < lu {
                    let hdr2 = &buffer[i..i + port::QBB_HDR02_SIZE];
                    let title_len = u16::from_le_bytes([
                        hdr2[port::QBB2_TITLE_OFF],
                        hdr2[port::QBB2_TITLE_OFF + 1],
                    ]) as usize;
                    if port::QBB_HDR02_SIZE + title_len
                        <= port::QBB_HDR_SIZE + data_len
                    {
                        let title = buffer.as_ptr().add(i + port::QBB_HDR02_SIZE);
                        file_rename(
                            rec,
                            title.cast::<c_void>(),
                            title_len as c_int,
                            0,
                            std::ptr::null(),
                            1,
                        );
                    }
                }
                return;
            }
            i += port::QBB_HDR_SIZE + data_len;
        }
    }
}

/// `header_check_qbb` (`src/file_qbb.c:137`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 0x10 bytes legibles y
/// `file_recovery_new` valido (2216 bytes), como exige el C.
pub unsafe extern "C" fn header_check_qbb_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let Some((calc, ext)) = port::qbb_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        let ext_c: *const c_char = if ext == "qbmb" {
            c"qbmb".as_ptr()
        } else {
            c"qbb".as_ptr()
        };
        reset_and_ext(file_recovery_new, ext_c);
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
            file_rename_qbb_impl,
        );
    }
    1
}

/// `header_check_qbw` (`src/file_qbb.c:191`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 0x64 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_qbw_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(0x64)) };
    let Some(calc) = port::qbw_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"qbw".as_ptr());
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

/// `header_check_qbw2` (`src/file_qbb.c:215`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 0x880 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_qbw2_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(0x880)) };
    if !port::qbw2_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"qbw".as_ptr()) };
    1
}

/// `register_header_check_qbb` (`src/file_qbb.c:228`): 4 firmas.
pub unsafe extern "C" fn register_header_check_qbb_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            b"\x45\x86\x00\x00\x06\x00\x02\x00".as_ptr().cast::<c_void>(),
            8,
            header_check_qbb_impl,
            file_stat,
        );
        register_header_check(
            0,
            b"\x45\x86\x00\x00\x06\x00\x01\x00".as_ptr().cast::<c_void>(),
            8,
            header_check_qbb_impl,
            file_stat,
        );
        register_header_check(
            4,
            b"\x56\x00\x00\x00".as_ptr().cast::<c_void>(),
            4,
            header_check_qbw_impl,
            file_stat,
        );
        register_header_check(
            0x14,
            b"\x5e\xba\x7a\xda".as_ptr().cast::<c_void>(),
            4,
            header_check_qbw2_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_qbb_impl, register_header_check_qbb_impl,
    file_hint_qbb, rust_anything_file_hint_qbb_obj,
    rust_anything_header_check_qbb, rust_anything_register_header_check_qbb,
    c"qbb", c"Quickbooks (qbb/qbw)", port::HINT_QBB
);

/// Getter harness de `file_rename_qbb`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_rename_qbb() -> FileRenameFn {
    file_rename_qbb_impl
}

/// Getter harness de `header_check_qbw`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_qbw() -> HeaderCheckFn {
    header_check_qbw_impl
}

/// Getter harness de `header_check_qbw2`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_qbw2() -> HeaderCheckFn {
    header_check_qbw2_impl
}

// ---------------------------------------------------------------------------
// qxd (+ qxp)
// ---------------------------------------------------------------------------

/// `header_check_qxd` (`src/file_qxd.c:52`): min=4.
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_qxd_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"qxd".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_MIN_FILESIZE) as *mut u64,
            port::QXD_MIN,
        );
    }
    1
}

/// `header_check_qxp` (`src/file_qxd.c:68`): min=8, ext qxp.
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_qxp_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"qxp".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_MIN_FILESIZE) as *mut u64,
            port::QXP_MIN,
        );
    }
    1
}

/// `register_header_check_qxd` (`src/file_qxd.c:79`): 3 firmas.
pub unsafe extern "C" fn register_header_check_qxd_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            b"XPR3".as_ptr().cast::<c_void>(),
            4,
            header_check_qxd_impl,
            file_stat,
        );
        register_header_check(
            2,
            port::QXP_HEADER_BE.as_ptr().cast::<c_void>(),
            port::QXP_HEADER_BE.len() as c_uint,
            header_check_qxp_impl,
            file_stat,
        );
        register_header_check(
            2,
            port::QXP_HEADER_LE.as_ptr().cast::<c_void>(),
            port::QXP_HEADER_LE.len() as c_uint,
            header_check_qxp_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_qxd_impl, register_header_check_qxd_impl,
    file_hint_qxd, rust_anything_file_hint_qxd_obj,
    rust_anything_header_check_qxd, rust_anything_register_header_check_qxd,
    c"qxd", c"QuarkXpress Document", port::HINT_QXD
);

/// Getter harness de `header_check_qxp`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_qxp() -> HeaderCheckFn {
    header_check_qxp_impl
}

// ---------------------------------------------------------------------------
// ra
// ---------------------------------------------------------------------------

/// `header_check_ra` (`src/file_ra.c:97`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 68 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_ra_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(68)) };
    let Some(calc) = port::ra_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"ra".as_ptr());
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

/// `register_header_check_ra` (`src/file_ra.c:127`).
pub unsafe extern "C" fn register_header_check_ra_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::RA_HEADER.as_ptr().cast::<c_void>(),
            port::RA_HEADER.len() as c_uint,
            header_check_ra_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_ra_impl, register_header_check_ra_impl,
    file_hint_ra, rust_anything_file_hint_ra_obj,
    rust_anything_header_check_ra, rust_anything_register_header_check_ra,
    c"ra", c"Real Audio", port::HINT_RA
);

// ---------------------------------------------------------------------------
// r3d (+ data_check_r3d / file_rename_r3d transliterados)
// ---------------------------------------------------------------------------

/// `data_check_r3d` (`src/file_r3d.c:62`).
///
/// # Safety (C ABI)
/// `buffer` legible con `buffer_size` bytes y `rec` valido.
pub unsafe extern "C" fn data_check_r3d_impl(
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
        while calc + half >= file_size && calc + 8 <= file_size + half {
            let i = (calc + half - file_size) as usize;
            let slice =
                std::slice::from_raw_parts(buffer.add(i), (buffer_size as usize - i).min(8));
            match port::r3d_atom_step(slice, 0) {
                Some((atom_size, is_end)) => {
                    calc += atom_size;
                    if is_end {
                        // Fin de fichero: el C deja data_check=NULL.
                        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                        std::ptr::write_unaligned(
                            base.add(REC_DATA_CHECK) as *mut Option<DataCheckFn>,
                            None,
                        );
                        return DC_CONTINUE;
                    }
                }
                None => {
                    std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                    return DC_STOP;
                }
            }
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
    }
    DC_CONTINUE
}

/// `file_rename_r3d` (`src/file_r3d.c:112`): nombre desde 0x43
/// hasta NUL/dot, valido solo si todo es alfanumerico o '_'.
///
/// # Safety (C ABI)
/// `rec` valido con `filename` C-string en offset 0, como en C.
pub unsafe extern "C" fn file_rename_r3d_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let filename = (rec as *const u8).add(REC_FILENAME) as *const c_char;
        let file = fopen(filename, c"rb".as_ptr());
        if file.is_null() {
            return;
        }
        let mut buffer = [0u8; 512];
        let n = fread(buffer.as_mut_ptr().cast::<c_void>(), 1, buffer.len(), file);
        fclose(file);
        if n < port::R3D_NAME_OFF + 1 {
            return;
        }
        let mut i = port::R3D_NAME_OFF;
        while i < n {
            let b = buffer[i];
            if b == 0 || b == b'.' {
                break;
            }
            if !(b.is_ascii_alphanumeric() || b == b'_') {
                return;
            }
            i += 1;
        }
        file_rename(rec, buffer.as_ptr().cast::<c_void>(), i as c_int, port::R3D_NAME_OFF as c_int, std::ptr::null(), 1);
    }
}

/// `header_check_r3d` (`src/file_r3d.c:144`): v1.
///
/// # Safety (C ABI)
/// `buffer` con al menos 12 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_r3d_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(12)) };
    if !port::r3d_v1_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C. Bifurca tras el reset por blocksize.
    unsafe {
        reset_and_ext(file_recovery_new, c"r3d".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(
            base.add(REC_FILE_RENAME) as *mut FileRenameFn,
            file_rename_r3d_impl,
        );
        let blocksize = (base.add(REC_BLOCKSIZE) as *const c_uint).read_unaligned();
        if blocksize < 8 {
            return 1;
        }
        std::ptr::write_unaligned(
            base.add(REC_DATA_CHECK) as *mut DataCheckFn,
            data_check_r3d_impl,
        );
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_size,
        );
    }
    1
}

/// `header_check_r3d_v2` (`src/file_r3d.c:175`): simple.
///
/// # Safety (C ABI)
/// `buffer` con al menos 12 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_r3d_v2_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(12)) };
    if !port::r3d_v2_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"r3d".as_ptr()) };
    1
}

/// `register_header_check_r3d` (`src/file_r3d.c:188`): dos firmas.
pub unsafe extern "C" fn register_header_check_r3d_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            4,
            port::R3D_HEADER1.as_ptr().cast::<c_void>(),
            port::R3D_HEADER1.len() as c_uint,
            header_check_r3d_impl,
            file_stat,
        );
        register_header_check(
            4,
            port::R3D_HEADER2.as_ptr().cast::<c_void>(),
            port::R3D_HEADER2.len() as c_uint,
            header_check_r3d_v2_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_r3d_impl, register_header_check_r3d_impl,
    file_hint_r3d, rust_anything_file_hint_r3d_obj,
    rust_anything_header_check_r3d, rust_anything_register_header_check_r3d,
    c"r3d", c"RED r3d camera", port::HINT_R3D
);

/// Getter harness de `header_check_r3d_v2`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_r3d_v2() -> HeaderCheckFn {
    header_check_r3d_v2_impl
}

/// Getter harness de `data_check_r3d`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_r3d() -> DataCheckFn {
    data_check_r3d_impl
}

/// Getter harness de `file_rename_r3d`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_rename_r3d() -> FileRenameFn {
    file_rename_r3d_impl
}
