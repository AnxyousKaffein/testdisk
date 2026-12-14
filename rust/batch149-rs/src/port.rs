//! Puerto Rust de `apfs_common.c`/`bfs.c`/`refs.c`/
//! `pdisksel.c`/`tanalyse.c`/`toptions.c`/`tpartwr.c`
//! (build sin ncurses): predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// NX_MINIMUM_BLOCK_SIZE.
pub const NX_MINIMUM_BLOCK_SIZE: u32 = 4096;
/// NX_MAXIMUM_BLOCK_SIZE.
pub const NX_MAXIMUM_BLOCK_SIZE: u32 = 65536;
/// BFS_SUPERBLOCK_SIZE.
pub const BFS_SUPERBLOCK_SIZE: usize = 512;
/// ReFS_BS_SIZE.
pub const REFS_BS_SIZE: usize = 512;
/// UP_BEOS.
pub const UP_BEOS: i32 = 2;
/// UP_REFS.
pub const UP_REFS: i32 = 37;
/// P_BEOS.
pub const P_BEOS: u8 = 235;
/// PMAC_BEOS.
pub const PMAC_BEOS: u8 = 235;
/// P_NTFS.
pub const P_NTFS: u8 = 7;
/// STATUS_LOG.
pub const STATUS_LOG: i32 = 3;
/// AFF_PART_ORDER|AFF_PART_STATUS.
pub const AFF_PART_ORDER_STATUS: u32 = 3;
/// GPT_ENT_TYPE_BEOS_BFS en bytes host LSB (macro en common.h).
pub const GPT_BEOS_BFS: [u8; 16] = [
    0x31, 0x53, 0x46, 0x42, 0xa3, 0x3b, 0xf1, 0x10, 0x80, 0x2a, 0x48, 0x61, 0x69, 0x6b, 0x75, 0x21,
];
/// GPT_ENT_TYPE_MS_BASIC_DATA en bytes host LSB.
pub const GPT_MS_BASIC: [u8; 16] = [
    0xa2, 0xa0, 0xd0, 0xeb, 0xe5, 0xb9, 0x33, 0x44, 0x87, 0xc0, 0x68, 0xb6, 0xb7, 0x26, 0x99, 0xc7,
];

/// Fletcher-64 de APFS (sumas mod 2^32-1) sobre palabras u32 LE.
pub fn fletcher64(data: &[u32], init: u64) -> u64 {
    let mut sum1: u64 = init & 0xFFFF_FFFF;
    let mut sum2: u64 = init >> 32;
    for &v in data {
        sum1 = (sum1 + v as u64) % 0xFFFF_FFFF;
        sum2 = (sum2 + sum1) % 0xFFFF_FFFF;
    }
    (sum2 << 32) | sum1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote149() {
        assert_eq!(fletcher64(&[], 0), 0);
        // APFS: VerifyBlock sobre ceros da 0.
        let words = [0u32; 1024];
        let cs = fletcher64(&words[2..], 0);
        assert_eq!(fletcher64(&words[..2], cs), 0);
        assert_eq!(UP_BEOS, 2);
        assert_eq!(UP_REFS, 37);
    }
}
