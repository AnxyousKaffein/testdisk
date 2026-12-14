//! Puerto Rust de `rfs_dir.c` (build sin libreiserfs):
//! predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// `td_reiserfs_version` sin libreiserfs.
pub const REISERFS_VERSION: &str = "none";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote127() {
        assert_eq!(REISERFS_VERSION, "none");
    }
}
