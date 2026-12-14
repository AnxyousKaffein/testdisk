//! C ABI de `src/setdate.c` + `src/hidden.c` + `src/autoset.c`, escrita
//! a mano (el bridge de rust-anything dejo las tres unidades keep-in-C
//! por ownership: `disk_t*`, punteros a `arch_*`, `time_t`).
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe Rust.
//!
//! La frontera reproduce fielmente el C, incluidos los efectos:
//! - `set_date`: llama a `utime(2)`; NULL -> -1 sin log; fallo ->
//!   `log_error` y -1.
//! - `is_hpa_or_dco`: lee `user_max`/`native_max`/`dco`/`device` de
//!   `disk_t` por offsets (medidos en x86_64 LP64, ver abajo) y emite
//!   los mismos `log_info`/`log_warning`/`log_flush` que el C.
//! - `autoset_unit`: escribe `disk->unit`; NULL es no-op; la identidad
//!   `disk->arch == &arch_gpt|&arch_humax|&arch_mac` usa los simbolos
//!   externos reales de los objetos C.
//!
//! Offsets de `disk_t`/`CHSgeometry_t` (Linux x86_64, LP64), medidos
//! compilando `offsetof` sobre `src/common.h` del repo:
//! `geom=256`, `CHSgeometry_t.heads_per_cylinder=+8`,
//! `sectors_per_head=+12`, `device=288`, `arch=368`, `user_max=400`,
//! `native_max=408`, `dco=416`, `unit=468`, `sizeof(disk_t)=480`.
//! Son los mismos que cualquier TU enlazada con `common.h` ve; si el
//! header cambiara, la verificacion enlazada lo cazaria (ADR-009).

pub mod port;

use std::ffi::{CStr, c_char, c_int};

#[repr(C)]
struct Utimbuf {
    actime: i64,
    modtime: i64,
}

unsafe extern "C" {
    fn utime(pathname: *const c_char, times: *const Utimbuf) -> c_int;
    fn log_redirect(level: std::ffi::c_uint, format: *const c_char, ...) -> c_int;
    fn log_flush() -> c_int;
    static arch_gpt: u8;
    static arch_humax: u8;
    static arch_mac: u8;
}

const LOG_LEVEL_INFO: std::ffi::c_uint = 1 << 3;
const LOG_LEVEL_WARNING: std::ffi::c_uint = 1 << 6;
const LOG_LEVEL_ERROR: std::ffi::c_uint = 1 << 7;

const DISK_GEOM: usize = 256;
const GEOM_HEADS: usize = 8;
const GEOM_SECTORS: usize = 12;
const DISK_DEVICE: usize = 288;
const DISK_ARCH: usize = 368;
const DISK_USER_MAX: usize = 400;
const DISK_NATIVE_MAX: usize = 408;
const DISK_DCO: usize = 416;
const DISK_UNIT: usize = 468;

// SAFETY: `disk` es un `disk_t*` valido (o NULL, comprobado por el
// llamante antes de llamar); los offsets son los de `common.h`.
unsafe fn disk_u64(disk: *const u8, off: usize) -> u64 {
    // SAFETY: ver el comentario del modulo; `off+8` dentro de `disk_t`.
    unsafe { (disk.add(off) as *const u64).read_unaligned() }
}

// SAFETY: como `disk_u64`.
unsafe fn disk_u32(disk: *const u8, off: usize) -> u32 {
    // SAFETY: ver el comentario del modulo.
    unsafe { (disk.add(off) as *const u32).read_unaligned() }
}

// SAFETY: como `disk_u64`; devuelve el puntero crudo almacenado.
unsafe fn disk_ptr(disk: *const u8, off: usize) -> *const u8 {
    // SAFETY: ver el comentario del modulo.
    unsafe { (disk.add(off) as *const *const u8).read_unaligned() }
}

/// `int set_date(const char *pathname, time_t actime, time_t modtime)` (`src/setdate.c:49`).
#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn set_date(
    pathname: *const c_char,
    actime: i64,
    modtime: i64,
) -> c_int {
    set_date_impl(pathname, actime, modtime)
}

/// `set_date` as `rust_anything_set_date`, for shadow builds beside the original.
// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_set_date(
    pathname: *const c_char,
    actime: i64,
    modtime: i64,
) -> c_int {
    set_date_impl(pathname, actime, modtime)
}

