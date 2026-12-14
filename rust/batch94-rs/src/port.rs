//! Puerto Rust del bloque ext2/exfat/btrfs/jfs/sysv/iso/
//! poptions: predicados puros; `lib.rs` frontera C.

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
fn be16_at(b: &[u8], off: usize) -> u16 {
    b.get(off..off + 2)
        .map(|s| u16::from_be_bytes([s[0], s[1]]))
        .unwrap_or(0)
}
fn le24_at(b: &[u8], off: usize) -> u32 {
    // le24: 3 bytes LE (bajo->alto) — ver types.h le24 en LSB = (x)&0xffffff
    (b.get(off).copied().unwrap_or(0) as u32)
        | ((b.get(off + 1).copied().unwrap_or(0) as u32) << 8)
        | ((b.get(off + 2).copied().unwrap_or(0) as u32) << 16)
}

/// `EXT2_HAS_INCOMPAT_FEATURE(64BIT)` = bit 7 (0x80) de s_feature_incompat@96.
fn ext2_has_64bit(sb: &[u8]) -> bool {
    le32_at(sb, 96) & 0x80 != 0
}
/// `td_ext2fs_blocks_count` (`src/ext2_common.c`).
pub fn ext2_blocks_count(sb: &[u8]) -> u64 {
    let lo = u64::from(le32_at(sb, 4));
    if ext2_has_64bit(sb) {
        lo | (u64::from(le32_at(sb, 336)) << 32)
    } else {
        lo
    }
}
/// `td_ext2fs_free_blocks_count`.
pub fn ext2_free_blocks_count(sb: &[u8]) -> u64 {
    let lo = u64::from(le32_at(sb, 12));
    if ext2_has_64bit(sb) {
        lo | (u64::from(le32_at(sb, 344)) << 32)
    } else {
        lo
    }
}
/// `test_EXT2` (`src/ext2_common.c`): codigo 0..9 o fail.
pub fn test_ext2(sb: &[u8], part_size: u64, has_partition: bool) -> i32 {
    let s_errors = le16_at(sb, 60);
    let blocks_count = ext2_blocks_count(sb);
    let log_block_size = le32_at(sb, 24);
    if le16_at(sb, 56) != 0xef53 {
        return 1;
    }
    if ext2_free_blocks_count(sb) > blocks_count {
        return 2;
    }
    if le32_at(sb, 16) > le32_at(sb, 0) {
        return 3;
    }
    if s_errors != 0 && s_errors != 1 && s_errors != 2 && s_errors != 3 {
        return 4;
    }
    if le16_at(sb, 58) & !(1u16 | 2u16) != 0 {
        return 5;
    }
    if blocks_count == 0 {
        return 6;
    }
    match log_block_size {
        0..=6 => {}
        _ => return 7,
    }
    if le32_at(sb, 32) == 0 {
        return 8;
    }
    if !has_partition {
        return 0;
    }
    if blocks_count >= 1u64 << (64 - 10 - log_block_size) {
        return 9;
    }
    if part_size != 0
        && part_size < blocks_count * (1024u64 << log_block_size)
    {
        return 8;
    }
    0
}

/// `ext2_fix_group`/`ext2_fix_inode` pasos: (mult, divd, extra1024).
pub fn ext2_fix_params(sb: &[u8]) -> (u64, u64, u64) {
    let log_bs = le32_at(sb, 24);
    let blocksize = 1024u64 << log_bs;
    let mult = u64::from(le32_at(sb, 32)) * blocksize;
    let divd = u64::from(le32_at(sb, 40));
    let extra = if log_bs == 0 { 1024 } else { 0 };
    (mult, divd, extra)
}

/// `test_exFAT` (`src/exfat.c`).
pub fn test_exfat(h: &[u8]) -> bool {
    le16_at(h, 510) == 0xaa55 && h.get(3..11) == Some(b"EXFAT   ")
}
/// Campos exFAT: (nr_sectors@72, start_sector@64, fat_blocknr@80,
/// clus_blocknr@88, total_clusters@92, rootdir_clusnr@96,
/// blocksize_bits@108, block_per_clus_bits@109).
pub fn exfat_fields(h: &[u8]) -> (u64, u64, u32, u32, u32, u32, u32, u32) {
    (
        le64_at(h, 72),
        le64_at(h, 64),
        le32_at(h, 80),
        le32_at(h, 88),
        le32_at(h, 92),
        le32_at(h, 96),
        u32::from(h.get(108).copied().unwrap_or(0)),
        u32::from(h.get(109).copied().unwrap_or(0)),
    )
}
/// `exfat_cluster_to_offset`.
pub fn exfat_cluster_to_offset(h: &[u8], cluster: u32) -> u64 {
    let (_, _, _, clus_blocknr, _, _, blocksize_bits, block_per_clus_bits) = exfat_fields(h);
    let inner = ((cluster.wrapping_sub(2) as u64) << block_per_clus_bits)
        + u64::from(clus_blocknr);
    inner << blocksize_bits
}
/// `exfat_get_bitmap`: offset del primer 0x81 cada 0x20, o None.
pub fn exfat_bitmap_offset(buffer: &[u8]) -> Option<usize> {
    let mut i = 0usize;
    while i < buffer.len() {
        if buffer[i] == 0x81 {
            return Some(i);
        }
        i += 0x20;
    }
    None
}

