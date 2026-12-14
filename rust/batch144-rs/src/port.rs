//! Puerto Rust de `askloc.c` (build sin ncurses):
//! predicados puros; `lib.rs` frontera C.
//!
//! Sin HAVE_NCURSES solo compilan `td_getcwd` y
//! `get_default_location`; todo el explorador
//! interactivo queda bajo `#ifdef HAVE_NCURSES`.

#![forbid(unsafe_code)]

/// Bytes que `td_getcwd` escribe al fallar `getcwd`
/// en la rama HAVE_GETCWD: "/" + NUL.
pub const FALLBACK_ROOT: &[u8] = b"/\0";

/// `ask_location` no existe en este build.
pub fn ask_location_compiled() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote144() {
        assert_eq!(FALLBACK_ROOT, b"/\0");
        assert!(!ask_location_compiled());
    }
}
