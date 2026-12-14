//! Puerto Rust de `src/file_ibd.c`, `src/file_icc.c`,
//! `src/file_icns.c` y `src/file_info.c`: safe Rust; `lib.rs`
//! exporta bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch27-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `ibd`: firma "infimum" en 0xc063; check bifurca por tipo de
//!   pagina (0=Antelope flags!=0; 8=FSP_HDR: flags==0 o formato
//!   ZIP) y exige "supremum"@0xc070 si buffer>=0xc078. min=0xc078.
//! - `icc`: firma acsp@36; check exige file_size>=128 (be32@0),
//!   bytes 10/11 cero y 100..128 cero; calc=file_size + Size.
//! - `icns`: firma icns; check exige hdr_size>=8, icon_size>=8,
//!   icon_size<=hdr_size-8 y tipo de icono valido (tabla de 34).
//! - `info`: firma zbex... de 20B; sin chequeo.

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
fn be16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2)
        .map(|s| u16::from_be_bytes([s[0], s[1]]))
}

/// `file_hint_ibd` (`src/file_ibd.c:39`).
pub const HINT_IBD: FormatHint = FormatHint {
    extension: "ibd",
    description: "InnoDB database file",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0xc063,
    signature: b"infimum",
};
/// `FIL_PAGE_TYPE_FSP_HDR=8`, `DICT_TF_FORMAT_ZIP=1`,
/// `DICT_TF_FORMAT_MASK` calculado, `FSP_HEADER_OFFSET=38`,
/// `FSP_SPACE_FLAGS=16` (`src/file_ibd.c:48`).
pub const FIL_PAGE_TYPE_FSP_HDR: u16 = 8;
pub const DICT_TF_FORMAT_ZIP: u32 = 1;
pub const DICT_TF_FORMAT_MASK: u32 = 0x20;
pub const FSP_HEADER_OFFSET: usize = 38;
pub const FSP_SPACE_FLAGS: usize = 16;
/// `min_filesize=0xc078` y offset de "supremum" (0xc070).
pub const IBD_MIN: u64 = 0xc078;
pub const IBD_SUPREMUM_OFF: usize = 0xc070;

/// Aceptacion de `header_check_ibd` (`src/file_ibd.c:81`):
/// tipo be16@24 (tras lsn@16..24: offset=16+2=18? ver nota), flags
/// be32 en FSP_HEADER_OFFSET+FSP_SPACE_FLAGS=54, y supremum@0xc070
/// si el buffer alcanza 0xc078.
pub fn ibd_accept(buffer: &[u8]) -> bool {
    // type: fil header packed: space4 off4 prev4 next4 lsn8 type@24
    let ty = be16_at(buffer, 24).unwrap_or(0);
    let flags = be32_at(buffer, FSP_HEADER_OFFSET + FSP_SPACE_FLAGS).unwrap_or(0);
    if ty == 0 {
        if flags == 0 {
            return false;
        }
    } else if ty == FIL_PAGE_TYPE_FSP_HDR {
        let format = (flags & DICT_TF_FORMAT_MASK) >> 5;
        if flags != 0 && format != DICT_TF_FORMAT_ZIP {
            return false;
        }
    } else {
        return false;
    }
    if buffer.len() >= 0xc078
        && buffer.get(IBD_SUPREMUM_OFF..IBD_SUPREMUM_OFF + 8) != Some(b"supremum")
    {
        return false;
    }
    true
}

/// `file_hint_icc` (`src/file_icc.c:36`).
pub const HINT_ICC: FormatHint = FormatHint {
    extension: "icc",
    description: "Color profiles",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 36,
    signature: b"acsp",
};

/// Aceptacion de `header_check_icc`: devuelve el calc (be32@0)
/// si >=128, bytes 10/11 cero y 100..128 cero.
pub fn icc_accept(buffer: &[u8]) -> Option<u64> {
    let size = be32_at(buffer, 0).map(u64::from)?;
    if size < 128 || buffer.get(10) != Some(&0) || buffer.get(11) != Some(&0) {
        return None;
    }
    if !(100..128).all(|i| buffer.get(i) == Some(&0)) {
        return None;
    }
    Some(size)
}

/// `file_hint_icns` (`src/file_icns.c:38`).
pub const HINT_ICNS: FormatHint = FormatHint {
    extension: "icns",
    description: "Apple Icon Image",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"icns",
};
/// Tipos de icono validos (`src/file_icns.c:64`), 34 entradas.
pub const ICNS_TYPES: [&[u8; 4]; 34] = [
    b"ICON", b"ICN#", b"icm#", b"icm4", b"icm8", b"ics#", b"ics4", b"ics8",
    b"is32", b"s8mk", b"icl4", b"icl8", b"il32", b"l8mk", b"ich#", b"ich4",
    b"ich8", b"ih32", b"h8mk", b"it32", b"t8mk", b"icp4", b"icp5", b"icp6",
    b"ic07", b"ic08", b"ic09", b"ic10", b"ic11", b"ic12", b"ic13", b"ic14",
    b"TOC ", b"icnV",
];

/// `check_icon_type` puro.
pub fn icns_icon_type_ok(ty: &[u8]) -> bool {
    ICNS_TYPES.iter().any(|t| &t[..] == ty)
}

