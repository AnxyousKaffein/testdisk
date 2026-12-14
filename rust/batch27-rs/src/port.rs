//! Puerto Rust de `src/file_hds.c`, `src/file_hfsp.c`,
//! `src/file_hr9.c` y `src/file_http.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `gz-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `hds`: firma WithoutFreeSpace+\x02; check exige heads/
//!   cylinders/tracks/nb_sectors (le32@20,24,28,36) no cero.
//! - `hfsp`: firmas H+\0\x04 / HX\0\x05; check exige blocksize
//!   multiplo de 512 no cero y free<=total (be32 en 40/44/48).
//!   `recover=0`, `max_filesize=2048` literal.
//! - `hr9`: firma Heredis; fija file_check propio (footer
//!   \xc0\xde\xca\xfe + 0x50-4 de extra).
//! - `http`: firma de respuesta HTTP de 22B; enable_by_default=0.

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

fn le32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}
fn be32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4)
        .map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}

/// `file_hint_hds` (`src/file_hds.c:37`).
pub const HDS_HEADER: [u8; 20] = [
    b'W', b'i', b't', b'h', b'o', b'u', b't', b'F',
    b'r', b'e', b'e', b'S', b'p', b'a', b'c', b'e',
    0x02, 0x00, 0x00, 0x00,
];
pub const HINT_HDS: FormatHint = FormatHint {
    extension: "hds",
    description: "Parallels disk image",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &HDS_HEADER,
};

/// Aceptacion de `header_check_hds`: heads@20, cylinders@24,
/// tracks@28 y nb_sectors@36 (le32, packed) todos no cero.
pub fn hds_accept(buffer: &[u8]) -> bool {
    [20usize, 24, 28, 36]
        .iter()
        .all(|&off| le32_at(buffer, off).is_some_and(|v| v != 0))
}

/// `file_hint_hfsp` (`src/file_hfsp.c:39`): recover=0, max=2048.
pub const HINT_HFSP: FormatHint = FormatHint {
    extension: "hfsp",
    description: "HFS+/HFSX",
    max_filesize: 2048,
    recover: 0,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"H+\0\x04", // primera de 2 (ver lib.rs)
};

/// Aceptacion de `header_check_hfsp`: `blocksize@40 %512==0`,
/// `!=0` y `free_blocks@48 <= total_blocks@44` (be32).
pub fn hfsp_accept(buffer: &[u8]) -> bool {
    let blocksize = be32_at(buffer, 40).unwrap_or(0);
    blocksize != 0
        && blocksize % 512 == 0
        && be32_at(buffer, 48).unwrap_or(u32::MAX) <= be32_at(buffer, 44).unwrap_or(0)
}

/// `file_hint_hr9` (`src/file_hr9.c:36`).
pub const HR9_HEADER: [u8; 17] = [
    0xc0, 0xde, 0xca, 0xfe, 0x00, 0x00, 0x00, 0x00,
    b'H', b'e', b'r', b'e', b'd', b'i', b's', 0x99, 0x20,
];
pub const HINT_HR9: FormatHint = FormatHint {
    extension: "hr9",
    description: "Heredis - Genealogy",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &HR9_HEADER,
};
/// Footer de `file_check_hr9`: `\xc0\xde\xca\xfe` (4B) con 0x50-4 extra.
pub const HR9_FOOTER: [u8; 4] = [0xc0, 0xde, 0xca, 0xfe];
pub const HR9_FOOTER_EXTRA: u32 = 0x50 - 4;

/// `file_hint_http` (`src/file_http.c:37`): enable_by_default=0.
pub const HINT_HTTP: FormatHint = FormatHint {
    extension: "http",
    description: "HTTP Cache",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 0,
    sig_offset: 0,
    signature: b"HTTP/1.1 200 OK\r\nDate:",
};

#[cfg(test)]
mod tests {
    use super::*;

    fn put32le(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }
    fn put32be(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_be_bytes());
    }

    #[test]
    fn hints_lote27() {
        assert_eq!(HINT_HDS.extension, "hds");
        assert_eq!(HINT_HDS.description, "Parallels disk image");
        assert_eq!(HINT_HDS.signature, &HDS_HEADER);
        assert_eq!(HINT_HDS.signature.len(), 20);
        assert_eq!(HINT_HFSP.extension, "hfsp");
        assert_eq!(HINT_HFSP.description, "HFS+/HFSX");
        assert_eq!(HINT_HFSP.max_filesize, 2048);
        assert_eq!(HINT_HFSP.recover, 0);
        assert_eq!(HINT_HFSP.signature, b"H+\0\x04");
        assert_eq!(HINT_HR9.extension, "hr9");
        assert_eq!(HINT_HR9.description, "Heredis - Genealogy");
        assert_eq!(HINT_HR9.signature, &HR9_HEADER);
        assert_eq!(HINT_HR9.signature.len(), 17);
        assert_eq!(HR9_FOOTER, [0xc0, 0xde, 0xca, 0xfe]);
        assert_eq!(HR9_FOOTER_EXTRA, 0x4c);
        assert_eq!(HINT_HTTP.extension, "http");
        assert_eq!(HINT_HTTP.description, "HTTP Cache");
        assert_eq!(HINT_HTTP.enable_by_default, 0);
        assert_eq!(HINT_HTTP.signature, b"HTTP/1.1 200 OK\r\nDate:");
        assert_eq!(HINT_HTTP.signature.len(), 22);
        for h in [HINT_HDS, HINT_HFSP, HINT_HR9, HINT_HTTP] {
            assert_eq!(h.recover == 0 || h.recover == 1, true);
        }
        assert_eq!(HINT_HDS.max_filesize, PHOTOREC_MAX_FILE_SIZE);
        assert_eq!(HINT_HR9.max_filesize, PHOTOREC_MAX_FILE_SIZE);
        assert_eq!(HINT_HTTP.max_filesize, PHOTOREC_MAX_FILE_SIZE);
    }

    #[test]
    fn aceptaciones_lote27() {
        let mut h = vec![0u8; 64];
        h[0..16].copy_from_slice(b"WithoutFreeSpace");
        h[16] = 2;
        put32le(&mut h, 20, 16);
        put32le(&mut h, 24, 100);
        put32le(&mut h, 28, 63);
        put32le(&mut h, 36, 100000);
        assert!(hds_accept(&h));
        put32le(&mut h, 28, 0);
        assert!(!hds_accept(&h));
        put32le(&mut h, 28, 63);
        put32le(&mut h, 36, 0);
        assert!(!hds_accept(&h));

        let mut v = vec![0u8; 512];
        v[0..4].copy_from_slice(b"H+\0\x04");
        put32be(&mut v, 40, 4096);
        put32be(&mut v, 44, 100000);
        put32be(&mut v, 48, 50000);
        assert!(hfsp_accept(&v));
        put32be(&mut v, 40, 1000);
        assert!(!hfsp_accept(&v));
        put32be(&mut v, 40, 0);
        assert!(!hfsp_accept(&v));
        put32be(&mut v, 40, 4096);
        put32be(&mut v, 48, 100001);
        assert!(!hfsp_accept(&v));
        assert!(!hfsp_accept(&[0u8; 40]));
    }
}
