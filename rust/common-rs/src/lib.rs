//! C ABI for `src/common.c`: drop-in replacements with the original names and signatures, generated
//! by rust-anything from `rust-anything.json`. All of the crate's `unsafe` code lives in this file.

pub mod port;

use std::ffi::c_char;

mod __rust_anything_c_abi {
    use std::ffi::{CStr, c_char};

    /// A `const char *` argument as bytes; `None` for `NULL`.
    pub(super) fn c_str<'a>(ptr: *const c_char) -> Option<&'a [u8]> {
        if ptr.is_null() {
            return None;
        }

        // SAFETY: the C API takes NUL-terminated strings that stay valid for the call;
        // NULL is handled above.
        Some(unsafe { CStr::from_ptr(ptr) }.to_bytes())
    }

    /// La cadena C detras de un `char**` como estado del puerto:
    /// `None` para `char**` NULL; en caso contrario `(None, bytes)`,
    /// con `bytes == None` si `*slot` es NULL.
    ///
    /// A diferencia del modelo `outptr:1` del bridge (offset dentro
    /// de `cmd`), ambos punteros se leen de forma independiente: en el
    /// uso real `*current_cmd` apunta dentro de la linea de comandos y
    /// `cmd` es otra cadena. Verificado contra el C enlazado: el
    /// modelo por offset daba -116/-44 donde el original daba 0.
    pub(super) fn c_str_slot<'a>(
        slot: *mut *const c_char,
    ) -> Option<(Option<&'a [u8]>, Option<&'a [u8]>)> {
        // SAFETY: the C API passes NULL or a valid `char**` whose
        // target stays valid for the call; NULL is handled by `as_ref`
        // and the inner pointer goes through `c_str`.
        let target = unsafe { slot.as_ref() }?;
        Some((None, c_str(*target)))
    }

    /// Escribe el sufijo restante detras de `slot`. Un sufijo vacio
    /// apunta al terminador de la cadena original (`orig + orig_len`),
    /// no a NULL, como haria `*current_cmd += n` en C.
    pub(super) fn set_slot_suffix(
        slot: *mut *const c_char,
        orig: *const c_char,
        orig_len: usize,
        suffix: Option<&[u8]>,
    ) {
        // SAFETY: `slot` was valid for `c_str_slot` and stays valid for
        // this call; `orig` is the pointer it held, `orig_len` its
        // string length, and `suffix` a sub-slice of that string.
        if let (Some(target), Some(bytes)) = (unsafe { slot.as_mut() }, suffix) {
            *target = if bytes.is_empty() {
                // SAFETY: orig + orig_len is the NUL terminator inside
                // the caller's buffer.
                unsafe { orig.add(orig_len) }
            } else {
                bytes.as_ptr().cast()
            };
        }
    }
}

/// `int check_command(char **current_cmd, const char *cmd, const size_t n)` (`src/common.c:453`).
#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn check_command(current_cmd: *mut *const std::ffi::c_char, cmd: *const c_char, n: usize) -> std::ffi::c_int {
    // SAFETY: see `c_str_slot`; the original pointer and length are
    // kept so an emptied suffix can point at its NUL terminator.
    let orig = unsafe { current_cmd.as_ref().copied() }.unwrap_or(std::ptr::null());
    let orig_len = crate::__rust_anything_c_abi::c_str(orig).map_or(0, <[_]>::len);
    let mut state = crate::__rust_anything_c_abi::c_str_slot(current_cmd);
    let result = port::check_command(state.as_mut(), crate::__rust_anything_c_abi::c_str(cmd), n);
    if let Some((_, suffix)) = state {
        crate::__rust_anything_c_abi::set_slot_suffix(current_cmd, orig, orig_len, suffix);
    }
    result
}

/// `check_command` as `rust_anything_check_command`, for shadow builds beside the original.
// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_command(current_cmd: *mut *const std::ffi::c_char, cmd: *const c_char, n: usize) -> std::ffi::c_int {
    // SAFETY: see `c_str_slot`; the original pointer and length are
    // kept so an emptied suffix can point at its NUL terminator.
    let orig = unsafe { current_cmd.as_ref().copied() }.unwrap_or(std::ptr::null());
    let orig_len = crate::__rust_anything_c_abi::c_str(orig).map_or(0, <[_]>::len);
    let mut state = crate::__rust_anything_c_abi::c_str_slot(current_cmd);
    let result = port::check_command(state.as_mut(), crate::__rust_anything_c_abi::c_str(cmd), n);
    if let Some((_, suffix)) = state {
        crate::__rust_anything_c_abi::set_slot_suffix(current_cmd, orig, orig_len, suffix);
    }
    result
}

/// `unsigned int log_set_levels(const unsigned int levels)` (`src/log.c:63`).
#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn log_set_levels(levels: std::ffi::c_uint) -> std::ffi::c_uint {
    port::log_set_levels(levels)
}

/// `log_set_levels` as `rust_anything_log_set_levels`, for shadow builds beside the original.
// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_log_set_levels(levels: std::ffi::c_uint) -> std::ffi::c_uint {
    port::log_set_levels(levels)
}

/// `int log_flush(void)` (`src/log.c:165`).
#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn log_flush() -> std::ffi::c_int {
    port::log_flush()
}

/// `log_flush` as `rust_anything_log_flush`, for shadow builds beside the original.
// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_log_flush() -> std::ffi::c_int {
    port::log_flush()
}

/// `int log_close(void)` (`src/log.c:202`).
#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn log_close() -> std::ffi::c_int {
    port::log_close()
}

/// `log_close` as `rust_anything_log_close`, for shadow builds beside the original.
// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_log_close() -> std::ffi::c_int {
    port::log_close()
}
