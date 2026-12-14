//! C ABI de `rfs_dir.c` en su variante compilada real
//! (HAVE_LIBREISERFS no definido en config.h): solo el
//! stub DIR_PART_ENOSYS y td_reiserfs_version. Escrita a
//! mano (mismo patron que `batch125-rs`). Todo el
//! `unsafe` vive en este fichero; `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_int, c_void};

pub type Disk = c_void;
pub type Partition = c_void;
pub type DirData = c_void;

/// `dir_partition_reiser_init` (sin libreiserfs).
/// # Safety (C ABI): puro (ignora sus argumentos como la C).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dir_partition_reiser_init_impl(
    _disk_car: *mut Disk,
    _partition: *const Partition,
    _dir_data: *mut DirData,
    _verbose: c_int,
) -> c_int {
    -2 // DIR_PART_ENOSYS
}
/// `td_reiserfs_version` (`src/rfs_dir.c`).
/// # Safety (C ABI): puro.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn td_reiserfs_version_impl() -> *const c_char {
    c"none".as_ptr()
}

// Getters para el harness shadow.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_dir_partition_reiser_init() -> unsafe extern "C" fn(*mut Disk, *const Partition, *mut DirData, c_int) -> c_int {
    dir_partition_reiser_init_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_td_reiserfs_version() -> unsafe extern "C" fn() -> *const c_char {
    td_reiserfs_version_impl
}
