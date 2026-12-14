//! Puerto Rust de los hints `src/file_ado.c`, `src/file_all.c`,
//! `src/file_atd.c` y `src/file_bdm.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch2-rs`, ampliado con los
//! chequeos propios de este lote).
//!
//! Quirks por formato (fieles al C):
//! - `ado`: `header_check` valida `buffer[0]==0 && buffer[1]==1`
//!   ANTES del reset; si no, devuelve 0 sin tocar nada. Firma en
//!   offset 0x2c: `"\5Black\0\0"` (8 bytes).
//! - `all`: `max_filesize` literal `50*1024*1024` (no el maximo) y
//!   `header_check` fija `min_filesize=122` tras el reset.
//! - `atd`: firma `"ABSOLUTE" "DATABASE"` (16 bytes) en 0, sin chequeo.
//! - `bdm`: registra DOS firmas (`INDX0100` siempre, `MOBJ0100`
//!   salvo FRAMAC — en este build, siempre) con el mismo check.

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;

/// Tabla pura de un formato (campos de `file_hint_t` + firma(s)).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormatHint {
    pub extension: &'static str,
    pub description: &'static str,
    pub max_filesize: u64,
    pub recover: i32,
    pub enable_by_default: u32,
    /// Todas las firmas registradas (offset, bytes). `bdm` tiene 2.
    pub signatures: &'static [(u32, &'static [u8])],
}

/// `file_hint_ado` (`src/file_ado.c:37`).
pub const HINT_ADO: FormatHint = FormatHint {
    extension: "ado",
    description: "Adobe Duotone Options",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    signatures: &[(0x2c, b"\x05Black\0\0")],
};

/// Chequeo previo de `header_check_ado`: `buffer[0]==0 && buffer[1]==1`
/// (requiere `buffer_size >= 2` segun el contrato FramaC del C).
pub fn ado_prefix_ok(buffer: &[u8]) -> bool {
    buffer.len() >= 2 && buffer[0] == 0 && buffer[1] == 1
}

/// `file_hint_all` (`src/file_all.c:37`): max literal y min_filesize.
pub const HINT_ALL: FormatHint = FormatHint {
    extension: "all",
    description: "Cubase Song file: .all",
    max_filesize: 50 * 1024 * 1024,
    recover: 1,
    enable_by_default: 1,
    signatures: &[(0, &[0x00, 0x00, 0x00, 0x48, 0x00, 0x00, 0x06, 0x04])],
};

/// `min_filesize` que fija `header_check_all` (`src/file_all.c:52`).
pub const ALL_MIN_FILESIZE: u64 = 122;

/// `file_hint_atd` (`src/file_atd.c:37`).
pub const HINT_ATD: FormatHint = FormatHint {
    extension: "atd",
    description: "Agelong Tree Database/Abs0luteDatabase",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    signatures: &[(0, b"ABS0LUTEDATABASE")],
};

/// `file_hint_bdm` (`src/file_bdm.c:37`): dos firmas, mismo check.
pub const HINT_BDM: FormatHint = FormatHint {
    extension: "bdm",
    description: "AVHCD index",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    signatures: &[(0, b"INDX0100"), (0, b"MOBJ0100")],
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hints_lote3() {
        assert_eq!(HINT_ADO.extension, "ado");
        assert_eq!(HINT_ADO.description, "Adobe Duotone Options");
        assert_eq!(HINT_ADO.max_filesize, PHOTOREC_MAX_FILE_SIZE);
        assert_eq!(HINT_ADO.signatures, &[(0x2c, &b"\x05Black\0\0"[..])]);
        assert_eq!(HINT_ALL.extension, "all");
        assert_eq!(HINT_ALL.description, "Cubase Song file: .all");
        assert_eq!(HINT_ALL.max_filesize, 50 * 1024 * 1024);
        assert_eq!(ALL_MIN_FILESIZE, 122);
        assert_eq!(HINT_ALL.signatures[0].1, &[0x00, 0x00, 0x00, 0x48, 0x00, 0x00, 0x06, 0x04]);
        assert_eq!(HINT_ATD.extension, "atd");
        assert_eq!(HINT_ATD.description, "Agelong Tree Database/Abs0luteDatabase");
        assert_eq!(HINT_ATD.signatures, &[(0, &b"ABS0LUTEDATABASE"[..])]);
        assert_eq!(HINT_BDM.extension, "bdm");
        assert_eq!(HINT_BDM.description, "AVHCD index");
        assert_eq!(
            HINT_BDM.signatures,
            &[(0, &b"INDX0100"[..]), (0, &b"MOBJ0100"[..])]
        );
        for h in [HINT_ADO, HINT_ATD, HINT_BDM] {
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
        assert_eq!(HINT_ALL.recover, 1);
    }

    #[test]
    fn ado_prefijo() {
        assert!(ado_prefix_ok(&[0, 1]));
        assert!(ado_prefix_ok(&[0, 1, 9, 9]));
        assert!(!ado_prefix_ok(&[0, 2]));
        assert!(!ado_prefix_ok(&[1, 1]));
        assert!(!ado_prefix_ok(&[0]));
        assert!(!ado_prefix_ok(&[]));
    }
}
