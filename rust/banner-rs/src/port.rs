//! Puerto Rust de `src/suspend_no.c`, `src/tbanner.c` y `src/pbanner.c`:
//! safe Rust; `lib.rs` exporta bajo los nombres C `suspend_memory`,
//! `resume_memory`, `aff_copy` y `aff_copy_short` para verificacion
//! contra el C enlazado.
//!
//! El bridge de rust-anything dejo las tres unidades en C por
//! ownership/tipos externos (`j_common_ptr` de libjpeg, `WINDOW*` de
//! ncurses). Aqui la logica se redisena a escalares:
//! - `suspend_no`: el memory manager no-libjpeg es un no-op
//!   (`suspend_memory` no hace nada, `resume_memory` devuelve -1 =
//!   "Can't resume"). Port directo en `lib.rs` (no hay estado).
//! - banners: el texto es puro (constantes + `VERSION`/`TESTDISKDATE`);
//!   la secuencia de llamadas ncurses es la misma del C y vive en
//!   `lib.rs` tras la feature `ncurses`, igual que `#ifdef HAVE_NCURSES`
//!   en C. Sin la feature, `aff_copy*` son no-op con la misma firma,
//!   como el C sin ncurses (donde las funciones ni existen; aqui un
//!   no-op con la firma correcta es lo verificable sin enlazar ncurses).
//!
//! Quirks fieles:
//! - El banner PhotoRec tiene `\n` tras la fecha en `aff_copy_short`;
//!   el de TestDisk NO. `aff_copy` reutiliza `aff_copy_short` y añade
//!   dos lineas fijas (autor y URL) antes del refresh.
//! - `wclear` + `keypad(TRUE)` + `wmove(0,0)` preceden al primer print.

#![forbid(unsafe_code)]

/// `VERSION` (`config.h:598` en este arbol).
pub const VERSION: &str = "7.3-WIP";
/// `TESTDISKDATE` (`config.h:588` en este arbol).
pub const TESTDISKDATE: &str = "August 2026";

/// Primera linea del banner corto de TestDisk (`src/tbanner.c:37`), sin `\n`.
pub fn testdisk_banner_short() -> String {
    format!("TestDisk {VERSION}, Data Recovery Utility, {TESTDISKDATE}")
}

/// Primera linea del banner corto de PhotoRec (`src/pbanner.c:37`), CON `\n`.
pub fn photorec_banner_short() -> String {
    format!("PhotoRec {VERSION}, Data Recovery Utility, {TESTDISKDATE}\n")
}

/// Lineas adicionales de `aff_copy` (ambos banners, identicas).
pub const BANNER_AUTHOR: &str = "Christophe GRENIER <grenier@cgsecurity.org>";
pub const BANNER_URL: &str = "https://www.cgsecurity.org";

/// Resultado de `resume_memory` en el manager no-libjpeg (`src/suspend_no.c:23`):
/// -1 = no se puede reanudar (el llamante aborta la sesion JPEG).
pub const RESUME_CANT: i32 = -1;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn banner_corto_testdisk_sin_salto() {
        assert_eq!(
            testdisk_banner_short(),
            "TestDisk 7.3-WIP, Data Recovery Utility, August 2026"
        );
        assert!(!testdisk_banner_short().ends_with('\n'));
    }

    #[test]
    fn banner_corto_photorec_con_salto() {
        assert_eq!(
            photorec_banner_short(),
            "PhotoRec 7.3-WIP, Data Recovery Utility, August 2026\n"
        );
        assert!(photorec_banner_short().ends_with('\n'));
    }

    #[test]
    fn lineas_extra() {
        assert_eq!(BANNER_AUTHOR, "Christophe GRENIER <grenier@cgsecurity.org>");
        assert_eq!(BANNER_URL, "https://www.cgsecurity.org");
        assert_eq!(RESUME_CANT, -1);
    }
}
