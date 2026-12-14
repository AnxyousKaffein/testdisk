//! Puerto Rust de `fat1x.c`: predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// FAT1x_BOOT_SECTOR_SIZE.
pub const FAT1X_BOOT_SECTOR_SIZE: usize = 0x200;

/// Options segun test_FAT/expert (OK: DRCL o DRCIL; Bad: DRC).
pub fn options_for(test_ok: bool, expert: bool) -> &'static str {
    if test_ok {
        if expert {
            "DRCIL"
        } else {
            "DRCL"
        }
    } else {
        "DRC"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote133() {
        assert_eq!(FAT1X_BOOT_SECTOR_SIZE, 512);
        assert_eq!(options_for(true, false), "DRCL");
        assert_eq!(options_for(true, true), "DRCIL");
        assert_eq!(options_for(false, true), "DRC");
    }
}
