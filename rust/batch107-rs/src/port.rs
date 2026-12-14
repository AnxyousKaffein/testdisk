//! Puerto Rust de `fnctdsk.c`: predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// `C_H_S2LBA`.
pub fn c_h_s2lba(c: u32, h: u32, s: u32, heads: u32, sph: u32) -> u64 {
    (u64::from(c) * u64::from(heads) + u64::from(h)) * u64::from(sph) + u64::from(s) - 1
}
/// `CHS2offset` (C, H, S, heads, sph, sector_size).
pub fn chs2offset(c: u32, h: u32, s: u32, heads: u32, sph: u32, sector_size: u64) -> u64 {
    c_h_s2lba(c, h, s, heads, sph) * sector_size
}
/// `offset2sector`.
pub fn offset2sector(offset: u64, sector_size: u64, sph: u32) -> u32 {
    if sph == 0 || sector_size == 0 {
        return 0;
    }
    (((offset / sector_size) % u64::from(sph)) + 1) as u32
}
/// `offset2head`.
pub fn offset2head(offset: u64, sector_size: u64, sph: u32, heads: u32) -> u32 {
    if sph == 0 || heads == 0 || sector_size == 0 {
        return 0;
    }
    (((offset / sector_size) / u64::from(sph)) % u64::from(heads)) as u32
}
/// `offset2cylinder`.
pub fn offset2cylinder(offset: u64, sector_size: u64, sph: u32, heads: u32) -> u32 {
    if sph == 0 || heads == 0 || sector_size == 0 {
        return 0;
    }
    (((offset / sector_size) / u64::from(sph)) / u64::from(heads)) as u32
}
/// `offset2CHS`: (cylinder, head, sector).
pub fn offset2chs(offset: u64, sector_size: u64, sph: u32, heads: u32) -> (u32, u32, u32) {
    if sector_size == 0 || sph == 0 || heads == 0 {
        return (0, 0, 0);
    }
    let mut pos = offset / sector_size;
    let sector = ((pos % u64::from(sph)) + 1) as u32;
    pos /= u64::from(sph);
    let head = (pos % u64::from(heads)) as u32;
    let cyl = (pos / u64::from(heads)) as u32;
    (cyl, head, sector)
}
/// `size_to_unit` (`src/fnctdsk.c`).
pub fn size_to_unit(disk_size: u64) -> String {
    if disk_size < 10 * 1024 {
        format!("{} B", disk_size as u32)
    } else if disk_size < 10u64 * 1024 * 1024 {
        format!("{} KB / {} KiB", (disk_size / 1000) as u32, (disk_size / 1024) as u32)
    } else if disk_size < 10u64 * 1024 * 1024 * 1024 {
        format!(
            "{} MB / {} MiB",
            (disk_size / 1000 / 1000) as u32,
            (disk_size / 1024 / 1024) as u32
        )
    } else if disk_size < 10u64 * 1024 * 1024 * 1024 * 1024 {
        format!(
            "{} GB / {} GiB",
            (disk_size / 1000 / 1000 / 1000) as u32,
            (disk_size / 1024 / 1024 / 1024) as u32
        )
    } else {
        format!(
            "{} TB / {} TiB",
            (disk_size / 1000 / 1000 / 1000 / 1000) as u32,
            (disk_size / 1024 / 1024 / 1024 / 1024) as u32
        )
    }
}
/// Lista de cabezas candidatas de `get_geometry_from_list_part`.
pub const HEAD_LIST: [u32; 7] = [8, 16, 32, 64, 128, 240, 255];

/// Componente de puntuacion de `get_geometry_from_list_part_aux`
/// para una particion (inicio, fin, heads).
pub fn geom_score_part(start: (u32, u32, u32), end: (u32, u32, u32), heads: u32) -> u32 {
    let (_sc, sh, ss) = (start.0, start.1, start.2);
    let eh = end.1;
    if ss == 1 && sh <= 1 {
        let mut n = 1;
        if eh == heads.wrapping_sub(1) {
            n += 1;
        }
        n
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote107() {
        assert_eq!(c_h_s2lba(1, 2, 3, 16, 63), (1 * 16 + 2) * 63 + 2);
        assert_eq!(offset2sector(510, 512, 63), 1);
        assert_eq!(offset2chs(512 * (2 * 63 + 5), 512, 63, 16), (0, 2, 6));
        assert_eq!(size_to_unit(512), "512 B");
        assert_eq!(size_to_unit(10240), "10 KB / 10 KiB");
    }
}
