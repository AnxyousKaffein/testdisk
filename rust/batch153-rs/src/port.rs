//! Puerto Rust de `fat_adv.c` (build sin ncurses):
//! predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// DEFAULT_SECTOR_SIZE.
pub const DEFAULT_SECTOR_SIZE: usize = 512;
/// UP_UNK.
pub const UP_UNK: i32 = 0;
/// UP_FAT12.
pub const UP_FAT12: i32 = 10;
/// UP_FAT16.
pub const UP_FAT16: i32 = 11;
/// UP_FAT32.
pub const UP_FAT32: i32 = 12;
/// FAT12_EOC.
pub const FAT12_EOC: u16 = 0x0FF8;
/// FAT16_EOC.
pub const FAT16_EOC: u16 = 0xFFF8;
/// FAT32_EOC.
pub const FAT32_EOC: u32 = 0x0FFF_FFF8;
/// ATTR_EXT.
pub const ATTR_EXT: u8 = 0x0F;
/// ATTR_EXT_MASK.
pub const ATTR_EXT_MASK: u8 = 0x3F;
/// ATTR_VOLUME.
pub const ATTR_VOLUME: u8 = 0x08;
/// ATTR_DIR.
pub const ATTR_DIR: u8 = 0x10;
/// DELETED_FLAG.
pub const DELETED_FLAG: u8 = 0xE5;
/// FAT_NAME1.
pub const FAT_NAME1: usize = 54;
/// FAT_NAME2.
pub const FAT_NAME2: usize = 82;
/// FAT32_PART_NAME.
pub const FAT32_PART_NAME: usize = 71;
/// FAT1X_PART_NAME.
pub const FAT1X_PART_NAME: usize = 43;
/// FILE_STATUS_DELETED.
pub const FILE_STATUS_DELETED: u32 = 1;
/// FLAG_LIST_MASK12.
pub const FLAG_LIST_MASK12: u32 = 2;
/// FLAG_LIST_MASK16.
pub const FLAG_LIST_MASK16: u32 = 4;

/// `check_FAT_dir_entry` puro (0 libre, 1 usado, 2 invalido).
pub fn check_fat_dir_entry(entry: &[u8], entry_nr: u32) -> i32 {
    if (entry[0xB] & ATTR_EXT_MASK) == ATTR_EXT {
        return 1;
    }
    if entry[0] == 0 {
        for &b in &entry[..0x20] {
            if b != 0 {
                return 2;
            }
        }
        return 0;
    }
    if entry[0] == 0x20 {
        return 2;
    }
    if entry[0] == 0xE5 {
        return 1;
    }
    if entry_nr < 10 && (entry[0xB] & ATTR_VOLUME) == ATTR_VOLUME {
        return 1;
    }
    for &car in &entry[..11] {
        if (0x06..=0x1F).contains(&car) || (0x3A..=0x3F).contains(&car) || car.is_ascii_lowercase() {
            return 2;
        }
        match car {
            0x01 | 0x02 | 0x03 | 0x04 | b'"' | b'*' | b'+' | b',' | b'.' | b'/' | b'[' | b'\\'
            | b']' | b'|' => return 2,
            _ => {}
        }
    }
    1
}

/// `up2power_aux`/`up2power` puros.
pub fn up2power(number: u32) -> u32 {
    if number == 0 {
        return 1;
    }
    fn aux(mut n: u32) -> u32 {
        let mut r = 0u32;
        while n != 0 {
            r += 1;
            n /= 2;
        }
        r
    }
    1u32 << aux(number - 1)
}

/// `calcul_sectors_per_cluster` puro (0 si denominador invalido).
pub fn calcul_sectors_per_cluster(upart: i32, data_size: u64, fat_length: u32, sector_size: u32) -> i32 {
    if fat_length == 0 {
        return 0;
    }
    let fl = fat_length as u64;
    let ss = sector_size as u64;
    let denom: u64 = match upart {
        UP_FAT12 => (fl * ss * 2) / 3 - 1,
        UP_FAT16 => fl * ss / 2 - 1,
        UP_FAT32 => fl * ss / 4 - 1,
        _ => return 0,
    };
    if denom == 0 {
        return 0;
    }
    up2power((data_size / denom) as u32) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote153() {
        let mut e = [0u8; 32];
        assert_eq!(check_fat_dir_entry(&e, 0), 0);
        e[0] = 0xE5;
        assert_eq!(check_fat_dir_entry(&e, 0), 1);
        let mut f = [b'A'; 32];
        assert_eq!(check_fat_dir_entry(&f, 0), 1);
        f[0] = b'a';
        assert_eq!(check_fat_dir_entry(&f, 0), 2);
        let mut g = [0u8; 32];
        g[0xB] = ATTR_EXT;
        assert_eq!(check_fat_dir_entry(&g, 5), 1);
        assert_eq!(up2power(0), 1);
        assert_eq!(up2power(1), 1);
        assert_eq!(up2power(8), 8);
        assert_eq!(calcul_sectors_per_cluster(UP_FAT32, 100000, 100, 512), 8);
    }
}
