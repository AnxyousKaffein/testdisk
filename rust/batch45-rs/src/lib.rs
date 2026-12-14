//! C ABI de `src/file_pfx.c`, `src/file_pgdump.c`,
//! `src/file_plist.c` y `src/file_plr.c`, escrita a mano (mismo
//! patron que `batch44-rs`: el bridge dejo las unidades
//! keep-in-C por ownership del callback `header_check` y de
//! `file_recovery_t`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `pfx`: cabecera DER; calc=be16+4; Size compartidos.
//! - `pgdump`: intSize en 1..=32 antes del reset.
//! - `plist`: guarda adv solo si el recovery viejo es qbb o
//!   sqlite (hints externas enlazadas, como el C).
//! - `plr`: calc FIJO 1856 + Size, sin chequeo.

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
    fn header_ignored_adv(old: *const FileRecovery, new: *mut FileRecovery) -> c_int;
    /// `file_hint_qbb` real (cruce entre unidades, como el C).
    #[link_name = "file_hint_qbb"]
    static FILE_HINT_QBB_EXT: FileHint;
    /// `file_hint_sqlite` real (de `file_sql.c`).
    #[link_name = "file_hint_sqlite"]
    static FILE_HINT_SQLITE_EXT: FileHint;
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
const REC_EXTENSION: usize = 2120;
const REC_CALC: usize = 2160;
const REC_DATA_CHECK: usize = 2168;
const REC_FILE_CHECK: usize = 2176;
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
// pfx
// ---------------------------------------------------------------------------

/// `header_check_pfx` (`src/file_pfx.c:75`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 9 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_pfx_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(9)) };
    let Some(calc) = port::pfx_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"pfx".as_ptr());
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

/// `register_header_check_pfx` (`src/file_pfx.c:96`).
pub unsafe extern "C" fn register_header_check_pfx_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            11,
            port::PFX_OID.as_ptr().cast::<c_void>(),
            port::PFX_OID.len() as c_uint,
            header_check_pfx_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_pfx_impl, register_header_check_pfx_impl,
    file_hint_pfx, rust_anything_file_hint_pfx_obj,
    rust_anything_header_check_pfx, rust_anything_register_header_check_pfx,
    c"pfx", c"PKCS#12 keys", port::HINT_PFX
);

// ---------------------------------------------------------------------------
// pgdump
// ---------------------------------------------------------------------------

/// `header_check_pgdump` (`src/file_pgdump.c:105`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 43 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_pgdump_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(port::PGDUMP_HDR_SIZE))
    };
    if !port::pgdump_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe { reset_and_ext(file_recovery_new, c"dump".as_ptr()) };
    1
}

/// `register_header_check_pgdump` (`src/file_pgdump.c:117`).
pub unsafe extern "C" fn register_header_check_pgdump_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            b"PGDMP".as_ptr().cast::<c_void>(),
            5,
            header_check_pgdump_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_pgdump_impl, register_header_check_pgdump_impl,
    file_hint_pgdump, rust_anything_file_hint_pgdump_obj,
    rust_anything_header_check_pgdump, rust_anything_register_header_check_pgdump,
    c"dump", c"Postgresql Binary Dump", port::HINT_PGDUMP
);

// ---------------------------------------------------------------------------
// plist (guarda qbb/sqlite)
// ---------------------------------------------------------------------------

/// `header_check_plist` (`src/file_plist.c:56`).
///
/// # Safety (C ABI)
/// `file_recovery` valido (su file_stat se lee) y
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_plist_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C. Guarda: recovery viejo qbb/sqlite -> adv.
    unsafe {
        if !file_recovery.is_null() {
            let base_old = file_recovery as *const u8;
            let fstat = (base_old.add(REC_FILE_STAT) as *const *const u8).read_unaligned();
            if !fstat.is_null() {
                let hint = (fstat.add(FSTAT_HINT) as *const *const u8).read_unaligned();
                let is_qbb = hint == std::ptr::addr_of!(FILE_HINT_QBB_EXT) as *const u8;
                let is_sqlite = hint == std::ptr::addr_of!(FILE_HINT_SQLITE_EXT) as *const u8;
                if (is_qbb || is_sqlite)
                    && header_ignored_adv(file_recovery, file_recovery_new) == 0
                {
                    return 0;
                }
            }
        }
        reset_and_ext(file_recovery_new, c"plist".as_ptr());
    }
    1
}

/// `register_header_check_plist` (`src/file_plist.c:76`).
pub unsafe extern "C" fn register_header_check_plist_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            b"bplist00".as_ptr().cast::<c_void>(),
            8,
            header_check_plist_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_plist_impl, register_header_check_plist_impl,
    file_hint_plist, rust_anything_file_hint_plist_obj,
    rust_anything_header_check_plist, rust_anything_register_header_check_plist,
    c"plist", c"Apple binary property list", port::HINT_PLIST
);

// ---------------------------------------------------------------------------
// plr (calc fijo 1856)
// ---------------------------------------------------------------------------

/// `header_check_plr` (`src/file_plr.c:52`): calc fijo + Size.
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_plr_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"plr".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, port::PLR_CALC);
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

/// `register_header_check_plr` (`src/file_plr.c:64`).
pub unsafe extern "C" fn register_header_check_plr_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::PLR_HEADER.as_ptr().cast::<c_void>(),
            port::PLR_HEADER.len() as c_uint,
            header_check_plr_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_plr_impl, register_header_check_plr_impl,
    file_hint_plr, rust_anything_file_hint_plr_obj,
    rust_anything_header_check_plr, rust_anything_register_header_check_plr,
    c"plr", c"Terraria Player File", port::HINT_PLR
);
