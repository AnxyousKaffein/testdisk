//! Puerto Rust de `phcli.c`: predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// Modos de inicializacion de espacio (init_mode_t).
pub const INIT_SPACE_WHOLE: i32 = 0;
/// INIT_SPACE_PREINIT.
pub const INIT_SPACE_PREINIT: i32 = 1;
/// INIT_SPACE_EXT2_GROUP.
pub const INIT_SPACE_EXT2_GROUP: i32 = 2;
/// INIT_SPACE_EXT2_INODE.
pub const INIT_SPACE_EXT2_INODE: i32 = 3;

/// Comparador `spacerange_cmp` sobre (start,end).
pub fn spacerange_cmp(a_start: u64, a_end: u64, b_start: u64, b_end: u64) -> i32 {
    if a_start < b_start {
        -1
    } else if a_start > b_start {
        1
    } else {
        (a_end as i128 - b_end as i128) as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote117() {
        assert_eq!(spacerange_cmp(1, 5, 2, 3), -1);
        assert_eq!(spacerange_cmp(2, 3, 1, 5), 1);
        assert_eq!(spacerange_cmp(2, 3, 2, 9), -6);
        assert_eq!(spacerange_cmp(2, 9, 2, 3), 6);
        assert_eq!(INIT_SPACE_WHOLE, 0);
    }
}
