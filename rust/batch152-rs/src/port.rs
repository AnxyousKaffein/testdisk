//! Puerto Rust de `phrecn.c` (build sin ncurses con
//! ENABLE_DFXML): predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// DEFAULT_IMAGE_NAME.
pub const DEFAULT_IMAGE_NAME: &str = "image_remaining.dd";
/// DEFAULT_RECUP_DIR (fotorec.h).
pub const DEFAULT_RECUP_DIR: &str = "recup_dir";
/// STATUS_* (photorec_status_t).
pub const STATUS_FIND_OFFSET: i32 = 0;
/// STATUS_UNFORMAT.
pub const STATUS_UNFORMAT: i32 = 1;
/// STATUS_EXT2_ON_BF.
pub const STATUS_EXT2_ON_BF: i32 = 3;
/// STATUS_EXT2_OFF_BF.
pub const STATUS_EXT2_OFF_BF: i32 = 5;
/// STATUS_QUIT.
pub const STATUS_QUIT: i32 = 8;
/// PSTATUS_OK.
pub const PSTATUS_OK: i32 = 0;
/// PSTATUS_ENOSPC.
pub const PSTATUS_ENOSPC: i32 = 3;
/// PSTATUS_STOP.
pub const PSTATUS_STOP: i32 = 1;
/// PSTATUS_EACCES.
pub const PSTATUS_EACCES: i32 = 2;

/// `interface_cannot_create_file` sin ncurses: siempre 1.
pub fn cannot_create_file() -> i32 {
    1
}

/// Plurales de la linea "Pass %u +%u file%s" de phrecn.c.
pub fn pass_plural(delta: u32) -> &'static str {
    if delta <= 1 {
        ""
    } else {
        "s"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote152() {
        assert_eq!(DEFAULT_IMAGE_NAME, "image_remaining.dd");
        assert_eq!(cannot_create_file(), 1);
        assert_eq!(pass_plural(0), "");
        assert_eq!(pass_plural(1), "");
        assert_eq!(pass_plural(2), "s");
    }
}
