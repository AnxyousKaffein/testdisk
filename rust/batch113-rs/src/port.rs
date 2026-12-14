//! Puerto Rust de `partnone.c`: predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// Tabla de tipos none (`none_sys_types`): upart_type -> nombre.
pub const NONE_SYS_TYPES: &[(i32, &str)] = &[
    (1, "APFS"),
    (2, "BeFS"),
    (3, "btrfs"),
    (4, "CramFS"),
    (6, "ext2"),
    (7, "ext3"),
    (8, "ext4"),
    (5, "exFAT"),
    (10, "FAT12"),
    (11, "FAT16"),
    (12, "FAT32"),
    (14, "FreeBSD"),
    (15, "f2fs"),
    (16, "GFS2"),
    (17, "HFS"),
    (18, "HFS+"),
    (19, "HFSX"),
    (20, "HPFS"),
    (21, "ISO"),
    (22, "JFS"),
    (23, "Linux SWAP"),
    (24, "Linux SWAP 2"),
    (25, "Linux SWAP"),
    (26, "Linux SWAP 2"),
    (27, "Linux SWAP 2"),
    (28, "Linux LUKS"),
    (29, "Linux LVM"),
    (30, "Linux LVM2"),
    (31, "Linux md 0.9 RAID"),
    (32, "Linux md 1.x RAID"),
    (33, "Netware"),
    (34, "NTFS"),
    (35, "OpenBSD"),
    (36, "OS2 Multiboot"),
    (37, "ReFS"),
    (38, "ReiserFS 3.5"),
    (39, "ReiserFS 3.6"),
    (40, "ReiserFS 3.x"),
    (41, "ReiserFS 4"),
    (42, "Sun"),
    (43, "SysV 4"),
    (44, "UFS"),
    (45, "UFS 2"),
    (46, "UFS - Little Endian"),
    (47, "UFS 2 - Little Endian"),
    (0, "Unknown"),
    (48, "VMFS"),
    (49, "WBFS"),
    (50, "XFS"),
    (51, "XFS 2"),
    (52, "XFS 3"),
    (53, "XFS 4"),
    (54, "XFS 5"),
    (55, "ZFS"),
];

/// `get_partition_typename_none_aux`.
pub fn none_typename(upart_type: i32) -> Option<&'static str> {
    NONE_SYS_TYPES
        .iter()
        .find(|(t, _)| *t == upart_type)
        .map(|(_, n)| *n)
}

/// Geometria aceptada por `get_geometry_from_nonembr` desde FAT.
pub fn fat_geom_ok(secs_track: u32, heads: u32, sector_size: u32) -> bool {
    secs_track > 0
        && secs_track <= 63
        && heads > 0
        && heads <= 255
        && sector_size > 0
        && sector_size % 512 == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote113() {
        assert_eq!(none_typename(6), Some("ext2"));
        assert_eq!(none_typename(0), Some("Unknown"));
        assert_eq!(none_typename(9), None); // UP_EXTENDED comentado en la C
        assert!(fat_geom_ok(63, 255, 512));
        assert!(!fat_geom_ok(0, 255, 512));
        assert!(!fat_geom_ok(63, 255, 511));
    }
}
