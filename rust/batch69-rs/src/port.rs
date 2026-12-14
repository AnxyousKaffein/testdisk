//! Puerto Rust de `src/file_xcf.c`, `src/file_xfi.c`,
//! `src/file_xfs.c` y `src/file_xm.c`: safe Rust; `lib.rs`
//! exporta bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch68-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `xcf`: zero@13==0, width/height be32!=0, base_type<=2;
//!   TRES firmas; max propio 1GiB.
//! - `xfi`: sin chequeo; firma en offset 0x10.
//! - `xfs`: hint max=0; checks sb/save/inode con
//!   data_check_stopasap compartida.
//! - `xm`: sin chequeo previo, min=365; file_check propio
//!   con parse_patterns/parse_instruments sobre el handle.

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;
/// `max_filesize=1024*1024*1024` de `file_xcf.c:41`.
pub const XCF_MAX_FILESIZE: u64 = 1024 * 1024 * 1024;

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

fn be16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2).map(|s| u16::from_be_bytes([s[0], s[1]]))
}
fn be32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4).map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}

/// `file_hint_xcf` (`src/file_xcf.c:38`).
pub const HINT_XCF: FormatHint = FormatHint {
    extension: "xcf",
    description: "Gimp XCF File",
    max_filesize: XCF_MAX_FILESIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"gimp xcf file",
};
/// `sizeof(struct xcf_header)`=26 (packed): zero@13, width@14
/// be32, heigth@18 be32, base_type@22 be32 (medidos).
pub const XCF_HEADER_SIZE: usize = 26;
pub const XCF_ZERO_OFF: usize = 13;
pub const XCF_WIDTH_OFF: usize = 14;
pub const XCF_HEIGHT_OFF: usize = 18;
pub const XCF_BASE_TYPE_OFF: usize = 22;

/// Aceptacion de `header_check_xcf`.
pub fn xcf_accept(buffer: &[u8]) -> bool {
    if buffer.len() < XCF_HEADER_SIZE {
        return false;
    }
    if buffer[XCF_ZERO_OFF] != 0 {
        return false;
    }
    if be32_at(buffer, XCF_WIDTH_OFF) == Some(0) || be32_at(buffer, XCF_HEIGHT_OFF) == Some(0) {
        return false;
    }
    be32_at(buffer, XCF_BASE_TYPE_OFF).is_some_and(|t| t <= 2)
}

/// `file_hint_xfi` (`src/file_xfi.c:37`).
pub const XFI_HEADER: [u8; 0x20] = [
    0x2c, b' ', b'F', b'u', b'e', b'l', b' ', b'A', b'i', b'r', b' ', b'S',
    b'p', b'a', b'r', b'k', b' ', b'T', b'e', b'c', b'h', b'n', b'o', b'l',
    b'o', b'g', b'i', b'e', b's', b' ', b' ', b' ',
];
pub const HINT_XFI: FormatHint = FormatHint {
    extension: "xfi",
    description: "XFI Electronic Fuel Injection Systems",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0x10,
    signature: &XFI_HEADER,
};

/// `file_hint_xfs` (`src/file_xfs.c:39`): max_filesize=0 (quirk).
pub const HINT_XFS: FormatHint = FormatHint {
    extension: "xfs",
    description: "xfs structure",
    max_filesize: 0,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"XFSB",
};
/// `sizeof(struct xfs_sb)`=204: magic@0 be32, blocksize@4 be32,
/// sectsize@102 be16, inodesize@104 be16, blocklog@120,
/// sectlog@121, inodelog@122 (medidos con offsetof).
pub const XFS_SB_SIZE: usize = 204;
pub const XFS_SB_MAGIC: u32 = 0x5846_5342; // "XFSB"
pub const XFS_SB_BLOCKSIZE_OFF: usize = 4;
pub const XFS_SB_SECTSIZE_OFF: usize = 102;
pub const XFS_SB_INODESIZE_OFF: usize = 104;
pub const XFS_SB_BLOCKLOG_OFF: usize = 120;
pub const XFS_SB_SECTLOG_OFF: usize = 121;
pub const XFS_SB_INODELOG_OFF: usize = 122;
/// `xfs_dinode_core_t` (struct NO packed, 96B): di_version@4
/// (i8), di_pad@22..30 (medidos con offsetof).
pub const XFS_INODE_VERSION_OFF: usize = 4;
pub const XFS_INODE_PAD_OFF: usize = 22;

