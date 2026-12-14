//! Puerto Rust de `ewf.c` (sin libewf) y `msdos.c`
//! (DJGPP-only): predicados puros; `lib.rs` frontera C.
//!
//! En este arbol, `HAVE_LIBEWF`/`HAVE_LIBEWF_H` estan
//! indefinidos en config.h: `ewf.c` compila solo el
//! stub `td_ewf_version()="none"` (rama `#else` final).
//! `msdos.c` entero esta bajo `#ifdef DJGPP`: en Linux
//! compila vacio (verificado con `nm`: sin simbolos).

#![forbid(unsafe_code)]

/// Version devuelta por `td_ewf_version` sin libewf.
pub const TD_EWF_VERSION_NONE: &std::ffi::CStr = c"none";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote138() {
        assert_eq!(TD_EWF_VERSION_NONE.to_str().unwrap(), "none");
    }
}
