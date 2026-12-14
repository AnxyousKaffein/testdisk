//! Puerto Rust de `tntfs.c`/`thfs.c` (build sin
//! ncurses): predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// NTFS_BOOT_SECTOR_SIZE.
pub const NTFS_BOOT_SECTOR_SIZE: usize = 0x200;
/// HFSP_BOOT_SECTOR_SIZE.
pub const HFSP_BOOT_SECTOR_SIZE: usize = 512;

/// Opciones NTFS segun opt_O/opt_B/identical/expert
/// (sin la rama ncurses de menu).
pub fn ntfs_options(opt_o: bool, opt_b: bool, identical: bool, expert: bool) -> &'static str {
    if opt_o && opt_b {
        if identical {
            "DRML"
        } else {
            "DOBRL"
        }
    } else if opt_b {
        if expert {
            "DBRML"
        } else {
            "DBRL"
        }
    } else if opt_o {
        "DORL"
    } else {
        "DR"
    }
}

/// Opciones HFS segun opt_O/opt_B (sin ncurses).
pub fn hfs_options(opt_o: bool, opt_b: bool) -> &'static str {
    if opt_o && opt_b {
        "DOB"
    } else if opt_b {
        "DB"
    } else if opt_o {
        "DO"
    } else {
        "D"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote143() {
        assert_eq!(NTFS_BOOT_SECTOR_SIZE, 512);
        assert_eq!(HFSP_BOOT_SECTOR_SIZE, 512);
        assert_eq!(ntfs_options(true, true, false, false), "DOBRL");
        assert_eq!(ntfs_options(true, true, true, false), "DRML");
        assert_eq!(ntfs_options(false, true, false, true), "DBRML");
        assert_eq!(ntfs_options(false, true, false, false), "DBRL");
        assert_eq!(ntfs_options(true, false, false, false), "DORL");
        assert_eq!(ntfs_options(false, false, false, false), "DR");
        assert_eq!(hfs_options(true, true), "DOB");
        assert_eq!(hfs_options(false, false), "D");
    }
}
