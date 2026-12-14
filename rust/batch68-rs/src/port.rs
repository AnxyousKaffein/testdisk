//! Puerto Rust de `src/file_x3f.c`, `src/file_x3i.c`,
//! `src/file_x4a.c` y `src/file_xar.c`: safe Rust; `lib.rs`
//! exporta bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch67-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `x3f`: rows/columns le32 != 0; rotation en {0,90,180,270};
//!   guarda: si el viejo es x3i y !safe_header_only rechaza.
//!   min=1024.
//! - `x3i`: sin chequeo; min=1024.
//! - `x4a` (ysfc100): "Ver 01.00"@0x10 y "YSFC"@0x30; extension
//!   dinamica por buffer[6..] (ALL/SONG/PATTERN/ARPEGGIO);
//!   file_check propio sobre el handle.
//! - `xar`: version be16==1; hdr_size>=28; alg ranges; min.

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
    b.get(off..off + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}
fn be16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2).map(|s| u16::from_be_bytes([s[0], s[1]]))
}
fn be32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4).map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}
fn be64_at(b: &[u8], off: usize) -> Option<u64> {
    b.get(off..off + 8)
        .map(|s| u64::from_le_bytes([s[7], s[6], s[5], s[4], s[3], s[2], s[1], s[0]]))
}

/// `file_hint_x3f` (`src/file_x3f.c:42`).
pub const X3F_HEADER: [u8; 4] = [b'F', b'O', b'V', b'b'];
pub const HINT_X3F: FormatHint = FormatHint {
    extension: "x3f",
    description: "Sigma/Foveon X3 raw picture",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &X3F_HEADER,
};
/// `sizeof(struct x3f_header)`=40 (packed): columns@28 le32,
/// rows@32 le32, rotation@36 le32 (medidos con offsetof).
pub const X3F_HEADER_SIZE: usize = 40;
pub const X3F_COLUMNS_OFF: usize = 28;
pub const X3F_ROWS_OFF: usize = 32;
pub const X3F_ROTATION_OFF: usize = 36;
/// `min_filesize=1024` de ambos checks x3f/x3i.
pub const X3_MIN: u64 = 1024;

/// Aceptacion pura de `header_check_x3f` (sin la guarda x3i,
/// que vive en lib.rs por identidad de hint).
pub fn x3f_accept(buffer: &[u8]) -> bool {
    if buffer.len() < X3F_HEADER_SIZE {
        return false;
    }
    if le32_at(buffer, X3F_ROWS_OFF) == Some(0) || le32_at(buffer, X3F_COLUMNS_OFF) == Some(0) {
        return false;
    }
    matches!(le32_at(buffer, X3F_ROTATION_OFF), Some(0 | 90 | 180 | 270))
}

/// `file_hint_x3i` (`src/file_x3i.c:37`).
pub const X3I_HEADER: [u8; 8] = [b'F', b'O', b'V', b'i', 0x00, 0x00, 0x01, 0x00];
pub const HINT_X3I: FormatHint = FormatHint {
    extension: "x3i",
    description: "Sigma/Foveon X3 raw picture",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &X3I_HEADER,
};

/// `file_hint_x4a` (`src/file_x4a.c:38`, internamente ysfc100).
pub const X4A_HEADER: [u8; 8] = [b'Y', b'S', b'F', b'C', 0xff, 0xff, 0xff, 0xff];
pub const HINT_X4A: FormatHint = FormatHint {
    extension: "x4a",
    description: "Yamaha-YSFC",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0x30,
    signature: &X4A_HEADER,
};
/// Segunda marca exigida en 0x10 ("Ver 01.00", memcmp 8 en C).
pub const X4A_VER_OFF: usize = 0x10;
pub const X4A_VER: [u8; 8] = *b"Ver 01.0";
/// `min_filesize=0x200` de `header_check_ysfc100`.
pub const X4A_MIN: u64 = 0x200;
/// `sizeof(struct x4a_catalog)`=8 (packed): size@4 be32.
pub const X4A_CATALOG_SIZE: usize = 8;
pub const X4A_CATALOG_SIZE_OFF: usize = 4;

