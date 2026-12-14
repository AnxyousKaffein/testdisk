//! C ABI de `askloc.c` (build sin ncurses): solo
//! `td_getcwd` y `get_default_location` (con
//! HAVE_GETCWD). Todo el `unsafe` vive en este
//! fichero; `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_void};

unsafe extern "C" {
    fn getcwd(buf: *mut c_char, size: usize) -> *mut c_char;
    fn strdup(s: *const c_char) -> *mut c_char;
}

/// `td_getcwd` (`src/askloc.c`, rama HAVE_GETCWD).
/// # Safety (C ABI): buf no nulo, size valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn td_getcwd_impl(buf: *mut c_char, size: usize) -> *mut c_char {
    // SAFETY: contrato C.
    unsafe {
        if !getcwd(buf, size).is_null() {
            return buf;
        }
        *buf = b'/' as c_char;
        *buf.add(1) = 0;
        buf
    }
}
/// `get_default_location` (`src/askloc.c`).
/// # Safety (C ABI): puro.
/// Devuelve memoria de `strdup` (liberar con free).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_default_location_impl() -> *mut c_char {
    // SAFETY: contrato C (stack buffer de 4096 como en la C).
    unsafe {
        let mut dst_directory = [0u8; 4096];
        td_getcwd_impl(dst_directory.as_mut_ptr() as *mut c_char, 4096);
        strdup(dst_directory.as_ptr() as *const c_char)
    }
}

/// Getters harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_td_getcwd(
) -> unsafe extern "C" fn(*mut c_char, usize) -> *mut c_char {
    td_getcwd_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_get_default_location() -> unsafe extern "C" fn() -> *mut c_char {
    get_default_location_impl
}
