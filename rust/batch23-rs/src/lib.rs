//! C ABI de `src/file_fos.c`, `src/file_found.c`,
//! `src/file_freeway.c` y `src/file_fwd.c`, escrita a mano (mismo
//! patron que `batch22-rs`: el bridge dejo las unidades keep-in-C
//! por ownership de los callbacks y de las listas enlazadas).
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `fos`: reset+extension+min=0x10.
//! - `found`: particion de la lista transliterada sobre punteros
//!   crudos (layout alloc_data_t medido: list@0 next@0 prev@8,
//!   start@16 end@24 file_stat@32 data@40, sizeof=48).
//! - `freeway`/`fwd`: reset+extension+1, sin chequeo.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

/// `file_stat_t` opaco (solo se asigna como puntero).
pub type FileStat = c_void;
/// Firma del callback C de `header_check`.
pub type HeaderCheckFn = unsafe extern "C" fn(
    *const u8,
    c_uint,
    c_uint,
    *const c_void,
    *mut c_void,
) -> c_int;

unsafe extern "C" {
    fn register_header_check(
        offset: c_uint,
        value: *const c_void,
        length: c_uint,
        header_check: HeaderCheckFn,
        file_stat: *mut FileStat,
    );
    fn reset_file_recovery(file_recovery: *mut c_void);
    fn malloc(size: usize) -> *mut c_void;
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

// SAFETY: `FileHint` solo se usa en los estaticos `file_hint_*` (const
// en C, nunca escritos tras la inicializacion estatica); los punteros
// apuntan a literales inmutables. Compartirlos entre hilos es seguro.
unsafe impl Sync for FileHint {}

/// reset + extension, como en C.
///
/// # Safety (C ABI)
/// `rec` valido (2216 bytes) segun contrato.
unsafe fn reset_and_ext(rec: *mut c_void, ext: *const c_char) {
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

type HeaderCheckSig = unsafe extern "C" fn(
    *const u8,
    c_uint,
    c_uint,
    *const c_void,
    *mut c_void,
) -> c_int;

// ---------------------------------------------------------------------------
// fos
// ---------------------------------------------------------------------------

/// `header_check_fos` (`src/file_fos.c:52`): reset + min=0x10.
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_fos_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const c_void,
    file_recovery_new: *mut c_void,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"fos".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_MIN_FILESIZE) as *mut u64,
            port::FOS_MIN,
        );
    }
    1
}

/// `register_header_check_fos` (`src/file_fos.c:62`): longitud 11
/// (el literal tiene 12; el C registra solo "FO4_SAVEGAM").
pub unsafe extern "C" fn register_header_check_fos_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            c"FO4_SAVEGAME".as_ptr().cast::<c_void>(),
            11,
            header_check_fos_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_fos_impl, register_header_check_fos_impl,
    file_hint_fos, rust_anything_file_hint_fos_obj,
    rust_anything_header_check_fos, rust_anything_register_header_check_fos,
    c"fos", c"Fallout 4 Savegame", port::HINT_FOS
);

// ---------------------------------------------------------------------------
// freeway / fwd (simples)
// ---------------------------------------------------------------------------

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
            _file_recovery: *const c_void,
            file_recovery_new: *mut c_void,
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

define_simple!(
    header_check_freeway_impl, register_header_check_freeway_impl,
    file_hint_freeway, rust_anything_file_hint_freeway_obj,
    rust_anything_header_check_freeway, rust_anything_register_header_check_freeway,
    c"freeway", c"Freeway 5 Pro", port::HINT_FREEWAY, port::FREEWAY_HEADER.as_slice()
);
define_simple!(
    header_check_fwd_impl, register_header_check_fwd_impl,
    file_hint_fwd, rust_anything_file_hint_fwd_obj,
    rust_anything_header_check_fwd, rust_anything_register_header_check_fwd,
    c"fwd", c"FRWD Sports Computer", port::HINT_FWD, &b"FRWD0120"[..]
);

// ---------------------------------------------------------------------------
// found (particion de la lista de espacios de busqueda)
// ---------------------------------------------------------------------------

