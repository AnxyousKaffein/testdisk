//! Puerto Rust de `intrfn.c` (build sin ncurses):
//! predicados puros; `lib.rs` frontera C.
//!
//! Sin HAVE_NCURSES solo compilan `td_curses_version`
//! (devuelve "None") y `display_message` (log_info);
//! todo el resto de la UI queda bajo `#if defined(HAVE_NCURSES)`.

#![forbid(unsafe_code)]

/// Version devuelta por `td_curses_version` sin ncurses.
pub const TD_CURSES_VERSION_NONE: &std::ffi::CStr = c"None";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote146() {
        assert_eq!(TD_CURSES_VERSION_NONE.to_str().unwrap(), "None");
    }
}
