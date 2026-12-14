//! Puerto Rust de `src/file_gam.c`, `src/file_gct.c`,
//! `src/file_gpx.c` y `src/file_gi.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch23-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `gam`: firma GAPP\x07\x02, sin chequeo.
//! - `gct`: firma JLGEN2XFI; calc FIJO 2416 + Size, sin chequeo.
//! - `gpx`: firma BCFZ; check exige magic binario en offset 8.
//! - `gi`: firma Roxio de 12B; check rechaza size>MAX; calc=size+20.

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

/// `file_hint_gam` (`src/file_gam.c:37`).
pub const GAM_HEADER: [u8; 6] = [b'G', b'A', b'P', b'P', 0x07, 0x02];
pub const HINT_GAM: FormatHint = FormatHint {
    extension: "gam",
    description: "Games Factory",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &GAM_HEADER,
};

/// `file_hint_gct` (`src/file_gct.c:37`).
pub const GCT_HEADER: [u8; 9] = [b'J', b'L', b'G', b'E', b'N', b'2', b'X', b'F', b'I'];
pub const HINT_GCT: FormatHint = FormatHint {
    extension: "gct",
    description: "XFI Electronic Fuel Injection Systems",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &GCT_HEADER,
};
/// `calculated_file_size=2416` fijo de `header_check_gct`.
pub const GCT_CALC: u64 = 2416;

/// `file_hint_gpx` (`src/file_gpx.c:37`).
pub const HINT_GPX: FormatHint = FormatHint {
    extension: "gpx",
    description: "Guitar Pro 6",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"BCFZ",
};
/// Magic binario que exige el check en offset 8 (`src/file_gpx.c:55`).
pub const GPX_MAGIC2: [u8; 8] = [0x68, 0x48, 0x68, 0xcd, 0x4c, 0x00, 0x01, 0x80];

/// Aceptacion de `header_check_gpx`: magic2 en offset 8.
pub fn gpx_accept(buffer: &[u8]) -> bool {
    buffer.get(8..16) == Some(&GPX_MAGIC2[..])
}

/// `file_hint_gi` (`src/file_gi.c:38`).
pub const GI_HEADER: [u8; 12] = [
    0xda, 0xda, 0xfe, 0xfe, 0x00, 0x06, 0x1c, 0x04, 0x00, 0x04, 0x00, 0x00,
];
pub const HINT_GI: FormatHint = FormatHint {
    extension: "gi",
    description: "Roxio Creator",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &GI_HEADER,
};

fn le64_at(b: &[u8], off: usize) -> Option<u64> {
    b.get(off..off + 8).map(|s| {
        u64::from_le_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]])
    })
}

/// Aceptacion de `header_check_gi`: `le64(size@12) <= MAX`;
/// devuelve calc = size + 20.
pub fn gi_accept(buffer: &[u8]) -> Option<u64> {
    let size = le64_at(buffer, 12)?;
    if size > PHOTOREC_MAX_FILE_SIZE {
        None
    } else {
        Some(size + 20)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put64le(b: &mut [u8], off: usize, v: u64) {
        b[off..off + 8].copy_from_slice(&v.to_le_bytes());
    }

    #[test]
    fn hints_lote24() {
        assert_eq!(HINT_GAM.extension, "gam");
        assert_eq!(HINT_GAM.description, "Games Factory");
        assert_eq!(HINT_GAM.signature, &GAM_HEADER);
        assert_eq!(HINT_GCT.extension, "gct");
        assert_eq!(HINT_GCT.description, "XFI Electronic Fuel Injection Systems");
        assert_eq!(HINT_GCT.signature, &GCT_HEADER);
        assert_eq!(HINT_GCT.signature.len(), 9);
        assert_eq!(GCT_CALC, 2416);
        assert_eq!(HINT_GPX.extension, "gpx");
        assert_eq!(HINT_GPX.description, "Guitar Pro 6");
        assert_eq!(HINT_GPX.signature, b"BCFZ");
        assert_eq!(GPX_MAGIC2.len(), 8);
        assert_eq!(HINT_GI.extension, "gi");
        assert_eq!(HINT_GI.description, "Roxio Creator");
        assert_eq!(HINT_GI.signature, &GI_HEADER);
        assert_eq!(HINT_GI.signature.len(), 12);
        for h in [HINT_GAM, HINT_GCT, HINT_GPX, HINT_GI] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    #[test]
    fn aceptaciones_lote24() {
        let mut g = [0u8; 16];
        g[0..4].copy_from_slice(b"BCFZ");
        g[8..16].copy_from_slice(&GPX_MAGIC2);
        assert!(gpx_accept(&g));
        g[9] = 0x00;
        assert!(!gpx_accept(&g));
        assert!(!gpx_accept(&[0u8; 8]));

        let mut i = [0u8; 20];
        i[0..12].copy_from_slice(&GI_HEADER);
        put64le(&mut i, 12, 1000);
        assert_eq!(gi_accept(&i), Some(1020));
        put64le(&mut i, 12, PHOTOREC_MAX_FILE_SIZE + 1);
        assert_eq!(gi_accept(&i), None);
        put64le(&mut i, 12, PHOTOREC_MAX_FILE_SIZE);
        assert!(gi_accept(&i).is_some());
        assert_eq!(gi_accept(&[0u8; 12]), None);
    }
}
