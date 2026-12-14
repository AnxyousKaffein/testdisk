//! Puerto Rust de `src/file_xz.c`, `src/file_z2d.c`,
//! `src/file_zcode.c` y `src/file_zpr.c`: safe Rust; `lib.rs`
//! exporta bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch70-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `xz`: sin chequeo previo; min=9; footer "YZ" propio.
//! - `z2d`: cinco pares de bytes en 0x28..0x4a (firma en 0x28).
//! - `zcode`: simple sin chequeo.
//! - `zpr`: "RPZ" en 0x4c..0x4f antes del reset.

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

/// `file_hint_xz` (`src/file_xz.c:37`).
pub const XZ_HEADER: [u8; 7] = [0xfd, b'7', b'z', b'X', b'Z', 0x00, 0x00];
pub const HINT_XZ: FormatHint = FormatHint {
    extension: "xz",
    description: "xz Archive",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &XZ_HEADER,
};
/// Footer de `file_check_xz` (2B, sin extra); `min_filesize=9`.
pub const XZ_FOOTER: [u8; 2] = [b'Y', b'Z'];
pub const XZ_MIN: u64 = 9;

/// `file_hint_z2d` (`src/file_z2d.c:37`).
pub const Z2D_HEADER: [u8; 2] = [0xc3, 0x40];
/// Pares exigidos en 0x28/0x30/0x38/0x40/0x48 (paso 8).
pub const Z2D_PAIRS: [(usize, u8, u8); 5] = [
    (0x28, 0xc3, 0x40),
    (0x30, 0xc3, 0x40),
    (0x38, 0xbf, 0x40),
    (0x40, 0xbf, 0x40),
    (0x48, 0xb7, 0x40),
];
pub const HINT_Z2D: FormatHint = FormatHint {
    extension: "z2d",
    description: "ZeroCad",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0x28,
    signature: &Z2D_HEADER,
};

/// Aceptacion de `header_check_z2d`: los cinco pares.
pub fn z2d_accept(buffer: &[u8]) -> bool {
    Z2D_PAIRS
        .iter()
        .all(|&(off, a, b)| buffer.get(off) == Some(&a) && buffer.get(off + 1) == Some(&b))
}

/// `file_hint_zcode` (`src/file_zcode.c:37`).
pub const ZCODE_HEADER: [u8; 8] = [b'Z', b'C', b'o', b'd', b'e', 0x00, 0x00, 0x00];
pub const HINT_ZCODE: FormatHint = FormatHint {
    extension: "zcode",
    description: "Zortrax 3D printing",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &ZCODE_HEADER,
};

/// `file_hint_zpr` (`src/file_zpr.c:37`).
pub const HINT_ZPR: FormatHint = FormatHint {
    extension: "zpr",
    description: "ZBrush",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"ZBrush File.",
};
/// Segunda marca exigida en 0x4c.
pub const ZPR_RPZ_OFF: usize = 0x4c;
pub const ZPR_RPZ: [u8; 3] = [b'R', b'P', b'Z'];

/// Aceptacion de `header_check_zpr`: "RPZ" en 0x4c.
pub fn zpr_accept(buffer: &[u8]) -> bool {
    buffer.get(ZPR_RPZ_OFF..ZPR_RPZ_OFF + 3) == Some(&ZPR_RPZ[..])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hints_lote71() {
        assert_eq!(HINT_XZ.extension, "xz");
        assert_eq!(HINT_XZ.description, "xz Archive");
        assert_eq!(HINT_XZ.signature, &XZ_HEADER);
        assert_eq!(XZ_FOOTER, *b"YZ");
        assert_eq!(XZ_MIN, 9);
        assert_eq!(HINT_Z2D.extension, "z2d");
        assert_eq!(HINT_Z2D.description, "ZeroCad");
        assert_eq!(HINT_Z2D.sig_offset, 0x28);
        assert_eq!(HINT_Z2D.signature, &Z2D_HEADER);
        assert_eq!(Z2D_PAIRS.len(), 5);
        assert_eq!(HINT_ZCODE.extension, "zcode");
        assert_eq!(HINT_ZCODE.description, "Zortrax 3D printing");
        assert_eq!(HINT_ZCODE.signature, &ZCODE_HEADER);
        assert_eq!(HINT_ZPR.extension, "zpr");
        assert_eq!(HINT_ZPR.description, "ZBrush");
        assert_eq!(HINT_ZPR.signature, b"ZBrush File.");
        assert_eq!(ZPR_RPZ_OFF, 0x4c);
        assert_eq!(ZPR_RPZ, *b"RPZ");
        for h in [HINT_XZ, HINT_Z2D, HINT_ZCODE, HINT_ZPR] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    #[test]
    fn aceptaciones_lote71() {
        // z2d: los cinco pares
        let mut z = vec![0u8; 0x4a];
        for &(off, a, b) in &Z2D_PAIRS {
            z[off] = a;
            z[off + 1] = b;
        }
        assert!(z2d_accept(&z));
        z[0x38] = 0xc3;
        assert!(!z2d_accept(&z));

        // zpr
        let mut p = vec![0u8; 0x4f];
        p[0..12].copy_from_slice(b"ZBrush File.");
        p[ZPR_RPZ_OFF..ZPR_RPZ_OFF + 3].copy_from_slice(&ZPR_RPZ);
        assert!(zpr_accept(&p));
        p[ZPR_RPZ_OFF] = b'X';
        assert!(!zpr_accept(&p));
    }
}
