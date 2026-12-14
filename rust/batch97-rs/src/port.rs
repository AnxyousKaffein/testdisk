//! Puerto Rust del bloque bsd/swap/ext2/lvm/ufs/rfs:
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

/// Entrada de particion BSD i: (fstype@+12, offset@+4, size@+0), base 148 paso 16.
pub fn bsd_part(h: &[u8], i: usize) -> (u8, u32, u32) {
    let base = 148 + i * 16;
    (
        h.get(base + 12).copied().unwrap_or(0),
        le32_at(h, base + 4),
        le32_at(h, base),
    )
}
/// CRC xor16 del disklabel hasta partitions[npart).
pub fn bsd_crc(h: &[u8], npart: u16) -> u16 {
    let end = (148 + npart as usize * 16) / 2;
    let mut crc: u16 = 0;
    for k in 0..end {
        crc ^= le16_at(h, k * 2);
    }
    crc
}

/// `test_BSD` parcial: (magic_ok, npart, crc). El caller decide.
pub fn bsd_magic_ok(h: &[u8]) -> bool {
    le32_at(h, 0) == 0x8256_4557 && le32_at(h, 132) == 0x8256_4557
}

/// `test_Linux_SWAP` (`src/swap.c`): que variante (0=4k v1,1=4k v2,
/// 2=8k v1,3=8k v2) o None.
pub fn swap_variant(h: &[u8]) -> Option<u8> {
    if h.get(4086..4096) == Some(b"SWAP-SPACE") {
        Some(0)
    } else if h.get(4086..4096) == Some(b"SWAPSPACE2") {
        Some(1)
    } else if h.get(8182..8192) == Some(b"SWAP-SPACE") {
        Some(2)
    } else if h.get(8182..8192) == Some(b"SWAPSPACE2") {
        Some(3)
    } else {
        None
    }
}
/// version le32@1024 / be32@1024 y last_page@1028.
pub fn swap_info_ver(h: &[u8]) -> (u32, u32) {
    (le32_at(h, 1024), le32_at(h, 1028))
}
/// Tamano por el escaneo de reserved (variantes 4K): ultimo byte no-cero.
pub fn swap_reserved_size(h: &[u8], page: u32) -> u64 {
    let n = page as usize - 10;
    // magic.reserved ocupa [0, PAGE-10); el C escanea desde PAGE-10-1 hacia 0
    let mut i: i64 = (n as i64) - 1;
    while i >= 0 {
        let b = h.get(i as usize).copied().unwrap_or(0);
        if b != 0 {
            let mut j: i64 = 7;
            while j >= 0 {
                if (b & (1u8 << j)) != 0 {
                    break;
                }
                j -= 1;
            }
            return (8 * i as u64 + j as u64 + 1) * u64::from(page);
        }
        i -= 1;
    }
    u64::from(page)
}

/// Features ext2: (compat@92, incompat@96, ro_compat@100).
pub fn ext2_features(sb: &[u8]) -> (u32, u32, u32) {
    (
        le32_at(sb, 92),
        le32_at(sb, 96),
        le32_at(sb, 100),
    )
}
/// `set_EXT2_info`: (upart_code 2/3/4, blocksize, suffixes, volname16).
pub fn ext2_info(sb: &[u8]) -> (i32, u32, String, [u8; 16]) {
    let (compat, incompat, ro) = ext2_features(sb);
    let is4 = ro & 0x38 != 0 || incompat & 0x180 != 0;
    let is3 = compat & 0x4 != 0;
    let (code, mut info) = if is4 {
        (4, format!("ext4 blocksize={}", 1024u32 << le32_at(sb, 24)))
    } else if is3 {
        (3, format!("ext3 blocksize={}", 1024u32 << le32_at(sb, 24)))
    } else {
        (2, format!("ext2 blocksize={}", 1024u32 << le32_at(sb, 24)))
    };
    if ro & 0x2 != 0 {
        info.push_str(" Large_file");
    }
    if ro & 0x1 != 0 {
        info.push_str(" Sparse_SB");
    }
    if incompat & 0x4 != 0 {
        info.push_str(" Recover");
    }
    if incompat & 0x8 != 0 {
        info.push_str(" Journal_dev");
    }
    let mut vol = [0u8; 16];
    if let Some(s) = sb.get(120..136) {
        vol.copy_from_slice(s);
    }
    let _ = (code,);
    let code2 = if is4 {
        8 // UP_EXT4
    } else if is3 {
        7 // UP_EXT3
    } else {
        6 // UP_EXT2
    };
    (code2, 1024u32 << le32_at(sb, 24), info, vol)
}

