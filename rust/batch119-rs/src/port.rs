//! Puerto Rust de `hdaccess.c`: predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// `check_geometry`: -1 si invalida, 0 si valida.
pub fn check_geometry(cylinders: u64, heads: u32, sph: u32) -> i32 {
    if heads == 0 || heads > 255 {
        return -1;
    }
    if sph == 0 || sph > 63 {
        return -1;
    }
    if cylinders == 0 || cylinders >= 0x2000_0000_0000 {
        return -1;
    }
    0
}

/// `is_dosemu_image` sobre la cabecera (heads, sectors, cylinders, header_end).
pub fn is_dosemu(heads: u32, sectors: u32, cylinders: u32, header_end: u32) -> bool {
    sectors > 0 && sectors <= 63 && heads > 0 && heads <= 255 && cylinders > 0 && header_end > 0
}

/// `rtrim`: longitud tras recortar espacios finales.
pub fn rtrim_len(buf: &[u8]) -> usize {
    let mut i = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    while i > 0 && buf[i - 1] == b' ' {
        // La C comprueba buf[i]==' ' con i desde strlen (incluye el NUL
        // en el primer paso: buf[strlen] es siempre '\0', nunca ' ').
        i -= 1;
    }
    i
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote119() {
        assert_eq!(check_geometry(100, 16, 63), 0);
        assert_eq!(check_geometry(0, 16, 63), -1);
        assert_eq!(check_geometry(100, 256, 63), -1);
        assert_eq!(check_geometry(100, 16, 64), -1);
        assert!(is_dosemu(16, 63, 100, 512));
        assert!(!is_dosemu(16, 64, 100, 512));
    }
}
