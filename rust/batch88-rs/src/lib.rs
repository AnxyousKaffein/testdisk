//! C ABI del lote bac/berkeley/bfa/bkf/bld/bmp/bpg/bvr,
//! escrita a mano (mismo patron que `batch87-rs`). Todo el
//! `unsafe` vive en este fichero; `port.rs` es safe Rust.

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

/// `DC_CONTINUE`/`DC_STOP` (`src/filegen.h:45`).
const DC_CONTINUE: c_int = 1;
const DC_STOP: c_int = 2;
/// `LOG_LEVEL_ERROR` = 1<<7 en `src/log.h` (para log_error de bac).
const LOG_LEVEL_ERROR: c_uint = 1 << 7;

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
    fn file_check_size_min(rec: *mut FileRecovery);
    fn file_search_footer(
        rec: *mut FileRecovery,
        footer: *const c_void,
        footer_length: c_uint,
        extra_length: c_uint,
    );
    fn header_ignored(rec: *const FileRecovery);
    fn log_redirect(level: c_uint, format: *const c_char, ...) -> c_int;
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

const REC_EXTENSION: usize = 2120;
const REC_MINFS: usize = 2128;
const REC_FILE_SIZE: usize = 2112;
const REC_CALC: usize = 2160;
const REC_DATA_CHECK: usize = 2168;
const REC_FILE_CHECK: usize = 2176;
const REC_BLOCKSIZE: usize = 2204;
const REC_FILE_STAT: usize = 2088;
const FSTAT_HINT: usize = 8;

// SAFETY: `FileHint` solo se usa en estaticos const en C.
unsafe impl Sync for FileHint {}

/// Escribe extension+calc/minfs+checks tras reset.
/// # Safety (C ABI): `rec` valido (2216 bytes).
unsafe fn set_result(
    rec: *mut FileRecovery,
    ext: *const c_char,
    calc: Option<u64>,
    minfs: Option<u64>,
    data_check: Option<DataCheckFn>,
    file_check: Option<FileCheckFn>,
) {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        std::ptr::write_unaligned(base.add(REC_EXTENSION) as *mut *const c_char, ext);
        if let Some(c) = calc {
            std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, c);
        }
        if let Some(m) = minfs {
            std::ptr::write_unaligned(base.add(REC_MINFS) as *mut u64, m);
        }
        if let Some(dc) = data_check {
            std::ptr::write_unaligned(base.add(REC_DATA_CHECK) as *mut DataCheckFn, dc);
        }
        if let Some(fc) = file_check {
            std::ptr::write_unaligned(base.add(REC_FILE_CHECK) as *mut FileCheckFn, fc);
        }
    }
}

/// Dirección del propio hint bvr segun la feature (guarda).
#[cfg(feature = "shadow")]
fn bvr_hint_addr() -> *const u8 {
    std::ptr::addr_of!(rust_anything_file_hint_bvr_obj) as *const u8
}
#[cfg(not(feature = "shadow"))]
fn bvr_hint_addr() -> *const u8 {
    std::ptr::addr_of!(file_hint_bvr) as *const u8
}

/// `data_check_bac` (`src/file_bac.c`).
/// # Safety (C ABI): buffer legible con buffer_size bytes y rec valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn data_check_bac_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        let mut calc = (base.add(REC_CALC) as *const u64).read_unaligned();
        let file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let half = u64::from(buffer_size / 2);
        let slice = std::slice::from_raw_parts(buffer, buffer_size as usize);
        while calc + half >= file_size && calc + 0x18 < file_size + half {
            let i = (calc + half - file_size) as usize;
            match port::bac_block_step(slice, i) {
                Some(step) => calc += step,
                None => {
                    let _ = log_redirect(
                        LOG_LEVEL_ERROR,
                        b"file_bac.c: invalid block at %llu\n\0".as_ptr() as *const c_char,
                        calc,
                    );
                    std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                    return DC_STOP;
                }
            }
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
    }
    DC_CONTINUE
}

