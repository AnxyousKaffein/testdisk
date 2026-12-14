//! Puerto Rust de `texfat.c` (build sin ncurses) y
//! `phnc.c` (vacio sin ncurses): predicados puros;
//! `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// Opciones de exFAT_boot_sector_rescan segun opt_O/opt_B
/// (sin la rama ncurses de pantalla).
pub fn options_for(opt_o: bool, opt_b: bool) -> &'static str {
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

/// `photorec_info`/`photorec_progressbar` no existen en
/// este build: `phnc.c` entero esta bajo HAVE_NCURSES.
pub fn phnc_compiled() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote142() {
        assert_eq!(options_for(true, true), "DOB");
        assert_eq!(options_for(true, false), "DO");
        assert_eq!(options_for(false, true), "DB");
        assert_eq!(options_for(false, false), "D");
        assert!(!phnc_compiled());
    }
}
