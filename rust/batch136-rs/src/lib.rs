//! C ABI de `diskacc.c` (build sin ncurses), con
//! `sudo.c`/`nodisk.c` vacios en este arbol (SUDO_BIN y
//! HAVE_NCURSES indefinidos en config.h).
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Disk = c_void;

const DISK_ACCESS_MODE: usize = 464;

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_warning(level: c_uint, fmt: *const c_char, ...);
    fn log_flush() -> c_int;
}

/// `interface_check_disk_access` (`src/diskacc.c`, sin ncurses).
/// # Safety (C ABI): disk_car/current_cmd validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn interface_check_disk_access_impl(
    disk: *mut Disk,
    current_cmd: *mut *mut c_char,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        // Divergencia documentada: la C desreferencia
        // *current_cmd sin comprobar current_cmd!=NULL
        // (UB si es NULL). El puerto lo trata como "sin
        // comando" y sigue el ramo de aviso.
        let access_mode = (disk as *const u8)
            .add(DISK_ACCESS_MODE)
            .cast::<i32>()
            .read_unaligned();
        if (access_mode & port::TESTDISK_O_RDWR) == port::TESTDISK_O_RDWR {
            return 0;
        }
        let has_cmd = !current_cmd.is_null() && !(*current_cmd).is_null();
        if has_cmd {
            return port::check_disk_access(access_mode, true);
        }
        log_warning(64, c"Media is opened in read-only.\n".as_ptr());
        log_flush();
        // Sin ncurses la C devuelve 0.
        port::check_disk_access(access_mode, false)
    }
}

/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_interface_check_disk_access(
) -> unsafe extern "C" fn(*mut Disk, *mut *mut c_char) -> c_int {
    interface_check_disk_access_impl
}