/// Paso comun de los 4 data_check_blend (le/be x 4/8).
/// # Safety (C ABI): buffer legible, rec valido.
unsafe fn data_check_blend_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
    hdr_size: u64,
    be: bool,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        let mut calc = (base.add(REC_CALC) as *const u64).read_unaligned();
        let file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let half = u64::from(buffer_size / 2);
        let slice = std::slice::from_raw_parts(buffer, buffer_size as usize);
        while calc + half >= file_size && calc + hdr_size < file_size + half {
            let i = (calc + half - file_size) as usize;
            if slice.get(i..i + 4) == Some(&port::BLEND_FOOTER[..]) {
                calc += hdr_size;
                std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                return DC_STOP;
            }
            let len = if be {
                slice
                    .get(i + 4..i + 8)
                    .map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
                    .unwrap_or(0)
            } else {
                slice
                    .get(i + 4..i + 8)
                    .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
                    .unwrap_or(0)
            };
            calc += hdr_size + u64::from(len);
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
    }
    DC_CONTINUE
}

/// `data_check_blend4le` (`src/file_bld.c`). # Safety como bac.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn data_check_blend4le_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { data_check_blend_impl(buffer, buffer_size, rec, 0x14, false) }
}
/// `data_check_blend8le` (`src/file_bld.c`). # Safety como bac.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn data_check_blend8le_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { data_check_blend_impl(buffer, buffer_size, rec, 0x18, false) }
}
/// `data_check_blend4be` (`src/file_bld.c`). # Safety como bac.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn data_check_blend4be_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { data_check_blend_impl(buffer, buffer_size, rec, 0x14, true) }
}
/// `data_check_blend8be` (`src/file_bld.c`). # Safety como bac.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn data_check_blend8be_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { data_check_blend_impl(buffer, buffer_size, rec, 0x18, true) }
}

/// `data_check_bvr` (`src/file_bvr.c`). # Safety como bac.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn data_check_bvr_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        let mut calc = (base.add(REC_CALC) as *const u64).read_unaligned();
        let file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let half = u64::from(buffer_size / 2);
        let slice = std::slice::from_raw_parts(buffer, buffer_size as usize);
        while calc + half >= file_size && calc + 16 < file_size + half {
            let i = (calc + half - file_size) as usize;
            if slice.get(i..i + 4) != Some(&b"BLUE"[..]) {
                std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                return DC_STOP;
            }
            let valp = slice
                .get(i + 12..i + 16)
                .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
                .unwrap_or(0);
            calc += 0x20 + u64::from(valp);
            if valp == 0 {
                std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                return DC_STOP;
            }
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
    }
    DC_CONTINUE
}

/// `file_check_bkf` (`src/file_bkf.c`): footer SFMB + extra 0x400-4.
/// # Safety (C ABI): rec valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_check_bkf_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        file_search_footer(rec, port::BKF_FOOTER.as_ptr().cast::<c_void>(), 4, 0x400 - 4);
    }
}

/// `header_check_bac` (`src/file_bac.c`). # Safety: buffer>=24, rec valido.
pub unsafe extern "C" fn header_check_bac_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let Some(bs) = port::accept_bac(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_result(new_rec, c"bac".as_ptr(), Some(0), Some(bs), None, None);
        let blocksize = ((new_rec as *const u8).add(REC_BLOCKSIZE) as *const c_uint).read_unaligned();
        if blocksize >= 0x18 {
            let base = new_rec as *mut u8;
            std::ptr::write_unaligned(
                base.add(REC_DATA_CHECK) as *mut DataCheckFn,
                data_check_bac_impl,
            );
            std::ptr::write_unaligned(
                base.add(REC_FILE_CHECK) as *mut FileCheckFn,
                file_check_size,
            );
        }
    }
    1
}

/// `header_check_berkeley_le` (`src/file_berkeley.c`). # Safety: rec valido.
pub unsafe extern "C" fn header_check_berkeley_le_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_result(new_rec, c"db".as_ptr(), None, Some(0xC + 8), None, None);
    }
    1
}

/// `header_check_bfa` (`src/file_bfa.c`). # Safety: buffer>=40, rec valido.
pub unsafe extern "C" fn header_check_bfa_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let Some(calc) = port::accept_bfa(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_result(new_rec, c"bfa".as_ptr(), Some(calc), None, None, Some(file_check_size_min));
    }
    1
}

/// `header_check_bkf` (`src/file_bkf.c`). # Safety: buffer>=52, rec valido.
pub unsafe extern "C" fn header_check_bkf_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    if !port::accept_bkf(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_result(new_rec, c"bkf".as_ptr(), None, Some(52), None, Some(file_check_bkf_impl));
    }
    1
}

