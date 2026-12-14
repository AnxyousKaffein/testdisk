//! C ABI de `intrfn.c` (build sin ncurses): solo
//! `td_curses_version`="None" y `display_message`
//! (log_info). Todo el `unsafe` vive en este
//! fichero; `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_uint};

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_info(level: c_uint, fmt: *const c_char, ...);
}

/// `td_curses_version` (`src/intrfn.c`, sin ncurses).
/// # Safety (C ABI): puro.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn td_curses_version_impl() -> *const c_char {
    // SAFETY: literal CStr estatico.
    port::TD_CURSES_VERSION_NONE.as_ptr()
}
/// `display_message` (`src/intrfn.c`, sin ncurses).
/// # Safety (C ABI): msg valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn display_message_impl(msg: *const c_char) {
    // SAFETY: contrato C (log_info("%s", msg)).
    unsafe {
        log_info(8, c"%s".as_ptr(), msg);
    }
}

/// Getters harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_td_curses_version() -> unsafe extern "C" fn() -> *const c_char {
    td_curses_version_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_display_message() -> unsafe extern "C" fn(*const c_char) {
    display_message_impl
}
