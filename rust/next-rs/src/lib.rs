//! C ABI for `src/next.c`: drop-in replacements with the original names and signatures, generated
//! by rust-anything from `rust-anything.json`. All of the crate's `unsafe` code lives in this file.

pub mod port;

/// `uint64_t search_location_update(const uint64_t location)` (`src/next.c:215`).
#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn search_location_update(location: u64) -> u64 {
    port::search_location_update(location)
}

/// `search_location_update` as `rust_anything_search_location_update`, for shadow builds beside the original.
// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_search_location_update(location: u64) -> u64 {
    port::search_location_update(location)
}