const ADDR_LIST_NEXT: usize = 0;
const ADDR_LIST_PREV: usize = 8;
const ADDR_START: usize = 16;
const ADDR_END: usize = 24;
const ADDR_FILE_STAT: usize = 32;
const ADDR_DATA: usize = 40;
const ALLOC_DATA_SIZE: usize = 48;

// SAFETY: helpers de punteros crudos sobre `alloc_data_t`; el
// contrato es el de `file_found` en C (nodos validos de la lista).
unsafe fn ad_u64(p: *const u8, off: usize) -> u64 {
    // SAFETY: ver el contrato.
    unsafe { (p.add(off) as *const u64).read_unaligned() }
}
unsafe fn ad_set_u64(p: *mut u8, off: usize, v: u64) {
    // SAFETY: ver el contrato.
    unsafe { (p.add(off) as *mut u64).write_unaligned(v) };
}
unsafe fn ad_ptr(p: *const u8, off: usize) -> *mut u8 {
    // SAFETY: ver el contrato.
    unsafe { (p.add(off) as *const *mut u8).read_unaligned() }
}
unsafe fn ad_set_ptr(p: *mut u8, off: usize, v: *mut u8) {
    // SAFETY: ver el contrato.
    unsafe { (p.add(off) as *mut *mut u8).write_unaligned(v) };
}

/// `td_list_add(new, head)` (`src/list.h:168`): inserta tras `head`.
///
/// # Safety (C ABI)
/// `new`/`head` nodos validos y enlazados como en C.
unsafe fn td_list_add(new: *mut u8, head: *mut u8) {
    // SAFETY: contrato de la lista circular.
    unsafe {
        let next = ad_ptr(head, ADDR_LIST_NEXT);
        ad_set_ptr(new, ADDR_LIST_NEXT, next);
        ad_set_ptr(new, ADDR_LIST_PREV, head);
        ad_set_ptr(next, ADDR_LIST_PREV, new);
        ad_set_ptr(head, ADDR_LIST_NEXT, new);
    }
}

/// `alloc_data_t *file_found(alloc_data_t *cur, uint64_t offset, file_stat_t *fs)`
/// (`src/file_found.c:46`): transliterado completo.
///
/// # Safety (C ABI)
/// `cur` es NULL o un nodo `alloc_data_t` (48B) de la lista de
/// espacios; `file_stat` es el puntero a asignar (puede ser NULL).
#[unsafe(no_mangle)]
pub extern "C" fn file_found(
    cur: *mut c_void,
    offset: u64,
    file_stat: *mut FileStat,
) -> *mut c_void {
    if cur.is_null() {
        return cur;
    }
    let base = cur as *mut u8;
    // SAFETY: contrato C; offsets medidos en `alloc_data_t`.
    unsafe {
        let start = ad_u64(base, ADDR_START);
        let end = ad_u64(base, ADDR_END);
        match port::file_found_case(Some(start), end, offset) {
            port::FoundCase::Null | port::FoundCase::Outside => cur,
            port::FoundCase::AtStart => {
                ad_set_ptr(base, ADDR_FILE_STAT, file_stat.cast::<u8>());
                ad_set_u64(base, ADDR_DATA, 1);
                cur
            }
            port::FoundCase::Split => {
                let next = malloc(ALLOC_DATA_SIZE) as *mut u8;
                // Como el C: copia completa, luego recorta el actual.
                std::ptr::copy_nonoverlapping(base, next, ALLOC_DATA_SIZE);
                ad_set_u64(base, ADDR_END, offset - 1);
                ad_set_u64(next, ADDR_START, offset);
                ad_set_ptr(next, ADDR_FILE_STAT, file_stat.cast::<u8>());
                ad_set_u64(next, ADDR_DATA, 1);
                td_list_add(next, base);
                next.cast::<c_void>()
            }
        }
    }
}

/// `file_found` as `rust_anything_file_found`, for shadow builds.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_found(
    cur: *mut c_void,
    offset: u64,
    file_stat: *mut FileStat,
) -> *mut c_void {
    file_found(cur, offset, file_stat)
}
