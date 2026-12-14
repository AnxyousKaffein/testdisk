//! Puerto Rust de `src/file_ses.c`, `src/file_sgcta.c`,
//! `src/file_shn.c` y `src/file_shp.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch54-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `ses`: firma COOLNESS; sin chequeo.
//! - `sgcta`: firma CamFile 16B; sin chequeo.
//! - `shn`: firma ajkg02; sin chequeo.
//! - `shp`: firma 0000270a; version le32@28==1000 y
//!   size=2*be32@24 >= 100; min=100; calc=size. Size.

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
fn be32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4).map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}

/// `file_hint_ses` (`src/file_ses.c:38`).
pub const HINT_SES: FormatHint = FormatHint {
    extension: "ses",
    description: "Cool Edit/Adobe Audition session",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"COOLNESS",
};

/// `file_hint_sgcta` (`src/file_sgcta.c:37`).
pub const SGCTA_HEADER: [u8; 16] = [
    b'C', b'a', b'm', b'B', b'F', b'i', b'l', b'e', 0x01, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00,
];
pub const HINT_SGCTA: FormatHint = FormatHint {
    extension: "sgcta",
    description: "Ciel",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &SGCTA_HEADER,
};

/// `file_hint_shn` (`src/file_shn.c:37`).
pub const SHN_HEADER: [u8; 5] = [b'a', b'j', b'k', b'g', 0x02];
pub const HINT_SHN: FormatHint = FormatHint {
    extension: "shn",
    description: "Shorten audio file",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &SHN_HEADER,
};

/// `file_hint_shp` (`src/file_shp.c:40`).
pub const SHP_HEADER: [u8; 4] = [0x00, 0x00, 0x27, 0x0a];
pub const HINT_SHP: FormatHint = FormatHint {
    extension: "shp",
    description: "ESRI Shapefile",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &SHP_HEADER,
};
/// `sizeof(struct shp_header)`=36; size be32@24, version
/// le32@28 (medidos). `min_filesize=100` en el check.
pub const SHP_HEADER_SIZE: usize = 36;
pub const SHP_SIZE_OFF: usize = 24;
pub const SHP_VERSION_OFF: usize = 28;
pub const SHP_MIN: u64 = 100;

/// Aceptacion de `header_check_shp`: version==1000 y
/// 2*be32(size) >= 100. Devuelve el calc.
pub fn shp_accept(buffer: &[u8]) -> Option<u64> {
    if le32_at(buffer, SHP_VERSION_OFF) != Some(1000) {
        return None;
    }
    let size = 2 * u64::from(be32_at(buffer, SHP_SIZE_OFF)?);
    if size < SHP_MIN {
        return None;
    }
    Some(size)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put32le(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }
    fn put32be(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_be_bytes());
    }

    #[test]
    fn hints_lote55() {
        assert_eq!(HINT_SES.extension, "ses");
        assert_eq!(HINT_SES.description, "Cool Edit/Adobe Audition session");
        assert_eq!(HINT_SES.signature, b"COOLNESS");
        assert_eq!(HINT_SGCTA.extension, "sgcta");
        assert_eq!(HINT_SGCTA.description, "Ciel");
        assert_eq!(HINT_SGCTA.signature, &SGCTA_HEADER);
        assert_eq!(SGCTA_HEADER.len(), 16);
        assert_eq!(HINT_SHN.extension, "shn");
        assert_eq!(HINT_SHN.description, "Shorten audio file");
        assert_eq!(HINT_SHN.signature, &SHN_HEADER);
        assert_eq!(HINT_SHP.extension, "shp");
        assert_eq!(HINT_SHP.description, "ESRI Shapefile");
        assert_eq!(HINT_SHP.signature, &SHP_HEADER);
        assert_eq!(SHP_HEADER_SIZE, 36);
        assert_eq!(SHP_SIZE_OFF, 24);
        assert_eq!(SHP_VERSION_OFF, 28);
        assert_eq!(SHP_MIN, 100);
        for h in [HINT_SES, HINT_SGCTA, HINT_SHN, HINT_SHP] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    #[test]
    fn aceptaciones_lote55() {
        // shp: version 1000, size be32 50 -> calc 100 (borde)
        let mut s = vec![0u8; 36];
        s[0..4].copy_from_slice(&SHP_HEADER);
        put32be(&mut s, SHP_SIZE_OFF, 50);
        put32le(&mut s, SHP_VERSION_OFF, 1000);
        assert_eq!(shp_accept(&s), Some(100));
        put32be(&mut s, SHP_SIZE_OFF, 49);
        assert_eq!(shp_accept(&s), None);
        put32be(&mut s, SHP_SIZE_OFF, 50);
        put32le(&mut s, SHP_VERSION_OFF, 999);
        assert_eq!(shp_accept(&s), None);
    }
}