/// Aceptacion de `header_check_xfs_sb`: calc=blocksize o None.
pub fn xfs_sb_accept(buffer: &[u8]) -> Option<u64> {
    if buffer.len() < XFS_SB_SIZE {
        return None;
    }
    let sectlog = buffer[XFS_SB_SECTLOG_OFF];
    let inodelog = buffer[XFS_SB_INODELOG_OFF];
    let blocklog = buffer[XFS_SB_BLOCKLOG_OFF];
    if sectlog >= 16 || inodelog >= 16 || blocklog >= 16 {
        return None;
    }
    let blocksize = be32_at(buffer, XFS_SB_BLOCKSIZE_OFF)?;
    if be32_at(buffer, 0) != Some(XFS_SB_MAGIC)
        || be16_at(buffer, XFS_SB_SECTSIZE_OFF) != Some(1u16 << sectlog)
        || blocksize != (1u32 << blocklog)
        || be16_at(buffer, XFS_SB_INODESIZE_OFF) != Some(1u16 << inodelog)
    {
        return None;
    }
    Some(u64::from(blocksize))
}

/// Aceptacion de `header_check_xfs_inode` (sin safe_header_only,
/// que vive en lib.rs): version==2 y pad todo cero.
pub fn xfs_inode_accept(buffer: &[u8]) -> bool {
    buffer.get(XFS_INODE_VERSION_OFF) == Some(&2)
        && (XFS_INODE_PAD_OFF..XFS_INODE_PAD_OFF + 8)
            .all(|o| buffer.get(o) == Some(&0))
}

/// Firmas secundarias de `header_save_xfs` (8B cada una).
pub const XFS_SAVE_SIGS: [[u8; 8]; 5] = [
    [b'X', b'A', b'G', b'F', 0, 0, 0, 1],
    [b'X', b'A', b'G', b'I', 0, 0, 0, 1],
    [b'A', b'B', b'T', b'B', 0, 0, 0, 1],
    [b'A', b'B', b'T', b'C', 0, 0, 0, 1],
    [b'I', b'A', b'B', b'T', 0, 0, 0, 1],
];

