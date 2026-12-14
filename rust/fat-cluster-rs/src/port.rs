//! Puerto Rust de la parte portable de `src/fat_cluster.c`:
//! `no_of_cluster2part_type` (clasificacion FAT12/16/32 por numero de
//! clusters, umbrales ICBMicrosoft). Las funciones con `disk_t*` quedan
//! en C por diseno de ownership (segun el bridge de rust-anything).

#![forbid(unsafe_code)]

/// Valores del enum `upart_type` (src/common.h): UP_FAT12=10, UP_FAT16=11,
/// UP_FAT32=12 contando desde UP_UNK=0.
pub const UP_FAT12: std::ffi::c_int = 10;
pub const UP_FAT16: std::ffi::c_int = 11;
pub const UP_FAT32: std::ffi::c_int = 12;

/// Port of `upart_type_t no_of_cluster2part_type(const unsigned long int no_of_cluster)` (`src/fat_cluster.c:204`).
pub fn no_of_cluster2part_type(no_of_cluster: std::ffi::c_ulong) -> std::ffi::c_int {
    if no_of_cluster < 65525 {
        if no_of_cluster < 4085 {
            UP_FAT12
        } else {
            UP_FAT16
        }
    } else {
        UP_FAT32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fronteras_fat() {
        assert_eq!(no_of_cluster2part_type(0), UP_FAT12);
        assert_eq!(no_of_cluster2part_type(4084), UP_FAT12);
        assert_eq!(no_of_cluster2part_type(4085), UP_FAT16);
        assert_eq!(no_of_cluster2part_type(65524), UP_FAT16);
        assert_eq!(no_of_cluster2part_type(65525), UP_FAT32);
        assert_eq!(no_of_cluster2part_type(u64::MAX as std::ffi::c_ulong), UP_FAT32);
    }
}
