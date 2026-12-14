//! Puerto Rust de `fat32.c`: predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// UP_FAT32.
pub const UP_FAT32: i32 = 12;

/// Options segun opt_over/opt_B/opt_O (sin la rama ncurses de menu).
pub fn options_for(opt_over: bool, opt_b: bool, opt_o: bool) -> &'static str {
    if opt_over {
        if opt_b && opt_o {
            "DOBRL"
        } else if opt_b {
            "DBRL"
        } else {
            "DORL"
        }
    } else if opt_b {
        "DRCL"
    } else {
        "DR"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote134() {
        assert_eq!(options_for(true, true, true), "DOBRL");
        assert_eq!(options_for(true, true, false), "DBRL");
        assert_eq!(options_for(true, false, true), "DORL");
        assert_eq!(options_for(false, true, false), "DRCL");
        assert_eq!(options_for(false, false, false), "DR");
    }
}