/// `file_hint_xm` (`src/file_xm.c:40`).
pub const XM_HEADER: [u8; 17] = [
    b'E', b'x', b't', b'e', b'n', b'd', b'e', b'd', b' ', b'M', b'o', b'd',
    b'u', b'l', b'e', b':', b' ',
];
pub const HINT_XM: FormatHint = FormatHint {
    extension: "xm",
    description: "FastTrackerII Extended Module",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &XM_HEADER,
};
/// `min_filesize=336+29=365` de `header_check_xm`.
pub const XM_MIN: u64 = 336 + 29;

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
    fn hints_lote69() {
        assert_eq!(HINT_XCF.extension, "xcf");
        assert_eq!(HINT_XCF.description, "Gimp XCF File");
        assert_eq!(HINT_XCF.max_filesize, XCF_MAX_FILESIZE);
        assert_eq!(HINT_XCF.signature, b"gimp xcf file");
        assert_eq!(XCF_HEADER_SIZE, 26);
        assert_eq!(XCF_ZERO_OFF, 13);
        assert_eq!(XCF_WIDTH_OFF, 14);
        assert_eq!(XCF_HEIGHT_OFF, 18);
        assert_eq!(XCF_BASE_TYPE_OFF, 22);
        assert_eq!(HINT_XFI.extension, "xfi");
        assert_eq!(HINT_XFI.description, "XFI Electronic Fuel Injection Systems");
        assert_eq!(HINT_XFI.sig_offset, 0x10);
        assert_eq!(HINT_XFI.signature, &XFI_HEADER);
        assert_eq!(XFI_HEADER.len(), 0x20);
        assert_eq!(HINT_XFS.extension, "xfs");
        assert_eq!(HINT_XFS.description, "xfs structure");
        assert_eq!(HINT_XFS.max_filesize, 0);
        assert_eq!(XFS_SB_SIZE, 204);
        assert_eq!(XFS_SB_MAGIC, 0x5846_5342);
        assert_eq!(XFS_SB_BLOCKSIZE_OFF, 4);
        assert_eq!(XFS_SB_SECTSIZE_OFF, 102);
        assert_eq!(XFS_SB_INODESIZE_OFF, 104);
        assert_eq!(XFS_SB_BLOCKLOG_OFF, 120);
        assert_eq!(XFS_SB_SECTLOG_OFF, 121);
        assert_eq!(XFS_SB_INODELOG_OFF, 122);
        assert_eq!(XFS_SAVE_SIGS.len(), 5);
        assert_eq!(HINT_XM.extension, "xm");
        assert_eq!(HINT_XM.description, "FastTrackerII Extended Module");
        assert_eq!(HINT_XM.signature, &XM_HEADER);
        assert_eq!(XM_MIN, 365);
        for h in [HINT_XFI, HINT_XM] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
        assert_eq!(HINT_XCF.recover, 1);
        assert_eq!(HINT_XFS.recover, 1);
    }

    #[test]
    fn aceptaciones_lote69() {
        // xcf
        let mut c = vec![0u8; 26];
        c[0..13].copy_from_slice(b"gimp xcf file");
        put32be(&mut c, XCF_WIDTH_OFF, 100);
        put32be(&mut c, XCF_HEIGHT_OFF, 50);
        put32be(&mut c, XCF_BASE_TYPE_OFF, 1);
        assert!(xcf_accept(&c));
        c[XCF_ZERO_OFF] = 1;
        assert!(!xcf_accept(&c));
        c[XCF_ZERO_OFF] = 0;
        put32be(&mut c, XCF_BASE_TYPE_OFF, 3);
        assert!(!xcf_accept(&c));
        put32be(&mut c, XCF_BASE_TYPE_OFF, 2);
        put32be(&mut c, XCF_WIDTH_OFF, 0);
        assert!(!xcf_accept(&c));

        // xfs sb: sectlog=9(512), blocklog=12(4096), inodelog=8(256)
        let mut s = vec![0u8; 204];
        put32be(&mut s, 0, XFS_SB_MAGIC);
        put32be(&mut s, XFS_SB_BLOCKSIZE_OFF, 4096);
        put16be(&mut s, XFS_SB_SECTSIZE_OFF, 512);
        put16be(&mut s, XFS_SB_INODESIZE_OFF, 256);
        s[XFS_SB_BLOCKLOG_OFF] = 12;
        s[XFS_SB_SECTLOG_OFF] = 9;
        s[XFS_SB_INODELOG_OFF] = 8;
        assert_eq!(xfs_sb_accept(&s), Some(4096));
        s[XFS_SB_SECTLOG_OFF] = 16;
        assert_eq!(xfs_sb_accept(&s), None);
        s[XFS_SB_SECTLOG_OFF] = 9;
        put16be(&mut s, XFS_SB_SECTSIZE_OFF, 256);
        assert_eq!(xfs_sb_accept(&s), None);

        // xfs inode
        let mut i = vec![0u8; 96];
        i[XFS_INODE_VERSION_OFF] = 2;
        assert!(xfs_inode_accept(&i));
        i[XFS_INODE_PAD_OFF + 3] = 1;
        assert!(!xfs_inode_accept(&i));
        i[XFS_INODE_PAD_OFF + 3] = 0;
        i[XFS_INODE_VERSION_OFF] = 1;
        assert!(!xfs_inode_accept(&i));
    }
}
