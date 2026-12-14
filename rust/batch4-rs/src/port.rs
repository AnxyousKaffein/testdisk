//! Puerto Rust de `src/file_bim.c`, `src/file_bz2.c`,
//! `src/file_gho.c` y `src/file_hm.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch3-rs`, con los chequeos
//! propios de este lote).
//!
//! Quirks por formato (fieles al C):
//! - `bim`: firma de 32 bytes en 0 (URN de schema), sin chequeo.
//! - `bz2`: firma corta `"BZh"` en 0 para el motor; el check valida
//!   los 10 bytes completos (`BZh[0-9]1AY&SY`) antes del reset.
//! - `gho`: firma `{fe,ef,01}` en 0; el check (`header_check_ghost`)
//!   valida `buffer[8..16]==01 01 00...` antes del reset.
//! - `hm`: firma de 23 bytes en 0 (incluye `1f 8b` gzip embebido),
//!   sin chequeo.
//! Los cuatro usan `max_filesize=PHOTOREC_MAX_FILE_SIZE`.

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

/// `file_hint_bim` (`src/file_bim.c:37`): firma URN de 32 bytes en 0.
pub const BIM_HEADER: [u8; 32] = [
    0x00, 0x1f, 0x01, b'4', b'u', b'r', b'n', b':',
    b's', b'c', b'h', b'e', b'm', b'a', b's', b'-',
    b'p', b'r', b'o', b'f', b'e', b's', b's', b'i',
    b'o', b'n', b'a', b'l', b'D', b'i', b's', b'c',
];
pub const HINT_BIM: FormatHint = FormatHint {
    extension: "bim",
    description: "Broadcast Interface Module",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &BIM_HEADER,
};

/// `file_hint_bz2` (`src/file_bz2.c:37`): firma motor `"BZh"`.
pub const HINT_BZ2: FormatHint = FormatHint {
    extension: "bz2",
    description: "bzip2 compressed data",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"BZh",
};

/// Chequeo de `header_check_bz2` (`src/file_bz2.c:52`): los 10 bytes
/// `BZh` + digito ASCII + `1AY&SY` (requiere `buffer_size >= 10`).
pub fn bz2_header_ok(buffer: &[u8]) -> bool {
    buffer.len() >= 10
        && buffer[0] == b'B'
        && buffer[1] == b'Z'
        && buffer[2] == b'h'
        && (b'0'..=b'9').contains(&buffer[3])
        && buffer[4] == b'1'
        && buffer[5] == b'A'
        && buffer[6] == b'Y'
        && buffer[7] == b'&'
        && buffer[8] == b'S'
        && buffer[9] == b'Y'
}

/// `file_hint_gho` (`src/file_gho.c:37`): firma `{fe,ef,01}` en 0.
pub const HINT_GHO: FormatHint = FormatHint {
    extension: "gho",
    description: "Ghost",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &[0xfe, 0xef, 0x01],
};

/// Segunda mitad que valida `header_check_ghost` en `buffer[8..16]`.
pub const GHO_NEXT: [u8; 8] = [0x01, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];

/// Chequeo de `header_check_ghost` (`src/file_gho.c:52`):
/// `memcmp(buffer+8, {01,01,00,00,00,00,00,00}, 8)==0`
/// (requiere `buffer_size >= 16`).
pub fn gho_header_ok(buffer: &[u8]) -> bool {
    buffer.len() >= 16 && buffer[8..16] == GHO_NEXT
}

/// `file_hint_hm` (`src/file_hm.c:37`): firma de 23 bytes en 0.
pub const HM_HEADER: [u8; 23] = [
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x14, 0x40, 0x1f, 0x8b, 0x08, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x0b, 0xed,
];
pub const HINT_HM: FormatHint = FormatHint {
    extension: "hm",
    description: "HyperMesh, structural analysis software",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &HM_HEADER,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hints_lote4() {
        assert_eq!(HINT_BIM.extension, "bim");
        assert_eq!(HINT_BIM.description, "Broadcast Interface Module");
        assert_eq!(HINT_BIM.signature.len(), 32);
        assert_eq!(HINT_BIM.signature[3], b'4');
        assert_eq!(HINT_BIM.signature[31], b'c');
        assert_eq!(HINT_BZ2.extension, "bz2");
        assert_eq!(HINT_BZ2.description, "bzip2 compressed data");
        assert_eq!(HINT_BZ2.signature, b"BZh");
        assert_eq!(HINT_GHO.extension, "gho");
        assert_eq!(HINT_GHO.description, "Ghost");
        assert_eq!(HINT_GHO.signature, &[0xfe, 0xef, 0x01]);
        assert_eq!(HINT_HM.extension, "hm");
        assert_eq!(HINT_HM.description, "HyperMesh, structural analysis software");
        assert_eq!(HINT_HM.signature.len(), 23);
        assert_eq!(HINT_HM.signature[12], 0x1f);
        assert_eq!(HINT_HM.signature[13], 0x8b);
        for h in [HINT_BIM, HINT_BZ2, HINT_GHO, HINT_HM] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
            assert_eq!(h.sig_offset, 0);
        }
    }

    #[test]
    fn bz2_y_gho_checks() {
        assert!(bz2_header_ok(b"BZh91AY&SY"));
        assert!(bz2_header_ok(b"BZh01AY&SY-tail"));
        assert!(!bz2_header_ok(b"BZhA1AY&SY"));
        assert!(!bz2_header_ok(b"BZh91AY&SZ"));
        assert!(!bz2_header_ok(b"BZh91AY&S"));
        assert!(!bz2_header_ok(b"BZ"));
        let mut g = [0u8; 16];
        g[8..16].copy_from_slice(&GHO_NEXT);
        assert!(gho_header_ok(&g));
        g[9] = 0x02;
        assert!(!gho_header_ok(&g));
        assert!(!gho_header_ok(&[0u8; 15]));
        assert!(!gho_header_ok(&[]));
    }
}
