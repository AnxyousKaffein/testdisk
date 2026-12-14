//! Puerto Rust de `fat_unformat.c`: predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// READ_SIZE del buffer de lectura.
pub const READ_SIZE: usize = 4 * 1024 * 1024;

/// pstatus_t.
pub const PSTATUS_OK: i32 = 0;
/// PSTATUS_STOP.
pub const PSTATUS_STOP: i32 = 1;

/// copy_file_t.
pub const CP_OK: i32 = 0;
/// CP_CREATE_FAILED.
pub const CP_CREATE_FAILED: i32 = -4;
/// CP_NOSPACE.
pub const CP_NOSPACE: i32 = -5;

/// `strip_fn` puro sobre bytes: recorta espacios/puntos por la derecha.
pub fn strip_len(bytes: &[u8], nul_pos: usize) -> usize {
    let mut i = nul_pos;
    while i > 0 && (bytes[i - 1] == b' ' || bytes[i - 1] == b'.') {
        i -= 1;
    }
    if i == 0 && nul_pos > 0 && (bytes[0] == b' ' || bytes[0] == b'.') {
        i = 1;
    }
    i
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote135() {
        assert_eq!(READ_SIZE, 4 * 1024 * 1024);
        assert_eq!(strip_len(b"file.txt..  ", 12), 8);
        assert_eq!(strip_len(b"...", 3), 1);
        assert_eq!(strip_len(b"  ", 2), 1);
        assert_eq!(strip_len(b"abc", 3), 3);
        assert_eq!(strip_len(b"", 0), 0);
    }
}
