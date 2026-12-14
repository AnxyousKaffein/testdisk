//! Puerto Rust de `fat.c`: predicados puros; `lib.rs` frontera C.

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

/// `fat_sector_size` (le16@11) — replica pura para tests.
pub fn fat_sector_size(b: &[u8]) -> u32 {
    let hi = b.get(12).copied().unwrap_or(0) as u32;
    let lo = b.get(11).copied().unwrap_or(0) as u32;
    (hi << 8) | lo
}
/// `get_dir_entries` (le16@17).
pub fn get_dir_entries(b: &[u8]) -> u32 {
    u32::from(le16_at(b, 17))
}
/// `fat_sectors` (le16@19).
pub fn fat_sectors(b: &[u8]) -> u32 {
    u32::from(le16_at(b, 19))
}
/// `check_VFAT_volume_name` (`src/fat.c`).
pub fn check_vfat_volume_name(name: &[u8], max_size: usize) -> bool {
    let mut i = 0usize;
    while i < max_size && name.get(i).copied().unwrap_or(0) != 0 {
        let c = name[i];
        if c < 0x20 {
            return true;
        }
        if matches!(c, b'<' | b'>' | b':' | b'"' | b'/' | b'\\' | b'|' | b'?' | b'*') {
            return true;
        }
        i += 1;
    }
    false
}
/// Geometria calculada de `test_FAT`/`set_FAT_info`.
pub struct FatGeom {
    pub fat_length: u64,
    pub part_size: u64,
    pub start_fat1: u64,
    pub start_data: u64,
    pub no_of_cluster: u64,
    pub kind: i32, // 12/16/32 por umbrales 4085/65525
}
/// Calcula la geometria FAT desde el boot sector.
pub fn fat_geom(b: &[u8]) -> FatGeom {
    let sector_size = fat_sector_size(b);
    let fat_length16 = u64::from(le16_at(b, 22));
    let fat_length = if fat_length16 > 0 {
        fat_length16
    } else {
        u64::from(le32_at(b, 36))
    };
    let part_size = {
        let s16 = u64::from(fat_sectors(b));
        if s16 > 0 { s16 } else { u64::from(le32_at(b, 32)) }
    };
    let start_fat1 = u64::from(le16_at(b, 14));
    let fats = u64::from(b.get(16).copied().unwrap_or(0));
    let dir_bytes = u64::from(get_dir_entries(b)) * 32;
    let start_data = if sector_size == 0 {
        start_fat1 + fats * fat_length
    } else {
        start_fat1 + fats * fat_length + (dir_bytes + u64::from(sector_size) - 1) / u64::from(sector_size)
    };
    let spc = u64::from(b.get(13).copied().unwrap_or(0));
    let no_of_cluster = if spc == 0 || part_size < start_data {
        0
    } else {
        (part_size - start_data) / spc
    };
    let kind = if no_of_cluster < 4085 {
        12
    } else if no_of_cluster < 65525 {
        16
    } else {
        32
    };
    FatGeom {
        fat_length,
        part_size,
        start_fat1,
        start_data,
        no_of_cluster,
        kind,
    }
}
/// `fat_length_calc` por tipo (como en test_FAT).
pub fn fat_length_calc(b: &[u8], kind: i32, no_of_cluster: u64) -> u64 {
    let ss = u64::from(fat_sector_size(b));
    if ss == 0 {
        return 0;
    }
    match kind {
        12 => ((no_of_cluster + 2 + ss * 2 / 3 - 1) * 3 / 2) / ss,
        16 => ((no_of_cluster + 2 + ss / 2 - 1) * 2) / ss,
        _ => ((no_of_cluster + 2 + ss / 4 - 1) * 4) / ss,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote106() {
        let mut b = vec![0u8; 512];
        b[11..13].copy_from_slice(&512u16.to_le_bytes());
        b[13] = 8;
        b[14..16].copy_from_slice(&63u16.to_le_bytes());
        b[16] = 2;
        b[17..19].copy_from_slice(&512u16.to_le_bytes());
        b[19..21].copy_from_slice(&10000u16.to_le_bytes());
        b[22..24].copy_from_slice(&100u16.to_le_bytes());
        assert_eq!(fat_sector_size(&b), 512);
        let g = fat_geom(&b);
        assert_eq!(g.kind, 12);
        assert_eq!(g.start_data, 63 + 200 + 32);
        assert!(!check_vfat_volume_name(b"VOLUME", 11));
        assert!(check_vfat_volume_name(b"BA< D", 11));
    }
}
