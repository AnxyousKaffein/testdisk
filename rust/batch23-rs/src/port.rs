//! Puerto Rust de `src/file_fos.c`, `src/file_found.c`,
//! `src/file_freeway.c` y `src/file_fwd.c`: safe Rust; `lib.rs`
//! exporta bajo los nombres C las hints y `file_found` equivalentes
//! para verificacion contra el C enlazado (mismo patron que
//! `batch22-rs`).
//!
//! Quirks (fieles al C):
//! - `fos`: firma FO4_SAVEGAME (11B); min=0x10, sin chequeo.
//! - `found`: NO es un hint: divide el espacio de busqueda actual
//!   en dos cuando `offset` cae dentro; asigna file_stat y data=1.
//!   Sin espacio (NULL) devuelve NULL; fuera de rango, intacto.
//! - `freeway`: firma en offset 0x10 (16B); sin chequeo.
//! - `fwd`: firma FRWD0120 (8B); sin chequeo.

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;

/// Tabla pura de un formato (campos de `file_hint_t` + firma registrada).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormatHint {
    pub extension: &'static str,
    pub description: &'static str,
    pub max_filesize: u64,
    pub recover: i32,
    pub enable_by_default: u32,
    pub sig_offset: u32,
    pub signature: &'static [u8],
}

/// Decision pura de `file_found` (`src/file_found.c:46`) sin tocar
/// la lista: que caso aplica para (start, end, offset).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FoundCase {
    /// `current_search_space == NULL`: devuelve NULL sin tocar.
    Null,
    /// `start == offset`: asigna file_stat/data=1 en el actual.
    AtStart,
    /// `start < offset <= end`: parte en dos (nuevo nodo tras el actual).
    Split,
    /// Fuera de rango: devuelve el actual intacto.
    Outside,
}

/// Clasifica la llamada a `file_found` (la frontera hace la mutacion).
pub fn file_found_case(start: Option<u64>, end: u64, offset: u64) -> FoundCase {
    let Some(start) = start else {
        return FoundCase::Null;
    };
    if start == offset {
        FoundCase::AtStart
    } else if start < offset && offset <= end {
        FoundCase::Split
    } else {
        FoundCase::Outside
    }
}

/// `file_hint_fos` (`src/file_fos.c:37`).
pub const HINT_FOS: FormatHint = FormatHint {
    extension: "fos",
    description: "Fallout 4 Savegame",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"FO4_SAVEGAME", // el registro C pasa longitud 11 (ver lib.rs)
};
/// `min_filesize=0x10` de `header_check_fos`.
pub const FOS_MIN: u64 = 0x10;

/// `file_hint_freeway` (`src/file_freeway.c:37`).
pub const FREEWAY_HEADER: [u8; 16] = [
    0x13, b'F', b'r', b'e', b'e', b'w', b'a', b'y',
    b' ', b'5', b' ', b'P', b'r', b'o', b' ', b'5',
];
pub const HINT_FREEWAY: FormatHint = FormatHint {
    extension: "freeway",
    description: "Freeway 5 Pro",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0x10,
    signature: &FREEWAY_HEADER,
};

/// `file_hint_fwd` (`src/file_fwd.c:37`).
pub const HINT_FWD: FormatHint = FormatHint {
    extension: "fwd",
    description: "FRWD Sports Computer",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"FRWD0120",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hints_lote23() {
        assert_eq!(HINT_FOS.extension, "fos");
        assert_eq!(HINT_FOS.description, "Fallout 4 Savegame");
        assert_eq!(HINT_FOS.signature, b"FO4_SAVEGAME");
        assert_eq!(HINT_FOS.signature.len(), 12); // el registro C pasa 11 (ver lib.rs)
        assert_eq!(FOS_MIN, 0x10);
        assert_eq!(HINT_FREEWAY.extension, "freeway");
        assert_eq!(HINT_FREEWAY.description, "Freeway 5 Pro");
        assert_eq!(HINT_FREEWAY.sig_offset, 0x10);
        assert_eq!(HINT_FREEWAY.signature, &FREEWAY_HEADER);
        assert_eq!(HINT_FREEWAY.signature.len(), 16);
        assert_eq!(HINT_FWD.extension, "fwd");
        assert_eq!(HINT_FWD.description, "FRWD Sports Computer");
        assert_eq!(HINT_FWD.signature, b"FRWD0120");
        for h in [HINT_FOS, HINT_FREEWAY, HINT_FWD] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    #[test]
    fn found_casos() {
        assert_eq!(file_found_case(None, 100, 50), FoundCase::Null);
        assert_eq!(file_found_case(Some(50), 100, 50), FoundCase::AtStart);
        assert_eq!(file_found_case(Some(0), 100, 50), FoundCase::Split);
        assert_eq!(file_found_case(Some(0), 100, 100), FoundCase::Split); // offset==end parte
        assert_eq!(file_found_case(Some(0), 100, 101), FoundCase::Outside);
        assert_eq!(file_found_case(Some(50), 100, 0), FoundCase::Outside);
        assert_eq!(file_found_case(Some(0), 0, 0), FoundCase::AtStart);
    }
}
