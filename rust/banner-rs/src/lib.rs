//! C ABI de `src/suspend_no.c` + `src/tbanner.c` + `src/pbanner.c`,
//! escrita a mano (el bridge de rust-anything dejo las tres unidades
//! keep-in-C por ownership: `j_common_ptr` de libjpeg, `WINDOW*` de
//! ncurses). Todo el `unsafe` vive en este fichero; `port.rs` es safe
//! Rust sin estado.
//!
//! - `suspend_memory`/`resume_memory` (`src/suspend_no.c`): el manager
//!   no-libjpeg no toca `cinfo`: `suspend` es vacio y `resume`
//!   devuelve -1. Se exportan siempre (el llamante en `file_jpg.c`
//!   los usa tal cual).
//! - Banners (`src/tbanner.c`/`src/pbanner.c`): solo existen con
//!   `HAVE_NCURSES` en C. Aqui van tras la feature `ncurses` (igual
//!   que el `#ifdef`): sin la feature son no-op con la firma correcta
//!   (en C sin ncurses las funciones ni existen; un no-op enlazable es
//!   lo unico verificable sin ncurses y no cambia el comportamiento
//!   de un binario que no las llama). Con la feature, la secuencia es
//!   transliterada: `wclear`, `keypad(TRUE)`, `wmove(0,0)`,
//!   `wprintw` del banner corto; en `aff_copy`: `wmove(1,0)`+autor,
//!   `wmove(2,0)`+URL. El C NO llama a `wrefresh` en ninguno de los
//!   dos (verificado contra `tbanner.c`/`pbanner.c` enlazados): se
//!   reproduce tal cual.
//!
//! `aff_copy`/`aff_copy_short` no pueden coexistir TestDisk+PhotoRec en
//! un mismo enlace (mismos nombres C): esta crate elige el texto con
//! la feature `photorec` (PhotoRec, con `\n` tras la fecha) o por
//! defecto TestDisk (sin `\n`), igual que C enlaza `tbanner.c` o
//! `pbanner.c` segun el binario. Cada variante se verifica enlazada
//! por separado en el harness.

pub mod port;

use std::ffi::{c_char, c_int};

// ---------------------------------------------------------------------------
// suspend_no.c
// ---------------------------------------------------------------------------

/// `void suspend_memory(j_common_ptr cinfo)` (`src/suspend_no.c:17`): no-op.
///
/// # Safety (C ABI)
/// El contrato C acepta el puntero sin tocarlo.
#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn suspend_memory(_cinfo: *mut std::ffi::c_void) {
    // No-op fiel: no hay memory manager que suspender.
}

/// `suspend_memory` as `rust_anything_suspend_memory`, for shadow builds beside the original.
// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_suspend_memory(_cinfo: *mut std::ffi::c_void) {}

/// `int resume_memory(j_common_ptr cinfo)` (`src/suspend_no.c:20`): -1.
///
/// # Safety (C ABI)
/// No toca `cinfo`; ver `suspend_memory`.
#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn resume_memory(_cinfo: *mut std::ffi::c_void) -> c_int {
    port::RESUME_CANT
}

/// `resume_memory` as `rust_anything_resume_memory`, for shadow builds beside the original.
// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_resume_memory(_cinfo: *mut std::ffi::c_void) -> c_int {
    port::RESUME_CANT
}

// ---------------------------------------------------------------------------
// tbanner.c / pbanner.c (solo con feature `ncurses`)
// ---------------------------------------------------------------------------

#[cfg(feature = "ncurses")]
mod ncurses_abi {
    use std::ffi::{c_char, c_int, c_void};

    pub type Window = c_void;

    unsafe extern "C" {
        pub fn wclear(win: *mut Window) -> c_int;
        pub fn keypad(win: *mut Window, bf: bool) -> c_int;
        pub fn wmove(win: *mut Window, y: c_int, x: c_int) -> c_int;
        pub fn wprintw(win: *mut Window, fmt: *const c_char, ...) -> c_int;
    }
}

