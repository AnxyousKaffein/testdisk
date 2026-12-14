//! Puerto Rust de `src/file_mpg.c`, `src/file_riff.c` y
//! `src/file_pdf.c`: safe Rust; `lib.rs` exporta bajo los
//! nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch74-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `mpg`: `calculate_packet_size` transliterado; checks
//!   pack/system/sequence/elemvideo con guarda de recovery
//!   viejo MPG (header_ignored sin chequeo de retorno).
//! - `riff`: extension dinamica por FourCC; avi con
//!   file_check propio (arbol LIST recursivo, depth<=5).
//! - `pdf`: isprint@6; extension ai si `<</Illustrator `;
//!   linearized con calc; rename/date transliterados.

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

fn be16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2).map(|s| u16::from_be_bytes([s[0], s[1]]))
}
fn le16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2).map(|s| u16::from_le_bytes([s[0], s[1]]))
}
fn le32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}
fn be32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4).map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}

/// `file_hint_mpg` (`src/file_mpg.c:41`).
pub const HINT_MPG: FormatHint = FormatHint {
    extension: "mpg",
    description: "Moving Picture Experts Group video",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &[0x00, 0x00, 0x01, 0xB3],
};

/// Transliteracion de `calculate_packet_size` (`src/file_mpg.c:55`).
/// Devuelve 0 si invalido/corto (el C lee buffer[0..13]).
pub fn calculate_packet_size(b: &[u8]) -> u32 {
    if b.len() < 14 {
        return 0;
    }
    if b[0] != 0 || b[1] != 0 || b[2] != 1 {
        return 0;
    }
    match b[3] {
        0xBA => {
            if (b[4] & 0xc4) == 0x44 && (b[6] & 4) == 4 && (b[8] & 4) == 4
                && (b[9] & 1) == 1 && (b[12] & 3) == 3
            {
                return u32::from(b[13] & 0x7) + 14;
            }
            if (b[4] & 0xF1) == 0x21 && (b[6] & 1) == 1 && (b[8] & 1) == 1
                && (b[9] & 0x80) == 0x80 && (b[11] & 1) == 1
            {
                return 12;
            }
            0
        }
        0xB3 => {
            if (b[10] & 0x20) == 0x20 {
                return if (b[11] & 3) != 0 { 12 + 64 } else { 12 };
            }
            0
        }
        0xB5 => {
            if (b[4] & 0xF0) == 0x10 && (b[7] & 1) == 1 {
                return 10;
            }
            if (b[4] & 0xF0) == 0x20 && (b[4] & 1) == 0 && (b[6] & 2) == 2 {
                return 9;
            }
            if (b[4] & 0xF0) == 0x20 && (b[4] & 1) == 1 && (b[9] & 2) == 2 {
                return 12;
            }
            if (b[4] & 0xF0) == 0x40 {
                return if (b[8] & 0x40) == 0 { 9 } else { 11 };
            }
            0
        }
        0xB8 => {
            if (b[5] & 0x40) == 0x40 { 8 } else { 0 }
        }
        0xB9 => 4,
        0xBD | 0xBB | 0xBE | 0xBF => u32::from((b[4] as u32) << 8) + u32::from(b[5]) + 6,
        0xC0..=0xDF | 0xE0..=0xEF => u32::from((b[4] as u32) << 8) + u32::from(b[5]) + 6,
        0 => 0,
        _ => 0,
    }
}

/// Transliteracion de `is_valid_packet_size` (`src/file_mpg.c:203`).
pub fn mpg_valid_packet_size(buffer: &[u8]) -> bool {
    let limit = buffer.len().min(512);
    let mut i = 0usize;
    while i + 14 < limit {
        let ret = calculate_packet_size(&buffer[i..]);
        if ret == 0 {
            return false;
        }
        i += ret as usize;
    }
    true
}

/// `file_hint_riff` (`src/file_riff.c:43`).
pub const HINT_RIFF: FormatHint = FormatHint {
    extension: "riff",
    description: "RIFF audio/video: wav, cdr, avi",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"RIFF",
};
/// `sizeof(riff_chunk_header)`=8 (dwSize@4), `sizeof(list)`=12.
pub const RIFF_CHUNK_SIZE: usize = 8;
pub const RIFF_LIST_SIZE: usize = 12;
pub const RIFF_CHUNK_DWSIZE_OFF: usize = 4;

/// Extension dinamica de `header_check_riff_various` segun FourCC@8.
pub fn riff_extension(fourcc: &[u8]) -> &'static str {
    if fourcc == b"CDDA" {
        "cda"
    } else if fourcc.starts_with(b"CDR") || fourcc == b"cdr6" {
        "cdr"
    } else if fourcc == b"RMP3" || fourcc == b"WAVE" {
        "wav"
    } else if fourcc == b"RMID" {
        "mid"
    } else if fourcc == b"IDF LIST" {
        "idf"
    } else if fourcc == b"AGNX" {
        "agn"
    } else if fourcc == b"MDLX" {
        "mdl"
    } else if fourcc == b"QLCM" {
        "qcp"
    } else if fourcc == b"WEBP" {
        "webp"
    } else {
        "avi"
    }
}

