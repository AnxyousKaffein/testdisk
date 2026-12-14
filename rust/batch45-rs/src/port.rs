//! Puerto Rust de `src/file_pfx.c`, `src/file_pgdump.c`,
//! `src/file_plist.c` y `src/file_plr.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch44-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `pfx`: firma OID pkcs7 en offset 11; check exige cabecera
//!   DER 30 82 .. 02 01 03 30 82 y size=be16@2+4 >= 22. Size.
//! - `pgdump`: firma PGDMP; check exige intSize@8 en 1..=32
//!   (sizeof hdr = 43 medido). Extension "dump" en la hint.
//! - `plist`: firma bplist00; guarda adv SOLO si el recovery
//!   viejo es qbb o sqlite (hints externas, enlace cruzado).
//! - `plr`: firma binaria de 16B; calc FIJO 1856 + Size.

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

/// `file_hint_pfx` (`src/file_pfx.c:37`).
pub const PFX_OID: [u8; 11] = [0x06, 0x09, 0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x07, 0x01];
pub const HINT_PFX: FormatHint = FormatHint {
    extension: "pfx",
    description: "PKCS#12 keys",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 11,
    signature: &PFX_OID,
};
/// Minimo exigido: size >= 11+11 = 22.
pub const PFX_MIN: u64 = 22;

/// Aceptacion de `header_check_pfx`: cabecera DER y size be16+4.
pub fn pfx_accept(buffer: &[u8]) -> Option<u64> {
    if buffer.get(0) != Some(&0x30)
        || buffer.get(1) != Some(&0x82)
        || buffer.get(4) != Some(&0x02)
        || buffer.get(5) != Some(&0x01)
        || buffer.get(6) != Some(&0x03)
        || buffer.get(7) != Some(&0x30)
        || buffer.get(8) != Some(&0x82)
    {
        return None;
    }
    let size = (u64::from(*buffer.get(2)?) << 8) + u64::from(*buffer.get(3)?) + 4;
    if size < PFX_MIN {
        return None;
    }
    Some(size)
}

/// `file_hint_pgdump` (`src/file_pgdump.c:89`).
pub const HINT_PGDUMP: FormatHint = FormatHint {
    extension: "dump",
    description: "Postgresql Binary Dump",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"PGDMP",
};
/// `sizeof(struct pgdmp_hdr)` packed = 43; intSize@8 (medido).
pub const PGDUMP_HDR_SIZE: usize = 43;
pub const PGDUMP_INTSIZE_OFF: usize = 8;

/// Aceptacion de `header_check_pgdump`: intSize en 1..=32.
pub fn pgdump_accept(buffer: &[u8]) -> bool {
    matches!(buffer.get(PGDUMP_INTSIZE_OFF), Some(1..=32))
}

/// `file_hint_plist` (`src/file_plist.c:42`).
pub const HINT_PLIST: FormatHint = FormatHint {
    extension: "plist",
    description: "Apple binary property list",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"bplist00",
};

/// `file_hint_plr` (`src/file_plr.c:37`).
pub const PLR_HEADER: [u8; 16] = [
    0x0f, b'w', b'g', 0xfe, 0xb1, b'J', 0xb2, 0xef, 0xfc, b'j', 0x9b, b'K',
    b'x', 0x5b, 0xf4, b'V',
];
pub const HINT_PLR: FormatHint = FormatHint {
    extension: "plr",
    description: "Terraria Player File",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &PLR_HEADER,
};
/// `calculated_file_size=1856` fijo de `header_check_plr`.
pub const PLR_CALC: u64 = 1856;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hints_lote45() {
        assert_eq!(HINT_PFX.extension, "pfx");
        assert_eq!(HINT_PFX.description, "PKCS#12 keys");
        assert_eq!(HINT_PFX.sig_offset, 11);
        assert_eq!(HINT_PFX.signature, &PFX_OID);
        assert_eq!(PFX_OID.len(), 11);
        assert_eq!(PFX_MIN, 22);
        assert_eq!(HINT_PGDUMP.extension, "dump");
        assert_eq!(HINT_PGDUMP.description, "Postgresql Binary Dump");
        assert_eq!(HINT_PGDUMP.signature, b"PGDMP");
        assert_eq!(PGDUMP_HDR_SIZE, 43);
        assert_eq!(PGDUMP_INTSIZE_OFF, 8);
        assert_eq!(HINT_PLIST.extension, "plist");
        assert_eq!(HINT_PLIST.description, "Apple binary property list");
        assert_eq!(HINT_PLIST.signature, b"bplist00");
        assert_eq!(HINT_PLR.extension, "plr");
        assert_eq!(HINT_PLR.description, "Terraria Player File");
        assert_eq!(HINT_PLR.signature, &PLR_HEADER);
        assert_eq!(PLR_HEADER.len(), 16);
        assert_eq!(PLR_CALC, 1856);
        for h in [HINT_PFX, HINT_PGDUMP, HINT_PLIST, HINT_PLR] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    #[test]
    fn aceptaciones_lote45() {
        // pfx: 30 82 XX XX 02 01 03 30 82; size=0x0100+4
        let mut x = vec![0u8; 22];
        x[0] = 0x30;
        x[1] = 0x82;
        x[2] = 0x01;
        x[3] = 0x00;
        x[4] = 0x02;
        x[5] = 0x01;
        x[6] = 0x03;
        x[7] = 0x30;
        x[8] = 0x82;
        assert_eq!(pfx_accept(&x), Some(0x100 + 4));
        x[6] = 0x04;
        assert_eq!(pfx_accept(&x), None);
        x[6] = 0x03;
        x[2] = 0x00;
        x[3] = 0x05; // size=9 < 22
        assert_eq!(pfx_accept(&x), None);

        // pgdump
        let mut d = vec![0u8; 43];
        d[0..5].copy_from_slice(b"PGDMP");
        d[PGDUMP_INTSIZE_OFF] = 4;
        assert!(pgdump_accept(&d));
        d[PGDUMP_INTSIZE_OFF] = 0;
        assert!(!pgdump_accept(&d));
        d[PGDUMP_INTSIZE_OFF] = 33;
        assert!(!pgdump_accept(&d));
        d[PGDUMP_INTSIZE_OFF] = 32;
        assert!(pgdump_accept(&d));
    }
}
