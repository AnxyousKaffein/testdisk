//! Puerto Rust de `photorec.c`: predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// Estados de photorec (photorec_status_t).
pub const STATUS_FIND_OFFSET: i32 = 0;
/// STATUS_UNFORMAT.
pub const STATUS_UNFORMAT: i32 = 1;
/// STATUS_EXT2_ON.
pub const STATUS_EXT2_ON: i32 = 2;
/// STATUS_EXT2_ON_BF.
pub const STATUS_EXT2_ON_BF: i32 = 3;
/// STATUS_EXT2_OFF.
pub const STATUS_EXT2_OFF: i32 = 4;
/// STATUS_EXT2_OFF_BF.
pub const STATUS_EXT2_OFF_BF: i32 = 5;
/// STATUS_EXT2_ON_SAVE_EVERYTHING.
pub const STATUS_EXT2_ON_SAVE_EVERYTHING: i32 = 6;
/// STATUS_EXT2_OFF_SAVE_EVERYTHING.
pub const STATUS_EXT2_OFF_SAVE_EVERYTHING: i32 = 7;
/// STATUS_QUIT.
pub const STATUS_QUIT: i32 = 8;
/// PFSTATUS_BAD.
pub const PFSTATUS_BAD: i32 = 0;
/// PFSTATUS_OK.
pub const PFSTATUS_OK: i32 = 1;
/// PFSTATUS_OK_TRUNCATED.
pub const PFSTATUS_OK_TRUNCATED: i32 = 2;
/// MAX_FILES_PER_DIR.
pub const MAX_FILES_PER_DIR: u32 = 500;

/// `status_to_name`.
pub fn status_to_name(status: i32) -> &'static str {
    match status {
        1 => "STATUS_UNFORMAT",
        0 => "STATUS_FIND_OFFSET",
        2 => "STATUS_EXT2_ON",
        3 => "STATUS_EXT2_ON_BF",
        4 => "STATUS_EXT2_OFF",
        5 => "STATUS_EXT2_OFF_BF",
        6 => "STATUS_EXT2_ON_SAVE_EVERYTHING",
        7 => "STATUS_EXT2_OFF_SAVE_EVERYTHING",
        _ => "STATUS_QUIT",
    }
}

/// `sorfile_stat_ts`: descendente por recovered.
pub fn sorfile_stat_cmp(a_recovered: u32, b_recovered: u32) -> i32 {
    if a_recovered < b_recovered {
        1
    } else if a_recovered > b_recovered {
        -1
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote121() {
        assert_eq!(status_to_name(0), "STATUS_FIND_OFFSET");
        assert_eq!(status_to_name(8), "STATUS_QUIT");
        assert_eq!(status_to_name(99), "STATUS_QUIT");
        assert_eq!(sorfile_stat_cmp(5, 9), 1);
        assert_eq!(sorfile_stat_cmp(9, 5), -1);
        assert_eq!(sorfile_stat_cmp(5, 5), 0);
    }
}
