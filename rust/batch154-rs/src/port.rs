//! Puerto Rust de `ntfs_udl.c` (build sin ncurses con
//! HAVE_LIBNTFS3G): predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// DIR_PART_OK.
pub const DIR_PART_OK: i32 = 0;
/// DIR_PART_EIO.
pub const DIR_PART_EIO: i32 = -1;
/// DIR_PART_ENOSYS.
pub const DIR_PART_ENOSYS: i32 = -2;
/// DIR_PART_ENOIMP.
pub const DIR_PART_ENOIMP: i32 = -3;
/// FILE_STATUS_DELETED.
pub const FILE_STATUS_DELETED: u32 = 1;
/// FILE_STATUS_MARKED.
pub const FILE_STATUS_MARKED: u32 = 2;
/// LINUX_S_IFREG.
pub const LINUX_S_IFREG: u32 = 0o100000;
/// LINUX_S_IFDIR.
pub const LINUX_S_IFDIR: u32 = 0o040000;
/// LINUX_S_IRUGO.
pub const LINUX_S_IRUGO: u32 = 0o444;
/// LINUX_S_IXUGO.
pub const LINUX_S_IXUGO: u32 = 0o111;
/// UNKNOWN (nombre por defecto en ntfs_udl.c).
pub const UNKNOWN: &str = "unknown";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote154() {
        assert_eq!(DIR_PART_OK, 0);
        assert_eq!(DIR_PART_ENOSYS, -2);
        assert_eq!(UNKNOWN, "unknown");
    }
}
