//! Puerto Rust del lote ace/aseprite/asf: predicados puros;
//! `lib.rs` con la frontera C.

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

/// `file_hint_ace`.
pub const HINT_ACE: FormatHint = FormatHint {
    extension: "ace",
    description: "ACE archive",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_aseprite`.
pub const HINT_ASEPRITE: FormatHint = FormatHint {
    extension: "aseprite",
    description: "LibreSprite/Aseprite .ase/.aseprite Files.",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_asf`.
pub const HINT_ASF: FormatHint = FormatHint {
    extension: "asf",
    description: "ASF, WMA, WMV: Advanced Streaming Format used for Audio/Video",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};

/// Firmas registradas.
pub const SIG_ACE: [u8; 7] = [b'*', b'*', b'A', b'C', b'E', b'*', b'*'];
pub const SIG_ASEPRITE: [u8; 2] = [0xE0, 0xA5];
pub const SIG_ASF: [u8; 16] = [
    0x30, 0x26, 0xb2, 0x75, 0x8e, 0x66, 0xcf, 0x11, 0xa6, 0xd9, 0x00, 0xaa, 0x00, 0x62, 0xce, 0x6c,
];
/// GUIDs ASF de objetos.
pub const ASF_FILE_PROP_ID: [u8; 16] = [
    0xa1, 0xdc, 0xab, 0x8c, 0x47, 0xa9, 0xcf, 0x11, 0x8e, 0xe4, 0x00, 0xc0, 0x0c, 0x20, 0x53, 0x65,
];
pub const ASF_STREAM_PROP_ID: [u8; 16] = [
    0x91, 0x07, 0xdc, 0xb7, 0xb7, 0xa9, 0xcf, 0x11, 0x8e, 0xe6, 0x00, 0xc0, 0x0c, 0x20, 0x53, 0x65,
];
pub const ASF_WMA_STREAM: [u8; 16] = [
    0x40, 0x9e, 0x69, 0xf8, 0x4d, 0x5b, 0xcf, 0x11, 0xa8, 0xfd, 0x00, 0x80, 0x5f, 0x5c, 0x44, 0x2b,
];
pub const ASF_WMV_STREAM: [u8; 16] = [
    0xc0, 0xef, 0x19, 0xbc, 0x4d, 0x5b, 0xcf, 0x11, 0xa8, 0xfd, 0x00, 0x80, 0x5f, 0x5c, 0x44, 0x2b,
];
/// Offsets medidos: aseprite=128B; asf hdr=30B (objsize@16 nbr@24);
/// file_prop=56B (fsize@40 fdate@48); ace=11B (size@2 type@4 flags@5 add@7).
pub const ASE_HEADER_SIZE: usize = 128;
pub const ASF_HDR_SIZE: usize = 30;
pub const ASF_OBJSIZE_OFF: usize = 16;
pub const ASF_NBR_OFF: usize = 24;
pub const ASF_FILEPROP_SIZE: usize = 56;
pub const ASF_FSIZE_OFF: usize = 40;
pub const ASF_FDATE_OFF: usize = 48;
pub const ACE_HDR_SIZE: usize = 11;

fn le16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2).map(|s| u16::from_le_bytes([s[0], s[1]]))
}
fn le32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}
fn le64_at(b: &[u8], off: usize) -> Option<u64> {
    b.get(off..off + 8)
        .map(|s| u64::from_le_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]]))
}

/// `header_check_ace` puro: size>=3 y type==0.
pub fn accept_ace(buffer: &[u8]) -> bool {
    le16_at(buffer, 2).unwrap_or(0) >= 3 && buffer.get(4) == Some(&0)
}

