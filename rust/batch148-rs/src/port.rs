//! Puerto Rust de `tlog.c`/`tdelete.c`/`tmbrcode.c`/
//! `ext2_sbn.c` (build sin ncurses): predicados puros;
//! `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// TD_LOG_NONE.
pub const TD_LOG_NONE: i32 = 0;
/// DEFAULT_SECTOR_SIZE.
pub const DEFAULT_SECTOR_SIZE: u64 = 512;
/// EXT2_MIN_BLOCK_SIZE.
pub const EXT2_MIN_BLOCK_SIZE: u64 = 1024;
/// EXT2_MIN_BLOCK_LOG_SIZE.
pub const EXT2_MIN_BLOCK_LOG_SIZE: u64 = 10;

/// `ask_testdisk_log_creation` sin ncurses: TD_LOG_NONE.
pub fn ask_log_creation() -> i32 {
    TD_LOG_NONE
}

/// `next_sb` puro de ext2_sbn.c.
pub fn next_sb(hd_offset_old: u64) -> u64 {
    const GROUP_SIZE: [u64; 4] = [
        (1024u64 << 0) * 8 * (1024u64 << 0),
        (1024u64 << 1) * 8 * (1024u64 << 1),
        (1024u64 << 2) * 8 * (1024u64 << 2),
        (1024u64 << 6) * 8 * (1024u64 << 6),
    ];
    const FACTORS: [u64; 3] = [3, 5, 7];
    let mut hd_offset: u64 = 0;
    for (j, &gs) in GROUP_SIZE.iter().enumerate() {
        let offset: u64 = if j == 0 { 2 * 512 } else { 0 };
        for &factor in &FACTORS {
            let mut val: u64 = 1;
            while val * gs + offset <= hd_offset_old {
                val *= factor;
            }
            let cand = val * gs + offset;
            if hd_offset == 0 || cand < hd_offset {
                hd_offset = cand;
            }
        }
    }
    if hd_offset_old < (1024u64 << 0) && (1024u64 << 0) < hd_offset {
        hd_offset = 1024u64 << 0;
    } else if hd_offset_old < (1024u64 << 1) && (1024u64 << 1) < hd_offset {
        hd_offset = 1024u64 << 1;
    } else if hd_offset_old < (1024u64 << 2) && (1024u64 << 2) < hd_offset {
        hd_offset = 1024u64 << 2;
    } else if hd_offset_old < (1024u64 << 6) && (1024u64 << 6) < hd_offset {
        hd_offset = 1024u64 << 6;
    }
    hd_offset
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote148() {
        assert_eq!(ask_log_creation(), 0);
        assert_eq!(next_sb(0), 1024);
        // Clamp: 1024 < 2048 < candidato de grupo -> 2048.
        assert_eq!(next_sb(1024), 2048);
        assert_eq!(next_sb(2048), 4096);
    }
}
