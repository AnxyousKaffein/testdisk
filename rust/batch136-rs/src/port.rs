//! Puerto Rust de `sudo.c`/`nodisk.c`/`diskacc.c` (build
//! sin ncurses ni SUDO_BIN): predicados puros; `lib.rs`
//! frontera C.
//!
//! En este arbol, `sudo.c` compila vacio (SUDO_BIN
//! indefinido en config.h) y `nodisk.c` compila vacio
//! (HAVE_NCURSES indefinido): solo `interface_check_disk_access`
//! de `diskacc.c` tiene cuerpo real.

#![forbid(unsafe_code)]

/// TESTDISK_O_RDWR.
pub const TESTDISK_O_RDWR: i32 = 2;

/// `interface_check_disk_access` sin ncurses: devuelve 0
/// si hay acceso de escritura o si hay comando CLI,
/// registrando ademas el aviso en el ramo read-only.
pub fn check_disk_access(access_mode: i32, has_cmd: bool) -> i32 {
    if (access_mode & TESTDISK_O_RDWR) == TESTDISK_O_RDWR {
        return 0;
    }
    if has_cmd {
        return 0;
    }
    // log_warning + log_flush; sin ncurses devuelve 0.
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote136() {
        assert_eq!(TESTDISK_O_RDWR, 2);
        assert_eq!(check_disk_access(2, false), 0);
        assert_eq!(check_disk_access(0, true), 0);
        assert_eq!(check_disk_access(0, false), 0);
        assert_eq!(check_disk_access(1, false), 0);
    }
}
