//! C ABI de `src/file_ogg.c`, `src/file_pa.c`, `src/file_paf.c` y
//! `src/file_pap.c`, escrita a mano (mismo patron que `batch41-rs`:
//! el bridge dejo las unidades keep-in-C por ownership del callback
//! `header_check` y de `file_recovery_t`). Todo el `unsafe` vive en
//! este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `ogg`: guarda BOS con header_ignored; extension dinamica
//!   ogg/ogv; data_check propio transliterado; bifurca por
//!   blocksize>282 tras el reset.
//! - `pa`: calc=70+size sin chequeo de contenido; Size.
//! - `paf`/`pap`: simples sin chequeo (pap con max 1 MiB).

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
    fn header_ignored(file_recovery_new: *mut FileRecovery);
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

const REC_FILE_STAT: usize = 2088;
const REC_FILE_SIZE: usize = 2112;
const REC_EXTENSION: usize = 2120;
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

/// Genera check simple (reset+extension+1) + registro de una firma.
macro_rules! define_simple {
    ($check_impl:ident, $reg_impl:ident,
     $hint_name:ident, $shadow_name:ident,
     $getter_check:ident, $getter_reg:ident,
     $ext_c:expr, $desc_c:expr, $hint:expr, $sig_expr:expr) => {
        /// `header_check_*` simple (sin chequeo previo).
        ///
        /// # Safety (C ABI)
        /// `file_recovery_new` valido (2216 bytes); buffer ignorado.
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

/// Direccion del propio hint ogg segun la feature (para la guarda).
#[cfg(feature = "shadow")]
fn ogg_hint_addr() -> *const u8 {
    std::ptr::addr_of!(rust_anything_file_hint_ogg_obj) as *const u8
}
#[cfg(not(feature = "shadow"))]
fn ogg_hint_addr() -> *const u8 {
    std::ptr::addr_of!(file_hint_ogg) as *const u8
}

// ---------------------------------------------------------------------------
// ogg (+ data_check_ogg transliterado)
// ---------------------------------------------------------------------------

/// `data_check_ogg` (`src/file_ogg.c:57`).
///
/// # Safety (C ABI)
/// `buffer` legible con `buffer_size` bytes y `rec` valido.
pub unsafe extern "C" fn data_check_ogg_impl(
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
        while calc + half >= file_size && calc + 27 + 255 < file_size + half {
            let i = (calc + half - file_size) as usize;
            let slice =
                std::slice::from_raw_parts(buffer.add(i), (buffer_size as usize - i).min(27 + 255));
            match port::ogg_page_size(slice, 0) {
                Some(page_size) => {
                    calc += page_size as u64;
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

/// `header_check_ogg_aux` (`src/file_ogg.c:109`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 0x7f bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_ogg_aux_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let slice = std::slice::from_raw_parts(buffer, (buffer_size as usize).min(0x78 + 7));
        reset_file_recovery(file_recovery_new);
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, 0);
        let ext_c = if port::ogg_extension(slice) == "ogv" {
            c"ogv".as_ptr()
        } else {
            c"ogg".as_ptr()
        };
        std::ptr::write_unaligned(
            base.add(REC_EXTENSION) as *mut *const c_char,
            ext_c,
        );
        let blocksize = (base.add(REC_BLOCKSIZE) as *const c_uint).read_unaligned();
        if blocksize > 27 + 255 {
            std::ptr::write_unaligned(
                base.add(REC_DATA_CHECK) as *mut DataCheckFn,
                data_check_ogg_impl,
            );
            std::ptr::write_unaligned(
                base.add(REC_FILE_CHECK) as *mut FileCheckFn,
                file_check_size,
            );
        }
    }
    1
}

/// `header_check_ogg` (`src/file_ogg.c:137`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 0x7f bytes legibles, `file_recovery`
/// valido (su file_stat/file_check se leen) y `file_recovery_new`
/// valido, como exige el contrato del C.
pub unsafe extern "C" fn header_check_ogg_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C. Guarda: no-BOS y ya guardando un ogg.
    unsafe {
        let bos = std::slice::from_raw_parts(buffer, (buffer_size as usize).min(6));
        let is_bos = bos.get(5).copied().unwrap_or(0) & port::OGG_BOS_FLAG == port::OGG_BOS_FLAG;
        if !is_bos && !file_recovery.is_null() {
            let base_old = file_recovery as *const u8;
            let fstat = (base_old.add(REC_FILE_STAT) as *const *const u8).read_unaligned();
            let fcheck = (base_old.add(REC_FILE_CHECK) as *const *const u8).read_unaligned();
            if !fstat.is_null() && !fcheck.is_null() {
                let hint = (fstat.add(FSTAT_HINT) as *const *const u8).read_unaligned();
                if hint == ogg_hint_addr() {
                    header_ignored(file_recovery_new);
                    return 0;
                }
            }
        }
        header_check_ogg_aux_impl(buffer, buffer_size, file_recovery_new)
    }
}

/// `register_header_check_ogg` (`src/file_ogg.c:152`).
pub unsafe extern "C" fn register_header_check_ogg_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::OGG_HEADER.as_ptr().cast::<c_void>(),
            port::OGG_HEADER.len() as c_uint,
            header_check_ogg_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_ogg_impl, register_header_check_ogg_impl,
    file_hint_ogg, rust_anything_file_hint_ogg_obj,
    rust_anything_header_check_ogg, rust_anything_register_header_check_ogg,
    c"ogg", c"OGG audio", port::HINT_OGG
);

/// Getter harness de `data_check_ogg`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_ogg() -> DataCheckFn {
    data_check_ogg_impl
}

/// Firma de `header_check_ogg_aux` (sin recovery viejo).
pub type AuxCheckFn = unsafe extern "C" fn(*const u8, c_uint, *mut FileRecovery) -> c_int;

/// Getter harness de `header_check_ogg_aux`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_ogg_aux() -> AuxCheckFn {
    header_check_ogg_aux_impl
}

// ---------------------------------------------------------------------------
// pa
// ---------------------------------------------------------------------------

/// `header_check_pa` (`src/file_pa.c:58`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 20 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_pa_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(20)) };
    let Some(calc) = port::pa_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"pa".as_ptr());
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

/// `register_header_check_pa` (`src/file_pa.c:74`).
pub unsafe extern "C" fn register_header_check_pa_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::PA_HEADER.as_ptr().cast::<c_void>(),
            port::PA_HEADER.len() as c_uint,
            header_check_pa_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_pa_impl, register_header_check_pa_impl,
    file_hint_pa, rust_anything_file_hint_pa_obj,
    rust_anything_header_check_pa, rust_anything_register_header_check_pa,
    c"pa", c"PowerArchiver", port::HINT_PA
);

define_simple!(
    header_check_paf_impl, register_header_check_paf_impl,
    file_hint_paf, rust_anything_file_hint_paf_obj,
    rust_anything_header_check_paf, rust_anything_register_header_check_paf,
    c"paf", c"Personal Ancestral File", port::HINT_PAF, port::PAF_HEADER.as_slice()
);

define_simple!(
    header_check_pap_impl, register_header_check_pap_impl,
    file_hint_pap, rust_anything_file_hint_pap_obj,
    rust_anything_header_check_pap, rust_anything_register_header_check_pap,
    c"pap", c"Papyrus word file", port::HINT_PAP, port::PAP_HEADER.as_slice()
);
