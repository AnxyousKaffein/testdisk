//! C ABI de `ewf.c` sin libewf (solo
//! `td_ewf_version`="none") y de `msdos.c` (vacio en
//! Linux: DJGPP-only). Todo el `unsafe` vive en este
//! fichero; `port.rs` es safe Rust.

pub mod port;

use std::ffi::c_char;

/// `td_ewf_version` (`src/ewf.c`, rama sin libewf).
/// # Safety (C ABI): puro.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn td_ewf_version_impl() -> *const c_char {
    // SAFETY: literal CStr estatico.
    port::TD_EWF_VERSION_NONE.as_ptr()
}

/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_td_ewf_version() -> unsafe extern "C" fn() -> *const c_char {
    td_ewf_version_impl
}
