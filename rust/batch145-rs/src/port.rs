//! Puerto Rust de `ntfs_adv.c` (build sin ncurses):
//! predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// NTFS_SECTOR_SIZE.
pub const NTFS_SECTOR_SIZE: usize = 0x200;
/// MAX_INFO_MFT.
pub const MAX_INFO_MFT: usize = 10;

/// `testdisk_ffs` puro (transliteracion de ntfs_adv.c).
pub fn testdisk_ffs(mut x: i32) -> i32 {
    let mut r: i32 = 1;
    if x == 0 {
        return 0;
    }
    if (x & 0xffff) == 0 {
        x >>= 16;
        r += 16;
    }
    if (x & 0xff) == 0 {
        x >>= 8;
        r += 8;
    }
    if (x & 0xf) == 0 {
        x >>= 4;
        r += 4;
    }
    if (x & 3) == 0 {
        x >>= 2;
        r += 2;
    }
    if (x & 1) == 0 {
        r += 1;
    }
    r
}

/// Valor de `clusters_per_*_record` extrapolado en la C.
pub fn clusters_per(size: u32, cluster_size: u32) -> i32 {
    if size >= cluster_size {
        (size / cluster_size) as i32
    } else {
        -(testdisk_ffs(size as i32) - 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote145() {
        assert_eq!(NTFS_SECTOR_SIZE, 512);
        assert_eq!(testdisk_ffs(0), 0);
        assert_eq!(testdisk_ffs(1), 1);
        assert_eq!(testdisk_ffs(1024), 11);
        assert_eq!(testdisk_ffs(4096), 13);
        assert_eq!(clusters_per(1024, 512), 2);
        assert_eq!(clusters_per(1024, 4096), -10);
    }
}
