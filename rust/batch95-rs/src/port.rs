//! Puerto Rust del bloque crc/hfs/chgarch: predicados puros;
//! `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// Tabla CRC32 (polinomio 0xEDB88320), generada por el mismo
/// algoritmo que `make_crc32_table` comentado en `src/crc.c`.
pub const fn make_crc32_table() -> [u32; 256] {
    let mut tab = [0u32; 256];
    let mut i = 0;
    while i < 256 {
        let mut r = i as u32;
        let mut j = 8;
        while j > 0 {
            r = if r & 1 != 0 { (r >> 1) ^ 0xEDB8_8320 } else { r >> 1 };
            j -= 1;
        }
        tab[i] = r;
        i += 1;
    }
    tab
}

/// `get_crc32` (`src/crc.c`).
pub fn crc32(buf: &[u8], seed: u32) -> u32 {
    let tab = make_crc32_table();
    let mut v = seed;
    for &b in buf {
        v = tab[((v ^ u32::from(b)) & 0xff) as usize] ^ (v >> 8);
    }
    v
}

fn le32_at(b: &[u8], off: usize) -> u32 {
    b.get(off..off + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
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

/// `test_HFS` (`src/hfs.c`): 0 ok, 1 fail (con tamano calculado).
pub fn test_hfs(mdb: &[u8]) -> (bool, u64) {
    let sig = be16_at(mdb, 0);
    let alblsiz = be32_at(mdb, 20);
    let nmall = be16_at(mdb, 18);
    let alblst = be16_at(mdb, 28);
    let free = be16_at(mdb, 34);
    let part_size = u64::from(nmall) * u64::from(alblsiz) + u64::from(alblst) * 512 + 0x400;
    let ok = sig == 0x4244
        && alblsiz >= 512
        && (alblsiz.wrapping_sub(1) & alblsiz) == 0
        && nmall != 0
        && free <= nmall
        && part_size <= 2049u64 * 1024 * 1024 * 1024;
    (ok, part_size)
}
/// `set_HFS_info`: (blocksize, volumen nombre drVN@36 len-1).
pub fn hfs_info(mdb: &[u8]) -> (u32, Vec<u8>) {
    let blocksize = be32_at(mdb, 20);
    // drVN es Pascal string: [0]=longitud, [1..] nombre; name_size=min(27, drVN[0])
    let declared = mdb.get(36).copied().unwrap_or(0) as usize;
    let name_size = declared.min(27);
    let name = mdb
        .get(37..37 + name_size)
        .map(|s| s.to_vec())
        .unwrap_or_default();
    (blocksize, name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote95() {
        // CRC32 clasico: "123456789" con seed ~0 -> 0xCBF43926 (con xor final)
        let v = crc32(b"123456789", 0xFFFF_FFFF) ^ 0xFFFF_FFFF;
        assert_eq!(v, 0xCBF4_3926);
        assert_eq!(make_crc32_table()[1], 0x7707_3096);

        let mut m = vec![0u8; 162];
        m[0..2].copy_from_slice(&0x4244u16.to_be_bytes());
        m[18..20].copy_from_slice(&100u16.to_be_bytes());
        m[20..24].copy_from_slice(&4096u32.to_be_bytes());
        m[28..30].copy_from_slice(&1u16.to_be_bytes());
        assert!(test_hfs(&m).0);
    }
}
