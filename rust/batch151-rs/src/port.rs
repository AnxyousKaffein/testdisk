//! Puerto Rust de `pdiskseln.c`/`ppartseln.c`/
//! `psearchn.c`/`tdisksel.c`/`tdiskop.c` (build sin
//! ncurses): predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// READ_SIZE de psearchn.
pub const READ_SIZE: usize = 1024 * 512;
/// PHOTOREC_MAX_SIZE_32.
pub const PHOTOREC_MAX_SIZE_32: u64 = 2147483647;
/// STATUS_EXT2_ON.
pub const STATUS_EXT2_ON: i32 = 2;
/// STATUS_EXT2_ON_SAVE_EVERYTHING.
pub const STATUS_EXT2_ON_SAVE_EVERYTHING: i32 = 6;
/// DC_SCAN.
pub const DC_SCAN: i32 = 0;
/// DC_CONTINUE.
pub const DC_CONTINUE: i32 = 1;
/// DC_STOP.
pub const DC_STOP: i32 = 2;
/// DC_ERROR.
pub const DC_ERROR: i32 = 3;
/// PFSTATUS_BAD.
pub const PFSTATUS_BAD: i32 = 0;
/// PFSTATUS_OK.
pub const PFSTATUS_OK: i32 = 1;
/// PFSTATUS_OK_TRUNCATED.
pub const PFSTATUS_OK_TRUNCATED: i32 = 2;
/// PSTATUS_OK.
pub const PSTATUS_OK: i32 = 0;
/// PSTATUS_STOP.
pub const PSTATUS_STOP: i32 = 1;
/// PSTATUS_ENOSPC.
pub const PSTATUS_ENOSPC: i32 = 3;
/// STATUS_LOG.
pub const STATUS_LOG: i32 = 3;
/// AFF_PART_ORDER|AFF_PART_STATUS.
pub const AFF_ORDER_STATUS: i32 = 3;
/// DEFAULT_RECUP_DIR.
pub const DEFAULT_RECUP_DIR: &str = "recup_dir";

/// `td_list_empty` sobre cabeza circular (avanza por next).
pub fn list_is_empty(head_next: usize, head: usize) -> bool {
    head_next == head
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote151() {
        assert_eq!(READ_SIZE, 512 * 1024);
        assert_eq!(PHOTOREC_MAX_SIZE_32, 2147483647);
        assert!(list_is_empty(100, 100));
        assert!(!list_is_empty(104, 100));
    }
}