/// `test_btrfs` (`src/btrfs.c`): magic "_BHRfS_M"@64 y sector_size!=0
/// (dev_item@201 + sector_size@32 => @233).
pub fn test_btrfs(sb: &[u8]) -> bool {
    sb.get(64..72) == Some(b"_BHRfS_M") && le32_at(sb, 233) != 0
}
/// Campos btrfs: (bytenr@48, fsid@32, label@299(256), sector_size@233, total_bytes@209).
pub fn btrfs_fields(sb: &[u8]) -> (u64, [u8; 16], [u8; 256], u32, u64) {
    let mut fsid = [0u8; 16];
    if let Some(s) = sb.get(32..48) {
        fsid.copy_from_slice(s);
    }
    let mut label = [0u8; 256];
    if let Some(s) = sb.get(299..555) {
        label.copy_from_slice(s);
    }
    (
        le64_at(sb, 48),
        fsid,
        label,
        le32_at(sb, 233),
        le64_at(sb, 209),
    )
}

/// `test_JFS` (`src/jfs.c`).
pub fn test_jfs(sb: &[u8]) -> bool {
    if sb.get(0..4) != Some(b"JFS1") {
        return false;
    }
    let bsize = le32_at(sb, 16);
    bsize >= 512 && (bsize.wrapping_sub(1) & bsize) == 0
}
/// Campos JFS: (bsize@16, version@4, pbsize@24, size@8, uuid@136,
/// fpack@101, fscklen le24@80, loglen le24@72).
pub fn jfs_fields(sb: &[u8]) -> (u32, u32, u32, u64, [u8; 16], [u8; 11], u32, u32) {
    let mut uuid = [0u8; 16];
    if let Some(s) = sb.get(136..152) {
        uuid.copy_from_slice(s);
    }
    let mut fpack = [0u8; 11];
    if let Some(s) = sb.get(101..112) {
        fpack.copy_from_slice(s);
    }
    (
        le32_at(sb, 16),
        le32_at(sb, 4),
        le32_at(sb, 24),
        le64_at(sb, 8),
        uuid,
        fpack,
        le24_at(sb, 80),
        le24_at(sb, 72),
    )
}

/// `test_sysv4` (`src/sysv.c`): magic@504 le/be 0xfd187e20 (en LSB le32
/// identidad: el valor en disco LE es 20 7e 18 fd; BE es fd 18 7e 20).
pub fn test_sysv4(sbd: &[u8]) -> bool {
    let m = le32_at(sbd, 504);
    m == 0xfd18_7e20 || m == 0x207e_18fd
}
/// `recover_sysv` part_size segun endianness detectada.
pub fn sysv_part_size(sbd: &[u8]) -> u64 {
    let m_le = le32_at(sbd, 504);
    if m_le == 0xfd18_7e20 {
        // le32 path (LSB: identidad; el C compara contra le32(0xfd187e20)=valor)
        u64::from(le32_at(sbd, 4)) * (512u64 << (le32_at(sbd, 508).wrapping_sub(1)))
    } else {
        u64::from(be32_at(sbd, 4)) * (512u64 << (be32_at(sbd, 508).wrapping_sub(1)))
    }
}
/// `set_sysv4_info`: fname@438 (sizeof s_fname).
pub fn sysv_fname(sbd: &[u8]) -> [u8; 6] {
    let mut n = [0u8; 6];
    if let Some(s) = sbd.get(438..444) {
        n.copy_from_slice(s);
    }
    n
}

/// `test_ISO` (`src/iso.c`).
pub fn test_iso(iso: &[u8]) -> bool {
    iso.get(0..6) == Some(&[0x01, b'C', b'D', b'0', b'0', b'1'][..])
}
/// Campos ISO: (vol_le@80, vol_be@84, blk_le@128, blk_be@130, vol_id@40).
pub fn iso_fields(iso: &[u8]) -> (u32, u32, u16, u16, [u8; 32]) {
    let mut vol = [0u8; 32];
    if let Some(s) = iso.get(40..72) {
        vol.copy_from_slice(s);
    }
    (
        le32_at(iso, 80),
        be32_at(iso, 84),
        le16_at(iso, 128),
        be16_at(iso, 130),
        vol,
    )
}

/// `set_part_name_chomp` (common.c): quita espacios finales y copia.
pub fn chomped_name(vol: &[u8; 32]) -> Vec<u8> {
    let mut end = vol.len();
    while end > 0 && vol[end - 1] == b' ' {
        end -= 1;
    }
    vol[..end].to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote94() {
        let mut sb = vec![0u8; 1024];
        sb[56..58].copy_from_slice(&0xef53u16.to_le_bytes());
        sb[4..8].copy_from_slice(&100000u32.to_le_bytes());
        sb[12..16].copy_from_slice(&5000u32.to_le_bytes());
        sb[24..28].copy_from_slice(&2u32.to_le_bytes());
        sb[32..36].copy_from_slice(&32768u32.to_le_bytes());
        assert_eq!(test_ext2(&sb, 0, false), 0);
        sb[58..60].copy_from_slice(&0x4u16.to_le_bytes());
        assert_eq!(test_ext2(&sb, 0, false), 5);

        let mut h = vec![0u8; 512];
        h[510..512].copy_from_slice(&0xaa55u16.to_le_bytes());
        h[3..11].copy_from_slice(b"EXFAT   ");
        assert!(test_exfat(&h));

        let mut j = vec![0u8; 512];
        j[0..4].copy_from_slice(b"JFS1");
        j[16..20].copy_from_slice(&4096u32.to_le_bytes());
        assert!(test_jfs(&j));

        let mut i = vec![0u8; 2048];
        i[0] = 1;
        i[1..6].copy_from_slice(b"CD001");
        assert!(test_iso(&i));
    }
}
