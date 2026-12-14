//! Puerto Rust de `adv.c` (build sin ncurses):
//! predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// DEFAULT_IMAGE_NAME.
pub const DEFAULT_IMAGE_NAME: &str = "image.dd";
/// P_LINUX.
pub const P_LINUX: u8 = 0x83;
/// P_HFS / P_HFSP (ambos 0xAF en common.h).
pub const P_HFS: u8 = 0xAF;
/// PMAC_LINUX.
pub const PMAC_LINUX: u8 = 0x83;
/// PMAC_HFS.
pub const PMAC_HFS: u8 = 0xAF;
/// UP_UNK.
pub const UP_UNK: i32 = 0;
/// UP_CRAMFS.
pub const UP_CRAMFS: i32 = 4;
/// UP_EXFAT.
pub const UP_EXFAT: i32 = 5;
/// UP_EXT2.
pub const UP_EXT2: i32 = 6;
/// UP_EXT3.
pub const UP_EXT3: i32 = 7;
/// UP_EXT4.
pub const UP_EXT4: i32 = 8;
/// UP_FAT12.
pub const UP_FAT12: i32 = 10;
/// UP_FAT16.
pub const UP_FAT16: i32 = 11;
/// UP_FAT32.
pub const UP_FAT32: i32 = 12;
/// UP_HFS.
pub const UP_HFS: i32 = 17;
/// UP_HFSP.
pub const UP_HFSP: i32 = 18;
/// UP_HFSX.
pub const UP_HFSX: i32 = 19;
/// UP_JFS.
pub const UP_JFS: i32 = 22;
/// UP_NTFS.
pub const UP_NTFS: i32 = 34;
/// UP_RFS.
pub const UP_RFS: i32 = 38;
/// UP_RFS2.
pub const UP_RFS2: i32 = 39;
/// UP_RFS3.
pub const UP_RFS3: i32 = 40;
/// UP_RFS4.
pub const UP_RFS4: i32 = 41;
/// UP_XFS.
pub const UP_XFS: i32 = 50;
/// UP_XFS2.
pub const UP_XFS2: i32 = 51;
/// UP_XFS3.
pub const UP_XFS3: i32 = 52;
/// UP_XFS4.
pub const UP_XFS4: i32 = 53;
/// UP_XFS5.
pub const UP_XFS5: i32 = 54;

/// GUIDs GPT como bytes en orden host LSB (macros en common.h).
pub const GPT_LINUX_DATA: [u8; 16] = [
    0xaf, 0x3d, 0xc6, 0x0f, 0x83, 0x84, 0x72, 0x47, 0x8e, 0x79, 0x3d, 0x69, 0xd8, 0x47, 0xe4, 0x77,
];
/// GPT_LINUX_HOME.
pub const GPT_LINUX_HOME: [u8; 16] = [
    0xe1, 0xc7, 0x3a, 0x93, 0x2e, 0x4f, 0x13, 0xb8, 0x44, 0x9e, 0xae, 0xa4, 0x3f, 0xae, 0xf9, 0x15,
];
/// GPT_LINUX_SRV.
pub const GPT_LINUX_SRV: [u8; 16] = [
    0x25, 0x84, 0x8f, 0x3b, 0xb8, 0x20, 0x4f, 0x3b, 0x90, 0x7f, 0x1a, 0x25, 0xa7, 0x6f, 0x98, 0xe8,
];
/// GPT_MAC_HFS.
pub const GPT_MAC_HFS: [u8; 16] = [
    0x00, 0x53, 0x46, 0x48, 0x00, 0x00, 0xaa, 0x11, 0xaa, 0x11, 0x00, 0x30, 0x65, 0x43, 0xec, 0xac,
];

/// `is_linux` por upart_type (switch de adv.c).
pub fn is_linux_upart(u: i32) -> bool {
    matches!(
        u,
        UP_CRAMFS
            | UP_EXT2
            | UP_EXT3
            | UP_EXT4
            | UP_JFS
            | UP_RFS
            | UP_RFS2
            | UP_RFS3
            | UP_RFS4
            | UP_XFS
            | UP_XFS2
            | UP_XFS3
            | UP_XFS4
            | UP_XFS5
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote139() {
        assert_eq!(DEFAULT_IMAGE_NAME, "image.dd");
        assert!(is_linux_upart(UP_EXT4));
        assert!(is_linux_upart(UP_RFS));
        assert!(!is_linux_upart(UP_FAT32));
        assert!(!is_linux_upart(UP_NTFS));
    }
}
