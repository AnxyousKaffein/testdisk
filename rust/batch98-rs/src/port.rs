//! Puerto Rust del bloque geometry/fatp/partauto/io_redir:
//! predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

fn le32_at(b: &[u8], off: usize) -> u32 {
    b.get(off..off + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
        .unwrap_or(0)
}
fn le16_at(b: &[u8], off: usize) -> u16 {
    b.get(off..off + 2)
        .map(|s| u16::from_le_bytes([s[0], s[1]]))
        .unwrap_or(0)
}

/// `set_cylinders_from_size_up` (`src/geometry.c`).
pub fn cylinders_from_size_up(disk_size: u64, sector_size: u64, heads: u32, sph: u32) -> u64 {
    if sector_size == 0 || heads == 0 || sph == 0 {
        return 0;
    }
    let prod = u64::from(sph) * u64::from(heads);
    (disk_size / sector_size + prod - 1) / prod
}

/// `change_sector_size` (`src/geometry.c`): tamanos aceptados.
pub fn sector_size_ok(sector_size: u32) -> bool {
    matches!(sector_size, 1 | 256 | 512 | 1024 | 1536 | 2048 | 4096 | 8192)
}

/// Parametros de `fat_remove_used_space` desde el boot sector FAT.
pub struct FatParams {
    pub sector_size: u32,
    pub fat_length: u64,
    pub part_size_sectors: u64,
    pub start_fat1: u64,
    pub start_data: u64,
    pub no_of_cluster: u64,
    pub sectors_per_cluster: u32,
    pub dir_entries_bytes: u64,
}
/// `fat_sector_size`/`fat_sectors`/`get_dir_entries` + calculos de fatp.c.
pub fn fat_params(h: &[u8]) -> Option<FatParams> {
    let sector_size = u32::from(le16_at(h, 11));
    if sector_size == 0 {
        return None;
    }
    let fat_length16 = u64::from(le16_at(h, 22));
    let fat_length = if fat_length16 > 0 {
        fat_length16
    } else {
        u64::from(le32_at(h, 36))
    };
    let sectors16 = u64::from(le16_at(h, 19));
    let part_size = if sectors16 > 0 {
        sectors16
    } else {
        u64::from(le32_at(h, 32))
    };
    let start_fat1 = u64::from(le16_at(h, 14));
    let fats = u64::from(h.get(16).copied().unwrap_or(0));
    let dir_entries = u64::from(le16_at(h, 17));
    let dir_bytes = dir_entries * 32;
    let start_data = start_fat1 + fats * fat_length + (dir_bytes + u64::from(sector_size) - 1) / u64::from(sector_size);
    let spc = u32::from(h.get(13).copied().unwrap_or(0));
    let no_of_cluster = if spc == 0 {
        0
    } else if part_size >= start_data {
        (part_size - start_data) / u64::from(spc)
    } else {
        0
    };
    Some(FatParams {
        sector_size,
        fat_length,
        part_size_sectors: part_size,
        start_fat1,
        start_data,
        no_of_cluster,
        sectors_per_cluster: spc,
        dir_entries_bytes: dir_bytes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote98() {
        assert_eq!(cylinders_from_size_up(16 * 63 * 512 * 100, 512, 16, 63), 100);
        assert!(sector_size_ok(512));
        assert!(!sector_size_ok(513));

        let mut h = vec![0u8; 512];
        h[11..13].copy_from_slice(&512u16.to_le_bytes());
        h[13] = 8;
        h[14..16].copy_from_slice(&63u16.to_le_bytes());
        h[16] = 2;
        h[17..19].copy_from_slice(&512u16.to_le_bytes());
        h[22..24].copy_from_slice(&100u16.to_le_bytes());
        h[19..21].copy_from_slice(&10000u16.to_le_bytes());
        let p = fat_params(&h).unwrap();
        assert_eq!(p.sector_size, 512);
        assert_eq!(p.fat_length, 100);
        assert_eq!(p.start_data, 63 + 2 * 100 + 32);
        assert_eq!(p.no_of_cluster, (10000 - p.start_data) / 8);
    }
}
