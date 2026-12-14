//! Puerto Rust del bloque core fat_common/unicode/setdate/
//! hidden/apfs_common/gfs2/bfs/vmfs/wbfs/refs/netware/
//! autoset/diskcapa/addpart/tdelete/tmbrcode/suspend_no/
//! log_part: predicados puros + pasos; `lib.rs` frontera C.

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

/// `UCSle2str` (`src/unicode.c`, struct ascii).
pub fn ucsle_to_ascii(to: &mut [u8], from: &[u8], len: usize) -> usize {
    let mut i = 0usize;
    while i < len {
        let v = le16_at(from, i * 2);
        if v == 0 {
            break;
        }
        if v & 0xff00 != 0 {
            to[i] = b'?';
        } else {
            to[i] = v as u8;
        }
        i += 1;
    }
    if i < len {
        to[i] = 0;
    }
    i
}

/// `str2UCSle` (`src/unicode.c`).
pub fn ascii_to_ucsle(to: &mut [u8], from: &[u8], len: usize) -> usize {
    let mut i = 0usize;
    while i < len {
        let c = from.get(i).copied().unwrap_or(0);
        if c == 0 {
            break;
        }
        to[i * 2..i * 2 + 2].copy_from_slice(&u16::from(c).to_le_bytes());
        i += 1;
    }
    if i < len {
        to[i * 2..i * 2 + 2].copy_from_slice(&[0, 0]);
    }
    i
}

/// `fletcher64` APFS (`src/apfs_common.c`).
pub fn fletcher64(data: &[u32], init: u64) -> u64 {
    let mut sum1 = init & 0xffff_ffff;
    let mut sum2 = init >> 32;
    for &w in data {
        sum1 += u64::from(w);
        sum2 += sum1;
    }
    let sum1 = sum1 % 0xffff_ffff;
    let sum2 = sum2 % 0xffff_ffff;
    (sum2 << 32) | sum1
}

/// `VerifyBlock` APFS (`src/apfs_common.c`).
pub fn verify_block(block: &[u8]) -> u64 {
    let words: Vec<u32> = block
        .chunks_exact(4)
        .map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect();
    let size4 = words.len();
    if size4 < 2 {
        return 0;
    }
    let mut cs = fletcher64(&words[2..], 0);
    cs = fletcher64(&words[..2], cs);
    cs
}

/// `test_APFS` (`src/apfs_common.c`): 0 ok, 1/2/3/4 error code.
pub fn test_apfs(sb: &[u8]) -> i32 {
    if le32_at(sb, 32) != 0x4253_584e {
        return 1;
    }
    if u64::from(le32_at(sb, 104)) + u64::from(le32_at(sb, 108)) > le64_at(sb, 40) {
        return 2;
    }
    let bs = le32_at(sb, 36);
    if bs < 4096 || bs > 65536 {
        return 3;
    }
    if verify_block(sb) != 0 {
        return 4;
    }
    0
}

/// `test_ReFS` (`src/refs.c`).
pub fn test_refs(h: &[u8]) -> bool {
    // fsname@3 be32 0x52654653, identifier@16 be32 0x46535253
    be32_at(h, 3) == 0x5265_4653 && be32_at(h, 16) == 0x4653_5253
}

/// `test_gfs2` (`src/gfs2.c`): (magic@0, format@16).
pub fn test_gfs2(sb: &[u8]) -> bool {
    be32_at(sb, 0) == 0x0116_1970 && be32_at(sb, 16) == 100
}

/// `test_BeFS` (`src/bfs.c`): magic1@32 || magic2@68 || magic3@112.
pub fn test_befs(h: &[u8]) -> bool {
    le32_at(h, 32) == 0x4246_5331 || le32_at(h, 68) == 0xdd12_1031 || le32_at(h, 112) == 0x15b6_830e
}

/// BFS: (block_shift, num_blocks, name_out) medidos.
pub fn bfs_fields(h: &[u8]) -> (u32, u64, [u8; 32]) {
    let mut name = [0u8; 32];
    if let Some(s) = h.get(0..32) {
        name.copy_from_slice(s);
    }
    (le32_at(h, 44), le64_at(h, 48), name)
}

/// `test_VMFS` (`src/vmfs.c`): magic@0 == 0xc001d00d and version@4 <= 20.
pub fn test_vmfs(h: &[u8]) -> bool {
    le32_at(h, 0) == 0xc001_d00d && le32_at(h, 4) <= 20
}

/// `recover_VMFS` part_size = le64 lvm@sb+0x200.
pub fn vmfs_lvm_size(h: &[u8]) -> u64 {
    le64_at(h, 0x200)
}

