//! Puerto Rust de `src/file_drw.c`, `src/file_drw2.c`,
//! `src/file_ds2.c` y `src/file_dsc.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch11-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `drw`: firma `#UGC:2 DRAWING` (14B); check exige `isprint` en
//!   bytes 14..18; fija `file_check_drw` (footer `#END_OF_UGC`+1).
//! - `drw2`: firma binaria de 10B; MISMA extension "drw" que drw,
//!   descripcion distinta ("Designer DRW file"); sin chequeo.
//! - `ds2`: firma `\x03ds2`; check exige 24 digitos en 0x26..;
//!   fija min=0x200 y time via `get_time_from_YYMMDDHHMMSS` externa.
//! - `dsc`: firma `MLT` en offset 588; `recover=0`,
//!   `enable_by_default=0`, max 1MiB; check exige buffer_size>=1024
//!   y fija min=591.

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

/// `file_hint_drw` (`src/file_drw.c:38`).
pub const DRW_HEADER: [u8; 14] = [
    b'#', b'U', b'G', b'C', b':', b'2', b' ', b'D',
    b'R', b'A', b'W', b'I', b'N', b'G',
];
pub const HINT_DRW: FormatHint = FormatHint {
    extension: "drw",
    description: "Pro/ENGINEER Drawing",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &DRW_HEADER,
};
/// Footer de `file_check_drw`: `#END_OF_UGC` (11B) con 1 extra.
pub const DRW_FOOTER: &[u8] = b"#END_OF_UGC";
pub const DRW_FOOTER_EXTRA: u32 = 1;

/// Aceptacion de `header_check_drw`: bytes 14..18 imprimibles
/// (C `isprint` en locale C: 0x20..=0x7e).
pub fn drw_accept(buffer: &[u8]) -> bool {
    (14..18).all(|i| buffer.get(i).is_some_and(|b| (0x20..=0x7e).contains(b)))
}

/// `file_hint_drw2` (`src/file_drw2.c:37`): misma extension "drw".
pub const DRW2_HEADER: [u8; 10] = [0x01, 0xff, 0x02, 0x04, 0x03, 0x02, 0x00, 0x02, 0x02, 0x02];
pub const HINT_DRW2: FormatHint = FormatHint {
    extension: "drw",
    description: "Designer DRW file",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &DRW2_HEADER,
};

/// `file_hint_ds2` (`src/file_ds2.c:40`).
pub const DS2_HEADER: [u8; 4] = [0x03, b'd', b's', b'2'];
pub const HINT_DS2: FormatHint = FormatHint {
    extension: "ds2",
    description: "Digital Speech Standard v2",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &DS2_HEADER,
};
/// Offset de la fecha (24 digitos) y min_filesize de `header_check_ds2`.
pub const DS2_DATE_OFF: usize = 0x26;
pub const DS2_MIN: u64 = 0x200;

/// Aceptacion de `header_check_ds2`: 24 digitos ASCII en 0x26...
pub fn ds2_accept(buffer: &[u8]) -> bool {
    buffer
        .get(DS2_DATE_OFF..DS2_DATE_OFF + 24)
        .is_some_and(|s| s.iter().all(|b| b.is_ascii_digit()))
}

/// `file_hint_dsc` (`src/file_dsc.c:36`): recover=0, en=0, max 1MiB.
pub const DSC_MAX: u64 = 1024 * 1024;
pub const HINT_DSC: FormatHint = FormatHint {
    extension: "dsc",
    description: "Nikon dsc",
    max_filesize: DSC_MAX,
    recover: 0,
    enable_by_default: 0,
    sig_offset: 588,
    signature: b"MLT",
};
/// `min_filesize=588+3` y `buffer_size>=1024` exigidos por el check.
pub const DSC_MIN: u64 = 591;
pub const DSC_MIN_BUFFER: usize = 1024;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hints_lote12() {
        assert_eq!(HINT_DRW.extension, "drw");
        assert_eq!(HINT_DRW.description, "Pro/ENGINEER Drawing");
        assert_eq!(HINT_DRW.signature, &DRW_HEADER);
        assert_eq!(DRW_HEADER.len(), 14);
        assert_eq!(DRW_FOOTER, b"#END_OF_UGC");
        assert_eq!(DRW_FOOTER.len(), 11);
        assert_eq!(DRW_FOOTER_EXTRA, 1);
        assert_eq!(HINT_DRW2.extension, "drw");
        assert_eq!(HINT_DRW2.description, "Designer DRW file");
        assert_eq!(HINT_DRW2.signature, &DRW2_HEADER);
        assert_eq!(HINT_DS2.extension, "ds2");
        assert_eq!(HINT_DS2.description, "Digital Speech Standard v2");
        assert_eq!(HINT_DS2.signature, &DS2_HEADER);
        assert_eq!(DS2_MIN, 0x200);
        assert_eq!(HINT_DSC.extension, "dsc");
        assert_eq!(HINT_DSC.description, "Nikon dsc");
        assert_eq!(HINT_DSC.max_filesize, 1024 * 1024);
        assert_eq!(HINT_DSC.recover, 0);
        assert_eq!(HINT_DSC.enable_by_default, 0);
        assert_eq!(HINT_DSC.sig_offset, 588);
        assert_eq!(HINT_DSC.signature, b"MLT");
        assert_eq!(DSC_MIN, 591);
        assert_eq!(DSC_MIN_BUFFER, 1024);
        for h in [HINT_DRW, HINT_DRW2, HINT_DS2] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    #[test]
    fn aceptaciones_lote12() {
        let mut d = vec![0u8; 18];
        d[0..14].copy_from_slice(&DRW_HEADER);
        d[14..18].copy_from_slice(b"ABCD");
        assert!(drw_accept(&d));
        d[15] = 0x00;
        assert!(!drw_accept(&d));
        d[15] = b'B';
        d[17] = 0x7f;
        assert!(!drw_accept(&d));
        assert!(!drw_accept(&[0u8; 14]));

        let mut s = vec![0u8; 0x26 + 24];
        s[0..4].copy_from_slice(&DS2_HEADER);
        s[DS2_DATE_OFF..DS2_DATE_OFF + 24].copy_from_slice(b"240615120000000000000000");
        assert!(ds2_accept(&s));
        s[DS2_DATE_OFF + 10] = b'x';
        assert!(!ds2_accept(&s));
        assert!(!ds2_accept(&[0u8; 0x20]));
    }
}