/// `test_LVM` (`src/lvm.c`).
pub fn test_lvm(pv: &[u8]) -> bool {
    let id_ok = pv.get(0..2) == Some(b"HM"); // LVM_ID = "HM" (src/lvm.h:47)
    let ver = le16_at(pv, 2);
    if !id_ok || (ver != 1 && ver != 2) {
        return false;
    }
    if le32_at(pv, 444) > 0x8000_0000 {
        return false;
    }
    let st = le32_at(pv, 436);
    if st != 0 && st != 1 {
        return false;
    }
    let al = le32_at(pv, 440);
    if al != 0 && al != 2 {
        return false;
    }
    if le32_at(pv, 448) > 256 {
        return false;
    }
    // strlen(vg_name@172) acotado a 128 (campo NAME_LEN): si no hay NUL en 128, strlen>64
    let vg = pv.get(172..300).unwrap_or(&[]);
    let vglen = vg.iter().position(|&c| c == 0).unwrap_or(vg.len());
    if vglen > 64 {
        return false;
    }
    let pe_size = le32_at(pv, 452);
    let size = pe_size / 16 * 16;
    if pe_size != size || pe_size < 16 || pe_size > 0x200_0000 {
        return false;
    }
    // pe_on_disk.size@40 (lvm_disk_data_t{base@36,size@40})
    let pe_on_size = le32_at(pv, 40);
    if le32_at(pv, 456) > pe_on_size / 12 {
        return false;
    }
    if le32_at(pv, 460) > le32_at(pv, 456) {
        return false;
    }
    true
}
/// UUID LVM @44.
pub fn lvm_uuid(pv: &[u8]) -> [u8; 16] {
    let mut u = [0u8; 16];
    if let Some(s) = pv.get(44..60) {
        u.copy_from_slice(s);
    }
    u
}

/// `test_LVM2` (`src/lvm.c`): (ok, offset_xl@?).
pub fn test_lvm2(lh: &[u8]) -> (bool, u32) {
    if lh.get(24..32) == Some(b"LVM2 001") {
        (true, le32_at(lh, 20))
    } else {
        (false, 0)
    }
}

/// `test_ufs` (`src/ufs.c`): variante 0=LE1,1=BE1,2=LE2,3=BE2.
pub fn ufs_variant(sb: &[u8]) -> Option<u8> {
    let ok_fs = |v: u32| matches!(v, 512 | 1024 | 2048 | 4096);
    if le32_at(sb, 1372) == 0x0001_1954 && le32_at(sb, 36) > 0 && ok_fs(le32_at(sb, 52)) {
        Some(0)
    } else if be32_at(sb, 1372) == 0x0001_1954 && be32_at(sb, 36) > 0 && ok_fs(be32_at(sb, 52)) {
        Some(1)
    } else if le32_at(sb, 1372) == 0x1954_0119
        && le64_at(sb, 1080) > 0
        && ok_fs(le32_at(sb, 52))
    {
        Some(2)
    } else if be32_at(sb, 1372) == 0x1954_0119
        && be64_at(sb, 1080) > 0
        && ok_fs(be32_at(sb, 52))
    {
        Some(3)
    } else {
        None
    }
}
/// Campos UFS: (fs_size32@36, fs_fsize@52, fs_sblkno@8, fsmnt@212(512), u2_size@36 u64, sblockloc@1000).
pub fn ufs_fields(sb: &[u8]) -> (u32, u32, u32, [u8; 512], u64, u64) {
    let mut mnt = [0u8; 512];
    if let Some(s) = sb.get(212..724) {
        mnt.copy_from_slice(s);
    }
    (
        le32_at(sb, 36),
        le32_at(sb, 52),
        le32_at(sb, 8),
        mnt,
        le64_at(sb, 1080),
        le64_at(sb, 1000),
    )
}

