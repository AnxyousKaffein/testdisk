//! Puerto Rust de `src/file_rns.c`, `src/file_rpm.c`,
//! `src/file_rvl.c` y `src/file_rw2.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch52-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `rns`: firma textual de 31B; sin chequeo.
//! - `rpm`: firma edabeedB03; type be16@6 <=1, signature_type
//!   be16@78 en {0,1,5}, name[0]!=0; min=96+16+16; rename propio
//!   (nombre en offset 10, 66B, ext rpm force=0).
//! - `rvl`: firma rvl\0; ceros en 5,9,10,11 y version 1/2 en 4;
//!   min=28.
//! - `rw2`: firma IIU\0; diroff le32@4 >= sizeof(TIFFHeader)=8;
//!   fecha TIFF + file_check_tiff_le externo.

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

/// `file_hint_rns` (`src/file_rns.c:37`).
pub const RNS_HEADER: &[u8] = b"Propellerheads Reason Song File";
pub const HINT_RNS: FormatHint = FormatHint {
    extension: "rns",
    description: "Reason Audio File",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: RNS_HEADER,
};

/// `file_hint_rpm` (`src/file_rpm.c:38`).
pub const RPM_HEADER: [u8; 5] = [0xed, 0xab, 0xee, 0xdb, 0x03];
pub const HINT_RPM: FormatHint = FormatHint {
    extension: "rpm",
    description: "RPM package",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &RPM_HEADER,
};
/// `sizeof(struct rpmlead)`=96; type@6, name@10 (66B),
/// signature_type@78 (medidos). min=96+16+16=128.
pub const RPM_LEAD_SIZE: usize = 96;
pub const RPM_TYPE_OFF: usize = 6;
pub const RPM_NAME_OFF: usize = 10;
pub const RPM_NAME_SIZE: usize = 66;
pub const RPM_SIGTYPE_OFF: usize = 78;
pub const RPM_MIN: u64 = 96 + 16 + 16;

/// Aceptacion de `header_check_rpm`.
pub fn rpm_accept(buffer: &[u8]) -> bool {
    let Some(ty) = be16_at(buffer, RPM_TYPE_OFF) else {
        return false;
    };
    if ty > 1 {
        return false;
    }
    match be16_at(buffer, RPM_SIGTYPE_OFF) {
        Some(0) | Some(1) | Some(5) => {}
        _ => return false,
    }
    buffer.get(RPM_NAME_OFF) != Some(&0)
}

/// `file_hint_rvl` (`src/file_rvl.c:37`).
pub const RVL_HEADER: [u8; 4] = [b'r', b'v', b'l', 0x00];
pub const HINT_RVL: FormatHint = FormatHint {
    extension: "rvl",
    description: "Revelation password",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &RVL_HEADER,
};
/// `min_filesize=12+16` de `header_check_rvl`.
pub const RVL_MIN: u64 = 12 + 16;

/// Aceptacion de `header_check_rvl`: ceros y version 1/2.
pub fn rvl_accept(buffer: &[u8]) -> bool {
    buffer.get(5) == Some(&0)
        && buffer.get(9) == Some(&0)
        && buffer.get(10) == Some(&0)
        && buffer.get(11) == Some(&0)
        && matches!(buffer.get(4), Some(1) | Some(2))
}

/// `file_hint_rw2` (`src/file_rw2.c:39`).
pub const RW2_HEADER: [u8; 4] = [b'I', b'I', b'U', 0x00];
pub const HINT_RW2: FormatHint = FormatHint {
    extension: "rw2",
    description: "Panasonic/Leica RAW",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &RW2_HEADER,
};
/// `sizeof(TIFFHeader)` = 8; diroff le32@4 (medido).
pub const TIFF_HEADER_SIZE: usize = 8;
pub const TIFF_DIROFF_OFF: usize = 4;

/// Aceptacion de `header_check_rw2`: diroff >= 8.
pub fn rw2_accept(buffer: &[u8]) -> bool {
    le32_at(buffer, TIFF_DIROFF_OFF).is_some_and(|v| v as usize >= TIFF_HEADER_SIZE)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put16be(b: &mut [u8], off: usize, v: u16) {
        b[off..off + 2].copy_from_slice(&v.to_be_bytes());
    }
    fn put32le(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }

    #[test]
    fn hints_lote53() {
        assert_eq!(HINT_RNS.extension, "rns");
        assert_eq!(HINT_RNS.description, "Reason Audio File");
        assert_eq!(HINT_RNS.signature, RNS_HEADER);
        assert_eq!(RNS_HEADER.len(), 31);
        assert_eq!(HINT_RPM.extension, "rpm");
        assert_eq!(HINT_RPM.description, "RPM package");
        assert_eq!(HINT_RPM.signature, &RPM_HEADER);
        assert_eq!(RPM_LEAD_SIZE, 96);
        assert_eq!(RPM_TYPE_OFF, 6);
        assert_eq!(RPM_NAME_OFF, 10);
        assert_eq!(RPM_NAME_SIZE, 66);
        assert_eq!(RPM_SIGTYPE_OFF, 78);
        assert_eq!(RPM_MIN, 128);
        assert_eq!(HINT_RVL.extension, "rvl");
        assert_eq!(HINT_RVL.description, "Revelation password");
        assert_eq!(HINT_RVL.signature, &RVL_HEADER);
        assert_eq!(RVL_MIN, 28);
        assert_eq!(HINT_RW2.extension, "rw2");
        assert_eq!(HINT_RW2.description, "Panasonic/Leica RAW");
        assert_eq!(HINT_RW2.signature, &RW2_HEADER);
        assert_eq!(TIFF_HEADER_SIZE, 8);
        assert_eq!(TIFF_DIROFF_OFF, 4);
        for h in [HINT_RNS, HINT_RPM, HINT_RVL, HINT_RW2] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    #[test]
    fn aceptaciones_lote53() {
        // rpm valido
        let mut r = vec![0u8; 96];
        r[0..5].copy_from_slice(&RPM_HEADER);
        put16be(&mut r, RPM_TYPE_OFF, 0);
        r[RPM_NAME_OFF] = b'a';
        put16be(&mut r, RPM_SIGTYPE_OFF, 5);
        assert!(rpm_accept(&r));
        put16be(&mut r, RPM_TYPE_OFF, 2);
        assert!(!rpm_accept(&r));
        put16be(&mut r, RPM_TYPE_OFF, 0);
        r[RPM_NAME_OFF] = 0;
        assert!(!rpm_accept(&r));
        r[RPM_NAME_OFF] = b'a';
        put16be(&mut r, RPM_SIGTYPE_OFF, 2);
        assert!(!rpm_accept(&r));

        // rvl
        let mut v = vec![0u8; 12];
        v[0..4].copy_from_slice(&RVL_HEADER);
        v[4] = 2;
        assert!(rvl_accept(&v));
        v[4] = 3;
        assert!(!rvl_accept(&v));
        v[4] = 1;
        v[9] = 1;
        assert!(!rvl_accept(&v));

        // rw2
        let mut t = vec![0u8; 8];
        t[0..4].copy_from_slice(&RW2_HEADER);
        put32le(&mut t, TIFF_DIROFF_OFF, 8);
        assert!(rw2_accept(&t));
        put32le(&mut t, TIFF_DIROFF_OFF, 7);
        assert!(!rw2_accept(&t));
    }
}
