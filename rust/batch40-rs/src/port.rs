//! Puerto Rust de `src/file_nds.c`, `src/file_nes.c`,
//! `src/file_njx.c` y `src/file_nsf.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch39-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `nds`: firma en 0xc0 (24ffae51699a); check RECHAZA si hay
//!   "NTRJ" en 0x0c (quirk invertido); min=0x180; rename propio
//!   (file_rename con los 12 primeros bytes, force_ext=0).
//! - `nes`: firma NES\x1a; calc=16+prg*0x4000+chr*0x2000 sin
//!   chequeo; enable_by_default=0 (quirk). Size compartidos.
//! - `njx`: firma 04 4e 6a 0f; check completo de 12 bytes
//!   (incl. "NJStar" en 6..12); footer "NJ*\x04" propio.
//! - `nsf`: firma 1a0000040000; exige 25 85 en 0x10/0x11.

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

/// `file_hint_nds` (`src/file_nds.c:37`).
pub const NDS_HEADER: [u8; 6] = [0x24, 0xff, 0xae, 0x51, 0x69, 0x9a];
pub const HINT_NDS: FormatHint = FormatHint {
    extension: "nds",
    description: "Nintendo DS Game ROM Image",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0xc0,
    signature: &NDS_HEADER,
};
/// `min_filesize=0x180` de `header_check_nds`.
pub const NDS_MIN: u64 = 0x180;

/// Aceptacion de `header_check_nds`: rechaza si "NTRJ" en 0x0c.
pub fn nds_accept(buffer: &[u8]) -> bool {
    buffer.get(0x0c..0x10) != Some(b"NTRJ")
}

/// `file_hint_nes` (`src/file_nes.c:38`); enable=0.
pub const NES_HEADER: [u8; 4] = [b'N', b'E', b'S', 0x1a];
pub const HINT_NES: FormatHint = FormatHint {
    extension: "nes",
    description: "iNES/iNES 2.0 ROM image",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 0,
    sig_offset: 0,
    signature: &NES_HEADER,
};
/// `sizeof(struct nes_header)` packed = 6 (contrato del check).
pub const NES_HEADER_SIZE: usize = 6;
/// `min_filesize=16` de `header_check_nes`.
pub const NES_MIN: u64 = 16;

/// Calc de `header_check_nes`: 16 + prg@4*0x4000 + chr@5*0x2000.
pub fn nes_calc(buffer: &[u8]) -> Option<u64> {
    let prg = u64::from(*buffer.get(4)?);
    let chr = u64::from(*buffer.get(5)?);
    Some(16 + prg * 0x4000 + chr * 0x2000)
}

/// `file_hint_njx` (`src/file_njx.c:37`).
pub const NJX_HEADER: [u8; 4] = [0x04, b'N', b'j', 0x0f];
pub const HINT_NJX: FormatHint = FormatHint {
    extension: "njx",
    description: "NJStar Document",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &NJX_HEADER,
};
/// Footer de `file_check_njx` sin extra.
pub const NJX_FOOTER: [u8; 4] = [b'N', b'J', b'*', 0x04];

/// Aceptacion de `header_check_njx`: patron completo de 12 bytes.
pub fn njx_accept(buffer: &[u8]) -> bool {
    buffer.get(0) == Some(&0x04)
        && buffer.get(1) == Some(&b'N')
        && buffer.get(2) == Some(&b'j')
        && buffer.get(3) == Some(&0x0f)
        && buffer.get(6..12) == Some(b"NJStar")
}

/// `file_hint_nsf` (`src/file_nsf.c:37`).
pub const NSF_HEADER: [u8; 6] = [0x1a, 0x00, 0x00, 0x04, 0x00, 0x00];
pub const HINT_NSF: FormatHint = FormatHint {
    extension: "nsf",
    description: "Lotus Notes",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &NSF_HEADER,
};

/// Aceptacion de `header_check_nsf`: 25 85 en 0x10/0x11.
pub fn nsf_accept(buffer: &[u8]) -> bool {
    buffer.get(0x10) == Some(&0x25) && buffer.get(0x11) == Some(&0x85)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hints_lote40() {
        assert_eq!(HINT_NDS.extension, "nds");
        assert_eq!(HINT_NDS.description, "Nintendo DS Game ROM Image");
        assert_eq!(HINT_NDS.sig_offset, 0xc0);
        assert_eq!(HINT_NDS.signature, &NDS_HEADER);
        assert_eq!(NDS_MIN, 0x180);
        assert_eq!(HINT_NES.extension, "nes");
        assert_eq!(HINT_NES.description, "iNES/iNES 2.0 ROM image");
        assert_eq!(HINT_NES.signature, &NES_HEADER);
        assert_eq!(HINT_NES.enable_by_default, 0);
        assert_eq!(NES_HEADER_SIZE, 6);
        assert_eq!(NES_MIN, 16);
        assert_eq!(HINT_NJX.extension, "njx");
        assert_eq!(HINT_NJX.description, "NJStar Document");
        assert_eq!(HINT_NJX.signature, &NJX_HEADER);
        assert_eq!(NJX_FOOTER, *b"NJ*\x04");
        assert_eq!(HINT_NSF.extension, "nsf");
        assert_eq!(HINT_NSF.description, "Lotus Notes");
        assert_eq!(HINT_NSF.signature, &NSF_HEADER);
        for h in [HINT_NDS, HINT_NJX, HINT_NSF] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
        assert_eq!(HINT_NES.recover, 1);
    }

    #[test]
    fn aceptaciones_lote40() {
        // nds: sin NTRJ acepta; con NTRJ rechaza (quirk)
        let mut d = vec![0u8; 0x10];
        assert!(nds_accept(&d));
        d[0x0c..0x10].copy_from_slice(b"NTRJ");
        assert!(!nds_accept(&d));

        // nes: calc 16 + 2*0x4000 + 1*0x2000
        let mut n = vec![0u8; 6];
        n[0..4].copy_from_slice(&NES_HEADER);
        n[4] = 2;
        n[5] = 1;
        assert_eq!(nes_calc(&n), Some(16 + 2 * 0x4000 + 0x2000));
        assert_eq!(nes_calc(&[0u8; 4]), None);

        // njx
        let mut j = vec![0u8; 12];
        j[0] = 0x04;
        j[1] = b'N';
        j[2] = b'j';
        j[3] = 0x0f;
        j[6..12].copy_from_slice(b"NJStar");
        assert!(njx_accept(&j));
        j[7] = b'X';
        assert!(!njx_accept(&j));

        // nsf
        let mut s = vec![0u8; 0x12];
        s[0x10] = 0x25;
        s[0x11] = 0x85;
        assert!(nsf_accept(&s));
        s[0x11] = 0x86;
        assert!(!nsf_accept(&s));
    }
}
