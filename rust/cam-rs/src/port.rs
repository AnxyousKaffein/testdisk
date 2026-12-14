//! Puerto Rust de `src/file_cam.c`, `src/file_cm.c` y
//! `src/file_binvox.c`: safe Rust; `lib.rs` exporta bajo los nombres
//! C `file_hint_{cam,cm,binvox}` y los `header_check_*` /
//! `register_header_check_*` correspondientes para verificacion
//! contra el C enlazado.
//!
//! El bridge de rust-anything dejo las tres unidades en C por
//! ownership (callback `header_check` con `file_recovery_t*`). Aqui
//! la logica pura es una tabla `FormatHint` (extension, descripcion,
//! max_filesize, firma+offset) y la decision `header_check` es
//! constante: `reset_file_recovery` + `extension` + return 1
//! (siempre acepta cuando la firma casa; el matching de la firma lo
//! hace el motor de `filegen.c` comparando `value/length/offset`).
//!
//! Quirks fieles:
//! - `max_filesize`: cam usa literal `10*1024*1024`; cm/binvox usan
//!   `PHOTOREC_MAX_FILE_SIZE` = `(1<<41)-1` en LP64 no-DJGPP.
//! - La firma binvox es el literal `"#binvox 1\ndim "` (14 bytes,
//!   con salto de linea embebido) pasada como `char*` + 14.
//! - `header_check_*` ignoran buffer/tamanos: siempre devuelven 1.

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;

/// Firma Casio QV (`src/file_cam.c:63`).
pub const CAM_HEADER: [u8; 4] = [0x07, 0x20, b'M', b'M'];
/// Firma Comic Life (`src/file_cm.c:63`).
pub const CM_HEADER: [u8; 8] = *b"fLmC0001";
/// Firma Binvox (`src/file_binvox.c:63`): literal con `\n` embebido.
pub const BINVOX_HEADER: &[u8] = b"#binvox 1\ndim ";

/// Tabla pura de un formato de estos tres (los campos de `file_hint_t`
/// mas la firma registrada).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormatHint {
    pub extension: &'static str,
    pub description: &'static str,
    pub max_filesize: u64,
    pub recover: i32,
    pub enable_by_default: u32,
    /// Offset de la firma dentro del bloque (siempre 0 en los tres).
    pub sig_offset: u32,
    pub signature: &'static [u8],
}

/// `file_hint_cam` (`src/file_cam.c:37`).
pub const HINT_CAM: FormatHint = FormatHint {
    extension: "cam",
    description: "Casio QV Digital Camera Image",
    max_filesize: 10 * 1024 * 1024,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &CAM_HEADER,
};

/// `file_hint_cm` (`src/file_cm.c:37`).
pub const HINT_CM: FormatHint = FormatHint {
    extension: "comicdoc",
    description: "Comic Life",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &CM_HEADER,
};

/// `file_hint_binvox` (`src/file_binvox.c:37`).
pub const HINT_BINVOX: FormatHint = FormatHint {
    extension: "binvox",
    description: "Binvox Voxel File",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: BINVOX_HEADER,
};

/// Decision de `header_check_*` de los tres: tras el reset, la
/// extension es la del formato y el retorno es siempre 1.
pub fn header_check_accepts() -> (bool, i32) {
    (true, 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hints_cam() {
        assert_eq!(HINT_CAM.extension, "cam");
        assert_eq!(HINT_CAM.description, "Casio QV Digital Camera Image");
        assert_eq!(HINT_CAM.max_filesize, 10 * 1024 * 1024);
        assert_eq!(HINT_CAM.recover, 1);
        assert_eq!(HINT_CAM.enable_by_default, 1);
        assert_eq!(HINT_CAM.signature, &[0x07, 0x20, b'M', b'M']);
        assert_eq!(HINT_CAM.sig_offset, 0);
    }

    #[test]
    fn hints_cm_binvox() {
        assert_eq!(HINT_CM.extension, "comicdoc");
        assert_eq!(HINT_CM.description, "Comic Life");
        assert_eq!(HINT_CM.max_filesize, PHOTOREC_MAX_FILE_SIZE);
        assert_eq!(HINT_CM.signature, b"fLmC0001");
        assert_eq!(HINT_BINVOX.extension, "binvox");
        assert_eq!(HINT_BINVOX.description, "Binvox Voxel File");
        assert_eq!(HINT_BINVOX.max_filesize, PHOTOREC_MAX_FILE_SIZE);
        assert_eq!(HINT_BINVOX.signature, b"#binvox 1\ndim ");
        assert_eq!(HINT_BINVOX.signature.len(), 14);
    }

    #[test]
    fn max_file_size_valor() {
        assert_eq!(PHOTOREC_MAX_FILE_SIZE, (1u64 << 41) - 1);
        assert_eq!(header_check_accepts(), (true, 1));
    }
}
