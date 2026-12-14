//! C ABI for `src/fat_cluster.c`: drop-in replacements with the original names and signatures, generated
//! by rust-anything from `rust-anything.json`. All of the crate's `unsafe` code lives in this file.

pub mod port;

/// `upart_type_t no_of_cluster2part_type(const unsigned long int no_of_cluster)` (`src/fat_cluster.c:204`).
#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn no_of_cluster2part_type(no_of_cluster: std::ffi::c_ulong) -> std::ffi::c_int {
    port::no_of_cluster2part_type(no_of_cluster)
}

/// `no_of_cluster2part_type` as `rust_anything_no_of_cluster2part_type`, for shadow builds beside the original.
// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_no_of_cluster2part_type(no_of_cluster: std::ffi::c_ulong) -> std::ffi::c_int {
    port::no_of_cluster2part_type(no_of_cluster)
}
