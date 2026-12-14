//! Puerto Rust de `ext2_dir.c` (build sin libext2fs):
//! predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// `td_ext2fs_version` sin libext2fs.
pub const EXT2FS_VERSION: &str = "none";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote125() {
        assert_eq!(EXT2FS_VERSION, "none");
    }
}
