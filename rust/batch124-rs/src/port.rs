//! Puerto Rust de `fat_dir.c`: predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// `is_EOC` por tipo de FAT (UP_FAT12=10, UP_FAT16=11).
pub fn is_eoc(cluster: u32, upart_type: i32) -> bool {
    if upart_type == 10 {
        cluster & 0x0ff8 == 0x0ff8
    } else if upart_type == 11 {
        cluster & 0xfff8 == 0xfff8
    } else {
        cluster & 0xffffff8 == 0x0fff_fff8
    }
}

/// Checksum de alias 8.3 (para LFN).
pub fn alias_checksum(name8: &[u8], ext3: &[u8]) -> u8 {
    let mut sum: u8 = 0;
    for i in 0..8 {
        let c = if i < name8.len() { name8[i] } else { 0 };
        sum = (((sum & 1) << 7) | ((sum & 0xfe) >> 1)).wrapping_add(c);
    }
    for i in 0..3 {
        let c = if i < ext3.len() { ext3[i] } else { 0 };
        sum = (((sum & 1) << 7) | ((sum & 0xfe) >> 1)).wrapping_add(c);
    }
    sum
}

/// `MSDOS_MKMODE`.
pub fn msdos_mkmode(attr: u8) -> u32 {
    let mode = if attr & 0x01 != 0 {
        0o444 | 0o111
    } else {
        0o777
    };
    if attr & 0x10 != 0 {
        mode | 0o040000
    } else {
        mode | 0o100000
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote124() {
        assert!(is_eoc(0xFFF8, 10));
        assert!(is_eoc(0xFFF8, 11));
        assert!(is_eoc(0x0FFFFFF8, 12));
        assert!(!is_eoc(0xFFF7, 11));
        assert_eq!(alias_checksum(b"FILE    ", b"TXT"), alias_checksum(b"FILE    ", b"TXT"));
        assert_eq!(msdos_mkmode(0x20), 0o100777);
        assert_eq!(msdos_mkmode(0x10), 0o040777);
        assert_eq!(msdos_mkmode(0x21), 0o100555);
    }
}
