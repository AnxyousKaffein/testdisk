//! Puerto Rust del bloque ntfsp/ntfs_utl: predicados puros;
//! `lib.rs` frontera C.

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

/// `ntfs_sector_size` (de ntfs.c, enlazado como externa en lib.rs;
/// aqui la replica pura para el calculo de cluster_size).
pub fn ntfs_sector_size_from_boot(boot: &[u8]) -> u32 {
    // bytes_per_sector le16@11; si es 0 -> 512 por defecto segun ntfs_sector_size
    let v = le16_at(boot, 11);
    if v == 0 { 512 } else { u32::from(v) }
}

/// `ntfs_remove_used_space`: (cluster_size, no_of_cluster recortado).
pub fn ntfs_cluster_params(boot: &[u8], part_size: u64) -> (u32, u64) {
    let spc = boot.get(13).copied().unwrap_or(0) as u32;
    let sector = ntfs_sector_size_from_boot(boot);
    let cluster_size = spc * sector;
    if cluster_size == 0 {
        return (0, 0);
    }
    let mut no = le64_at(boot, 40) / u64::from(spc);
    let maxn = part_size / u64::from(cluster_size);
    if no > maxn {
        no = maxn;
    }
    (cluster_size, no)
}

/// `utils_cluster_in_use`: caché por bloques de 512 bytes bitmap.
#[derive(Debug, Clone)]
pub struct BitmapCache {
    pub buffer: [u8; 512],
    pub bmplcn: i64,
}
impl BitmapCache {
    pub fn new() -> Self {
        Self {
            buffer: [0u8; 512],
            bmplcn: -(512i64) - 1,
        }
    }
    /// bit de lcn dentro del buffer cacheado (sin releer).
    pub fn bit(&self, lcn: i64) -> i32 {
        let byte = ((lcn >> 3) & 511) as usize;
        let bit = 1u8 << (lcn & 7);
        i32::from(self.buffer[byte] & bit)
    }
    /// bmplcn alineado para lcn.
    pub fn aligned(lcn: i64) -> i64 {
        lcn & !((512i64 << 3) - 1)
    }
    /// ¿lcn está en el rango cacheado?
    pub fn contains(&self, lcn: i64) -> bool {
        self.bmplcn >= 0
            && lcn >= self.bmplcn
            && lcn < self.bmplcn + (512i64 << 3)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote99() {
        let mut b = vec![0u8; 512];
        b[11..13].copy_from_slice(&512u16.to_le_bytes());
        b[13] = 8;
        b[40..48].copy_from_slice(&8000u64.to_le_bytes());
        assert_eq!(ntfs_cluster_params(&b, u64::MAX), (4096, 1000));
        assert_eq!(ntfs_sector_size_from_boot(&[0u8; 16]), 512);

        let mut c = BitmapCache::new();
        c.buffer[2] = 0x04;
        c.bmplcn = 0;
        assert_eq!(c.bit(18), 4);
        assert!(c.contains(18));
        assert!(!c.contains(5000));
        assert_eq!(BitmapCache::aligned(5000), 4096);
    }
}
