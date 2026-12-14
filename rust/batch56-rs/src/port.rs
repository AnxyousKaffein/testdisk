//! Puerto Rust de `src/file_sib.c`, `src/file_sit.c`,
//! `src/file_skd.c` y `src/file_skp.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch55-rs`).
//!
//! Los cuatro son checks simples sin validacion de contenido:
//! aqui solo viven las tablas puras de firmas (como en los
//! lotes simples anteriores).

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

/// `file_hint_sib` (`src/file_sib.c:37`).
pub const SIB_HEADER: [u8; 9] = [0x0F, b'S', b'I', b'B', b'E', b'L', b'I', b'U', b'S'];
pub const HINT_SIB: FormatHint = FormatHint {
    extension: "sib",
    description: "Sibelius",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &SIB_HEADER,
};

/// `file_hint_sit` (`src/file_sit.c:37`).
pub const SIT_HEADER: [u8; 14] = [b'7', b'1', b'0', b'0', b' ', b'3', b'.', b'3', b'D', b' ', b'7', b'1', b'0', b'0'];
pub const HINT_SIT: FormatHint = FormatHint {
    extension: "sit",
    description: "Mikron image",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &SIT_HEADER,
};

/// `file_hint_skd` (`src/file_skd.c:36`).
pub const SKD_HEADER: [u8; 29] = *b"AutoSketch drawing database\r\n";
pub const HINT_SKD: FormatHint = FormatHint {
    extension: "skd",
    description: "AutoSketch drawing",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &SKD_HEADER,
};

/// `file_hint_skp` (`src/file_skp.c:37`).
pub const SKP_HEADER: [u8; 32] = [
    0xff, 0xfe, 0xff, 0x0e, b'S', 0x00, b'k', 0x00, b'e', 0x00, b't', 0x00,
    b'c', 0x00, b'h', 0x00, b'U', 0x00, b'p', 0x00, b' ', 0x00, b'M', 0x00,
    b'o', 0x00, b'd', 0x00, b'e', 0x00, b'l', 0x00,
];
pub const HINT_SKP: FormatHint = FormatHint {
    extension: "skp",
    description: "SketchUp",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &SKP_HEADER,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hints_lote56() {
        assert_eq!(HINT_SIB.extension, "sib");
        assert_eq!(HINT_SIB.description, "Sibelius");
        assert_eq!(HINT_SIB.signature, &SIB_HEADER);
        assert_eq!(SIB_HEADER.len(), 9);
        assert_eq!(SIB_HEADER[0], 0x0F);
        assert_eq!(HINT_SIT.extension, "sit");
        assert_eq!(HINT_SIT.description, "Mikron image");
        assert_eq!(HINT_SIT.signature, &SIT_HEADER);
        assert_eq!(SIT_HEADER, *b"7100 3.3D 7100");
        assert_eq!(HINT_SKD.extension, "skd");
        assert_eq!(HINT_SKD.description, "AutoSketch drawing");
        assert_eq!(HINT_SKD.signature, &SKD_HEADER);
        assert_eq!(SKD_HEADER.len(), 29);
        assert_eq!(HINT_SKP.extension, "skp");
        assert_eq!(HINT_SKP.description, "SketchUp");
        assert_eq!(HINT_SKP.signature, &SKP_HEADER);
        assert_eq!(SKP_HEADER.len(), 32);
        assert_eq!(SKP_HEADER[0..4], [0xff, 0xfe, 0xff, 0x0e]);
        for h in [HINT_SIB, HINT_SIT, HINT_SKD, HINT_SKP] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }
}
