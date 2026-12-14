//! Puerto Rust de `src/file_xml.c`, `src/file_xpt.c`,
//! `src/file_xsv.c` y `src/file_xv.c`: safe Rust; `lib.rs`
//! exporta bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch69-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `xml`: sin chequeo previo, min=512; rename propio con
//!   busqueda UTF-16 de `<filename>` y file_rename_unicode.
//! - `xpt`: file_length be32@20 >= 65; calc+Size, min=65.
//! - `xsv`: sin chequeo; calc FIJO 202772 + Size; firma en 20.
//! - `xv`: isprint en 7,8,9 tras la firma.

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;

/// Tabla pura de un formato (campos de `file_hint_t` + firma registrada).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormatHint {
    pub extension: &'static str,
    pub description: &'static str,
    pub max_filesize: u64,
    pub recover: i32,
    pub enable_by_default: u32,
    pub sig_offset: u32,
    pub signature: &'static [u8],
}

fn be32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4).map(|s| u32::from_le_bytes([s[3], s[2], s[1], s[0]]))
}

/// `file_hint_xml` (`src/file_xml.c:38`).
pub const XML_HEADER: [u8; 142] = [
    0x3c, 0x00, 0x3f, 0x00, b'x', 0x00, b'm', 0x00, b'l', 0x00, b' ', 0x00,
    b'v', 0x00, b'e', 0x00, b'r', 0x00, b's', 0x00, b'i', 0x00, b'o', 0x00,
    b'n', 0x00, 0x3d, 0x00, 0x22, 0x00, b'1', 0x00, b'.', 0x00, b'0', 0x00,
    0x22, 0x00, b' ', 0x00, b'e', 0x00, b'n', 0x00, b'c', 0x00, b'o', 0x00,
    b'd', 0x00, b'i', 0x00, b'n', 0x00, b'g', 0x00, 0x3d, 0x00, 0x22, 0x00,
    b'U', 0x00, b'T', 0x00, b'F', 0x00, b'-', 0x00, b'1', 0x00, b'6', 0x00,
    0x22, 0x00, 0x3f, 0x00, 0x3e, 0x00, 0x3c, 0x00, 0x21, 0x00, 0x2d, 0x00,
    0x2d, 0x00, b'G', 0x00, b'E', 0x00, b'T', 0x00, b'R', 0x00, b'S', 0x00,
    0x46, 0x00, 0x69, 0x00, 0x6c, 0x00, 0x65, 0x00, 0x48, 0x00, 0x65, 0x00,
    0x61, 0x00, 0x64, 0x00, 0x65, 0x00, 0x72, 0x00, 0x53, 0x00, 0x69, 0x00,
    0x7a, 0x00, 0x65, 0x00, 0x3d, 0x00, 0x30, 0x00, 0x78, 0x00, 0x30, 0x00,
    0x30, 0x00, 0x30, 0x00, 0x30, 0x00, 0x30, 0x00, 0x38, 0x00,
];
pub const HINT_XML: FormatHint = FormatHint {
    extension: "xml",
    description: "Symantec encrypted xml files",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &XML_HEADER,
};
/// `min_filesize=512` y marca UTF-16 `<filename>` (20B) del rename.
pub const XML_MIN: u64 = 512;
pub const XML_FILENAME_TAG: [u8; 20] = [
    b'<', 0x00, b'f', 0x00, b'i', 0x00, b'l', 0x00, b'e', 0x00, b'n', 0x00,
    b'a', 0x00, b'm', 0x00, b'e', 0x00, b'>', 0x00,
];

/// Paso de `file_rename_xml_aux`: longitud del titulo hasta
/// `00 00` o `< 00` en pares (o `size` completo).
pub fn xml_title_len(title: &[u8]) -> usize {
    if title.len() < 2 {
        return title.len();
    }
    let mut j = 0usize;
    while j + 1 < title.len() {
        if (title[j] == 0 && title[j + 1] == 0) || (title[j] == b'<' && title[j + 1] == 0) {
            return j;
        }
        j += 2;
    }
    title.len()
}

/// Paso de busqueda en `file_rename_xml`: offset de la marca
/// `<filename>` UTF-16 en pasos de 2 hasta lu-20, o None.
pub fn xml_find_filename(buffer: &[u8], lu: usize) -> Option<usize> {
    if lu <= 20 {
        return None;
    }
    let mut i = 0usize;
    while i < lu - 20 && !(buffer[i] == 0 && buffer[i + 1] == 0) {
        if buffer.get(i..i + 20) == Some(&XML_FILENAME_TAG[..]) {
            return Some(i);
        }
        i += 2;
    }
    None
}

