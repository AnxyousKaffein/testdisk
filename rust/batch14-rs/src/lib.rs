//! C ABI de `src/file_dump.c`, `src/file_dv.c`, `src/file_dvi.c` y
//! `src/file_dvr.c`, escrita a mano (mismo patron que `batch13-rs`:
//! el bridge dejo las unidades keep-in-C por ownership del callback
//! `header_check` y de `file_recovery_t`). Todo el `unsafe` vive en
//! este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma(s)
//! exacta(s), y checks fieles:
//! - `dump`: exige c_type==1 antes del reset; fija time=le32@4.
//! - `dv`: patron DV + guarda por hint/file_check (header_ignored);
//!   fija file_check NTSC/PAL segun buffer[3] y data_check si
//!   blocksize>=8. data/file checks DV transliterados (fseeko/fread).
//! - `dvi`: min=0x15+buffer[0x14] sin chequeo.
//! - `dvr`: XVID@8 + guarda por hint (return 0 seco); min=0x10.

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

unsafe extern "C" {
    fn register_header_check(
        offset: c_uint,
        value: *const c_void,
        length: c_uint,
        header_check: HeaderCheckFn,
        file_stat: *mut FileStat,
    );
    fn reset_file_recovery(file_recovery: *mut FileRecovery);
    fn header_ignored(rec_new: *const FileRecovery);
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
const REC_TIME: usize = 2104;
const REC_FILE_SIZE: usize = 2112;
const REC_EXTENSION: usize = 2120;
const REC_MIN_FILESIZE: usize = 2128;
const REC_CALC: usize = 2160;
const REC_DATA_CHECK: usize = 2168;
const REC_FILE_CHECK: usize = 2176;
const REC_BLOCKSIZE: usize = 2204;
const REC_FILE_STAT: usize = 2088;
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

/// Direccion del propio hint `dv`/`dvr` segun la feature (guardas).
#[cfg(feature = "shadow")]
fn dv_hint_addr() -> *const u8 {
    std::ptr::addr_of!(rust_anything_file_hint_dv_obj) as *const u8
}
#[cfg(not(feature = "shadow"))]
fn dv_hint_addr() -> *const u8 {
    std::ptr::addr_of!(file_hint_dv) as *const u8
}
#[cfg(feature = "shadow")]
fn dvr_hint_addr() -> *const u8 {
    std::ptr::addr_of!(rust_anything_file_hint_dvr_obj) as *const u8
}
#[cfg(not(feature = "shadow"))]
fn dvr_hint_addr() -> *const u8 {
    std::ptr::addr_of!(file_hint_dvr) as *const u8
}

/// `true` si `old` viene del mismo hint (para las guardas dv/dvr).
///
/// # Safety (C ABI)
/// `old` valido segun contrato (puede ser de ceros).
unsafe fn old_from_hint(old: *const FileRecovery, want: *const u8, need_fcheck: bool) -> bool {
    // SAFETY: contrato C.
    unsafe {
        let base = old as *const u8;
        let fstat = (base.add(REC_FILE_STAT) as *const *const u8).read_unaligned();
        if fstat.is_null() {
            return false;
        }
        if need_fcheck {
            let fc = (base.add(REC_FILE_CHECK) as *const usize).read_unaligned();
            if fc == 0 {
                return false;
            }
        }
        let hint = (fstat.add(FSTAT_HINT) as *const *const u8).read_unaligned();
        hint == want
    }
}

// ---------------------------------------------------------------------------
// dump
// ---------------------------------------------------------------------------

/// `header_check_dump` (`src/file_dump.c:135`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 8 bytes legibles (sizeof(dump_struct) por
/// contrato) y `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_dump_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza (c_type != TS_TAPE).
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(8))
    };
    let Some(old_date) = port::dump_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C. extension "dump" (sin DJGPP en este build).
    unsafe {
        reset_and_ext(file_recovery_new, c"dump".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_TIME) as *mut i64,
            i64::from(old_date),
        );
    }
    1
}