/// `header_check_blend` (`src/file_bld.c`). # Safety: buffer>=8, rec valido.
pub unsafe extern "C" fn header_check_blend_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let b7 = slice.get(7).copied().unwrap_or(0);
    if b7 != b'_' && b7 != b'-' {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        let bs = ((new_rec as *const u8).add(REC_BLOCKSIZE) as *const c_uint).read_unaligned();
        if bs < 0x14 {
            set_result(new_rec, c"blend".as_ptr(), None, None, None, None);
            return 1;
        }
        let is_le = slice.get(8) == Some(&b'v');
        let dc: DataCheckFn = match (is_le, b7) {
            (true, b'_') => data_check_blend4le_impl,
            (true, _) => data_check_blend8le_impl,
            (false, b'_') => data_check_blend4be_impl,
            (false, _) => data_check_blend8be_impl,
        };
        set_result(new_rec, c"blend".as_ptr(), Some(12), None, Some(dc), Some(file_check_size));
    }
    1
}

/// `header_check_bmp` (`src/file_bmp.c`). # Safety: buffer>=18, rec valido.
pub unsafe extern "C" fn header_check_bmp_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let Some(calc) = port::accept_bmp(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_result(new_rec, c"bmp".as_ptr(), Some(calc), Some(65), Some(data_check_size), Some(file_check_size));
    }
    1
}

/// `header_check_bpg` (`src/file_bpg.c`). # Safety: buffer>=21, rec valido.
pub unsafe extern "C" fn header_check_bpg_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let Some(calc) = port::accept_bpg(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_result(new_rec, c"bpg".as_ptr(), Some(calc), None, Some(data_check_size), Some(file_check_size));
    }
    1
}

/// `header_check_bvr` (`src/file_bvr.c`). # Safety: rec valido.
pub unsafe extern "C" fn header_check_bvr_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe: c_uint,
    file_recovery: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (guarda de recovery viejo bvr).
    unsafe {
        if !file_recovery.is_null() {
            let base_old = file_recovery as *const u8;
            let fstat = (base_old.add(REC_FILE_STAT) as *const *const u8).read_unaligned();
            let fc = (base_old.add(REC_FILE_CHECK) as *const usize).read_unaligned();
            if !fstat.is_null() && fc != 0 {
                let hint = (fstat.add(FSTAT_HINT) as *const *const u8).read_unaligned();
                if hint == bvr_hint_addr() {
                    header_ignored(new_rec);
                    return 0;
                }
            }
        }
        reset_file_recovery(new_rec);
        set_result(new_rec, c"bvr".as_ptr(), None, None, Some(data_check_bvr_impl), Some(file_check_size));
    }
    1
}

/// Registros (orden de cada register_* C).
pub unsafe extern "C" fn register_header_check_bac_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        const BAC_SIG: [u8; 8] = [0, 0, 0, 0, b'B', b'B', b'0', b'2'];
        register_header_check(8, BAC_SIG.as_ptr().cast::<c_void>(), 8, header_check_bac_impl, file_stat);
    }
}
/// Registro berkeley (4 firmas en 0xC).
pub unsafe extern "C" fn register_header_check_berkeley_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0xC, port::SIG_BERKELEY_HASH8.as_ptr().cast::<c_void>(), 8, header_check_berkeley_le_impl, file_stat);
        register_header_check(0xC, port::SIG_BERKELEY_HASH9.as_ptr().cast::<c_void>(), 8, header_check_berkeley_le_impl, file_stat);
        register_header_check(0xC, port::SIG_BERKELEY_BTREE8.as_ptr().cast::<c_void>(), 8, header_check_berkeley_le_impl, file_stat);
        register_header_check(0xC, port::SIG_BERKELEY_BTREE9.as_ptr().cast::<c_void>(), 8, header_check_berkeley_le_impl, file_stat);
    }
}
/// Registro bfa.
pub unsafe extern "C" fn register_header_check_bfa_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0, port::SIG_BFA.as_ptr().cast::<c_void>(), 8, header_check_bfa_impl, file_stat);
    }
}
/// Registro bkf.
pub unsafe extern "C" fn register_header_check_bkf_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0, port::SIG_BKF.as_ptr().cast::<c_void>(), 4, header_check_bkf_impl, file_stat);
    }
}
/// Registro blend.
pub unsafe extern "C" fn register_header_check_blend_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0, port::SIG_BLEND.as_ptr().cast::<c_void>(), 7, header_check_blend_impl, file_stat);
    }
}
/// Registro bmp.
pub unsafe extern "C" fn register_header_check_bmp_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0, port::SIG_BMP.as_ptr().cast::<c_void>(), 2, header_check_bmp_impl, file_stat);
    }
}
/// Registro bpg.
pub unsafe extern "C" fn register_header_check_bpg_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0, port::SIG_BPG.as_ptr().cast::<c_void>(), 4, header_check_bpg_impl, file_stat);
    }
}
/// Registro bvr.
pub unsafe extern "C" fn register_header_check_bvr_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0, port::SIG_BVR.as_ptr().cast::<c_void>(), 8, header_check_bvr_impl, file_stat);
    }
}

