//! Puerto Rust del lote apple/ari/arj/asl/asm/au/axp/axx:
//! predicados puros; `lib.rs` con la frontera C.

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;
/// `PHOTOREC_MAX_SIZE_32` (`src/filegen.h`).
pub const PHOTOREC_MAX_SIZE_32: u64 = 0x7fff_ffff;

/// Tabla pura de una hint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormatHint {
    pub extension: &'static str,
    pub description: &'static str,
    pub max_filesize: u64,
    pub recover: i32,
    pub enable_by_default: u32,
}

/// `file_hint_apple`.
pub const HINT_APPLE: FormatHint = FormatHint {
    extension: "apple",
    description: "AppleSingle/AppleDouble",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_ari`.
pub const HINT_ARI: FormatHint = FormatHint {
    extension: "ari",
    description: "ARRI Raw Video",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_arj` (max 32 bits).
pub const HINT_ARJ: FormatHint = FormatHint {
    extension: "arj",
    description: "ARJ archive",
    max_filesize: PHOTOREC_MAX_SIZE_32,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_asl`.
pub const HINT_ASL: FormatHint = FormatHint {
    extension: "asl",
    description: "Adobe Layer Style",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_asm`.
pub const HINT_ASM: FormatHint = FormatHint {
    extension: "asm",
    description: "Pro/ENGINEER Assembly",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_au`.
pub const HINT_AU: FormatHint = FormatHint {
    extension: "au",
    description: "Sun/NeXT audio data",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_axp`.
pub const HINT_AXP: FormatHint = FormatHint {
    extension: "axp",
    description: "Pinnacle Studio",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_axx`.
pub const HINT_AXX: FormatHint = FormatHint {
    extension: "axx",
    description: "AxCrypt",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};

/// Firmas registradas.
pub const SIG_APPLE: [u8; 8] = [0x00, 0x05, 0x16, 0x07, 0x00, 0x02, 0x00, 0x00];
pub const SIG_ARI: [u8; 12] = [b'A', b'R', b'R', b'I', 0x12, 0x34, 0x56, 0x78, 0x00, 0x10, 0x00, 0x00];
pub const SIG_ARJ: [u8; 2] = [0x60, 0xEA];
pub const ARJ_FOOTER: [u8; 4] = [0x60, 0xEA, 0x00, 0x00];
pub const SIG_ASL: [u8; 9] = [0x00, 0x02, b'8', b'B', b'S', b'L', 0x00, 0x03, 0x00];
pub const SIG_ASM: [u8; 16] = [b'#', b'U', b'G', b'C', b':', b'2', b' ', b'A', b'S', b'S', b'E', b'M', b'B', b'L', b'Y', b' '];
pub const ASM_FOOTER: [u8; 11] = [b'#', b'E', b'N', b'D', b'_', b'O', b'F', b'_', b'U', b'G', b'C'];
pub const SIG_AU: [u8; 4] = [b'.', b's', b'n', b'd'];
pub const SIG_AXX: [u8; 21] = [
    0xc0, 0xb9, 0x07, 0x2e, 0x4f, 0x93, 0xf1, 0x46, 0xa0, 0x15, 0x79, 0x2c, 0xa1, 0xd9, 0xe8, 0x21,
    0x15, 0x00, 0x00, 0x00, 0x02,
];
/// Footer AXP UTF-16LE (`<//VFNGDocument>\r\n`).
pub const AXP_FOOTER: [u8; 34] = [
    b'<', 0, b'/', 0, b'V', 0, b'F', 0, b'N', 0, b'G', 0, b'D', 0, b'o', 0, b'c', 0, b'u', 0,
    b'm', 0, b'e', 0, b'n', 0, b't', 0, b'>', 0, 0x0d, 0, 0x0a, 0,
];
/// Cabecera AXP de 0x70 bytes (UTF-16LE xml).
pub const SIG_AXP: [u8; 0x70] = [
    0xff, 0xfe, 0x3c, 0x00, 0x3f, 0x00, b'x', 0x00, b'm', 0x00, b'l', 0x00, b' ', 0x00, b'v', 0x00,
    b'e', 0x00, b'r', 0x00, b's', 0x00, b'i', 0x00, b'o', 0x00, b'n', 0x00, 0x3d, 0x00, 0x22, 0x00,
    b'1', 0x00, b'.', 0x00, b'0', 0x00, 0x22, 0x00, b' ', 0x00, b'e', 0x00, b'n', 0x00, b'c', 0x00,
    b'o', 0x00, b'd', 0x00, b'i', 0x00, b'n', 0x00, b'g', 0x00, 0x3d, 0x00, 0x22, 0x00, b'U', 0x00,
    b'T', 0x00, b'F', 0x00, 0x2d, 0x00, b'1', 0x00, b'6', 0x00, 0x22, 0x00, 0x3f, 0x00, 0x3e, 0x00,
    0x0d, 0x00, 0x0a, 0x00, 0x3c, 0x00, b'V', 0x00, b'F', 0x00, b'N', 0x00, b'G', 0x00, b'D', 0x00,
    b'o', 0x00, b'c', 0x00, b'u', 0x00, b'm', 0x00, b'e', 0x00, b'n', 0x00, b't', 0x00, 0x3e, 0x00,
];

fn le16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2).map(|s| u16::from_le_bytes([s[0], s[1]]))
}
fn le32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}
fn be32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4).map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}

