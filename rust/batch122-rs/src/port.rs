//! Puerto Rust de `hdcache.c`: predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// CACHE_BUFFER_NBR.
pub const CACHE_BUFFER_NBR: usize = 16;
/// CACHE_DEFAULT_SIZE.
pub const CACHE_DEFAULT_SIZE: usize = 64 * 512;
/// TESTDISK_O_READAHEAD_8K.
pub const TESTDISK_O_READAHEAD_8K: u32 = 4;
/// TESTDISK_O_READAHEAD_32K.
pub const TESTDISK_O_READAHEAD_32K: u32 = 8;

/// `cache_size_min` segun testdisk_mode.
pub fn cache_size_min(testdisk_mode: u32) -> u32 {
    if testdisk_mode & TESTDISK_O_READAHEAD_8K != 0 {
        16 * 512
    } else if testdisk_mode & TESTDISK_O_READAHEAD_32K != 0 {
        64 * 512
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote122() {
        assert_eq!(cache_size_min(4), 8192);
        assert_eq!(cache_size_min(8), 32768);
        assert_eq!(cache_size_min(0), 0);
        assert_eq!(cache_size_min(12), 8192);
    }
}