/// `test_rfs` (`src/rfs.c`): (ok, version_magic 0/1/2).
pub fn test_rfs(sb: &[u8]) -> (bool, u8) {
    let ver = if sb.get(52..60) == Some(b"ReIsErFs") {
        0u8
    } else if sb.get(52..60) == Some(b"ReIsEr2Fs") {
        1
    } else if sb.get(52..60) == Some(b"ReIsEr3Fs") {
        2
    } else {
        return (false, 0);
    };
    let blkcnt = le32_at(sb, 0);
    let free = le32_at(sb, 4);
    if blkcnt < free || blkcnt < 100 {
        return (false, ver);
    }
    let state = le16_at(sb, 50);
    if state != 1 && state != 2 {
        return (false, ver);
    }
    if le16_at(sb, 46) % 2 != 0 {
        return (false, ver);
    }
    if le16_at(sb, 46) < le16_at(sb, 48) {
        return (false, ver);
    }
    let bs = le16_at(sb, 44);
    if bs != 4096 && bs != 8192 {
        return (false, ver);
    }
    (true, ver)
}
/// Campos rfs: (blkcnt@0, blktsz@44, state@50, uuid@84, label@100, sb_version@72).
pub fn rfs_fields(sb: &[u8]) -> (u32, u16, u16, [u8; 16], [u8; 16], u16) {
    let mut uuid = [0u8; 16];
    if let Some(s) = sb.get(84..100) {
        uuid.copy_from_slice(s);
    }
    let mut label = [0u8; 16];
    if let Some(s) = sb.get(100..116) {
        label.copy_from_slice(s);
    }
    (
        le32_at(sb, 0),
        le16_at(sb, 44),
        le16_at(sb, 50),
        uuid,
        label,
        le16_at(sb, 72),
    )
}

/// `test_rfs4` (`src/rfs.c`).
pub fn test_rfs4(sb: &[u8]) -> bool {
    sb.get(0..8) == Some(b"ReIsEr4\0") && le16_at(sb, 18) == 4096
}
/// Campos rfs4: (blocksize@18, uuid@20, fmt40_block_count le64@blocksize+0).
pub fn rfs4_fields(sb: &[u8]) -> (u16, [u8; 16], u64) {
    let mut uuid = [0u8; 16];
    if let Some(s) = sb.get(20..36) {
        uuid.copy_from_slice(s);
    }
    let bs = le16_at(sb, 18);
    let cnt = le64_at(sb, bs as usize);
    (bs, uuid, cnt)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote97() {
        let mut s = vec![0u8; 8192];
        s[4086..4096].copy_from_slice(b"SWAP-SPACE");
        assert_eq!(swap_variant(&s), Some(0));
        assert_eq!(swap_reserved_size(&s, 4096), 4096);

        let mut u = vec![0u8; 2048];
        u[1372..1376].copy_from_slice(&0x11954u32.to_le_bytes());
        u[36..40].copy_from_slice(&100u32.to_le_bytes());
        u[52..56].copy_from_slice(&4096u32.to_le_bytes());
        assert_eq!(ufs_variant(&u), Some(0));

        let mut r = vec![0u8; 512];
        r[52..60].copy_from_slice(b"ReIsErFs");
        r[0..4].copy_from_slice(&1000u32.to_le_bytes());
        r[4..8].copy_from_slice(&10u32.to_le_bytes());
        r[50..52].copy_from_slice(&1u16.to_le_bytes());
        r[46..48].copy_from_slice(&8u16.to_le_bytes());
        r[48..50].copy_from_slice(&4u16.to_le_bytes());
        r[44..46].copy_from_slice(&4096u16.to_le_bytes());
        assert_eq!(test_rfs(&r), (true, 0));
    }
}