fn set_date_impl(pathname: *const c_char, actime: i64, modtime: i64) -> c_int {
    if pathname.is_null() {
        return -1;
    }
    let ut = Utimbuf {
        actime,
        modtime,
    };
    // SAFETY: `pathname` es la cadena C del llamante y `ut` vive en la pila.
    let r = unsafe { utime(pathname, &ut) };
    if r != 0 {
        // SAFETY: `pathname` valido durante la llamada, como en el C.
        unsafe {
            log_redirect(
                LOG_LEVEL_ERROR,
                c"ERROR: Couldn't set the file's date and time for %s\n".as_ptr(),
                pathname,
            );
        };
        return -1;
    }
    0
}

/// `int is_hpa_or_dco(const disk_t *disk)` (`src/hidden.c:32`).
#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn is_hpa_or_dco(disk: *const u8) -> c_int {
    is_hpa_or_dco_impl(disk)
}

/// `is_hpa_or_dco` as `rust_anything_is_hpa_or_dco`, for shadow builds beside the original.
// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_is_hpa_or_dco(disk: *const u8) -> c_int {
    is_hpa_or_dco_impl(disk)
}

fn is_hpa_or_dco_impl(disk: *const u8) -> c_int {
    // NULL es UB en C (desreferencia inmediata).
    // SAFETY: el contrato C exige un `disk_t` valido; la frontera no
    // comprueba NULL (mismo comportamiento que el original).
    let user_max = unsafe { disk_u64(disk, DISK_USER_MAX) };
    let native_max = unsafe { disk_u64(disk, DISK_NATIVE_MAX) };
    let dco = unsafe { disk_u64(disk, DISK_DCO) };
    let r = port::is_hpa_or_dco(user_max, native_max, dco);
    if r.dco_only_branch {
        // C: log_info("user_max=%llu dco=%llu\n", (unsigned long long)user_max, ...)
        // SAFETY: formato literal; argumentos escalares.
        unsafe {
            log_redirect(
                LOG_LEVEL_INFO,
                c"user_max=%llu dco=%llu\n".as_ptr(),
                std::ffi::c_ulonglong::from(user_max),
                std::ffi::c_ulonglong::from(dco),
            );
        };
    }
    if r.res > 0 {
        // SAFETY: `device` es el `char*` de `disk_t`, valido durante la llamada.
        let device = unsafe { disk_ptr(disk, DISK_DEVICE) };
        if r.res & 1 != 0 {
            // SAFETY: formato literal y `device` valido.
            unsafe {
                log_redirect(
                    LOG_LEVEL_WARNING,
                    c"%s: Host Protected Area (HPA) present.\n".as_ptr(),
                    device,
                );
            };
        }
        if r.res & 2 != 0 {
            // SAFETY: idem.
            unsafe {
                log_redirect(
                    LOG_LEVEL_WARNING,
                    c"%s: Device Configuration Overlay (DCO) present.\n".as_ptr(),
                    device,
                );
            };
        }
        // SAFETY: sin argumentos.
        unsafe {
            log_flush();
        };
    }
    r.res
}

/// `void autoset_unit(disk_t *disk)` (`src/autoset.c:40`).
#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn autoset_unit(disk: *mut u8) {
    autoset_unit_impl(disk)
}

/// `autoset_unit` as `rust_anything_autoset_unit`, for shadow builds beside the original.
// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_autoset_unit(disk: *mut u8) {
    autoset_unit_impl(disk)
}

fn autoset_unit_impl(disk: *mut u8) {
    if disk.is_null() {
        return;
    }
    // SAFETY: identidad de puntero contra los simbolos `arch_*`
    // reales enlazados; `disk` valido si no es NULL.
    let arch = unsafe { disk_ptr(disk, DISK_ARCH) };
    let sector_arch = arch == unsafe { &arch_gpt as *const u8 }
        || arch == unsafe { &arch_humax as *const u8 }
        || arch == unsafe { &arch_mac as *const u8 };
    // SAFETY: `disk` valido; geometria dentro de `geom`.
    let heads = unsafe { disk_u32(disk, DISK_GEOM + GEOM_HEADS) };
    let sectors = unsafe { disk_u32(disk, DISK_GEOM + GEOM_SECTORS) };
    let unit = port::autoset_unit_value(sector_arch, heads, sectors);
    // SAFETY: `disk->unit` es `int` escribible.
    unsafe { (*(disk.add(DISK_UNIT) as *mut c_int)) = unit };
}

// Mantiene `CStr` enlazado para lectores futuros de la frontera
// (documentacion de que `pathname`/`device` son cadenas C).
#[allow(dead_code)]
fn _cstr_marker(_: &CStr) {}