/// Aceptacion de `header_check_icns`: devuelve el calc (be32@4)
/// si hdr>=8, icon>=8, icon<=hdr-8 y tipo valido.
pub fn icns_accept(buffer: &[u8]) -> Option<u64> {
    let hdr_size = be32_at(buffer, 4)?;
    let icon_size = be32_at(buffer, 12)?;
    if hdr_size < 8 || icon_size < 8 || icon_size > hdr_size - 8 {
        return None;
    }
    if !icns_icon_type_ok(buffer.get(8..12)?) {
        return None;
    }
    Some(u64::from(hdr_size))
}

/// `file_hint_info` (`src/file_info.c:37`).
pub const INFO_HEADER: [u8; 20] = [
    b'z', b'b', b'e', b'x', 0x04, 0x00, 0x00, b'L',
    0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00,
    0x00, 0x04, 0x00, 0x00,
];
pub const HINT_INFO: FormatHint = FormatHint {
    extension: "info",
    description: "ZoomBrowser Thumbnail info",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &INFO_HEADER,
};

#[cfg(test)]
mod tests {
    use super::*;

    fn put32be(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_be_bytes());
    }
    fn put16be(b: &mut [u8], off: usize, v: u16) {
        b[off..off + 2].copy_from_slice(&v.to_be_bytes());
    }

    #[test]
    fn hints_lote28() {
        assert_eq!(HINT_IBD.extension, "ibd");
        assert_eq!(HINT_IBD.description, "InnoDB database file");
        assert_eq!(HINT_IBD.sig_offset, 0xc063);
        assert_eq!(HINT_IBD.signature, b"infimum");
        assert_eq!(IBD_MIN, 0xc078);
        assert_eq!(DICT_TF_FORMAT_MASK, 0x20);
        assert_eq!(HINT_ICC.extension, "icc");
        assert_eq!(HINT_ICC.description, "Color profiles");
        assert_eq!(HINT_ICC.sig_offset, 36);
        assert_eq!(HINT_ICC.signature, b"acsp");
        assert_eq!(HINT_ICNS.extension, "icns");
        assert_eq!(HINT_ICNS.description, "Apple Icon Image");
        assert_eq!(HINT_ICNS.signature, b"icns");
        assert_eq!(ICNS_TYPES.len(), 34);
        assert_eq!(ICNS_TYPES[0], b"ICON");
        assert_eq!(ICNS_TYPES[33], b"icnV");
        assert_eq!(HINT_INFO.extension, "info");
        assert_eq!(HINT_INFO.description, "ZoomBrowser Thumbnail info");
        assert_eq!(HINT_INFO.signature, &INFO_HEADER);
        assert_eq!(HINT_INFO.signature.len(), 20);
        for h in [HINT_IBD, HINT_ICC, HINT_ICNS, HINT_INFO] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    #[test]
    fn aceptaciones_lote28() {
        // ibd: tipo 0 con flags!=0 acepta; flags==0 rechaza
        let mut b = vec![0u8; 0xc080];
        b[24..26].copy_from_slice(&0u16.to_be_bytes());
        put32be(&mut b, 54, 1);
        b[0xc070..0xc070 + 8].copy_from_slice(b"supremum");
        assert!(ibd_accept(&b));
        put32be(&mut b, 54, 0);
        assert!(!ibd_accept(&b));
        // tipo 8 con flags formato ZIP (bit5) acepta; otro formato no
        put16be(&mut b, 24, 8);
        put32be(&mut b, 54, 0x20);
        assert!(ibd_accept(&b));
        put32be(&mut b, 54, 0x40);
        assert!(!ibd_accept(&b));
        put32be(&mut b, 54, 0);
        assert!(ibd_accept(&b)); // flags==0 en FSP_HDR acepta
        // tipo invalido
        put16be(&mut b, 24, 9);
        assert!(!ibd_accept(&b));
        // sin supremum con buffer grande -> rechaza
        put16be(&mut b, 24, 8);
        b[0xc070] = b'X';
        assert!(!ibd_accept(&b));

        // icc
        let mut c = vec![0u8; 128];
        put32be(&mut c, 0, 500);
        c[36..40].copy_from_slice(b"acsp");
        assert_eq!(icc_accept(&c), Some(500));
        put32be(&mut c, 0, 64);
        assert_eq!(icc_accept(&c), None);
        put32be(&mut c, 0, 500);
        c[120] = 1;
        assert_eq!(icc_accept(&c), None);
        c[120] = 0;
        c[10] = 1;
        assert_eq!(icc_accept(&c), None);

        // icns
        let mut n = vec![0u8; 16];
        n[0..4].copy_from_slice(b"icns");
        put32be(&mut n, 4, 100);
        n[8..12].copy_from_slice(b"ic10");
        put32be(&mut n, 12, 92);
        assert_eq!(icns_accept(&n), Some(100));
        put32be(&mut n, 12, 93);
        assert_eq!(icns_accept(&n), None);
        put32be(&mut n, 12, 8);
        n[8..12].copy_from_slice(b"XXXX");
        assert_eq!(icns_accept(&n), None);
        assert!(icns_icon_type_ok(b"TOC "));
        assert!(!icns_icon_type_ok(b"XXXX"));
    }
}
