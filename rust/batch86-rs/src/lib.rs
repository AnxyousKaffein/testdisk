//! C ABI del lote afdesign/ahn/aif/als/amd/amr/apa/ape,
//! escrita a mano (mismo patron que `batch85-rs`). Todo el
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

// SAFETY: `FileHint` solo se usa en estaticos const en C.
unsafe impl Sync for FileHint {}

/// Escribe extension+calc+checks tras reset.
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

/// `data_check_amr` (`src/file_amr.c`).
/// # Safety (C ABI): buffer legible con buffer_size bytes y rec valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn data_check_amr_impl(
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
        while calc + half >= file_size && calc + 4 < file_size + half {
            let i = (calc + half - file_size) as usize;
            let b0 = slice.get(i).copied().unwrap_or(0);
            let next3 = slice.get(i + 1..i + 4).unwrap_or(&[]);
            match port::amr_frame_step(b0, next3) {
                Some(step) => calc += step,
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

/// `file_check_als` (`src/file_als.c`): footer propio + extra 7.
/// # Safety (C ABI): rec valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_check_als_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        file_search_footer(
            rec,
            port::ALS_FOOTER.as_ptr().cast::<c_void>(),
            port::ALS_FOOTER.len() as c_uint,
            7,
        );
    }
}

/// `header_check_afdesign` (`src/file_afdesign.c`).
/// # Safety (C ABI): buffer>=72, rec valido.
pub unsafe extern "C" fn header_check_afdesign_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let Some(minfs) = port::accept_afdesign(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_result(new_rec, c"afdesign".as_ptr(), None, Some(minfs), None, None);
    }
    1
}

/// `header_check_ahn` (`src/file_ahn.c`). # Safety: buffer>=4, rec valido.
pub unsafe extern "C" fn header_check_ahn_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    if !port::accept_ahn(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_result(new_rec, c"ahn".as_ptr(), None, None, None, None);
    }
    1
}

/// `header_check_aif` (`src/file_aif.c`). # Safety: buffer>=16, rec valido.
pub unsafe extern "C" fn header_check_aif_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let Some((ext, calc)) = port::accept_aif(slice) else {
        return 0;
    };
    let ext_ptr = if ext == "iff" { c"iff".as_ptr() } else { c"aif".as_ptr() };
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_result(new_rec, ext_ptr, Some(calc), None, Some(data_check_size), Some(file_check_size));
    }
    1
}

/// `header_check_als` (`src/file_als.c`). # Safety: buffer>=24, rec valido.
pub unsafe extern "C" fn header_check_als_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    if slice.get(11..11 + port::SIG_ALS_HDR2.len()) != Some(&port::SIG_ALS_HDR2[..]) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_result(new_rec, c"als".as_ptr(), None, None, None, Some(file_check_als_impl));
    }
    1
}

/// `header_check_amd` (`src/file_amd.c`). # Safety: buffer>=20, rec valido.
pub unsafe extern "C" fn header_check_amd_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let ext = port::amd_extension(slice);
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_result(
            new_rec,
            if ext == "atd" { c"atd".as_ptr() } else { c"amd".as_ptr() },
            None, None, None, None,
        );
    }
    1
}

/// `header_check_amt` (`src/file_amd.c`). # Safety: buffer>=25, rec valido.
pub unsafe extern "C" fn header_check_amt_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let ext = port::amt_extension(slice);
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_result(
            new_rec,
            if ext == "att" { c"att".as_ptr() } else { c"amt".as_ptr() },
            None, None, None, None,
        );
    }
    1
}

/// `header_check_amr` (`src/file_amr.c`). # Safety: buffer>=10, rec valido.
pub unsafe extern "C" fn header_check_amr_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let b6 = slice.get(6).copied().unwrap_or(0);
    if (b6 & 0x83) != 0 {
        return 0;
    }
    if b6 == 0
        && slice.get(7) == Some(&0)
        && slice.get(8) == Some(&0)
        && slice.get(9) == Some(&0)
    {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_result(
            new_rec,
            c"amr".as_ptr(),
            Some(6),
            None,
            Some(data_check_amr_impl),
            Some(file_check_size),
        );
    }
    1
}

/// `header_check_apa` (`src/file_apa.c`). # Safety: rec valido.
pub unsafe extern "C" fn header_check_apa_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_result(new_rec, c"apa".as_ptr(), None, None, None, None);
    }
    1
}

/// `header_check_ape` (`src/file_ape.c`). # Safety: buffer>=32, rec valido.
pub unsafe extern "C" fn header_check_ape_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    if !port::accept_ape(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_result(new_rec, c"ape".as_ptr(), None, None, None, None);
    }
    1
}

