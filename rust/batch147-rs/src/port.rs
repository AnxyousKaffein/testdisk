//! Puerto Rust de `godmode.c` (build sin ncurses):
//! predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// MAX_SEARCH_LOCATION.
pub const MAX_SEARCH_LOCATION: usize = 1024;
/// RO (solo lectura, para write_part).
pub const RO: i32 = 1;
/// RW.
pub const RW: i32 = 0;
/// DEFAULT_SECTOR_SIZE.
pub const DEFAULT_SECTOR_SIZE: usize = 512;
/// EXT2_MIN_BLOCK_SIZE.
pub const EXT2_MIN_BLOCK_SIZE: u64 = 1024;
/// EXT2_SUPER_MAGIC.
pub const EXT2_SUPER_MAGIC: u16 = 0xEF53;
/// UP_MD / UP_MD1.
pub const UP_MD: i32 = 31;
/// UP_MD1.
pub const UP_MD1: i32 = 32;
/// UP_NTFS.
pub const UP_NTFS: i32 = 34;
/// UP_FAT32.
pub const UP_FAT32: i32 = 12;
/// UP_HFS / UP_HFSP / UP_HFSX.
pub const UP_HFS: i32 = 17;
/// UP_HFSP.
pub const UP_HFSP: i32 = 18;
/// UP_HFSX.
pub const UP_HFSX: i32 = 19;
/// STATUS_DELETED.
pub const STATUS_DELETED: i32 = 0;
/// STATUS_PRIM.
pub const STATUS_PRIM: i32 = 1;
/// STATUS_PRIM_BOOT.
pub const STATUS_PRIM_BOOT: i32 = 2;
/// STATUS_LOG.
pub const STATUS_LOG: i32 = 3;
/// STATUS_EXT.
pub const STATUS_EXT: i32 = 4;

/// `align_structure_aux` puro (godmode.c).
pub fn align_aux(offset: u64, hpc: u64, sph: u64, sector_size: u64) -> u64 {
    if offset % (1024 * 1024) == 0 {
        return 1024 * 1024;
    }
    let tmp = hpc * sph * sector_size;
    if tmp != 0 && (offset % tmp == 0 || offset % tmp == sph * sector_size) {
        return tmp;
    }
    let tmp2 = sph * sector_size;
    if tmp2 != 0 && offset % tmp2 == 0 {
        return tmp2;
    }
    sector_size
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote147() {
        assert_eq!(MAX_SEARCH_LOCATION, 1024);
        assert_eq!(align_aux(0, 255, 63, 512), 1024 * 1024);
        assert_eq!(align_aux(512, 255, 63, 512), 512);
        // offset%tmp == sph*ss -> devuelve tmp (hpc*sph*ss)
        assert_eq!(align_aux(63 * 512, 255, 63, 512), 255 * 63 * 512);
        assert_eq!(align_aux(255 * 63 * 512, 255, 63, 512), 255 * 63 * 512);
    }
}
