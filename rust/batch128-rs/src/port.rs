//! Puerto Rust de `ntfs_dir.c`: predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// `td_ntfs_version` con HAVE_LIBNTFS3G.
pub const NTFS_VERSION: &str = "libntfs-3g";
/// FILE_NAME_WIN32_AND_DOS.
pub const FILE_NAME_WIN32_AND_DOS: i32 = 0x03;
/// FILE_NAME_DOS.
pub const FILE_NAME_DOS: i32 = 0x02;
/// FILE_first_user.
pub const FILE_FIRST_USER: u64 = 16;
/// NTFS_DT_DIR.
pub const NTFS_DT_DIR: u32 = 4;
/// NTFS_DT_REG.
pub const NTFS_DT_REG: u32 = 8;

/// Extrae el numero de referencia MFT (MREF).
pub fn mref(mref: u64) -> u64 {
    mref & 0x0000_FFFF_FFFF_FFFF
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote128() {
        assert_eq!(NTFS_VERSION, "libntfs-3g");
        assert_eq!(mref(0x0001_0000_0000_0005), 5);
        assert_eq!(mref(5), 5);
    }
}