/// `register_header_check_dump` (`src/file_dump.c:151`): dos firmas.
pub unsafe extern "C" fn register_header_check_dump_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C (new_fs siempre en este build: sin FRAMAC).
    unsafe {
        register_header_check(
            0x18,
            port::DUMP_SIG_OLD.as_ptr().cast::<c_void>(),
            4,
            header_check_dump_impl,
            file_stat,
        );
        register_header_check(
            0x18,
            port::DUMP_SIG_NEW.as_ptr().cast::<c_void>(),
            4,
            header_check_dump_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_dump_impl, register_header_check_dump_impl,
    file_hint_dump, rust_anything_file_hint_dump_obj,
    rust_anything_header_check_dump, rust_anything_register_header_check_dump,
    c"dump", c"Dump/Restore archive", port::HINT_DUMP
);

// ---------------------------------------------------------------------------
// dv (+ data_check/file_check NTSC/PAL transliterados)
// ---------------------------------------------------------------------------

/// `data_check_NTSC`/`PAL` generica (`src/file_dv.c:56,137`).
///
/// # Safety (C ABI)
/// `rec` valido con calc/file_size coherentes y buffer legible.
unsafe fn dv_data_check(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
    frame: u64,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let buf = std::slice::from_raw_parts(buffer, buffer_size as usize);
        let base = rec as *mut u8;
        let mut calc = (base.add(REC_CALC) as *const u64).read_unaligned();
        let file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let half = u64::from(buffer_size / 2);
        while calc + half >= file_size && calc + 8 < file_size + half {
            let i = (calc + half - file_size) as usize;
            if i + 8 > buf.len() {
                break;
            }
            if buf[i] == 0x1f
                && buf[i + 1] == 0x07
                && buf[i + 2] == 0x00
                && buf[i + 5] == 0x78
                && buf[i + 6] == 0x78
                && buf[i + 7] == 0x78
            {
                calc += frame;
                std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
            } else {
                std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                return port::DC_STOP;
            }
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
    }
    port::DC_CONTINUE
}

/// `data_check_NTSC` (`src/file_dv.c:56`).
///
/// # Safety (C ABI)
/// Ver `dv_data_check`.
pub unsafe extern "C" fn data_check_ntsc_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { dv_data_check(buffer, buffer_size, rec, port::DV_FRAME_NTSC) }
}

/// `data_check_PAL` (`src/file_dv.c:137`).
///
/// # Safety (C ABI)
/// Ver `dv_data_check`.
pub unsafe extern "C" fn data_check_pal_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { dv_data_check(buffer, buffer_size, rec, port::DV_FRAME_PAL) }
}

/// `file_check_dv_NTSC`/`PAL` generica (`src/file_dv.c:84,165`):
/// retrunca a multiplos de frame verificando el nibble de status.
///
/// # Safety (C ABI)
/// `rec` valido con `handle` FILE* abierto y `file_size` puesto.
unsafe fn dv_file_check(rec: *mut FileRecovery, frame: u64) {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        let handle = (base.add(REC_HANDLE) as *const *mut c_void).read_unaligned();
        let file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let mut fs = file_size / frame * frame;
        let mut header = [0u8; 512];
        if fseeko(handle, 0, SEEK_SET) < 0
            || fread(header.as_mut_ptr().cast::<c_void>(), 512, 1, handle) != 1
        {
            return;
        }
        if fs > 0 {
            fs -= frame;
        }
        if fs > 0 {
            fs -= frame;
        }
        let want = header[1] & 0x0f;
        let mut buf = vec![0u8; frame as usize];
        while fs < file_size && fseeko(handle, fs as i64, SEEK_SET) >= 0 {
            if fread(buf.as_mut_ptr().cast::<c_void>(), frame as usize, 1, handle) != 1 {
                std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, fs);
                return;
            }
            let mut i = 1usize;
            while i < buf.len() {
                if (buf[i] & 0x0f) != want {
                    std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, fs);
                    return;
                }
                i += 0x50;
            }
            fs += frame;
        }
        std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, fs);
    }
}

/// `file_check_dv_NTSC` (`src/file_dv.c:84`).
///
/// # Safety (C ABI)
/// Ver `dv_file_check`.
pub unsafe extern "C" fn file_check_dv_ntsc_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe { dv_file_check(rec, port::DV_FRAME_NTSC) };
}

/// `file_check_dv_PAL` (`src/file_dv.c:165`).
///
/// # Safety (C ABI)
/// Ver `dv_file_check`.
pub unsafe extern "C" fn file_check_dv_pal_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe { dv_file_check(rec, port::DV_FRAME_PAL) };
}

