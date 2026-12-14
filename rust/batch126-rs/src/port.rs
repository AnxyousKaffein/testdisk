//! Puerto Rust de `exfat_dir.c`: predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// `is_EOC` exFAT.
pub fn is_eoc(cluster: u32) -> bool {
    cluster == 0xFFFF_FFFF
}

/// `EXFAT_MKMODE` (attr ya filtrado por NOT: se aplica en lib.rs igual
/// que en la C, donde el macro recibe el modo base sin IWGRP/IWOTH).
pub fn exfat_mkmode(attr: u16) -> u32 {
    let base = if attr & 0x01 != 0 { 0o444 | 0o111 } else { 0o777 };
    if attr & 0x10 != 0 {
        base | 0o040000
    } else {
        base | 0o100000
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote126() {
        assert!(is_eoc(0xFFFF_FFFF));
        assert!(!is_eoc(0xFFFFFFFE));
        assert_eq!(exfat_mkmode(0x20) & !0o022, 0o100755);
        assert_eq!(exfat_mkmode(0x10) & !0o022, 0o040755);
    }
}