/// `file_hint_pdf` (`src/file_pdf.c:54`).
pub const HINT_PDF: FormatHint = FormatHint {
    extension: "pdf",
    description: "Portable Document Format, Adobe Illustrator",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"%PDF-1",
};
/// `PDF_READ_SIZE` (ultimos bytes buscados) de `file_pdf.c:370`.
pub const PDF_READ_SIZE: u32 = 20;

/// `is_hexa`/`hex` transliterados (`src/file_pdf.c:67`).
pub fn pdf_is_hexa(c: u8) -> bool {
    c.is_ascii_hexdigit()
}
pub fn pdf_hex(c: u8) -> u32 {
    match c {
        b'0'..=b'9' => u32::from(c - b'0'),
        b'A'..=b'F' => u32::from(c - b'A' + 10),
        b'a'..=b'f' => u32::from(c - b'a' + 10),
        _ => 0,
    }
}

/// Transliteracion de `read_pdf_file_aux` (`src/file_pdf.c:441`):
/// parsea el entero tras `/L` saltando espacios (tope 512).
pub fn pdf_read_aux(buffer: &[u8], mut i: usize) -> u64 {
    let limit = buffer.len().min(512);
    while i < limit && matches!(buffer[i], b' ' | b'\t' | b'\n' | b'\r') {
        i += 1;
    }
    let mut file_size: u64 = 0;
    while i < limit && buffer[i].is_ascii_digit() {
        file_size = file_size * 10 + u64::from(buffer[i] - b'0');
        if file_size > PHOTOREC_MAX_FILE_SIZE {
            return PHOTOREC_MAX_FILE_SIZE + 1;
        }
        i += 1;
    }
    file_size
}

/// Busca subsecuencia (memmem) devolviendo el offset o None.
pub fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// Transliteracion de `read_pdf_file` (`src/file_pdf.c:473`).
pub fn pdf_read_file(buffer: &[u8]) -> u64 {
    let Some(mut i) = find_subslice(&buffer[..buffer.len().min(512)], b"Linearized") else {
        return 0;
    };
    i += "Linearized".len();
    if i >= 511 {
        return 0;
    }
    while i < 511 && buffer.get(i) != Some(&b'>') {
        if buffer.get(i) == Some(&b'/') && buffer.get(i + 1) == Some(&b'L') {
            return pdf_read_aux(buffer, i + 2);
        }
        i += 1;
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put32le(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }

    #[test]
    fn hints_lote75() {
        assert_eq!(HINT_MPG.extension, "mpg");
        assert_eq!(HINT_MPG.description, "Moving Picture Experts Group video");
        assert_eq!(HINT_RIFF.extension, "riff");
        assert_eq!(HINT_RIFF.description, "RIFF audio/video: wav, cdr, avi");
        assert_eq!(RIFF_CHUNK_SIZE, 8);
        assert_eq!(RIFF_LIST_SIZE, 12);
        assert_eq!(RIFF_CHUNK_DWSIZE_OFF, 4);
        assert_eq!(HINT_PDF.extension, "pdf");
        assert_eq!(HINT_PDF.description, "Portable Document Format, Adobe Illustrator");
        assert_eq!(HINT_PDF.signature, b"%PDF-1");
        assert_eq!(PDF_READ_SIZE, 20);
        for h in [HINT_MPG, HINT_RIFF, HINT_PDF] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    #[test]
    fn aceptaciones_lote75() {
        // mpg packet sizes
        let mut b = vec![0u8; 32];
        b[2] = 1;
        b[3] = 0xB3;
        b[10] = 0x20;
        b[11] = 0;
        assert_eq!(calculate_packet_size(&b), 12);
        b[11] = 1;
        assert_eq!(calculate_packet_size(&b), 76);
        let mut e = vec![0u8; 32];
        e[2] = 1;
        e[3] = 0xE0;
        e[4] = 0x01;
        e[5] = 0x02;
        assert_eq!(calculate_packet_size(&e), 0x102 + 6);
        assert_eq!(calculate_packet_size(&[0u8; 32]), 0);
        assert!(!mpg_valid_packet_size(&[0u8; 32]));
        // cadena valida corta (<14 no entra en bucle): true
        assert!(mpg_valid_packet_size(&[0u8; 8]));

        // riff extensions
        assert_eq!(riff_extension(b"WAVE"), "wav");
        assert_eq!(riff_extension(b"WEBP"), "webp");
        assert_eq!(riff_extension(b"AVI "), "avi");
        assert_eq!(riff_extension(b"CDDA"), "cda");
        assert_eq!(riff_extension(b"XXXX"), "avi");

        // pdf helpers
        assert!(pdf_is_hexa(b'9'));
        assert!(pdf_is_hexa(b'F'));
        assert!(!pdf_is_hexa(b'G'));
        assert_eq!(pdf_hex(b'a'), 10);
        assert_eq!(pdf_hex(b'Z'), 0);
        let mut p = vec![b' '; 64];
        p[10..20].copy_from_slice(b"Linearized");
        p[20..23].copy_from_slice(b" /L");
        p[23..27].copy_from_slice(b"1234");
        assert_eq!(pdf_read_file(&p), 1234);
        assert_eq!(pdf_read_aux(b"  0042x", 0), 42);
        let _ = (be16_at, le16_at, be32_at);
    }
}
