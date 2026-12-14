//! Puerto Rust de `dimage.c` (build sin ncurses con
//! HAVE_PWRITE) y `edit.c` (vacio sin ncurses):
//! predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// READ_SIZE de dimage.
pub const READ_SIZE: usize = 256 * 512;
/// SKIP_SIZE (10 MiB) al fallar una lectura.
pub const SKIP_SIZE: u64 = 10 * 1024 * 1024;

/// `interface_editor` sin ncurses: no-op (como en edit.c).
pub fn interface_editor_noop() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote140() {
        assert_eq!(READ_SIZE, 256 * 512);
        assert_eq!(SKIP_SIZE, 10 * 1024 * 1024);
        interface_editor_noop();
    }
}
