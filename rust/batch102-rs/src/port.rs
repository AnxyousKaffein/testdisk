//! Puerto Rust de `md.c`: predicados puros; `lib.rs` frontera C.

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

/// `MD_NEW_SIZE_SECTORS(x)` = (x & ~(128-1)) - 128 (MD_RESERVED_SECTORS=128).
pub fn md_new_size_sectors(x: u64) -> u64 {
    (x & !127u64).wrapping_sub(128)
}
/// `test_MD` (LE): (ok, major_version).
pub fn test_md_le(sb: &[u8]) -> (bool, u32) {
    let major = le32_at(sb, 4);
    (le32_at(sb, 0) == 0xa92b_4efc && major <= 1, major)
}
/// `test_MD_be`.
pub fn test_md_be(sb: &[u8]) -> (bool, u32) {
    let major = be32_at(sb, 4);
    (be32_at(sb, 0) == 0xa92b_4efc && major <= 1, major)
}
/// Entrada mdp_disk i (base 512, paso 128): (number@+0, major@+4, minor@+8).
pub fn md_disk(sb: &[u8], i: usize) -> (u32, u32, u32) {
    let base = 512 + i * 128;
    (
        le32_at(sb, base),
        le32_at(sb, base + 4),
        le32_at(sb, base + 8),
    )
}
/// this_disk de md0 (descriptor en 992): (major, minor) — offset medido en md.h.
pub fn md_this_disk(sb: &[u8]) -> (u32, u32) {
    // this_disk@3968 (medido): major@+4 minor@+8
    (
        le32_at(sb, 3968 + 4),
        le32_at(sb, 3968 + 8),
    )
}
/// Campos v0: (major@4, minor@8, patch@12, level@28, size@32, chunk@260, md_minor@44).
pub fn md0_fields(sb: &[u8]) -> (u32, u32, u32, u32, u32, u32, u32) {
    (
        le32_at(sb, 4),
        le32_at(sb, 8),
        le32_at(sb, 12),
        le32_at(sb, 28),
        le32_at(sb, 32),
        le32_at(sb, 260),
        le32_at(sb, 44),
    )
}
/// Campos v1: (major@4, level@72, dev_number@160, max_dev@220, super_offset@144, size@80, set_uuid@16, set_name@32).
pub fn md1_fields(sb: &[u8]) -> (u32, u32, u32, u32, u64, u64, [u8; 16], [u8; 32]) {
    let mut uuid = [0u8; 16];
    if let Some(s) = sb.get(16..32) {
        uuid.copy_from_slice(s);
    }
    let mut name = [0u8; 32];
    if let Some(s) = sb.get(32..64) {
        name.copy_from_slice(s);
    }
    (
        le32_at(sb, 4),
        le32_at(sb, 72),
        le32_at(sb, 160),
        le32_at(sb, 220),
        le64_at(sb, 144),
        le64_at(sb, 80),
        uuid,
        name,
    )
}
/// dev_roles[i] le16@256+2i / be16.
pub fn md1_role_le(sb: &[u8], i: usize) -> u16 {
    le16_at(sb, 256 + i * 2)
}
pub fn md1_role_be(sb: &[u8], i: usize) -> u16 {
    be16_at(sb, 256 + i * 2)
}
/// UUID v0: set_uuid0@20 (4) + set_uuid1@52 (12).
pub fn md0_uuid(sb: &[u8]) -> [u8; 16] {
    let mut u = [0u8; 16];
    if let Some(s) = sb.get(20..24) {
        u[0..4].copy_from_slice(s);
    }
    if let Some(s) = sb.get(52..64) {
        u[4..16].copy_from_slice(s);
    }
    u
}
/// BE v0 fields.
pub fn md0_fields_be(sb: &[u8]) -> (u32, u32, u32, u32, u32, u32, u32) {
    (
        be32_at(sb, 4),
        be32_at(sb, 8),
        be32_at(sb, 12),
        be32_at(sb, 28),
        be32_at(sb, 32),
        be32_at(sb, 260),
        be32_at(sb, 44),
    )
}
/// BE v1 fields.
pub fn md1_fields_be(sb: &[u8]) -> (u32, u32, u32, u32, u64, u64, [u8; 16], [u8; 32]) {
    let mut uuid = [0u8; 16];
    if let Some(s) = sb.get(16..32) {
        uuid.copy_from_slice(s);
    }
    let mut name = [0u8; 32];
    if let Some(s) = sb.get(32..64) {
        name.copy_from_slice(s);
    }
    (
        be32_at(sb, 4),
        be32_at(sb, 72),
        be32_at(sb, 160),
        be32_at(sb, 220),
        be64_at(sb, 144),
        be64_at(sb, 80),
        uuid,
        name,
    )
}
pub fn md_disk_be(sb: &[u8], i: usize) -> (u32, u32, u32) {
    let base = 512 + i * 128;
    (
        be32_at(sb, base),
        be32_at(sb, base + 4),
        be32_at(sb, base + 8),
    )
}
pub fn md_this_disk_be(sb: &[u8]) -> (u32, u32) {
    (be32_at(sb, 3968 + 4), be32_at(sb, 3968 + 8))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote102() {
        assert_eq!(md_new_size_sectors(10000), 10000 - 128 - (10000 % 128));
        let mut sb = vec![0u8; 4096];
        sb[0..4].copy_from_slice(&0xa92b_4efcu32.to_le_bytes());
        sb[4..8].copy_from_slice(&1u32.to_le_bytes());
        assert_eq!(test_md_le(&sb), (true, 1));
        assert_eq!(md0_fields(&sb).0, 1);
    }
}
