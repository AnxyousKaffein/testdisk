//! Puerto Rust de `dfxml.c`: predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// Escape XML de `xml_out2s` (solo `&` -> `&amp;`).
pub fn xml_escape_amp(s: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len());
    for &b in s {
        if b == b'&' {
            out.extend_from_slice(b"&amp;");
        } else {
            out.push(b);
        }
    }
    out
}

/// Nombre relativo a xml_dir (`relative_name`).
pub fn relative_name<'a>(fname: &'a [u8], xml_dir: &[u8]) -> &'a [u8] {
    if fname.len() >= xml_dir.len() && &fname[..xml_dir.len()] == xml_dir {
        &fname[xml_dir.len()..]
    } else {
        fname
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote103() {
        assert_eq!(xml_escape_amp(b"a&b&"), b"a&amp;b&amp;".to_vec());
        assert_eq!(relative_name(b"/out.1/f0001.jpg", b"/out.1/"), b"f0001.jpg");
        assert_eq!(relative_name(b"/other/x", b"/out.1/"), b"/other/x");
    }
}
