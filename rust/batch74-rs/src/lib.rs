//! C ABI de `src/file_png.c`, `src/file_swf.c` y `src/file_spe.c`,
//! escrita a mano (mismo patron que `batch73-rs`: el bridge dejo
//! las unidades keep-in-C por ownership del callback
//! `header_check` y de `file_recovery_t`). Todo el `unsafe` vive
//! en este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `png`: TRES checks; guarda doc con header_ignored_adv
//!   (hint externa en shadow); data png/mng transliterados;
//!   file_check_png iterativo sobre el handle.
//! - `swf`: TRES checks; read_SB transliterado; rama zlib de
//!   swfc NO compilada en este arbol (HAVE_LIBZ undef).
//! - `spe`: validacion completa con calc; firma en 0xbb4.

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

/// `DC_CONTINUE`/`DC_STOP`/`DC_ERROR` (`src/filegen.h:45`).
const DC_CONTINUE: c_int = 1;
const DC_STOP: c_int = 2;
const DC_ERROR: c_int = 3;
const PNG_MIN: u64 = 16;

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
    fn file_check_size_max(rec: *mut FileRecovery);
    fn header_ignored_adv(
        file_recovery: *const FileRecovery,
        file_recovery_new: *mut FileRecovery,
    ) -> c_int;
    #[link_name = "fseek"]
    fn libc_fseek(stream: *mut c_void, offset: std::ffi::c_long, whence: c_int) -> c_int;
    #[link_name = "fread"]
    fn libc_fread(ptr: *mut c_void, size: usize, nmemb: usize, stream: *mut c_void) -> usize;
    #[cfg(feature = "shadow")]
    static file_hint_doc: FileHint;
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
const REC_FILE_STAT: usize = 2088;
const REC_FILE_SIZE: usize = 2112;
const REC_EXTENSION: usize = 2120;
const REC_MIN_FILESIZE: usize = 2128;
const REC_OFFSET_OK: usize = 2136;
const REC_OFFSET_ERROR: usize = 2144;
const REC_CALC: usize = 2160;
const REC_DATA_CHECK: usize = 2168;
const REC_FILE_CHECK: usize = 2176;
const REC_BLOCKSIZE: usize = 2204;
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

// ---------------------------------------------------------------------------
// png (+ data_check_png/mng y file_check_png transliterados)
// ---------------------------------------------------------------------------

/// `data_check_png` (`src/file_png.c:221`) con tag fin parametric.
unsafe fn png_data_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
    end_tag: &[u8; 4],
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        let mut calc = (base.add(REC_CALC) as *const u64).read_unaligned();
        let file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let half = u64::from(buffer_size / 2);
        let slice = std::slice::from_raw_parts(buffer, buffer_size as usize);
        loop {
            match port::png_data_step(slice, calc, file_size, half, end_tag) {
                port::PngStep::None => break,
                port::PngStep::Error => {
                    std::ptr::write_unaligned(base.add(REC_OFFSET_ERROR) as *mut u64, calc + 7);
                    std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                    return DC_ERROR;
                }
                port::PngStep::Skip(new_calc) => {
                    let is_end = slice
                        .get((calc + half - file_size) as usize + 4
                            ..(calc + half - file_size) as usize + 8)
                        == Some(&end_tag[..]);
                    if is_end {
                        calc = new_calc;
                        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                        return DC_STOP;
                    }
                    std::ptr::write_unaligned(base.add(REC_OFFSET_OK) as *mut u64, calc + 7);
                    calc = new_calc;
                    std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                }
            }
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
    }
    DC_CONTINUE
}

/// `data_check_png` (`src/file_png.c:221`).
///
/// # Safety (C ABI)
/// `buffer` legible con `buffer_size` bytes y `rec` valido.
pub unsafe extern "C" fn data_check_png_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { png_data_impl(buffer, buffer_size, rec, b"IEND") }
}

/// `data_check_mng` (`src/file_png.c:180`).
///
/// # Safety (C ABI) como data_check_png.
pub unsafe extern "C" fn data_check_mng_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { png_data_impl(buffer, buffer_size, rec, b"MEND") }
}