/// `file_hint_xpt` (`src/file_xpt.c:38`).
pub const XPT_HEADER: [u8; 16] = [
    b'X', b'P', b'C', b'O', b'M', b'\n', b'T', b'y', b'p', b'e', b'L', b'i',
    b'b', b'\r', b'\n', 0x1a,
];
pub const HINT_XPT: FormatHint = FormatHint {
    extension: "xpt",
    description: "Mozilla XPCOM Type Library",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &XPT_HEADER,
};
/// `sizeof(struct TypeLibHeader)`=24 (packed): file_length@20 be32.
pub const XPT_HEADER_SIZE: usize = 24;
pub const XPT_FILE_LENGTH_OFF: usize = 20;
/// Minimo exigido (65) y `min_filesize=65`.
pub const XPT_MIN: u64 = 65;

/// Aceptacion de `header_check_xpt`: calc=file_length o None.
pub fn xpt_accept(buffer: &[u8]) -> Option<u64> {
    if buffer.len() < XPT_HEADER_SIZE {
        return None;
    }
    let len = be32_at(buffer, XPT_FILE_LENGTH_OFF)?;
    if u64::from(len) < XPT_MIN {
        return None;
    }
    Some(u64::from(len))
}

/// `file_hint_xsv` (`src/file_xsv.c:38`).
pub const XSV_HEADER: [u8; 9] = [b'B', b'L', b'O', b'C', b'K', b'L', 0xDC, 0x1D, b'd'];
pub const HINT_XSV: FormatHint = FormatHint {
    extension: "xsv",
    description: "XBOX GTA San Andreas Save File",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 20,
    signature: &XSV_HEADER,
};
/// `calculated_file_size=202772` fijo de `header_check_xsv`.
pub const XSV_CALC: u64 = 202772;

/// `file_hint_xv` (`src/file_xv.c:39`).
pub const XV_HEADER: [u8; 7] = [b'P', b'7', b' ', b'3', b'3', b'2', b'\n'];
pub const HINT_XV: FormatHint = FormatHint {
    extension: "xv",
    description: "XV thumbnail image",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &XV_HEADER,
};

/// Aceptacion de `header_check_xv`: isprint (0x20..=0x7e) en 7,8,9.
pub fn xv_accept(buffer: &[u8]) -> bool {
    (7..10).all(|o| buffer.get(o).is_some_and(|b| (0x20..=0x7e).contains(b)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put32be(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_be_bytes());
    }

    #[test]
    fn hints_lote70() {
        assert_eq!(HINT_XML.extension, "xml");
        assert_eq!(HINT_XML.description, "Symantec encrypted xml files");
        assert_eq!(HINT_XML.signature, &XML_HEADER);
        assert_eq!(XML_HEADER.len(), 142);
        assert_eq!(XML_MIN, 512);
        assert_eq!(XML_FILENAME_TAG.len(), 20);
        assert_eq!(HINT_XPT.extension, "xpt");
        assert_eq!(HINT_XPT.description, "Mozilla XPCOM Type Library");
        assert_eq!(HINT_XPT.signature, &XPT_HEADER);
        assert_eq!(XPT_HEADER_SIZE, 24);
        assert_eq!(XPT_FILE_LENGTH_OFF, 20);
        assert_eq!(XPT_MIN, 65);
        assert_eq!(HINT_XSV.extension, "xsv");
        assert_eq!(HINT_XSV.description, "XBOX GTA San Andreas Save File");
        assert_eq!(HINT_XSV.sig_offset, 20);
        assert_eq!(HINT_XSV.signature, &XSV_HEADER);
        assert_eq!(XSV_CALC, 202772);
        assert_eq!(HINT_XV.extension, "xv");
        assert_eq!(HINT_XV.description, "XV thumbnail image");
        assert_eq!(HINT_XV.signature, &XV_HEADER);
        for h in [HINT_XML, HINT_XPT, HINT_XSV, HINT_XV] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    #[test]
    fn aceptaciones_lote70() {
        // xml title/find
        let mut title = Vec::new();
        for c in "myfile".chars() {
            title.push(c as u8);
            title.push(0);
        }
        title.push(b'<');
        title.push(0);
        assert_eq!(xml_title_len(&title), 12);
        assert_eq!(xml_title_len(b"ab"), 2);
        let mut buf = vec![0xffu8; 64];
        buf[4..24].copy_from_slice(&XML_FILENAME_TAG);
        assert_eq!(xml_find_filename(&buf, 64), Some(4));

        // xpt
        let mut t = vec![0u8; 24];
        t[0..16].copy_from_slice(&XPT_HEADER);
        put32be(&mut t, XPT_FILE_LENGTH_OFF, 65);
        assert_eq!(xpt_accept(&t), Some(65));
        put32be(&mut t, XPT_FILE_LENGTH_OFF, 64);
        assert_eq!(xpt_accept(&t), None);

        // xv
        let mut v = vec![b' '; 10];
        v[0..7].copy_from_slice(&XV_HEADER);
        assert!(xv_accept(&v));
        v[8] = 0x01;
        assert!(!xv_accept(&v));
    }
}