/// Registros (orden de cada register_* C).
pub unsafe extern "C" fn register_header_check_afdesign_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0, port::SIG_AFDESIGN.as_ptr().cast::<c_void>(), 4, header_check_afdesign_impl, file_stat);
    }
}
/// Registro ahn.
pub unsafe extern "C" fn register_header_check_ahn_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(8, port::SIG_AHN_MAGIC.as_ptr().cast::<c_void>(), 10, header_check_ahn_impl, file_stat);
    }
}
/// Registro aif.
pub unsafe extern "C" fn register_header_check_aif_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0, b"FORM".as_ptr().cast::<c_void>(), 4, header_check_aif_impl, file_stat);
    }
}
/// Registro als.
pub unsafe extern "C" fn register_header_check_als_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0, port::SIG_ALS_HDR.as_ptr().cast::<c_void>(), 5, header_check_als_impl, file_stat);
    }
}
/// Registro amd+amt (2 firmas).
pub unsafe extern "C" fn register_header_check_amd_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0, port::SIG_AMD.as_ptr().cast::<c_void>(), 16, header_check_amd_impl, file_stat);
        register_header_check(0, port::SIG_AMT.as_ptr().cast::<c_void>(), 20, header_check_amt_impl, file_stat);
    }
}
/// Registro amr.
pub unsafe extern "C" fn register_header_check_amr_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0, port::SIG_AMR.as_ptr().cast::<c_void>(), 6, header_check_amr_impl, file_stat);
    }
}
/// Registro apa.
pub unsafe extern "C" fn register_header_check_apa_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(8, port::SIG_APA_MAGIC.as_ptr().cast::<c_void>(), 16, header_check_apa_impl, file_stat);
    }
}
/// Registro ape.
pub unsafe extern "C" fn register_header_check_ape_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0, port::SIG_APE.as_ptr().cast::<c_void>(), 4, header_check_ape_impl, file_stat);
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

define_hint!(header_check_afdesign_impl, register_header_check_afdesign_impl,
    file_hint_afdesign, rust_anything_file_hint_afdesign_obj,
    rust_anything_header_check_afdesign, rust_anything_register_header_check_afdesign,
    c"afdesign", c"afdesign", port::HINT_AFDESIGN);
define_hint!(header_check_ahn_impl, register_header_check_ahn_impl,
    file_hint_ahn, rust_anything_file_hint_ahn_obj,
    rust_anything_header_check_ahn, rust_anything_register_header_check_ahn,
    c"ahn", c"Ahnenblatt", port::HINT_AHN);
define_hint!(header_check_aif_impl, register_header_check_aif_impl,
    file_hint_aif, rust_anything_file_hint_aif_obj,
    rust_anything_header_check_aif, rust_anything_register_header_check_aif,
    c"aif", c"Audio Interchange File Format", port::HINT_AIF);
define_hint!(header_check_als_impl, register_header_check_als_impl,
    file_hint_als, rust_anything_file_hint_als_obj,
    rust_anything_header_check_als, rust_anything_register_header_check_als,
    c"als", c"Ableton Live Sets", port::HINT_ALS);
define_hint!(header_check_amd_impl, register_header_check_amd_impl,
    file_hint_amd, rust_anything_file_hint_amd_obj,
    rust_anything_header_check_amd, rust_anything_register_header_check_amd,
    c"amd", c"AlphaCAM (amd/amt/atd/att)", port::HINT_AMD);
define_hint!(header_check_amr_impl, register_header_check_amr_impl,
    file_hint_amr, rust_anything_file_hint_amr_obj,
    rust_anything_header_check_amr, rust_anything_register_header_check_amr,
    c"amr", c"Adaptive Multi-Rate", port::HINT_AMR);
define_hint!(header_check_apa_impl, register_header_check_apa_impl,
    file_hint_apa, rust_anything_file_hint_apa_obj,
    rust_anything_header_check_apa, rust_anything_register_header_check_apa,
    c"apa", c"APA Style Helper", port::HINT_APA);
define_hint!(header_check_ape_impl, register_header_check_ape_impl,
    file_hint_ape, rust_anything_file_hint_ape_obj,
    rust_anything_header_check_ape, rust_anything_register_header_check_ape,
    c"ape", c"Monkey's Audio compressed format", port::HINT_APE);

/// Getter harness de `header_check_amt`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_amt() -> HeaderCheckFn {
    header_check_amt_impl
}
/// Getter harness de `data_check_amr`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_amr() -> DataCheckFn {
    data_check_amr_impl
}
/// Getter harness de `file_check_als`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_als() -> FileCheckFn {
    file_check_als_impl
}
