//! Puerto Rust de `dirpart.c`: predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// Resultado de `dir_partition_init` (enum dir_partition).
pub const DIR_PART_OK: i32 = 0;
/// ENOIMP.
pub const DIR_PART_ENOIMP: i32 = -3;
/// ENOSYS.
pub const DIR_PART_ENOSYS: i32 = -2;
/// EIO.
pub const DIR_PART_EIO: i32 = -1;
/// FLAG_LIST_PATHNAME.
pub const FLAG_LIST_PATHNAME: u32 = 8;

/// Rama de `dir_partition_init` segun upart_type (switch final).
pub fn upart_branch(upart: i32) -> &'static str {
    match upart {
        // UP_FAT12=10, UP_FAT16=11, UP_FAT32=12
        10 | 11 | 12 => "fat",
        // UP_EXT4=8, UP_EXT3=7, UP_EXT2=6
        8 | 7 | 6 => "ext2",
        // UP_RFS=38
        38 | 39 | 40 | 41 => "reiser",
        // UP_NTFS=34
        34 => "ntfs",
        // UP_EXFAT=5
        5 => "exfat",
        _ => "enoimp",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote115() {
        assert_eq!(DIR_PART_OK, 0);
        assert_eq!(DIR_PART_ENOIMP, -3);
        assert_eq!(upart_branch(10), "fat");
        assert_eq!(upart_branch(6), "ext2");
        assert_eq!(upart_branch(38), "reiser");
        assert_eq!(upart_branch(34), "ntfs");
        assert_eq!(upart_branch(5), "exfat");
        assert_eq!(upart_branch(0), "enoimp");
    }
}
