//! C ABI de `src/file_ico.c`, `src/file_idx.c`, `src/file_ifo.c` y
//! `src/file_imb.c`, escrita a mano (mismo patron que `batch28-rs`:
//! el bridge dejo las unidades keep-in-C por ownership del callback
//! `header_check` y de `file_recovery_t`). Todo el `unsafe` vive en
//! este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma(s)
//! exacta(s), y checks fieles:
//! - `ico`: nueve firmas; validacion completa del directorio.
//! - `idx`: RT60@0x18 + guarda por data_check propio; su
//!   data_check (pasos de 0x30) transliterado.
//! - `ifo`: firmas VMG/VTS; calc=(ls_IFO+1)*2048 + Size.
//! - `imb`: min=16, firma en offset 1, sin chequeo de contenido.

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
const REC_MIN_FILESIZE: usize = 2128;
const REC_CALC: usize = 2160;
const REC_DATA_CHECK: usize = 2168;
const REC_FILE_CHECK: usize = 2176;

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
// ico
// ---------------------------------------------------------------------------

/// `header_check_ico` (`src/file_ico.c:89`).
///
/// # Safety (C ABI)
/// `buffer` legible con `buffer_size` bytes y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_ico_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(6 + 16 * 9))
    };
    let Some(calc) = port::ico_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"ico".as_ptr());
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

/// `register_header_check_ico` (`src/file_ico.c:162`): nueve firmas.
pub unsafe extern "C" fn register_header_check_ico_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C (todas salvo FRAMAC; aqui siempre).
    unsafe {
        for sig in port::ICO_SIGS.iter() {
            register_header_check(
                0,
                sig.as_ptr().cast::<c_void>(),
                6,
                header_check_ico_impl,
                file_stat,
            );
        }
    }
}

define_hint!(
    header_check_ico_impl, register_header_check_ico_impl,
    file_hint_ico, rust_anything_file_hint_ico_obj,
    rust_anything_header_check_ico, rust_anything_register_header_check_ico,
    c"ico", c"Windows Icon", port::HINT_ICO
);

// ---------------------------------------------------------------------------
// idx (+ data_check_idx transliterado)
// ---------------------------------------------------------------------------

/// `data_check_idx` (`src/file_idx.c:52`): pasos de 0x30 con RT60.
///
/// # Safety (C ABI)
/// `rec` valido con calc/file_size coherentes y buffer legible.
pub unsafe extern "C" fn data_check_idx_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    let base = rec as *mut u8;
    // SAFETY: contrato C.
    unsafe {
        let buf = std::slice::from_raw_parts(buffer, buffer_size as usize);
        let mut calc = (base.add(REC_CALC) as *const u64).read_unaligned();
        let file_size = (base.add(2112) as *const u64).read_unaligned();
        let half = u64::from(buffer_size / 2);
        while calc + half >= file_size && calc + 4 < file_size + half {
            let i = (calc + half - file_size) as usize;
            if i + 4 > buf.len() {
                break;
            }
            if &buf[i..i + 4] != b"RT60" {
                std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                return port::DC_STOP;
            }
            calc += port::IDX_STEP;
            std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
    }
    port::DC_CONTINUE
}

/// `header_check_idx` (`src/file_idx.c:79`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 0x22 bytes legibles, `file_recovery`
/// valido (su data_check se compara) y `file_recovery_new` valido.
pub unsafe extern "C" fn header_check_idx_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= 0x22); sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(0x1c))
    };
    if !port::idx_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C. Guarda: si ya viene de data_check_idx, 0.
    unsafe {
        let dc = ((file_recovery as *const u8).add(REC_DATA_CHECK) as *const DataCheckFn)
            .read_unaligned();
        if dc == data_check_idx_impl {
            return 0;
        }
        reset_and_ext(file_recovery_new, c"idx".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(
            base.add(REC_DATA_CHECK) as *mut DataCheckFn,
            data_check_idx_impl,
        );
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, port::IDX_STEP);
    }
    1
}

/// `register_header_check_idx` (`src/file_idx.c:94`).
pub unsafe extern "C" fn register_header_check_idx_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            c"RT60".as_ptr().cast::<c_void>(),
            4,
            header_check_idx_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_idx_impl, register_header_check_idx_impl,
    file_hint_idx, rust_anything_file_hint_idx_obj,
    rust_anything_header_check_idx, rust_anything_register_header_check_idx,
    c"idx", c"RT60", port::HINT_IDX
);

/// Getter harness de `data_check_idx`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_idx() -> DataCheckFn {
    data_check_idx_impl
}

// ---------------------------------------------------------------------------
// ifo
// ---------------------------------------------------------------------------

/// `header_check_ifo` (`src/file_ifo.c:61`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 32 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_ifo_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= sizeof(ifo_hdr)=32); sin chequeo.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(32))
    };
    let calc = port::ifo_calculated(slice).unwrap_or(2048);
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"ifo".as_ptr());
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

/// `register_header_check_ifo` (`src/file_ifo.c:74`): VMG + VTS.
pub unsafe extern "C" fn register_header_check_ifo_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C (VTS siempre en este build: sin FRAMAC).
    unsafe {
        register_header_check(
            0,
            port::IFO_SIG_VMG.as_ptr().cast::<c_void>(),
            12,
            header_check_ifo_impl,
            file_stat,
        );
        register_header_check(
            0,
            port::IFO_SIG_VTS.as_ptr().cast::<c_void>(),
            12,
            header_check_ifo_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_ifo_impl, register_header_check_ifo_impl,
    file_hint_ifo, rust_anything_file_hint_ifo_obj,
    rust_anything_header_check_ifo, rust_anything_register_header_check_ifo,
    c"ifo", c"DVD Video manager or title set", port::HINT_IFO
);

// ---------------------------------------------------------------------------
// imb
// ---------------------------------------------------------------------------

/// `header_check_imb` (`src/file_imb.c:52`): min=16, sin chequeo.
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_imb_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"imb".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_MIN_FILESIZE) as *mut u64,
            port::IMB_MIN,
        );
    }
    1
}

/// `register_header_check_imb` (`src/file_imb.c:62`): firma en 1.
pub unsafe extern "C" fn register_header_check_imb_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            1,
            port::IMB_HEADER.as_ptr().cast::<c_void>(),
            port::IMB_HEADER.len() as c_uint,
            header_check_imb_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_imb_impl, register_header_check_imb_impl,
    file_hint_imb, rust_anything_file_hint_imb_obj,
    rust_anything_header_check_imb, rust_anything_register_header_check_imb,
    c"imb", c"Incredimail", port::HINT_IMB
);