/// Extension dinamica de `header_check_ysfc100` segun buffer[6..].
/// Ojo: ALL se compara con memcmp 3 (prefijo), SONG 4, PATTERN 7,
/// ARPEGGIO 8; cualquier otra cosa -> "x4a".
pub fn x4a_extension(buffer: &[u8]) -> &'static str {
    if buffer.get(6..9) == Some(&b"ALL"[..]) {
        "x4a"
    } else if buffer.get(6..10) == Some(&b"SONG"[..]) {
        "x4s"
    } else if buffer.get(6..13) == Some(&b"PATTERN"[..]) {
        "x4p"
    } else if buffer.get(6..14) == Some(&b"ARPEGGIO"[..]) {
        "x4g"
    } else {
        "x4a"
    }
}

/// Aceptacion de `header_check_ysfc100`: marcas en 0x10/0x30.
pub fn x4a_accept(buffer: &[u8]) -> bool {
    buffer.get(X4A_VER_OFF..X4A_VER_OFF + 8) == Some(&X4A_VER[..])
        && buffer.get(0x30..0x34) == Some(&X4A_HEADER[0..4][..])
}

/// `file_hint_xar` (`src/file_xar.c:38`).
pub const HINT_XAR: FormatHint = FormatHint {
    extension: "xar",
    description: "xar archive",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"xar!",
};
/// `sizeof(struct xar_header)`=32: size@4 be16, version@6 be16,
/// toc_length_compressed@8 be64, cksum_alg@24 be32.
pub const XAR_HEADER_SIZE: usize = 32;
pub const XAR_SIZE_OFF: usize = 4;
pub const XAR_VERSION_OFF: usize = 6;
pub const XAR_TOC_C_OFF: usize = 8;
pub const XAR_CKSUM_ALG_OFF: usize = 24;

/// Aceptacion de `header_check_xar`: min=hdr_size+toc o None.
pub fn xar_accept(buffer: &[u8]) -> Option<u64> {
    if buffer.len() < XAR_HEADER_SIZE {
        return None;
    }
    if be16_at(buffer, XAR_VERSION_OFF) != Some(1) {
        return None;
    }
    let hdr_size = u32::from(be16_at(buffer, XAR_SIZE_OFF)?);
    if hdr_size < 28 {
        return None;
    }
    let alg = be32_at(buffer, XAR_CKSUM_ALG_OFF)?;
    if alg == 3 && (hdr_size < 32 || hdr_size % 4 != 0) {
        return None;
    }
    if alg > 4 {
        return None;
    }
    let toc = be64_at(buffer, XAR_TOC_C_OFF)?;
    if toc >= PHOTOREC_MAX_FILE_SIZE {
        return None;
    }
    Some(u64::from(hdr_size) + toc)
}

