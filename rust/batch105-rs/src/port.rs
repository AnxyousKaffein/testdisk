//! Puerto Rust de `analyse.c`: predicados puros de sondeo;
//! `lib.rs` despacha a los recover_* enlazados.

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

/// Firma 0xAA55 en marker/signature segun formato.
pub fn has_aa55(b: &[u8], off: usize) -> bool {
    le16_at(b, off) == 0xaa55
}
/// Sonda APFS magic nx@32.
pub fn is_apfs_magic(b: &[u8]) -> bool {
    le32_at(b, 32) == 0x4253_584e
}
/// Sonda SWAP (primeros 4 chars en 4086 o 8182).
pub fn is_swap4(b: &[u8]) -> bool {
    b.get(4086..4090) == Some(b"SWAP") || b.get(8182..8186) == Some(b"SWAP")
}
/// Sonda LVM id "HM" (sizeof pv->id = 2).
pub fn is_lvm_id(b: &[u8]) -> bool {
    b.get(0..2) == Some(b"HM")
}
/// Sonda FATX.
pub fn is_fatx(b: &[u8]) -> bool {
    b.get(0..4) == Some(b"FATX")
}
/// Sonda LUKS.
pub fn is_luks_magic(b: &[u8]) -> bool {
    b.get(0..6) == Some(b"LUKS\xba\xbe")
}
/// Sonda ReFS (fsname be32@3).
pub fn is_refs(b: &[u8]) -> bool {
    be32_at(b, 3) == 0x5265_4653
}
/// Sonda MD v1 (major_version le32@4 == 1).
pub fn is_md1(b: &[u8]) -> bool {
    le32_at(b, 4) == 1
}
/// super_offset md1 le64@144.
pub fn md1_super_offset(b: &[u8]) -> u64 {
    le64_at(b, 144)
}
/// Sonda WBFS.
pub fn is_wbfs(b: &[u8]) -> bool {
    b.get(0..4) == Some(b"WBFS")
}
/// Sonda XFS magic be32@0.
pub fn is_xfs(b: &[u8]) -> bool {
    be32_at(b, 0) == 0x5846_5342
}
/// Sonda cramfs magic le32@0.
pub fn is_cramfs(b: &[u8]) -> bool {
    le32_at(b, 0) == 0x28cd_3d45
}
/// Sonda BSD en +0x200.
pub fn is_bsd_at_200(b: &[u8]) -> bool {
    b.len() >= 0x200 + 136
        && le32_at(b, 0x200) == 0x8256_4557
        && le32_at(b, 0x200 + 132) == 0x8256_4557
}
/// Sonda BeFS magic1 le32@32 (en +0x200).
pub fn is_beos_at_200(b: &[u8]) -> bool {
    b.len() >= 0x200 + 36 && le32_at(b, 0x200 + 32) == 0x4246_5331
}
/// Sonda sysv magic le/be (en +0x200, s_magic@504).
pub fn is_sysv_at_200(b: &[u8]) -> bool {
    let m = le32_at(b, 0x200 + 504);
    m == 0xfd18_7e20 || m == 0x207e_18fd
}
/// Sonda LVM2 type en +0x200+24.
pub fn is_lvm2_at_200(b: &[u8]) -> bool {
    b.get(0x200 + 24..0x200 + 32) == Some(b"LVM2 001")
}
/// Sonda sun magic_start le32@12 (en +0x200).
pub fn is_sun_at_200(b: &[u8]) -> bool {
    le32_at(b, 0x200 + 12) == 0x600d_deee
}
/// Sonda EXT2 magic le16@56 (en +0x400).
pub fn is_ext2_at_400(b: &[u8]) -> bool {
    le16_at(b, 0x400 + 56) == 0xef53
}
/// Sonda HFS sig be16@0 (en +0x400).
pub fn is_hfs_at_400(b: &[u8]) -> bool {
    be16_at(b, 0x400) == 0x4244
}
/// Sonda HFSP version (en +0x400, version@2).
pub fn is_hfsp_at_400(b: &[u8]) -> bool {
    matches!(be16_at(b, 0x400 + 2), 4 | 5)
}
/// Sonda F2FS magic le32@0 (en +0x400).
pub fn is_f2fs_at_400(b: &[u8]) -> bool {
    le32_at(b, 0x400) == 0xf2f5_2010
}
/// Sonda UFS magic le/be en buffer (sin offset).
pub fn is_ufs_magic(b: &[u8]) -> bool {
    let m = le32_at(b, 1372);
    m == 0x11954 || m == 0x1954_0119
}
/// Sonda ZFS magic le64@0.
pub fn is_zfs_magic(b: &[u8]) -> bool {
    le64_at(b, 0) == 0x2f5b_007b_10c
}
/// Sonda JFS en +0x200 del buffer de search_type_64.
pub fn is_jfs_at_200(b: &[u8]) -> bool {
    b.get(0x200..0x204) == Some(b"JFS1")
}
/// Sonda Reiser en buffer+0x400 (search_type_128).
pub fn is_reiser_at_400(b: &[u8]) -> bool {
    b.get(0x400 + 52..0x400 + 56) == Some(b"ReIs")
        || b.get(0x400..0x400 + 8) == Some(b"ReIsEr4\0")
}
/// Sonda btrfs magic en +0x400+64.
pub fn is_btrfs_at_400(b: &[u8]) -> bool {
    b.get(0x400 + 64..0x400 + 72) == Some(b"_BHRfS_M")
}
/// Sonda gfs2 magic be32 en +0x400.
pub fn is_gfs2_at_400(b: &[u8]) -> bool {
    be32_at(b, 0x400) == 0x0116_1970
}
/// Sonda VMFS magic le32@0.
pub fn is_vmfs_magic(b: &[u8]) -> bool {
    le32_at(b, 0) == 0xc001_d00d
}
/// Sonda UFS sobre un sub-buffer (magic en +1372 dentro del sub-buffer).
pub fn is_ufs_magic_at(b: &[u8]) -> bool {
    is_ufs_magic(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote105() {
        let mut b = vec![0u8; 8192];
        b[4086..4090].copy_from_slice(b"SWAP");
        assert!(is_swap4(&b));
        assert!(has_aa55(&[0x55, 0xAA], 0));
        b[0x200 + 32..0x200 + 36].copy_from_slice(&0x4246_5331u32.to_le_bytes());
        assert!(is_beos_at_200(&b));
    }
}