/// `file_check_png` (`src/file_png.c:118`): camina chunks desde
/// 8 revalidando cada IHDR; file_size=0 en error.
///
/// # Safety (C ABI)
/// `rec` valido con `handle` FILE* abierto posicionable.
pub unsafe extern "C" fn file_check_png_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        let calc = (base.add(REC_CALC) as *const u64).read_unaligned();
        let mut file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        if file_size < calc {
            std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, 0);
            return;
        }
        file_size = 8;
        std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, file_size);
        let handle = (base.add(REC_HANDLE) as *const *mut c_void).read_unaligned();
        if handle.is_null() {
            std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, 0);
            return;
        }
        loop {
            let mut chunk = [0u8; 8];
            if libc_fseek(handle, file_size as std::ffi::c_long, 0) != 0
                || libc_fread(chunk.as_mut_ptr().cast::<c_void>(), 8, 1, handle) != 1
            {
                std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, 0);
                return;
            }
            let length =
                u32::from_be_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]) as u64;
            file_size += 12 + length;
            std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, file_size);
            if file_size >= 0x8000_0000_0000_0000 {
                return;
            }
            if &chunk[4..8] == b"IEND" {
                return;
            }
            if &chunk[4..8] == b"IHDR" {
                let mut ihdr = [0u8; 13];
                if libc_fread(ihdr.as_mut_ptr().cast::<c_void>(), 13, 1, handle) != 1 {
                    std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, 0);
                    return;
                }
                if !port::png_check_ihdr(&ihdr) {
                    std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, 0);
                    return;
                }
            }
        }
    }
}

/// Chunk-type alfabetico en buffer[12..16] (como el C).
fn png_first_chunk_alpha(slice: &[u8]) -> bool {
    slice.get(12..16).is_some_and(port::png_chunk_type_alpha)
}

/// `header_check_jng` (`src/file_png.c:265`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 16 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_jng_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(16)) };
    if !png_first_chunk_alpha(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe { png_finish(file_recovery_new, b"jng\0", data_check_png_impl, false) };
    1
}

/// `header_check_mng` (`src/file_png.c:294`).
///
/// # Safety (C ABI) como header_check_jng.
pub unsafe extern "C" fn header_check_mng_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(16)) };
    if !png_first_chunk_alpha(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe { png_finish(file_recovery_new, b"mng\0", data_check_mng_impl, false) };
    1
}

/// `header_check_png` (`src/file_png.c:323`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 29 bytes legibles, `file_recovery`
/// valido (su file_stat se lee) y `file_recovery_new` valido.
pub unsafe extern "C" fn header_check_png_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(29)) };
    if !png_first_chunk_alpha(slice) {
        return 0;
    }
    if slice.get(12..16) == Some(&b"IHDR"[..])
        && !port::png_check_ihdr(slice.get(16..29).unwrap_or(&[]))
    {
        return 0;
    }
    // SAFETY: contrato C. Guarda: viejo doc -> header_ignored_adv.
    #[cfg(feature = "shadow")]
    unsafe {
        if !file_recovery.is_null() {
            let base_old = file_recovery as *const u8;
            let fstat = (base_old.add(REC_FILE_STAT) as *const *const u8).read_unaligned();
            if !fstat.is_null() {
                let hint = (fstat.add(FSTAT_HINT) as *const *const u8).read_unaligned();
                if hint == std::ptr::addr_of!(file_hint_doc) as *const u8
                    && header_ignored_adv(file_recovery, file_recovery_new) == 0
                {
                    return 0;
                }
            }
        }
    }
    // SAFETY: contrato C.
    unsafe { png_finish(file_recovery_new, b"png\0", data_check_png_impl, true) };
    1
}

/// reset + extension + min=16; si blocksize>=8 fija la cadena.
///
/// # Safety (C ABI)
/// `rec` valido (2216 bytes).
unsafe fn png_finish(
    rec: *mut FileRecovery,
    ext: &[u8],
    data_check: DataCheckFn,
    use_png_file_check: bool,
) {
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(rec, ext.as_ptr() as *const c_char);
        let base = rec as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, PNG_MIN);
        let blocksize = (base.add(REC_BLOCKSIZE) as *const c_uint).read_unaligned();
        if blocksize >= 8 {
            std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, 8);
            std::ptr::write_unaligned(base.add(REC_DATA_CHECK) as *mut DataCheckFn, data_check);
            let fc: FileCheckFn = if use_png_file_check {
                file_check_png_impl
            } else {
                file_check_size
            };
            std::ptr::write_unaligned(base.add(REC_FILE_CHECK) as *mut FileCheckFn, fc);
        }
    }
}

/// `register_header_check_png` (`src/file_png.c:359`): 3 firmas.
pub unsafe extern "C" fn register_header_check_png_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::JNG_HEADER.as_ptr().cast::<c_void>(),
            port::JNG_HEADER.len() as c_uint,
            header_check_jng_impl,
            file_stat,
        );
        register_header_check(
            0,
            port::MNG_HEADER.as_ptr().cast::<c_void>(),
            port::MNG_HEADER.len() as c_uint,
            header_check_mng_impl,
            file_stat,
        );
        register_header_check(
            0,
            port::PNG_HEADER.as_ptr().cast::<c_void>(),
            port::PNG_HEADER.len() as c_uint,
            header_check_png_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_png_impl, register_header_check_png_impl,
    file_hint_png, rust_anything_file_hint_png_obj,
    rust_anything_header_check_png, rust_anything_register_header_check_png,
    c"png", c"Portable/JPEG/Multiple-Image Network Graphics", port::HINT_PNG
);

/// Getter harness de `header_check_mng`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_mng() -> HeaderCheckFn {
    header_check_mng_impl
}

