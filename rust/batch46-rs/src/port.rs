//! Puerto Rust de `src/file_plt.c`, `src/file_pnm.c`,
//! `src/file_prc.c` y `src/file_prd.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch45-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `plt`: firma larga en offset 2; sin chequeo.
//! - `pnm`: SEIS firmas (P1..P6 con "# ") y tres checks que solo
//!   exigen isprint en 5,6,7; extension segun el check
//!   (pbm/pgm/ppm). Un hint, tres extensiones dinamicas.
//! - `prc`: firma en 0x30; exige uniqueIDSeed be32@68 == 0;
//!   time = modificationDate be32@38.
//! - `prd`: firma de 8B; exige db e4 40 en 0x0d..0x10 y
//!   0x15..0x18.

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
    b.get(off..off + 4)
        .map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}

/// `file_hint_plt` (`src/file_plt.c:37`).
pub const PLT_HEADER: [u8; 44] = *b"Gerber Scientific Products GRAPHIX ADVANTAGE";
pub const HINT_PLT: FormatHint = FormatHint {
    extension: "plt",
    description: "Gerber Graphix Advantage",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 2,
    signature: &PLT_HEADER,
};

/// `file_hint_pnm` (`src/file_pnm.c:38`).
pub const HINT_PNM: FormatHint = FormatHint {
    extension: "pnm",
    description: "Netpbm (PBM/PGM/PPM)",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"P1\n# ",
};
/// Las seis firmas Netpbm (P1..P6) con su extension resultante:
/// P1/P4->pbm, P2/P5->pgm, P3/P6->ppm (orden del registro C).
pub const PNM_SIGNATURES: [(&[u8], &'static str); 6] = [
    (b"P1\n# ", "pbm"),
    (b"P2\n# ", "pgm"),
    (b"P3\n# ", "ppm"),
    (b"P4\n# ", "pbm"),
    (b"P5\n# ", "pgm"),
    (b"P6\n# ", "ppm"),
];

/// Aceptacion comun de los tres checks de `file_pnm.c`:
/// isprint (C locale: 0x20..=0x7e) en bytes 5,6,7.
pub fn pnm_accept(buffer: &[u8]) -> bool {
    [5usize, 6, 7]
        .iter()
        .all(|&o| buffer.get(o).is_some_and(|b| (0x20..=0x7e).contains(b)))
}

/// `file_hint_prc` (`src/file_prc.c:38`).
pub const PRC_HEADER: [u8; 16] = [
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    b'a', b'p', b'p', b'l',
];
pub const HINT_PRC: FormatHint = FormatHint {
    extension: "prc",
    description: "PalmOS application",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0x30,
    signature: &PRC_HEADER,
};
/// `sizeof(struct DatabaseHdrType_s)` = 72; offsets medidos:
/// modificationDate@38, uniqueIDSeed@68.
pub const PRC_HEADER_SIZE: usize = 72;
pub const PRC_MODDATE_OFF: usize = 38;
pub const PRC_SEED_OFF: usize = 68;

/// Aceptacion de `header_check_prc`: seed be32@68 == 0.
/// Devuelve el `time` (modificationDate be32@38) a fijar.
pub fn prc_accept(buffer: &[u8]) -> Option<u32> {
    if be32_at(buffer, PRC_SEED_OFF) != Some(0) {
        return None;
    }
    be32_at(buffer, PRC_MODDATE_OFF)
}

/// `file_hint_prd` (`src/file_prd.c:37`).
pub const PRD_HEADER: [u8; 8] = [0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
pub const HINT_PRD: FormatHint = FormatHint {
    extension: "prd",
    description: "Paessler PRTG",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &PRD_HEADER,
};

/// Aceptacion de `header_check_prd`: db e4 40 en ambas posiciones.
pub fn prd_accept(buffer: &[u8]) -> bool {
    buffer.get(0x0d..0x10) == Some(&[0xdb, 0xe4, 0x40][..])
        && buffer.get(0x15..0x18) == Some(&[0xdb, 0xe4, 0x40][..])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put32be(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_be_bytes());
    }

    #[test]
    fn hints_lote46() {
        assert_eq!(HINT_PLT.extension, "plt");
        assert_eq!(HINT_PLT.description, "Gerber Graphix Advantage");
        assert_eq!(HINT_PLT.sig_offset, 2);
        assert_eq!(HINT_PLT.signature, &PLT_HEADER);
        assert_eq!(PLT_HEADER.len(), 44);
        assert_eq!(HINT_PNM.extension, "pnm");
        assert_eq!(HINT_PNM.description, "Netpbm (PBM/PGM/PPM)");
        assert_eq!(PNM_SIGNATURES.len(), 6);
        assert_eq!(PNM_SIGNATURES[0], (b"P1\n# ".as_slice(), "pbm"));
        assert_eq!(PNM_SIGNATURES[3], (b"P4\n# ".as_slice(), "pbm"));
        assert_eq!(PNM_SIGNATURES[5], (b"P6\n# ".as_slice(), "ppm"));
        assert_eq!(HINT_PRC.extension, "prc");
        assert_eq!(HINT_PRC.description, "PalmOS application");
        assert_eq!(HINT_PRC.sig_offset, 0x30);
        assert_eq!(HINT_PRC.signature, &PRC_HEADER);
        assert_eq!(PRC_HEADER_SIZE, 72);
        assert_eq!(PRC_SEED_OFF, 68);
        assert_eq!(PRC_MODDATE_OFF, 38);
        assert_eq!(HINT_PRD.extension, "prd");
        assert_eq!(HINT_PRD.description, "Paessler PRTG");
        assert_eq!(HINT_PRD.signature, &PRD_HEADER);
        for h in [HINT_PLT, HINT_PNM, HINT_PRC, HINT_PRD] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    #[test]
    fn aceptaciones_lote46() {
        // pnm: bytes 5,6,7 imprimibles (tras "P1\n# ")
        let mut n = vec![b' '; 8];
        n[0..5].copy_from_slice(b"P1\n# ");
        assert!(pnm_accept(&n));
        n[6] = 0x01;
        assert!(!pnm_accept(&n));
        n[6] = 0x7f;
        assert!(!pnm_accept(&n));

        // prc: seed 0 acepta y devuelve fecha; seed!=0 rechaza
        let mut c = vec![0u8; 72];
        put32be(&mut c, PRC_MODDATE_OFF, 1234567);
        put32be(&mut c, PRC_SEED_OFF, 0);
        assert_eq!(prc_accept(&c), Some(1234567));
        put32be(&mut c, PRC_SEED_OFF, 1);
        assert_eq!(prc_accept(&c), None);

        // prd
        let mut d = vec![0u8; 0x18];
        d[0x0d] = 0xdb;
        d[0x0e] = 0xe4;
        d[0x0f] = 0x40;
        d[0x15] = 0xdb;
        d[0x16] = 0xe4;
        d[0x17] = 0x40;
        assert!(prd_accept(&d));
        d[0x16] = 0x00;
        assert!(!prd_accept(&d));
    }
}
