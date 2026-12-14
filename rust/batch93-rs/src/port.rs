//! Puerto Rust del bloque chgtype/zfs/f2fs/apfs/cramfs/
//! luks/ext2_sb/hpfs: predicados puros; `lib.rs` frontera C.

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
fn be16_at(b: &[u8], off: usize) -> u16 {
    b.get(off..off + 2)
        .map(|s| u16::from_be_bytes([s[0], s[1]]))
        .unwrap_or(0)
}
fn be32_at(b: &[u8], off: usize) -> u32 {
    b.get(off..off + 4)
        .map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
        .unwrap_or(0)
}

/// `test_ZFS` (`src/zfs.c`): magic le64@0 == VDEV_BOOT_MAGIC.
pub fn test_zfs(sb: &[u8]) -> bool {
    le64_at(sb, 0) == 0x2f5b_007b_10c
}
/// `recover_ZFS`: (vb_version@8, vb_offset@16).
pub fn zfs_fields(sb: &[u8]) -> (u64, u64) {
    (le64_at(sb, 8), le64_at(sb, 16))
}

/// `test_f2fs` (`src/f2fs.c`).
pub fn test_f2fs(h: &[u8]) -> bool {
    if le32_at(h, 0) != 0xf2f5_2010 {
        return false;
    }
    let log_sec = le32_at(h, 8);
    if log_sec < 9 || log_sec > 12 {
        return false;
    }
    let log_blk = le32_at(h, 16);
    if log_blk != 12 {
        return false;
    }
    if log_sec + le32_at(h, 12) != log_blk {
        return false;
    }
    if le32_at(h, 20) != 9 {
        return false;
    }
    le64_at(h, 36) != 0
}
/// `set_f2fs_info`: (blocksize, log_blocksize, block_count).
pub fn f2fs_fields(h: &[u8]) -> (u32, u32, u64) {
    let shift = le32_at(h, 16);
    let blocksize = if shift >= 32 { 0 } else { 1u32 << shift };
    (blocksize, shift, le64_at(h, 36))
}

/// `test_cramfs` (`src/cramfs.c`): magic le32@0.
pub fn test_cramfs(sb: &[u8]) -> bool {
    le32_at(sb, 0) == 0x28cd_3d45
}
/// `recover_cramfs`: size@4 (u32 LE en disco).
pub fn cramfs_size(sb: &[u8]) -> u32 {
    le32_at(sb, 4)
}
/// `set_cramfs_info`: name@48.
pub fn cramfs_name(sb: &[u8]) -> [u8; 16] {
    let mut n = [0u8; 16];
    if let Some(s) = sb.get(48..64) {
        n.copy_from_slice(s);
    }
    n
}

/// `test_LUKS` (`src/luks.c`): magic 6 bytes.
pub fn test_luks(sb: &[u8]) -> bool {
    sb.get(0..6) == Some(b"LUKS\xba\xbe")
}
/// `set_LUKS_info`: version be16@6.
pub fn luks_version(sb: &[u8]) -> u16 {
    be16_at(sb, 6)
}
/// `recover_LUKS`: (payloadOffset be32@104, uuid bytes@168).
pub fn luks_fields(sb: &[u8]) -> (u32, [u8; 16]) {
    let mut u = [0u8; 16];
    if let Some(s) = sb.get(168..184) {
        u.copy_from_slice(s);
    }
    (be32_at(sb, 104), u)
}

/// `test_HPFS` (`src/hpfs.c`): marker le16@510==0xAA55 y "IBM"@3.
pub fn test_hpfs(h: &[u8]) -> bool {
    le16_at(h, 510) == 0xaa55 && h.get(3..6) == Some(b"IBM")
}
/// `recover_HPFS`: (sectors16@19 o total_sect32@32, sector_size@11).
pub fn hpfs_fields(h: &[u8]) -> (u32, u32) {
    let s16 = u32::from(le16_at(h, 19));
    let tot = le32_at(h, 32);
    let sec = u32::from(le16_at(h, 11));
    (if s16 > 0 { s16 } else { tot }, sec)
}

/// `get_hex_from_command`/`skip_comma` (`src/chgtype.c` + `common.h`
/// inline): devuelve (valor hex, resto tras consumir hasta ',' o 0).
pub fn parse_hex_command(cmd: &[u8]) -> (i32, &[u8]) {
    let mut end = 0usize;
    let mut val: i64 = 0;
    let mut neg = false;
    let mut i = 0usize;
    // strtol base16: espacios, signo, 0x opcional, digitos hex
    while i < cmd.len() && matches!(cmd[i], b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r') {
        i += 1;
    }
    if i < cmd.len() && (cmd[i] == b'-' || cmd[i] == b'+') {
        neg = cmd[i] == b'-';
        i += 1;
    }
    if i + 1 < cmd.len() && cmd[i] == b'0' && (cmd[i + 1] == b'x' || cmd[i + 1] == b'X') {
        i += 2;
    }
    let start = i;
    while i < cmd.len() {
        let v = match cmd[i] {
            b'0'..=b'9' => i64::from(cmd[i] - b'0'),
            b'a'..=b'f' => i64::from(cmd[i] - b'a') + 10,
            b'A'..=b'F' => i64::from(cmd[i] - b'A') + 10,
            _ => break,
        };
        val = val.wrapping_mul(16).wrapping_add(v);
        i += 1;
    }
    if neg {
        val = val.wrapping_neg();
    }
    let _ = start;
    end = i;
    // skip hasta ',' o fin (C: while(*p!=',' && *p!='\0') p++)
    while end < cmd.len() && cmd[end] != b',' && cmd[end] != 0 {
        end += 1;
    }
    (val as i32, &cmd[end..])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote93() {
        let mut z = vec![0u8; 32];
        z[0..8].copy_from_slice(&0x2f5b_007b_10cu64.to_le_bytes());
        assert!(test_zfs(&z));

        let mut f = vec![0u8; 64];
        f[0..4].copy_from_slice(&0xf2f5_2010u32.to_le_bytes());
        f[8..12].copy_from_slice(&9u32.to_le_bytes());
        f[12..16].copy_from_slice(&3u32.to_le_bytes());
        f[16..20].copy_from_slice(&12u32.to_le_bytes());
        f[20..24].copy_from_slice(&9u32.to_le_bytes());
        f[36..44].copy_from_slice(&1000u64.to_le_bytes());
        assert!(test_f2fs(&f));
        assert_eq!(f2fs_fields(&f).0, 4096);

        let mut h = vec![0u8; 512];
        h[3..6].copy_from_slice(b"IBM");
        h[510..512].copy_from_slice(&0xaa55u16.to_le_bytes());
        assert!(test_hpfs(&h));

        assert_eq!(parse_hex_command(b"1f,rest").0, 0x1f);
        assert_eq!(parse_hex_command(b"0x83,rest").0, 0x83);
    }
}