/// `header_check_ari` puro (version/width/height != 0 en le32@12/20/24).
pub fn accept_ari(buffer: &[u8]) -> bool {
    le32_at(buffer, 12).unwrap_or(0) != 0
        && le32_at(buffer, 20).unwrap_or(0) != 0
        && le32_at(buffer, 24).unwrap_or(0) != 0
}

/// `header_check_arj` puro: (calc si secured, time) o None.
pub fn accept_arj(buffer: &[u8]) -> Option<(Option<u64>, u32, bool)> {
    let bhsize = le16_at(buffer, 2)?;
    let ver = *buffer.get(5)?;
    let vermin = *buffer.get(6)?;
    let flags = *buffer.get(8)?;
    let ftype = *buffer.get(10)?;
    if bhsize == 0 || bhsize > 2600 || vermin > ver || ver > 12 || (flags & 0x01) != 0 || ftype != 2 {
        return None;
    }
    let ctime = le32_at(buffer, 12)?;
    let mtime = le32_at(buffer, 16)?;
    let time = ctime.max(mtime);
    if flags & 0x40 != 0 {
        let size = le32_at(buffer, 20)?;
        if (size as usize) < 36 {
            return None;
        }
        Some((Some(u64::from(size)), time, true))
    } else {
        Some((None, time, false))
    }
}

/// `header_check_asm` puro: isprint en 16..20.
pub fn accept_asm(buffer: &[u8]) -> bool {
    (16..20).all(|i| buffer.get(i).is_some_and(|b| b.is_ascii_graphic() || *b == b' '))
}

/// `header_check_au` puro: (calc o None si size==~0, minfs 111).
pub fn accept_au(buffer: &[u8]) -> Option<Option<u64>> {
    let offset = be32_at(buffer, 4)?;
    let size = be32_at(buffer, 8)?;
    let encoding = be32_at(buffer, 12)?;
    let channels = be32_at(buffer, 20)?;
    if offset < 24 || encoding == 0 || encoding > 27 || channels == 0 || channels > 256 {
        return None;
    }
    if size != 0xFFFF_FFFF {
        let cfs = u64::from(offset) + u64::from(size);
        if cfs < 111 {
            return None;
        }
        Some(Some(cfs))
    } else {
        Some(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote87() {
        assert_eq!(HINT_ARJ.max_filesize, PHOTOREC_MAX_SIZE_32);
        assert_eq!(AXP_FOOTER.len(), 34);
        assert_eq!(SIG_AXP.len(), 0x70);

        let mut b = vec![0u8; 32];
        b[12..16].copy_from_slice(&3u32.to_le_bytes());
        b[20..24].copy_from_slice(&1920u32.to_le_bytes());
        b[24..28].copy_from_slice(&1080u32.to_le_bytes());
        assert!(accept_ari(&b));
        b[20..24].copy_from_slice(&0u32.to_le_bytes());
        assert!(!accept_ari(&b));

        let mut a = vec![0u8; 40];
        a[0] = 0x60; a[1] = 0xEA;
        a[2..4].copy_from_slice(&100u16.to_le_bytes());
        a[5] = 3; a[6] = 2; a[8] = 0; a[10] = 2;
        a[12..16].copy_from_slice(&1000u32.to_le_bytes());
        a[16..20].copy_from_slice(&2000u32.to_le_bytes());
        assert_eq!(accept_arj(&a), Some((None, 2000, false)));
        a[8] = 0x40;
        a[20..24].copy_from_slice(&5000u32.to_le_bytes());
        assert_eq!(accept_arj(&a), Some((Some(5000), 2000, true)));

        let mut u = vec![0u8; 32];
        u[0..4].copy_from_slice(b".snd");
        u[4..8].copy_from_slice(&24u32.to_be_bytes());
        u[8..12].copy_from_slice(&1000u32.to_be_bytes());
        u[12..16].copy_from_slice(&2u32.to_be_bytes());
        u[16..20].copy_from_slice(&8000u32.to_be_bytes());
        u[20..24].copy_from_slice(&1u32.to_be_bytes());
        assert_eq!(accept_au(&u), Some(Some(1024)));
    }
}
