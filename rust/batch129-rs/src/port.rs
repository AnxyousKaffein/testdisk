//! Puerto Rust de `ntfs_io.c`/`ntfs_utl.c`: predicados puros;
//! `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// SEEK_SET.
pub const SEEK_SET: i32 = 0;
/// SEEK_CUR.
pub const SEEK_CUR: i32 = 1;
/// SEEK_END.
pub const SEEK_END: i32 = 2;

/// `utils_cluster_in_use`: byte/bit dentro del buffer cacheado.
pub fn bitmap_bit(lcn: i64) -> (usize, i32) {
    let bit = 1i32 << (lcn & 7);
    let byte = ((lcn >> 3) & 511) as usize;
    (byte, bit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote129() {
        assert_eq!(bitmap_bit(0), (0, 1));
        assert_eq!(bitmap_bit(9), (1, 2));
        assert_eq!(bitmap_bit(4096 + 3), (0, 8));
    }
}