/// `header_check_dv` (`src/file_dv.c:219`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 8 bytes legibles, `file_recovery` valido
/// (su file_stat/file_check se leen) y `file_recovery_new` valido.
pub unsafe extern "C" fn header_check_dv_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= 8); sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(8))
    };
    if !port::dv_prefix_ok(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        if old_from_hint(file_recovery, dv_hint_addr(), true) {
            header_ignored(file_recovery_new);
            return 0;
        }
        let pal = port::dv_is_pal(slice);
        reset_and_ext(file_recovery_new, c"dv".as_ptr());
        let base = file_recovery_new as *mut u8;
        let (fc_ntsc, fc_pal): (FileCheckFn, FileCheckFn) =
            (file_check_dv_ntsc_impl, file_check_dv_pal_impl);
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            if pal { fc_pal } else { fc_ntsc },
        );
        let blocksize = (base.add(REC_BLOCKSIZE) as *const c_uint).read_unaligned();
        if blocksize >= 8 {
            std::ptr::write_unaligned(
                base.add(REC_DATA_CHECK) as *mut DataCheckFn,
                if pal {
                    data_check_pal_impl
                } else {
                    data_check_ntsc_impl
                },
            );
        }
    }
    1
}

/// `register_header_check_dv` (`src/file_dv.c:249`).
pub unsafe extern "C" fn register_header_check_dv_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::DV_HEADER.as_ptr().cast::<c_void>(),
            port::DV_HEADER.len() as c_uint,
            header_check_dv_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_dv_impl, register_header_check_dv_impl,
    file_hint_dv, rust_anything_file_hint_dv_obj,
    rust_anything_header_check_dv, rust_anything_register_header_check_dv,
    c"dv", c"DIF Digital Video", port::HINT_DV
);

/// Getter harness de `data_check_NTSC`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_ntsc() -> DataCheckFn {
    data_check_ntsc_impl
}

/// Getter harness de `data_check_PAL`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_pal() -> DataCheckFn {
    data_check_pal_impl
}

/// Getter harness de `file_check_dv_NTSC`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_dv_ntsc() -> FileCheckFn {
    file_check_dv_ntsc_impl
}

/// Getter harness de `file_check_dv_PAL`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_dv_pal() -> FileCheckFn {
    file_check_dv_pal_impl
}

// ---------------------------------------------------------------------------
// dvi
// ---------------------------------------------------------------------------

/// `header_check_dvi` (`src/file_dvi.c:53`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 0x15 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_dvi_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= 0x15); sin chequeo de contenido.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(0x15))
    };
    let Some(min_fs) = port::dvi_min(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"dvi".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, min_fs);
    }
    1
}

/// `register_header_check_dvi` (`src/file_dvi.c:62`).
pub unsafe extern "C" fn register_header_check_dvi_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::DVI_HEADER.as_ptr().cast::<c_void>(),
            port::DVI_HEADER.len() as c_uint,
            header_check_dvi_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_dvi_impl, register_header_check_dvi_impl,
    file_hint_dvi, rust_anything_file_hint_dvi_obj,
    rust_anything_header_check_dvi, rust_anything_register_header_check_dvi,
    c"dvi", c"TeX DVI", port::HINT_DVI
);

// ---------------------------------------------------------------------------
// dvr
// ---------------------------------------------------------------------------

/// `header_check_dvr` (`src/file_dvr.c:53`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 12 bytes legibles, `file_recovery` valido
/// (su file_stat se lee) y `file_recovery_new` valido.
pub unsafe extern "C" fn header_check_dvr_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= 12); sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(12))
    };
    if !port::dvr_xvid_ok(slice) {
        return 0;
    }
    // SAFETY: contrato C. Sin header_ignored (return 0 seco), como el C.
    unsafe {
        if old_from_hint(file_recovery, dvr_hint_addr(), false) {
            return 0;
        }
        reset_and_ext(file_recovery_new, c"dvr".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, port::DVR_MIN);
    }
    1
}

/// `register_header_check_dvr` (`src/file_dvr.c:69`).
pub unsafe extern "C" fn register_header_check_dvr_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            c"RT60".as_ptr().cast::<c_void>(),
            4,
            header_check_dvr_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_dvr_impl, register_header_check_dvr_impl,
    file_hint_dvr, rust_anything_file_hint_dvr_obj,
    rust_anything_header_check_dvr, rust_anything_register_header_check_dvr,
    c"dvr", c"RT60", port::HINT_DVR
);
