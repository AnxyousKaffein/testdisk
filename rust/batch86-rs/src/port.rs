//! Puerto Rust del lote afdesign/ahn/aif/als/amd/amr/apa/ape:
//! predicados puros; `lib.rs` con la frontera C.

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;

/// Tabla pura de una hint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormatHint {
    pub extension: &'static str,
    pub description: &'static str,
    pub max_filesize: u64,
    pub recover: i32,
    pub enable_by_default: u32,
}

/// `file_hint_afdesign`.
pub const HINT_AFDESIGN: FormatHint = FormatHint {
    extension: "afdesign",
    description: "afdesign",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_ahn`.
pub const HINT_AHN: FormatHint = FormatHint {
    extension: "ahn",
    description: "Ahnenblatt",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_aif`.
pub const HINT_AIF: FormatHint = FormatHint {
    extension: "aif",
    description: "Audio Interchange File Format",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_als` (max propio 100MiB).
pub const HINT_ALS: FormatHint = FormatHint {
    extension: "als",
    description: "Ableton Live Sets",
    max_filesize: 100 * 1024 * 1024,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_amd`.
pub const HINT_AMD: FormatHint = FormatHint {
    extension: "amd",
    description: "AlphaCAM (amd/amt/atd/att)",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_amr`.
pub const HINT_AMR: FormatHint = FormatHint {
    extension: "amr",
    description: "Adaptive Multi-Rate",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_apa`.
pub const HINT_APA: FormatHint = FormatHint {
    extension: "apa",
    description: "APA Style Helper",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_ape`.
pub const HINT_APE: FormatHint = FormatHint {
    extension: "ape",
    description: "Monkey's Audio compressed format",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};

/// Firmas registradas.
pub const SIG_AFDESIGN: [u8; 4] = [0x00, 0xff, b'K', b'A'];
pub const SIG_AHN_MAGIC: [u8; 10] = [b'A', b'H', b'N', b'E', b'N', b'B', b'L', b'A', b'T', b'T'];
pub const SIG_ALS_HDR: [u8; 5] = [0xab, 0x1e, b'V', b'x', 0x03];
pub const SIG_ALS_HDR2: [u8; 13] = [0x0c, b'L', b'i', b'v', b'e', b'D', b'o', b'c', b'u', b'm', b'e', b'n', b't'];
pub const SIG_AMD: [u8; 16] = [b'L', b'i', b'c', b'o', b'm', b'-', b'A', b'P', b'S', b' ', b'F', b'i', b'l', b'e', b' ', b'V'];
pub const SIG_AMT: [u8; 20] = [b'L', b'i', b'c', b'o', b'm', b'-', b'A', b'P', b'S', b' ', b'T', b'o', b'o', b'l', b' ', b'F', b'i', b'l', b'e', b' '];
pub const SIG_AMR: [u8; 6] = [b'#', b'!', b'A', b'M', b'R', b'\n'];
pub const SIG_APA_MAGIC: [u8; 16] = [b'c', b'o', b'm', b'.', b'a', b'p', b'a', b'.', b'D', b'o', b'c', b'u', b'm', b'e', b'n', b't'];
pub const SIG_APE: [u8; 4] = [b'M', b'A', b'C', b' '];
/// Footer ALS (`file_als.c`).
pub const ALS_FOOTER: [u8; 22] = [
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x80, 0x00, 0x00, 0x00, 0x80, 0x00,
    0x00, 0x00, 0x80, 0x00, 0x00, 0x00, 0x80, 0x01,
];
/// Offsets medidos: afdesign zlib@32; APE viejo ch@10 sr@12 tot@24;
/// descriptor dbytes@8 hdata@20; APE_HEADER ch@18.
pub const AFD_ZLIB_OFF: usize = 32;
pub const APE_OLD_CH: usize = 10;
pub const APE_DESC_SIZE: usize = 52;
pub const APE_DESC_DBYTES: usize = 8;
pub const APE_DESC_HDATA: usize = 20;
pub const APE_HDR_SIZE: usize = 24;
pub const APE_HDR_CH: usize = 18;

fn le16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2).map(|s| u16::from_le_bytes([s[0], s[1]]))
}
fn le32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}
fn be32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4).map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}
fn le64_at(b: &[u8], off: usize) -> Option<u64> {
    b.get(off..off + 8)
        .map(|s| u64::from_le_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]]))
}

/// `header_check_afdesign`: prsn=="nsrP" -> min=zlib_length.
pub fn accept_afdesign(buffer: &[u8]) -> Option<u64> {
    if buffer.get(8..12) != Some(&b"nsrP"[..]) {
        return None;
    }
    le64_at(buffer, AFD_ZLIB_OFF)
}

/// `header_check_ahn`: "dbf\0" en 0.
pub fn accept_ahn(buffer: &[u8]) -> bool {
    buffer.get(..4) == Some(&b"dbf\0"[..])
}

/// `header_check_aif`: (ext, calc) o None.
pub fn accept_aif(buffer: &[u8]) -> Option<(&'static str, u64)> {
    let size = be32_at(buffer, 4)?;
    if size < 4 {
        return None;
    }
    let calc = u64::from(size) + 8;
    if buffer.get(8) == Some(&b'A')
        && buffer.get(9) == Some(&b'I')
        && buffer.get(10) == Some(&b'F')
        && matches!(buffer.get(11), Some(b'F' | b'C'))
    {
        return Some(("aif", calc));
    }
    if buffer.get(8..16) == Some(&b"ILBMBMHD"[..]) {
        return Some(("iff", calc));
    }
    None
}

/// `header_check_amd`: atd si "1.19" en 16..20, si no amd.
pub fn amd_extension(buffer: &[u8]) -> &'static str {
    if buffer.get(16..20) == Some(&b"1.19"[..]) {
        "atd"
    } else {
        "amd"
    }
}

/// `header_check_amt`: att si "1.08" en 21..25, si no amt.
pub fn amt_extension(buffer: &[u8]) -> &'static str {
    if buffer.get(21..25) == Some(&b"1.08"[..]) {
        "att"
    } else {
        "amt"
    }
}

/// Cabecera de frame AMR: (valid, step).
pub fn amr_frame_step(b0: u8, next3: &[u8]) -> Option<u64> {
    if (b0 & 0x83) != 0 {
        return None;
    }
    if b0 == 0 && next3.len() >= 3 && next3[0] == 0 && next3[1] == 0 && next3[2] == 0 {
        return None;
    }
    Some(match (b0 >> 3) & 0x7 {
        0 => 13,
        1 => 14,
        2 => 16,
        3 => 18,
        4 => 20,
        5 => 21,
        6 => 27,
        _ => 32,
    })
}

/// `header_check_ape`: true si valido (nuevo >=3980 o viejo).
pub fn accept_ape(buffer: &[u8]) -> bool {
    let version = le16_at(buffer, 4).unwrap_or(0);
    if version >= 3980 {
        let ndesc = le32_at(buffer, APE_DESC_DBYTES).unwrap_or(0) as usize;
        if ndesc < APE_DESC_SIZE {
            return false;
        }
        let hdata = le32_at(buffer, APE_DESC_HDATA).unwrap_or(0);
        if hdata > 0 && (hdata as usize) < APE_HDR_SIZE {
            return false;
        }
        if ndesc >= buffer.len() {
            return false;
        }
        if ndesc + APE_HDR_SIZE >= buffer.len() {
            return false;
        }
        let ch = le16_at(buffer, ndesc + APE_HDR_CH).unwrap_or(0);
        return (1..=2).contains(&ch);
    }
    let ch = le16_at(buffer, APE_OLD_CH).unwrap_or(0);
    if !(1..=2).contains(&ch) {
        return false;
    }
    if le32_at(buffer, 12).unwrap_or(0) == 0 {
        return false;
    }
    if le32_at(buffer, 24).unwrap_or(0) == 0 {
        return false;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote86() {
        assert_eq!(HINT_AFDESIGN.extension, "afdesign");
        assert_eq!(HINT_ALS.max_filesize, 100 * 1024 * 1024);
        assert_eq!(HINT_AMD.description, "AlphaCAM (amd/amt/atd/att)");
        assert_eq!(ALS_FOOTER.len(), 22);
        assert_eq!(APE_DESC_SIZE, 52);

        let mut b = vec![0u8; 72];
        b[8..12].copy_from_slice(b"nsrP");
        b[32..40].copy_from_slice(&12345u64.to_le_bytes());
        assert_eq!(accept_afdesign(&b), Some(12345));
        assert!(accept_ahn(b"dbf\0rest"));
        assert!(!accept_ahn(b"dbfx"));

        let mut a = vec![0u8; 16];
        a[0..4].copy_from_slice(b"FORM");
        a[4..8].copy_from_slice(&100u32.to_be_bytes());
        a[8..12].copy_from_slice(b"AIFF");
        assert_eq!(accept_aif(&a), Some(("aif", 108)));
        a[8..16].copy_from_slice(b"ILBMBMHD");
        assert_eq!(accept_aif(&a), Some(("iff", 108)));

        assert_eq!(amr_frame_step(0x00, &[0, 0, 0]), None);
        assert_eq!(amr_frame_step(0x30, &[1, 2, 3]), Some(27));
        assert_eq!(amr_frame_step(0x38, &[1, 2, 3]), Some(32));
        assert_eq!(amr_frame_step(0x83, &[1, 2, 3]), None);
    }
}