/// Primera linea segun la variante enlazada (feature `photorec` o TestDisk).
#[cfg(all(feature = "ncurses", feature = "photorec"))]
const FIRST_LINE: &std::ffi::CStr =
    c"PhotoRec 7.3-WIP, Data Recovery Utility, August 2026\n";
#[cfg(all(feature = "ncurses", not(feature = "photorec")))]
const FIRST_LINE: &std::ffi::CStr =
    c"TestDisk 7.3-WIP, Data Recovery Utility, August 2026";

/// Banner corto: limpia, activa keypad, home y escribe la primera linea.
///
/// # Safety (C ABI)
/// `window` debe ser un `WINDOW*` valido.
#[cfg(feature = "ncurses")]
fn aff_copy_short_impl(window: *mut ncurses_abi::Window) {
    // SAFETY: `window` es el `WINDOW*` que pasa el llamante C.
    unsafe {
        ncurses_abi::wclear(window);
        ncurses_abi::keypad(window, true);
        ncurses_abi::wmove(window, 0, 0);
        ncurses_abi::wprintw(window, FIRST_LINE.as_ptr());
    }
}

/// `aff_copy` completo: banner corto + autor + URL (sin refresh, como el C).
///
/// # Safety (C ABI)
/// Ver `aff_copy_short_impl`.
#[cfg(feature = "ncurses")]
fn aff_copy_impl(window: *mut ncurses_abi::Window) {
    aff_copy_short_impl(window);
    // SAFETY: idem; literales C con terminador NUL.
    unsafe {
        ncurses_abi::wmove(window, 1, 0);
        ncurses_abi::wprintw(window, c"Christophe GRENIER <grenier@cgsecurity.org>".as_ptr());
        ncurses_abi::wmove(window, 2, 0);
        ncurses_abi::wprintw(window, c"https://www.cgsecurity.org".as_ptr());
    }
}

/// `void aff_copy_short(WINDOW *window)` (`src/tbanner.c:30` / `src/pbanner.c:30`).
///
/// # Safety (C ABI)
/// Con la feature `ncurses`, `window` debe ser un `WINDOW*` valido.
#[cfg(not(feature = "shadow"))]
#[cfg(feature = "ncurses")]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn aff_copy_short(window: *mut ncurses_abi::Window) {
    aff_copy_short_impl(window);
    let _ = c_char::default();
}

/// `aff_copy_short` as `rust_anything_aff_copy_short`, for shadow builds beside the original.
#[cfg(feature = "ncurses")]
// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_aff_copy_short(window: *mut ncurses_abi::Window) {
    aff_copy_short_impl(window);
}

/// `void aff_copy(WINDOW *window)` (`src/tbanner.c:40` / `src/pbanner.c:40`).
///
/// # Safety (C ABI)
/// Ver `aff_copy_short`.
#[cfg(not(feature = "shadow"))]
#[cfg(feature = "ncurses")]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn aff_copy(window: *mut ncurses_abi::Window) {
    aff_copy_impl(window);
}

/// `aff_copy` as `rust_anything_aff_copy`, for shadow builds beside the original.
#[cfg(feature = "ncurses")]
// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_aff_copy(window: *mut ncurses_abi::Window) {
    aff_copy_impl(window);
}

/// Sin ncurses: `aff_copy_short` como no-op enlazable (ver modulo).
#[cfg(not(feature = "shadow"))]
#[cfg(not(feature = "ncurses"))]
#[unsafe(no_mangle)]
pub extern "C" fn aff_copy_short(_window: *mut std::ffi::c_void) {}

/// `rust_anything_aff_copy_short` sin ncurses.
#[cfg(not(feature = "ncurses"))]
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_aff_copy_short(_window: *mut std::ffi::c_void) {}

/// Sin ncurses: `aff_copy` como no-op enlazable.
#[cfg(not(feature = "shadow"))]
#[cfg(not(feature = "ncurses"))]
#[unsafe(no_mangle)]
pub extern "C" fn aff_copy(_window: *mut std::ffi::c_void) {}

/// `rust_anything_aff_copy` sin ncurses.
#[cfg(not(feature = "ncurses"))]
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_aff_copy(_window: *mut std::ffi::c_void) {}
