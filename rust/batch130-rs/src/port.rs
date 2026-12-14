//! Puerto Rust de `testdisk.c`: predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// TD_LOG_NONE.
pub const TD_LOG_NONE: i32 = 0;
/// TD_LOG_CREATE.
pub const TD_LOG_CREATE: i32 = 1;
/// TD_LOG_APPEND.
pub const TD_LOG_APPEND: i32 = 2;
/// UNIT_DEFAULT (sin unidad explicita).
pub const UNIT_SECTOR: u32 = 1;

/// VERSION del arbol.
pub const VERSION: &str = "7.3-WIP";
/// TESTDISKDATE del arbol.
pub const TESTDISKDATE: &str = "August 2026";
/// VERSION como C string (para printf %s).
pub const VERSION_C: &std::ffi::CStr = c"7.3-WIP";
/// TESTDISKDATE como C string.
pub const TESTDISKDATE_C: &std::ffi::CStr = c"August 2026";

/// Texto de ayuda (display_help) sin el prefijo `\n` inicial.
pub const HELP_TEXT: &str = "\
Usage: testdisk [/log] [/debug] [file.dd|file.e01|device]\n\
       testdisk /list  [/log]   [file.dd|file.e01|device]\n \
       testdisk /version\n\
\n\
/log          : create a testdisk.log file\n\
/debug        : add debug information\n\
/list         : display current partitions\n\
\n\
TestDisk checks and recovers lost partitions\n\
It works with :\n\
- BeFS (BeOS)                           - BSD disklabel (Free/Open/Net BSD)\n\
- CramFS, Compressed File System        - DOS/Windows FAT12, FAT16 and FAT32\n\
- XBox FATX                             - Windows exFAT\n\
- HFS, HFS+, Hierarchical File System   - JFS, IBM's Journaled File System\n\
- Linux btrfs                           - Linux ext2, ext3 and ext4\n\
- Linux GFS2                            - Linux LUKS\n\
- Linux Raid                            - Linux Swap\n\
- LVM, LVM2, Logical Volume Manager     - Netware NSS\n\
- Windows NTFS                          - ReiserFS 3.5, 3.6 and 4\n\
- Sun Solaris i386 disklabel            - UFS and UFS2 (Sun/BSD/...)\n\
- XFS, SGI's Journaled File System      - Wii WBFS\n\
- Sun ZFS\n";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote130() {
        assert!(HELP_TEXT.starts_with("Usage: testdisk"));
        assert!(HELP_TEXT.contains("- Sun ZFS"));
        assert_eq!(VERSION, "7.3-WIP");
    }
}
