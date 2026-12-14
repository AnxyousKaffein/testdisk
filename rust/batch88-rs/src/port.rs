//! Puerto Rust del lote bac/berkeley/bfa/bkf/bld/bmp/bpg/bvr:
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

/// `file_hint_bac`.
pub const HINT_BAC: FormatHint = FormatHint {
    extension: "bac",
    description: "Bacula backup",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_berkeley`.
pub const HINT_BERKELEY: FormatHint = FormatHint {
    extension: "db",
    description: "Berkeley DB (Little Endian)",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_bfa`.
pub const HINT_BFA: FormatHint = FormatHint {
    extension: "bfa",
    description: "Blowfish Advanced CS",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_bkf`.
pub const HINT_BKF: FormatHint = FormatHint {
    extension: "bkf",
    description: "MS Backup file",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_blend` (fichero `file_bld.c`).
pub const HINT_BLEND: FormatHint = FormatHint {
    extension: "blend",
    description: "blender",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_bmp`.
pub const HINT_BMP: FormatHint = FormatHint {
    extension: "bmp",
    description: "BMP bitmap image",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_bpg` (max propio 0x800000).
pub const HINT_BPG: FormatHint = FormatHint {
    extension: "bpg",
    description: "Better Portable Graphics image",
    max_filesize: 0x80_0000,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_bvr`.
pub const HINT_BVR: FormatHint = FormatHint {
    extension: "bvr",
    description: "Blue Iris DVR",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};

/// Firmas registradas.
pub const SIG_BERKELEY_HASH8: [u8; 8] = [0x61, 0x15, 0x06, 0x00, 0x08, 0x00, 0x00, 0x00];
pub const SIG_BERKELEY_HASH9: [u8; 8] = [0x61, 0x15, 0x06, 0x00, 0x09, 0x00, 0x00, 0x00];
pub const SIG_BERKELEY_BTREE8: [u8; 8] = [0x62, 0x31, 0x05, 0x00, 0x08, 0x00, 0x00, 0x00];
pub const SIG_BERKELEY_BTREE9: [u8; 8] = [0x62, 0x31, 0x05, 0x00, 0x09, 0x00, 0x00, 0x00];
pub const SIG_BFA: [u8; 8] = [0x24, 0x08, 0x19, 0x92, 0x23, 0x00, 0x15, 0x01];
pub const SIG_BKF: [u8; 4] = [b'T', b'A', b'P', b'E'];
pub const BKF_FOOTER: [u8; 4] = [b'S', b'F', b'M', b'B'];
pub const SIG_BLEND: [u8; 7] = [b'B', b'L', b'E', b'N', b'D', b'E', b'R'];
pub const BLEND_FOOTER: [u8; 4] = [b'E', b'N', b'D', b'B'];
pub const SIG_BMP: [u8; 2] = [b'B', b'M'];
pub const SIG_BPG: [u8; 4] = [b'B', b'P', b'G', 0xFB];
pub const SIG_BVR: [u8; 8] = [b'B', b'L', b'U', b'E', 0x20, 0x00, 0x10, 0x00];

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

/// `header_check_bac` puro: BlockSize be32@4 >= 0x18.
pub fn accept_bac(buffer: &[u8]) -> Option<u64> {
    let bs = be32_at(buffer, 4)?;
    if bs < 0x18 {
        return None;
    }
    Some(u64::from(bs))
}

/// `data_check_bac` paso en `off`: Some(step) o None (STOP+log).
pub fn bac_block_step(buffer: &[u8], off: usize) -> Option<u64> {
    if off + 0x18 > buffer.len() || &buffer[off + 12..off + 16] != b"BB02" {
        return None;
    }
    let bs = be32_at(buffer, off + 4)?;
    if bs < 0x18 {
        return None;
    }
    Some(u64::from(bs))
}

/// `header_check_bfa` puro: calc = lLength(le64@8) + wSizeOfHeader(le16@4).
pub fn accept_bfa(buffer: &[u8]) -> Option<u64> {
    let size = le64_at(buffer, 8)?;
    if size > PHOTOREC_MAX_FILE_SIZE {
        return None;
    }
    Some(size + u64::from(le16_at(buffer, 4)?))
}

/// `header_check_bkf` puro (fla@20==0, cbId@36==0, strType@48<=2, off@8>=52;
/// offsets medidos con offsetof sobre mtf_db_hdr packed=52).
pub fn accept_bkf(buffer: &[u8]) -> bool {
    le64_at(buffer, 20).unwrap_or(1) == 0
        && le32_at(buffer, 36).unwrap_or(1) == 0
        && buffer.get(48).copied().unwrap_or(3) <= 2
        && le16_at(buffer, 8).unwrap_or(0) >= 52
}

/// `header_check_bmp` puro: (calc=size, minfs=65) o None.
pub fn accept_bmp(buffer: &[u8]) -> Option<u64> {
    if buffer.get(..2) != Some(&b"BM"[..]) {
        return None;
    }
    let size = le32_at(buffer, 2)?;
    let reserved = le32_at(buffer, 6)?;
    let offset = le32_at(buffer, 10)?;
    let hdr_size = le32_at(buffer, 14)?;
    if !matches!(hdr_size, 12 | 64 | 40 | 52 | 56 | 108 | 124) {
        return None;
    }
    if reserved != 0 {
        return None;
    }
    if offset >= size || size < 65 || hdr_size >= size {
        return None;
    }
    Some(u64::from(size))
}

/// `getue32` BPG (`src/file_bpg.c`): (valor, nuevo ptr).
pub fn getue32(buffer: &[u8], mut ptr: usize) -> (u32, usize) {
    let mut value: u64 = 0;
    let mut bits_read = 0;
    while ptr < buffer.len() {
        let b = buffer[ptr] as u64;
        ptr += 1;
        value <<= 7;
        value |= b & 0x7F;
        if b & 0x80 == 0 {
            break;
        }
        bits_read += 7;
        if bits_read >= 32 {
            break;
        }
    }
    ((value & 0xFFFF_FFFF) as u32, ptr)
}

/// `header_check_bpg` puro: calc o None.
pub fn accept_bpg(buffer: &[u8]) -> Option<u64> {
    let (w, p1) = getue32(buffer, 6);
    let (h, p2) = getue32(buffer, p1);
    let (raw_size, p3) = getue32(buffer, p2);
    if w == 0 || h == 0 {
        return None;
    }
    let mut size = u64::from(raw_size);
    if size == 0 {
        size = 0x80_0000;
    } else {
        size += p3 as u64;
    }
    Some(size)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote88() {
        assert_eq!(HINT_BPG.max_filesize, 0x80_0000);
        assert_eq!(HINT_BERKELEY.extension, "db");
        assert_eq!(SIG_BERKELEY_HASH8[0], 0x61);

        let mut b = vec![0u8; 32];
        b[4..8].copy_from_slice(&0x40u32.to_be_bytes());
        assert_eq!(accept_bac(&b), Some(0x40));

        let mut f = vec![0u8; 40];
        f[4..6].copy_from_slice(&33u16.to_le_bytes());
        f[8..16].copy_from_slice(&999u64.to_le_bytes());
        assert_eq!(accept_bfa(&f), Some(999 + 33));

        let mut m = vec![0u8; 64];
        m[0] = b'B'; m[1] = b'M';
        m[2..6].copy_from_slice(&1000u32.to_le_bytes());
        m[10..14].copy_from_slice(&54u32.to_le_bytes());
        m[14..18].copy_from_slice(&40u32.to_le_bytes());
        assert_eq!(accept_bmp(&m), Some(1000));
        m[14..18].copy_from_slice(&41u32.to_le_bytes());
        assert_eq!(accept_bmp(&m), None);

        // BPG: width=1, height=2, size=0 -> MAX
        let mut g = vec![0u8; 16];
        g[6] = 1; g[7] = 2; g[8] = 0;
        assert_eq!(accept_bpg(&g), Some(0x80_0000));
    }
}