/// Getter harness de `header_check_jng`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_jng() -> HeaderCheckFn {
    header_check_jng_impl
}

/// Getter harness de `data_check_png`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_png() -> DataCheckFn {
    data_check_png_impl
}

/// Getter harness de `data_check_mng`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_mng() -> DataCheckFn {
    data_check_mng_impl
}

/// Getter harness de `file_check_png`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_png() -> FileCheckFn {
    file_check_png_impl
}

// ---------------------------------------------------------------------------
// swf (tres checks; swfc sin rama zlib en este arbol)
// ---------------------------------------------------------------------------

/// `header_check_swfc` (`src/file_swf.c:132`): variante activa
/// sin HAVE_LIBZ (la validacion RECT/zlib no se compila aqui).
///
/// # Safety (C ABI)
/// `buffer` con al menos 512 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_swfc_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let version_ok = slice.get(3).is_some_and(|v| (6..=20).contains(v));
    let cmf_ok = slice.get(8).is_some_and(|b| (b & 0x0f) == 8);
    if !version_ok || !cmf_ok {
        return 0;
    }
    let Some(calc) = slice
        .get(port::SWF_SIZE_OFF..port::SWF_SIZE_OFF + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    else {
        return 0;
    };
    if calc < 9 {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, b"swc\0".as_ptr() as *const c_char);
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, u64::from(calc));
        std::ptr::write_unaligned(base.add(REC_DATA_CHECK) as *mut DataCheckFn, data_check_size);
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_size_max,
        );
    }
    1
}

/// `header_check_swf` (`src/file_swf.c:218`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 8 bytes legibles (RECT en 8..) y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_swf_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    if !port::swf_rect_ok(slice, 3) {
        return 0;
    }
    let calc = u64::from(u32::from_le_bytes([
        slice[port::SWF_SIZE_OFF],
        slice[port::SWF_SIZE_OFF + 1],
        slice[port::SWF_SIZE_OFF + 2],
        slice[port::SWF_SIZE_OFF + 3],
    ]));
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"swf".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
        std::ptr::write_unaligned(base.add(REC_DATA_CHECK) as *mut DataCheckFn, data_check_size);
        std::ptr::write_unaligned(base.add(REC_FILE_CHECK) as *mut FileCheckFn, file_check_size);
    }
    1
}

/// `header_check_swfz` (`src/file_swf.c:265`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 17 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_swfz_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(port::SWFZ_HEADER_SIZE))
    };
    let Some(calc) = port::swfz_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"swf".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
        std::ptr::write_unaligned(base.add(REC_DATA_CHECK) as *mut DataCheckFn, data_check_size);
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_size_max,
        );
    }
    1
}

/// `register_header_check_swf` (`src/file_swf.c:286`): 3 firmas.
pub unsafe extern "C" fn register_header_check_swf_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            b"CWS".as_ptr().cast::<c_void>(),
            3,
            header_check_swfc_impl,
            file_stat,
        );
        register_header_check(
            0,
            b"FWS".as_ptr().cast::<c_void>(),
            3,
            header_check_swf_impl,
            file_stat,
        );
        register_header_check(
            0,
            b"ZWS".as_ptr().cast::<c_void>(),
            3,
            header_check_swfz_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_swf_impl, register_header_check_swf_impl,
    file_hint_swf, rust_anything_file_hint_swf_obj,
    rust_anything_header_check_swf, rust_anything_register_header_check_swf,
    c"swf", c"Macromedia Flash (Compiled)", port::HINT_SWF
);

/// Getter harness de `header_check_swfc`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_swfc() -> HeaderCheckFn {
    header_check_swfc_impl
}

/// Getter harness de `header_check_swfz`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_swfz() -> HeaderCheckFn {
    header_check_swfz_impl
}

// ---------------------------------------------------------------------------
// spe
// ---------------------------------------------------------------------------

/// `header_check_spe` (`src/file_spe.c:280`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 4100 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_spe_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let Some(calc) = port::spe_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"spe".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, port::SPE_MIN);
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
        std::ptr::write_unaligned(base.add(REC_DATA_CHECK) as *mut DataCheckFn, data_check_size);
        std::ptr::write_unaligned(base.add(REC_FILE_CHECK) as *mut FileCheckFn, file_check_size);
    }
    1
}

/// `register_header_check_spe` (`src/file_spe.c:316`).
pub unsafe extern "C" fn register_header_check_spe_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0xbb4,
            port::SPE_HEADER.as_ptr().cast::<c_void>(),
            port::SPE_HEADER.len() as c_uint,
            header_check_spe_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_spe_impl, register_header_check_spe_impl,
    file_hint_spe, rust_anything_file_hint_spe_obj,
    rust_anything_header_check_spe, rust_anything_register_header_check_spe,
    c"spe", c"WinSpec bitmap image", port::HINT_SPE
);