/// Genera estatico + getters harness para un formato.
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
        /// Getter harness.
        #[unsafe(no_mangle)]
        pub extern "C" fn $getter_check() -> HeaderCheckFn { $impl_check }
        /// Getter harness del registro.
        #[unsafe(no_mangle)]
        pub extern "C" fn $getter_reg(f: *mut FileStat) {
            // SAFETY: contrato C.
            unsafe { $impl_reg(f) };
        }
    };
}

define_hint!(header_check_bac_impl, register_header_check_bac_impl,
    file_hint_bac, rust_anything_file_hint_bac_obj,
    rust_anything_header_check_bac, rust_anything_register_header_check_bac,
    c"bac", c"Bacula backup", port::HINT_BAC);
define_hint!(header_check_berkeley_le_impl, register_header_check_berkeley_impl,
    file_hint_berkeley, rust_anything_file_hint_berkeley_obj,
    rust_anything_header_check_berkeley, rust_anything_register_header_check_berkeley,
    c"db", c"Berkeley DB (Little Endian)", port::HINT_BERKELEY);
define_hint!(header_check_bfa_impl, register_header_check_bfa_impl,
    file_hint_bfa, rust_anything_file_hint_bfa_obj,
    rust_anything_header_check_bfa, rust_anything_register_header_check_bfa,
    c"bfa", c"Blowfish Advanced CS", port::HINT_BFA);
define_hint!(header_check_bkf_impl, register_header_check_bkf_impl,
    file_hint_bkf, rust_anything_file_hint_bkf_obj,
    rust_anything_header_check_bkf, rust_anything_register_header_check_bkf,
    c"bkf", c"MS Backup file", port::HINT_BKF);
define_hint!(header_check_blend_impl, register_header_check_blend_impl,
    file_hint_blend, rust_anything_file_hint_blend_obj,
    rust_anything_header_check_blend, rust_anything_register_header_check_blend,
    c"blend", c"blender", port::HINT_BLEND);
define_hint!(header_check_bmp_impl, register_header_check_bmp_impl,
    file_hint_bmp, rust_anything_file_hint_bmp_obj,
    rust_anything_header_check_bmp, rust_anything_register_header_check_bmp,
    c"bmp", c"BMP bitmap image", port::HINT_BMP);
define_hint!(header_check_bpg_impl, register_header_check_bpg_impl,
    file_hint_bpg, rust_anything_file_hint_bpg_obj,
    rust_anything_header_check_bpg, rust_anything_register_header_check_bpg,
    c"bpg", c"Better Portable Graphics image", port::HINT_BPG);
define_hint!(header_check_bvr_impl, register_header_check_bvr_impl,
    file_hint_bvr, rust_anything_file_hint_bvr_obj,
    rust_anything_header_check_bvr, rust_anything_register_header_check_bvr,
    c"bvr", c"Blue Iris DVR", port::HINT_BVR);

/// Getters harness de data_checks.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_bac() -> DataCheckFn { data_check_bac_impl }
/// Getter blend4le.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_blend4le() -> DataCheckFn { data_check_blend4le_impl }
/// Getter blend8le.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_blend8le() -> DataCheckFn { data_check_blend8le_impl }
/// Getter blend4be.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_blend4be() -> DataCheckFn { data_check_blend4be_impl }
/// Getter blend8be.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_blend8be() -> DataCheckFn { data_check_blend8be_impl }
/// Getter bvr.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_bvr() -> DataCheckFn { data_check_bvr_impl }
/// Getter file_check_bkf.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_bkf() -> FileCheckFn { file_check_bkf_impl }
