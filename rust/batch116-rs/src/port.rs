//! Puerto Rust de `intrf.c`: predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// MAX_LINES del buffer de pantalla.
pub const MAX_LINES: usize = 200;
/// BUFFER_LINE_LENGTH.
pub const BUFFER_LINE_LENGTH: usize = 255;

/// `get_partition_status`: caracter de estado.
pub fn partition_status_char(status: i32) -> u8 {
    match status {
        1 => b'P', // STATUS_PRIM
        2 => b'*', // STATUS_PRIM_BOOT
        4 => b'E', // STATUS_EXT
        5 => b'X', // STATUS_EXT_IN_EXT
        3 => b'L', // STATUS_LOG
        0 => b'D', // STATUS_DELETED
        _ => b' ',
    }
}

/// `atouint64`: parsea digitos iniciales.
pub fn atouint64(s: &[u8]) -> u64 {
    let mut tmp: u64 = 0;
    for &c in s {
        if (b'0'..=b'9').contains(&c) {
            tmp = tmp.wrapping_mul(10).wrapping_add(u64::from(c - b'0'));
        } else {
            break;
        }
    }
    tmp
}

/// Segmentacion de `screen_buffer_add`: (bytes, hay '\n' detras).
pub fn screen_segments(text: &[u8]) -> Vec<(usize, bool)> {
    let mut out = Vec::new();
    let mut start = 0usize;
    loop {
        match text[start..].iter().position(|&c| c == b'\n') {
            Some(off) => {
                out.push((text[start..start + off].len(), true));
                start += off + 1;
                if start >= text.len() {
                    break;
                }
            }
            None => {
                out.push((text.length(), false));
                break;
            }
        }
    }
    let _ = start;
    out
}

trait LenExt {
    fn length(&self) -> usize;
}
impl LenExt for [u8] {
    fn length(&self) -> usize {
        self.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote116() {
        assert_eq!(partition_status_char(1), b'P');
        assert_eq!(partition_status_char(2), b'*');
        assert_eq!(partition_status_char(99), b' ');
        assert_eq!(atouint64(b"123abc"), 123);
        assert_eq!(atouint64(b"abc"), 0);
        assert_eq!(screen_segments(b"a\nbc").len(), 2);
    }
}
