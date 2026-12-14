//! Puerto Rust de `intrface.c`/`parthumax.c`/`phbs.c`/
//! `ntfs_fix.c` (build sin ncurses): predicados puros;
//! `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// READ_SIZE de phbs (photorec_find_blocksize).
pub const READ_SIZE: usize = 1024 * 512;
/// PHUMAX_PARTITION.
pub const PHUMAX_PARTITION: u8 = 1;
/// STATUS_PRIM.
pub const STATUS_PRIM: i32 = 1;
/// STATUS_DELETED.
pub const STATUS_DELETED: i32 = 0;
/// DC_CONTINUE.
pub const DC_CONTINUE: i32 = 1;
/// DC_STOP.
pub const DC_STOP: i32 = 2;
/// DC_ERROR.
pub const DC_ERROR: i32 = 3;
/// AFF_PART_ORDER|AFF_PART_STATUS.
pub const AFF_ORDER_STATUS: i32 = 3;
/// PSTATUS_OK.
pub const PSTATUS_OK: i32 = 0;

/// `set_next_status_humax` puro.
pub fn humax_next_status(status: i32) -> i32 {
    if status == STATUS_DELETED {
        STATUS_PRIM
    } else {
        STATUS_DELETED
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote150() {
        assert_eq!(READ_SIZE, 512 * 1024);
        assert_eq!(humax_next_status(STATUS_DELETED), STATUS_PRIM);
        assert_eq!(humax_next_status(STATUS_PRIM), STATUS_DELETED);
        assert_eq!(PHUMAX_PARTITION, 1);
    }
}
