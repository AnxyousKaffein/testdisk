//! C ABI de `src/unicode.c` + `src/utfsize.c`, escrita a mano (el
//! bridge de rust-anything dejo ambas unidades keep-in-C por
//! ownership). Todo el `unsafe` vive en este fichero; `port.rs` es
//! safe Rust sobre rebanadas. Los punteros NULL (UB en C) devuelven 0.

pub mod port;

mod __rust_anything_c_abi {
    /// `len` elementos `u16` legibles en `ptr`; vacio si NULL/desbordado.
    pub(super) fn u16_slice<'a>(ptr: *const u16, len: usize) -> &'a [u16] {
        if ptr.is_null() || len == 0 || len > isize::MAX as usize / 2 {
            return &[];
        }
        // SAFETY: the C API passes `len` readable u16 at `ptr` that stay
        // valid for the call; NULL and oversized lengths handled above.
        unsafe { std::slice::from_raw_parts(ptr, len) }
    }

    /// `len` bytes escribibles en `ptr`; vacio si NULL/desbordado.
    pub(super) fn u16_slice_mut<'a>(ptr: *mut u16, len: usize) -> &'a mut [u16] {
        if ptr.is_null() || len == 0 || len > isize::MAX as usize / 2 {
            return &mut [];
        }
        // SAFETY: as in `u16_slice`, writable for the call.
        unsafe { std::slice::from_raw_parts_mut(ptr, len) }
    }

    /// `len` bytes legibles en `ptr`; vacio si NULL/desbordado.
    pub(super) fn byte_slice<'a>(ptr: *const u8, len: usize) -> &'a [u8] {
        if ptr.is_null() || len == 0 || len > isize::MAX as usize {
            return &[];
        }
        // SAFETY: the C API passes `len` readable bytes at `ptr`.
        unsafe { std::slice::from_raw_parts(ptr, len) }
    }

    /// `len` bytes escribibles en `ptr`; vacio si NULL/desbordado.
    pub(super) fn byte_slice_mut<'a>(ptr: *mut u8, len: usize) -> &'a mut [u8] {
        if ptr.is_null() || len == 0 || len > isize::MAX as usize {
            return &mut [];
        }
        // SAFETY: as in `byte_slice`, writable for the call.
        unsafe { std::slice::from_raw_parts_mut(ptr, len) }
    }
}

/// `unsigned int UCSle2str(char *to, const uint16_t *from, const unsigned int len)` (`src/unicode.c:31`).
#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn UCSle2str(to: *mut std::ffi::c_char, from: *const u16, len: std::ffi::c_uint) -> std::ffi::c_uint {
    let len = len as usize;
    let to_s = crate::__rust_anything_c_abi::byte_slice_mut(to.cast::<u8>(), len);
    let from_s = crate::__rust_anything_c_abi::u16_slice(from, len);
    port::ucsle2str(to_s, from_s) as std::ffi::c_uint
}

/// `UCSle2str` as `rust_anything_UCSle2str`, for shadow builds beside the original.
// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_UCSle2str(to: *mut std::ffi::c_char, from: *const u16, len: std::ffi::c_uint) -> std::ffi::c_uint {
    let len = len as usize;
    let to_s = crate::__rust_anything_c_abi::byte_slice_mut(to.cast::<u8>(), len);
    let from_s = crate::__rust_anything_c_abi::u16_slice(from, len);
    port::ucsle2str(to_s, from_s) as std::ffi::c_uint
}

/// `unsigned int str2UCSle(uint16_t *to, const char *from, const unsigned int len)` (`src/unicode.c:50`).
#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn str2UCSle(to: *mut u16, from: *const std::ffi::c_char, len: std::ffi::c_uint) -> std::ffi::c_uint {
    let len = len as usize;
    let to_s = crate::__rust_anything_c_abi::u16_slice_mut(to, len);
    let from_s = crate::__rust_anything_c_abi::byte_slice(from.cast::<u8>(), len);
    port::str2ucsle(to_s, from_s) as std::ffi::c_uint
}

/// `str2UCSle` as `rust_anything_str2UCSle`, for shadow builds beside the original.
// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_str2UCSle(to: *mut u16, from: *const std::ffi::c_char, len: std::ffi::c_uint) -> std::ffi::c_uint {
    let len = len as usize;
    let to_s = crate::__rust_anything_c_abi::u16_slice_mut(to, len);
    let from_s = crate::__rust_anything_c_abi::byte_slice(from.cast::<u8>(), len);
    port::str2ucsle(to_s, from_s) as std::ffi::c_uint
}

/// `int UTFsize(const unsigned char *buffer, const unsigned int buf_len)` (`src/utfsize.c:37`).
#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn UTFsize(buffer: *const u8, buf_len: std::ffi::c_uint) -> std::ffi::c_int {
    let len = buf_len as usize;
    let s = crate::__rust_anything_c_abi::byte_slice(buffer, len);
    port::utfsize_len(s, len) as std::ffi::c_int
}

/// `UTFsize` as `rust_anything_UTFsize`, for shadow builds beside the original.
// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_UTFsize(buffer: *const u8, buf_len: std::ffi::c_uint) -> std::ffi::c_int {
    let len = buf_len as usize;
    let s = crate::__rust_anything_c_abi::byte_slice(buffer, len);
    port::utfsize_len(s, len) as std::ffi::c_int
}