/// Paso maximo de `file_check_x4a` sobre la tabla de catalogos
/// (offset 0x80, pasos de 8, be32@+4): devuelve el fs maximo.
pub fn x4a_catalog_max(buffer: &[u8]) -> u32 {
    let mut fs: u32 = 0x80;
    let mut i = 0x80usize;
    while i < 0x200 {
        if let Some(tmp) = be32_at(buffer, i + X4A_CATALOG_SIZE_OFF) {
            if tmp > fs {
                fs = tmp;
            }
        }
        i += 8;
    }
    fs
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put32le(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }
    fn put16be(b: &mut [u8], off: usize, v: u16) {
        b[off..off + 2].copy_from_slice(&v.to_be_bytes());
    }
    fn put32be(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_be_bytes());
    }
    fn put64be(b: &mut [u8], off: usize, v: u64) {
        b[off..off + 8].copy_from_slice(&v.to_be_bytes());
    }

    #[test]
    fn hints_lote68() {
        assert_eq!(HINT_X3F.extension, "x3f");
        assert_eq!(HINT_X3F.description, "Sigma/Foveon X3 raw picture");
        assert_eq!(HINT_X3F.signature, &X3F_HEADER);
        assert_eq!(X3F_HEADER_SIZE, 40);
        assert_eq!(X3F_COLUMNS_OFF, 28);
        assert_eq!(X3F_ROWS_OFF, 32);
        assert_eq!(X3F_ROTATION_OFF, 36);
        assert_eq!(X3_MIN, 1024);
        assert_eq!(HINT_X3I.extension, "x3i");
        assert_eq!(HINT_X3I.signature, &X3I_HEADER);
        assert_eq!(HINT_X4A.extension, "x4a");
        assert_eq!(HINT_X4A.description, "Yamaha-YSFC");
        assert_eq!(HINT_X4A.sig_offset, 0x30);
        assert_eq!(HINT_X4A.signature, &X4A_HEADER);
        assert_eq!(X4A_VER_OFF, 0x10);
        assert_eq!(X4A_VER, *b"Ver 01.0");
        assert_eq!(X4A_MIN, 0x200);
        assert_eq!(X4A_CATALOG_SIZE, 8);
        assert_eq!(HINT_XAR.extension, "xar");
        assert_eq!(HINT_XAR.description, "xar archive");
        assert_eq!(HINT_XAR.signature, b"xar!");
        assert_eq!(XAR_HEADER_SIZE, 32);
        assert_eq!(XAR_SIZE_OFF, 4);
        assert_eq!(XAR_VERSION_OFF, 6);
        assert_eq!(XAR_TOC_C_OFF, 8);
        assert_eq!(XAR_CKSUM_ALG_OFF, 24);
        for h in [HINT_X3F, HINT_X3I, HINT_X4A, HINT_XAR] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    #[test]
    fn aceptaciones_lote68() {
        // x3f
        let mut f = vec![0u8; 40];
        f[0..4].copy_from_slice(&X3F_HEADER);
        put32le(&mut f, X3F_COLUMNS_OFF, 100);
        put32le(&mut f, X3F_ROWS_OFF, 50);
        put32le(&mut f, X3F_ROTATION_OFF, 90);
        assert!(x3f_accept(&f));
        put32le(&mut f, X3F_ROTATION_OFF, 45);
        assert!(!x3f_accept(&f));
        put32le(&mut f, X3F_ROTATION_OFF, 0);
        put32le(&mut f, X3F_ROWS_OFF, 0);
        assert!(!x3f_accept(&f));

        // x4a: marcas y extensiones
        let mut a = vec![0u8; 0x38];
        a[0x30..0x38].copy_from_slice(&X4A_HEADER);
        a[X4A_VER_OFF..X4A_VER_OFF + 8].copy_from_slice(&X4A_VER);
        assert!(x4a_accept(&a));
        a[6..10].copy_from_slice(b"SONG");
        assert_eq!(x4a_extension(&a), "x4s");
        a[6..13].copy_from_slice(b"PATTERN");
        assert_eq!(x4a_extension(&a), "x4p");
        a[6..14].copy_from_slice(b"ARPEGGIO");
        assert_eq!(x4a_extension(&a), "x4g");
        a[6..9].copy_from_slice(b"ALL");
        assert_eq!(x4a_extension(&a), "x4a");
        a[6] = b'Z';
        assert_eq!(x4a_extension(&a), "x4a");
        a[X4A_VER_OFF] = b'X';
        assert!(!x4a_accept(&a));

        // x4a catalog max: be32@0x84=500 -> fs=500
        let mut c = vec![0u8; 0x200];
        put32be(&mut c, 0x80 + 4, 300);
        put32be(&mut c, 0x100 + 4, 500);
        assert_eq!(x4a_catalog_max(&c), 500);
        assert_eq!(x4a_catalog_max(&vec![0u8; 0x200]), 0x80);

        // xar
        let mut x = vec![0u8; 32];
        x[0..4].copy_from_slice(b"xar!");
        put16be(&mut x, XAR_VERSION_OFF, 1);
        put16be(&mut x, XAR_SIZE_OFF, 28);
        put64be(&mut x, XAR_TOC_C_OFF, 100);
        put32be(&mut x, XAR_CKSUM_ALG_OFF, 0);
        assert_eq!(xar_accept(&x), Some(128));
        put16be(&mut x, XAR_VERSION_OFF, 2);
        assert_eq!(xar_accept(&x), None);
        put16be(&mut x, XAR_VERSION_OFF, 1);
        put16be(&mut x, XAR_SIZE_OFF, 27);
        assert_eq!(xar_accept(&x), None);
        put16be(&mut x, XAR_SIZE_OFF, 28);
        put32be(&mut x, XAR_CKSUM_ALG_OFF, 5);
        assert_eq!(xar_accept(&x), None);
        put32be(&mut x, XAR_CKSUM_ALG_OFF, 3);
        // alg=3 con hdr_size=28 (<32) -> rechaza
        assert_eq!(xar_accept(&x), None);
        put16be(&mut x, XAR_SIZE_OFF, 32);
        assert_eq!(xar_accept(&x), Some(132));
        put16be(&mut x, XAR_SIZE_OFF, 30); // %4 != 0 con alg=3
        assert_eq!(xar_accept(&x), None);
    }
}