/// `header_check_aseprite` puro: calc=file_size si valido.
pub fn accept_aseprite(buffer: &[u8]) -> Option<u64> {
    let file_size = le32_at(buffer, 0)?;
    let frames = le16_at(buffer, 6)?;
    let width = le16_at(buffer, 8)?;
    let height = le16_at(buffer, 10)?;
    let depth = le16_at(buffer, 12)?;
    let r1 = le32_at(buffer, 20)?;
    let r2 = le32_at(buffer, 24)?;
    if (file_size as usize) < ASE_HEADER_SIZE
        || frames == 0
        || width == 0
        || height == 0
        || r1 != 0
        || r2 != 0
        || !matches!(depth, 8 | 16 | 32)
    {
        return None;
    }
    Some(u64::from(file_size))
}

/// Recorrido ASF (`header_check_asf`): (ext, minfs-offset_prop, time, size).
/// `td_ntfs2utc` se aplica en lib.rs; aqui se devuelve fdate crudo.
pub fn accept_asf(buffer: &[u8]) -> Option<(&'static str, u64, u64, u64)> {
    let object_size = le64_at(buffer, ASF_OBJSIZE_OFF)?;
    let nbr = le32_at(buffer, ASF_NBR_OFF)? as usize;
    if object_size < 30 || object_size >= PHOTOREC_MAX_FILE_SIZE || nbr < 4 {
        return None;
    }
    let mut ext: &'static str = "asf";
    let mut size: u64 = 0;
    let mut fdate: u64 = 0;
    let mut offset_prop = ASF_HDR_SIZE;
    if buffer.len() <= offset_prop {
        return Some((ext, offset_prop as u64, fdate, size));
    }
    for _i in 0..nbr {
        if offset_prop + 0x28 >= buffer.len() {
            break;
        }
        let obj_size = le64_at(buffer, offset_prop + 16)?;
        if obj_size < 0x18 || obj_size > 0x8000_0000_0000_0000 {
            return None;
        }
        let id = &buffer[offset_prop..offset_prop + 16];
        if id == &ASF_FILE_PROP_ID[..] {
            if obj_size < 0x28 {
                return None;
            }
            size = le64_at(buffer, offset_prop + ASF_FSIZE_OFF)?;
            fdate = le64_at(buffer, offset_prop + ASF_FDATE_OFF)?;
            if size < (ASF_HDR_SIZE + ASF_FILEPROP_SIZE) as u64 {
                return None;
            }
        } else if id == &ASF_STREAM_PROP_ID[..] {
            if obj_size < 0x28 {
                return None;
            }
            let st = buffer.get(offset_prop + 16 + 8..offset_prop + 16 + 8 + 16);
            if st == Some(&ASF_WMA_STREAM[..]) {
                ext = "wma";
            } else if st == Some(&ASF_WMV_STREAM[..]) {
                ext = "wmv";
            }
        }
        offset_prop += obj_size as usize;
    }
    if size > 0 && size < offset_prop as u64 {
        return None;
    }
    Some((ext, offset_prop as u64, fdate, size))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote91() {
        assert_eq!(HINT_ACE.extension, "ace");
        assert_eq!(HINT_ASEPRITE.extension, "aseprite");
        assert_eq!(ASE_HEADER_SIZE, 128);
        assert_eq!(ASF_HDR_SIZE, 30);
        assert_eq!(ACE_HDR_SIZE, 11);

        let mut a = vec![0u8; 128];
        a[0..4].copy_from_slice(&200u32.to_le_bytes());
        a[4..6].copy_from_slice(&0xA5E0u16.to_le_bytes());
        a[6..8].copy_from_slice(&3u16.to_le_bytes());
        a[8..10].copy_from_slice(&64u16.to_le_bytes());
        a[10..12].copy_from_slice(&32u16.to_le_bytes());
        a[12..14].copy_from_slice(&32u16.to_le_bytes());
        assert_eq!(accept_aseprite(&a), Some(200));

        let mut c = vec![0u8; 16];
        c[2..4].copy_from_slice(&10u16.to_le_bytes());
        c[4] = 0;
        assert!(accept_ace(&c));
        c[4] = 1;
        assert!(!accept_ace(&c));
    }
}