/// `test_WBFS` (`src/wbfs.c`): magic be32@0 == 0x57424653.
pub fn test_wbfs(h: &[u8]) -> bool {
    be32_at(h, 0) == 0x5742_4653
}

/// `recover_WBFS` part_size = be32(n_hd_sec@4) << hd_sec_sz_s@8.
pub fn wbfs_part_size(h: &[u8]) -> u64 {
    let n = u64::from(be32_at(h, 4));
    let s = h.get(8).copied().unwrap_or(0) as u32;
    if s >= 64 {
        0
    } else {
        n << s
    }
}

/// `test_netware` (`src/netware.c`).
pub fn test_netware(h: &[u8]) -> bool {
    h.get(1..13) == Some(b"Nw_PaRtItIoN")
}

/// `recover_netware` part_size = le32(nbr_sectors@20) * sector_size.
pub fn netware_nbr_sectors(h: &[u8]) -> u32 {
    le32_at(h, 20)
}

/// `is_fat_directory` (`src/fat_common.c`).
pub fn is_fat_directory(buffer: &[u8]) -> bool {
    let at = |i: usize| buffer.get(i).copied().unwrap_or(0);
    buffer.get(0) == Some(&b'.')
        && buffer.get(0..11) == Some(b".          ")
        && buffer.get(0x20..0x20 + 11) == Some(b"..         ")
        && at(0xb) != 0x0f
        && at(0xb) & 0x10 != 0
        && at(0x20 + 0xb) != 0x0f
        && at(0x20 + 0xb) & 0x10 != 0
}

/// `fat_sector_size`/`get_dir_entries`/`fat_sectors` (le16 en offsets 11/17/19).
pub fn fat_le16_fields(h: &[u8]) -> (u32, u32, u32) {
    (
        u32::from(le16_at(h, 11)),
        u32::from(le16_at(h, 17)),
        u32::from(le16_at(h, 19)),
    )
}

/// `fat_get_cluster_from_entry` (`src/fat_common.c`): (starthi@20<<16)|start@26.
pub fn fat_cluster_of_entry(h: &[u8]) -> u32 {
    (u32::from(le16_at(h, 20)) << 16) | u32::from(le16_at(h, 26))
}

/// `is_hpa_or_dco` (`src/hidden.c`): bits max/dco.
pub fn hpa_dco_bits(native_max: u64, user_max: u64, dco: u64) -> i32 {
    let mut res = 0i32;
    if native_max > 0 && user_max < native_max + 1 {
        res = 1;
        if native_max < dco {
            res |= 2;
        }
    } else if dco > 0 && user_max < dco + 1 {
        res |= 2;
    }
    res
}

/// `autoset_unit` (`src/autoset.c`): unit si sector (arch en gpt/humax/mac
/// ya resuelto a bool por el caller).
pub fn autoset_unit(hepc: u32, sph: u32) -> i32 {
    // UNIT_SECTOR=1, UNIT_CHS=2 (src/common.h)
    if hepc == 1 && sph == 1 {
        1
    } else {
        2
    }
}

/// `interface_check_disk_capacity` (`src/diskcapa.c`): LBA28?
pub fn lba28_limit(cylinders: u64, heads: u32, sectors: u32) -> bool {
    sectors > 0
        && heads != 0
        && cylinders == (((1u64 << 28) - 1) / u64::from(heads) / u64::from(sectors))
}

/// `log_partition` sin `aff_part_aux`: el mensaje lo construye la frontera.
pub fn partition_size_str(part_size: u64) -> String {
    format!("{part_size}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote92() {
        let mut to = vec![0u8; 8];
        let from: Vec<u8> = [b'H', 0, b'i', 0, b'!', 0, 0, 0].to_vec();
        assert_eq!(ucsle_to_ascii(&mut to, &from, 4), 3);
        assert_eq!(&to[..3], b"Hi!");

        let mut h = vec![0u8; 32];
        h[3..7].copy_from_slice(&0x5265_4653u32.to_be_bytes());
        h[16..20].copy_from_slice(&0x4653_5253u32.to_be_bytes());
        assert!(test_refs(&h));

        let mut b = vec![0u8; 64];
        b[0] = b'.';
        b[0..11].copy_from_slice(b".          ");
        b[0x20..0x20 + 11].copy_from_slice(b"..         ");
        b[0xb] = 0x10;
        b[0x20 + 0xb] = 0x10;
        assert!(is_fat_directory(&b));

        assert_eq!(hpa_dco_bits(100, 50, 0), 1);
        assert_eq!(hpa_dco_bits(0, 0, 0), 0);
        assert_eq!(lba28_limit(((1u64 << 28) - 1) / 16 / 63, 16, 63), true);
    }
}
