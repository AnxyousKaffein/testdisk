//! Puerto Rust del bloque savehdr/phcfg/sun/xfs/hfsp:
//! predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

fn le32_at(b: &[u8], off: usize) -> u32 {
    b.get(off..off + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
        .unwrap_or(0)
}
fn le64_at(b: &[u8], off: usize) -> u64 {
    b.get(off..off + 8)
        .map(|s| u64::from_le_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]]))
        .unwrap_or(0)
}
fn le16_at(b: &[u8], off: usize) -> u16 {
    b.get(off..off + 2)
        .map(|s| u16::from_le_bytes([s[0], s[1]]))
        .unwrap_or(0)
}
fn be32_at(b: &[u8], off: usize) -> u32 {
    b.get(off..off + 4)
        .map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
        .unwrap_or(0)
}
fn be64_at(b: &[u8], off: usize) -> u64 {
    b.get(off..off + 8)
        .map(|s| u64::from_be_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]]))
        .unwrap_or(0)
}
fn be16_at(b: &[u8], off: usize) -> u16 {
    b.get(off..off + 2)
        .map(|s| u16::from_be_bytes([s[0], s[1]]))
        .unwrap_or(0)
}

/// `test_sun_i386` (`src/sun.c`).
pub fn test_sun(label: &[u8]) -> bool {
    le16_at(label, 508) == 0xdabe && le32_at(label, 12) == 0x600d_deee
}
/// Entrada Sun i: (id@+0, start@+4, num@+8) con base 72 y paso 12.
pub fn sun_part(label: &[u8], i: usize) -> (u16, u32, u32) {
    let base = 72 + i * 12;
    (
        le16_at(label, base),
        le32_at(label, base + 4),
        le32_at(label, base + 8),
    )
}
/// Sector size Sun @28.
pub fn sun_sector_size(label: &[u8]) -> u16 {
    le16_at(label, 28)
}

/// `test_xfs` (`src/xfs.c`): (ok, version_bits).
pub fn test_xfs(sb: &[u8]) -> (bool, u32) {
    let version = u32::from(be16_at(sb, 100)) & 0xf;
    let ok = be32_at(sb, 0) == 0x5846_5342
        && u32::from(be16_at(sb, 102)) == (1u32 << sb.get(121).copied().unwrap_or(0))
        && be32_at(sb, 4) == (1u32 << sb.get(120).copied().unwrap_or(0))
        && u32::from(be16_at(sb, 104)) == (1u32 << sb.get(122).copied().unwrap_or(0));
    (ok, version)
}
/// `set_xfs_info`: (version, blocksize, fname12).
pub fn xfs_info(sb: &[u8]) -> (u32, u32, [u8; 12]) {
    let mut fname = [0u8; 12];
    if let Some(s) = sb.get(108..120) {
        fname.copy_from_slice(s);
    }
    (
        u32::from(be16_at(sb, 100)) & 0xf,
        be32_at(sb, 4),
        fname,
    )
}
/// `recover_xfs` part_size = dblocks(be64@8) * blocksize(be32@4).
pub fn xfs_part_size(sb: &[u8]) -> u64 {
    be64_at(sb, 8) * u64::from(be32_at(sb, 4))
}
/// uuid XFS @32.
pub fn xfs_uuid(sb: &[u8]) -> [u8; 16] {
    let mut u = [0u8; 16];
    if let Some(s) = sb.get(32..48) {
        u.copy_from_slice(s);
    }
    u
}

/// `test_HFSP` (`src/hfsp.c`): (ok, es_hfsx, tamano total).
pub fn test_hfsp(vh: &[u8]) -> (bool, bool, u64) {
    let total = be32_at(vh, 44);
    let blocksize = be32_at(vh, 40);
    let free = be32_at(vh, 48);
    let part_size = u64::from(total) * u64::from(blocksize);
    if free > total {
        return (false, false, part_size);
    }
    if blocksize < 512 || (blocksize.wrapping_sub(1) & blocksize) != 0 {
        return (false, false, part_size);
    }
    let version = be16_at(vh, 2);
    let sig = be16_at(vh, 0);
    if version == 4 && sig == 0x482b {
        (true, false, part_size)
    } else if version == 5 && sig == 0x4858 {
        (true, true, part_size)
    } else {
        (false, false, part_size)
    }
}
/// `set_HFSP_info`: (version, blocksize).
pub fn hfsp_info(vh: &[u8]) -> (u16, u32) {
    (be16_at(vh, 2), be32_at(vh, 40))
}

/// `save_header`/`partition_save`: letra de estado.
pub fn status_char(status: i32) -> u8 {
    // STATUS_PRIM=1, PRIM_BOOT=2, LOG=3, EXT=4, EXT_IN_EXT=5, DELETED=0
    match status {
        1 => b'P',
        2 => b'*',
        4 => b'E',
        5 => b'X',
        3 => b'L',
        _ => b'D',
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote96() {
        let mut l = vec![0u8; 512];
        l[508..510].copy_from_slice(&0xdabeu16.to_le_bytes());
        l[12..16].copy_from_slice(&0x600d_deeeu32.to_le_bytes());
        assert!(test_sun(&l));

        let mut x = vec![0u8; 512];
        x[0..4].copy_from_slice(&0x5846_5342u32.to_be_bytes());
        x[100..102].copy_from_slice(&3u16.to_be_bytes());
        x[102..104].copy_from_slice(&512u16.to_be_bytes());
        x[104..106].copy_from_slice(&256u16.to_be_bytes());
        x[120] = 12;
        x[121] = 9;
        x[122] = 8;
        x[4..8].copy_from_slice(&4096u32.to_be_bytes());
        let (ok, ver) = test_xfs(&x);
        assert!(ok && ver == 3);

        let mut h = vec![0u8; 512];
        h[0..2].copy_from_slice(&0x482bu16.to_be_bytes());
        h[2..4].copy_from_slice(&4u16.to_be_bytes());
        h[40..44].copy_from_slice(&4096u32.to_be_bytes());
        h[44..48].copy_from_slice(&100u32.to_be_bytes());
        h[48..52].copy_from_slice(&10u32.to_be_bytes());
        let (ok, isx, sz) = test_hfsp(&h);
        assert!(ok && !isx && sz == 409600);
    }
}
