//! Puerto Rust de `log.c`: estado y formateo puros;
//! `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// Niveles por defecto: TRACE|QUIET|INFO|VERBOSE|PROGRESS|WARNING|ERROR|PERROR|CRITICAL.
pub const LOG_LEVELS_DEFAULT: u32 = (1 << 1)
    | (1 << 2)
    | (1 << 3)
    | (1 << 4)
    | (1 << 5)
    | (1 << 6)
    | (1 << 7)
    | (1 << 8)
    | (1 << 9);

/// Formato de una linea de `dump_log` (16 bytes).
pub fn dump_line(data: &[u8], offset: usize) -> String {
    let mut s = format!("{:04X} ", offset);
    for j in 0..16 {
        let o = offset + j;
        if o < data.len() {
            s.push_str(&format!("{:02x}", data[o]));
        } else {
            s.push_str("  ");
        }
        if j % 4 == 3 {
            s.push(' ');
        }
    }
    s.push_str("  ");
    for j in 0..16 {
        let o = offset + j;
        if o < data.len() {
            let c = data[o];
            if c < 32 || c >= 127 {
                s.push('.');
            } else {
                s.push(c as char);
            }
        } else {
            s.push_str("  ");
        }
    }
    s.push('\n');
    s
}

/// Formato de una linea de `dump2_log` (8 bytes x2): tras el
/// bloque de caracteres del primer buffer hay "  "; tras el
/// segundo, directamente "\n" (ver dump2_log en log.c).
pub fn dump2_line(d1: &[u8], d2: &[u8], offset: usize) -> String {
    let mut s = format!("{:04X} ", offset);
    for (idx, data) in [d1, d2].iter().enumerate() {
        for j in 0..8 {
            let o = offset + j;
            if o < data.len() {
                s.push_str(&format!("{:02x}", data[o]));
            } else {
                s.push_str("  ");
            }
            if j % 4 == 3 {
                s.push(' ');
            }
        }
        s.push_str("  ");
        for j in 0..8 {
            let o = offset + j;
            if o < data.len() {
                let c = data[o];
                if c < 32 || c >= 127 {
                    s.push('.');
                } else {
                    s.push(c as char);
                }
            } else {
                s.push(' ');
            }
        }
        if idx == 0 {
            s.push_str("  ");
        }
    }
    s.push('\n');
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote101() {
        assert_eq!(LOG_LEVELS_DEFAULT, 0x3FE);
        let l = dump_line(b"Hello, World!\x01\x02", 0);
        assert!(l.starts_with("0000 48"), "{}", l);
        assert!(l.contains("Hello, World!.."));
        let l2 = dump2_line(b"ABCDEFGH", b"12345678", 0);
        assert!(l2.contains("ABCDEFGH"));
        assert!(l2.contains("12345678"));
    }
}
