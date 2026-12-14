//! Puerto Rust de `src/file_dwg.c`, `src/file_dxf.c`,
//! `src/file_e01.c` y `src/file_ess.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch14-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `dwg`: NUEVE firmas AC1012..AC1027 (11B); sin chequeo.
//!   `max_filesize=20MiB` literal.
//! - `dxf`: CUATRO firmas (dxf/dxflib, unix/DOS); check fija
//!   `file_check_dxf` (footer `\nEOF`+0 + `file_allow_nl`) y
//!   `data_check_dxf` si blocksize>=3 (busca `\nEOF`).
//! - `e01`: extension DINAMICA en un buffer estatico `ext[10]`:
//!   segmento>2099 -> "E01_%05u"; si no "E"+'0'+(seg/100) y dos
//!   digitos. `file_check_e01` busca primero `next`(60) y solo si
//!   file_size==0 busca `done`(60) restaurando el tamano.
//! - `ess`: firma TESV_SAVEGAME (13B), sin chequeo.

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;
/// `DC_CONTINUE=1`, `DC_STOP=2` (`src/filegen.h:45`).
pub const DC_CONTINUE: i32 = 1;
pub const DC_STOP: i32 = 2;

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

/// `file_hint_dwg` (`src/file_dwg.c:37`): max literal 20 MiB.
pub const DWG_MAX: u64 = 20 * 1024 * 1024;
pub const HINT_DWG: FormatHint = FormatHint {
    extension: "dwg",
    description: "AutoCAD",
    max_filesize: DWG_MAX,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"AC1012\0\0\0\0\0", // primera de 9 (ver lib.rs)
};
/// Las 9 firmas DWG (`src/file_dwg.c:62`): AC10 + version + 5 ceros.
pub const DWG_SIGS: [[u8; 11]; 9] = [
    *b"AC1012\0\0\0\0\0",
    *b"AC1013\0\0\0\0\0",
    *b"AC1014\0\0\0\0\0",
    *b"AC1015\0\0\0\0\0",
    *b"AC1018\0\0\0\0\0",
    *b"AC1021\0\0\0\0\0",
    *b"AC1023\0\0\0\0\0",
    *b"AC1024\0\0\0\0\0",
    *b"AC1027\0\0\0\0\0",
];

/// `file_hint_dxf` (`src/file_dxf.c:38`).
pub const HINT_DXF: FormatHint = FormatHint {
    extension: "dxf",
    description: "Drawing Interchange File",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"  0\nSECTION", // primera de 4 (ver lib.rs)
};
/// Las 4 firmas DXF (`src/file_dxf.c:111`).
pub const DXF_SIGS: [&[u8]; 4] = [
    b"  0\nSECTION",
    b"  0\r\nSECTION",
    b"999\ndxflib",
    b"999\r\ndxflib",
];
/// Footer de `file_check_dxf`: `\nEOF` (4B) con 0 extra.
pub const DXF_FOOTER: &[u8] = b"\nEOF";

/// `file_hint_e01` (`src/file_e01.c:40`).
pub const E01_HEADER: [u8; 9] = [b'E', b'V', b'F', 0x09, 0x0d, 0x0a, 0xff, 0x00, 0x01];
pub const HINT_E01: FormatHint = FormatHint {
    extension: "e01",
    description: "Encase",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &E01_HEADER,
};
/// Firmas `done`/`next` de `file_check_e01` ("done"+12 ceros).
pub const E01_DONE: [u8; 16] = [
    b'd', b'o', b'n', b'e', 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
pub const E01_NEXT: [u8; 16] = [
    b'n', b'e', b'x', b't', 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
/// Extra de ambos footers E01.
pub const E01_FOOTER_EXTRA: u32 = 60;
/// Umbral del segmento largo: `('Z'-'E')*100+99 = 21*100+99 = 2199`.
pub const E01_LONG_THRESHOLD: u16 = (b'Z' - b'E') as u16 * 100 + 99;

/// Extension dinamica de `header_check_e01` (`src/file_e01.c:109`):
/// segmento > 2099 -> `E01_%05u`; si no `E{seg/100 as digit}{seg%100:02}`.
pub fn e01_extension(fields_segment: u16) -> String {
    if fields_segment > E01_LONG_THRESHOLD {
        format!("E01_{fields_segment:05}")
    } else {
        // `E` + ('0' + seg/100) + dos digitos del resto: 3 chars total.
        let hund = fields_segment / 100;
        let rest = fields_segment % 100;
        format!("{}{:02}", (b'E' + hund as u8) as char, rest)
    }
}

fn le16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2)
        .map(|s| u16::from_le_bytes([s[0], s[1]]))
}

/// `fields_segment` le16 en offset 9 del header packed (8+1).
pub fn e01_segment(buffer: &[u8]) -> Option<u16> {
    le16_at(buffer, 9)
}

/// `file_hint_ess` (`src/file_ess.c:37`).
pub const HINT_ESS: FormatHint = FormatHint {
    extension: "ess",
    description: "Skyrim Savegame",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"TESV_SAVEGAME",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hints_lote15() {
        assert_eq!(HINT_DWG.extension, "dwg");
        assert_eq!(HINT_DWG.description, "AutoCAD");
        assert_eq!(HINT_DWG.max_filesize, 20 * 1024 * 1024);
        assert_eq!(DWG_SIGS.len(), 9);
        assert_eq!(&DWG_SIGS[0], b"AC1012\0\0\0\0\0");
        assert_eq!(&DWG_SIGS[8], b"AC1027\0\0\0\0\0");
        assert!(DWG_SIGS.iter().all(|s| s.len() == 11 && s[6..] == [0; 5]));
        assert_eq!(HINT_DXF.extension, "dxf");
        assert_eq!(HINT_DXF.description, "Drawing Interchange File");
        assert_eq!(DXF_SIGS.len(), 4);
        assert_eq!(DXF_SIGS[0], b"  0\nSECTION");
        assert_eq!(DXF_SIGS[1], b"  0\r\nSECTION");
        assert_eq!(DXF_SIGS[2], b"999\ndxflib");
        assert_eq!(DXF_SIGS[3], b"999\r\ndxflib");
        assert_eq!(DXF_FOOTER, b"\nEOF");
        assert_eq!(HINT_E01.extension, "e01");
        assert_eq!(HINT_E01.description, "Encase");
        assert_eq!(HINT_E01.signature, &E01_HEADER);
        assert_eq!(E01_DONE.len(), 16);
        assert_eq!(E01_NEXT.len(), 16);
        assert_eq!(E01_FOOTER_EXTRA, 60);
        assert_eq!(E01_LONG_THRESHOLD, 2199);
        assert_eq!(HINT_ESS.extension, "ess");
        assert_eq!(HINT_ESS.description, "Skyrim Savegame");
        assert_eq!(HINT_ESS.signature, b"TESV_SAVEGAME");
        assert_eq!(HINT_ESS.signature.len(), 13);
        for h in [HINT_DWG, HINT_DXF, HINT_E01, HINT_ESS] {
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
        assert_eq!(HINT_DXF.max_filesize, PHOTOREC_MAX_FILE_SIZE);
        assert_eq!(HINT_E01.max_filesize, PHOTOREC_MAX_FILE_SIZE);
        assert_eq!(HINT_ESS.max_filesize, PHOTOREC_MAX_FILE_SIZE);
    }

    #[test]
    fn e01_extensiones() {
        assert_eq!(e01_extension(0), "E00");
        assert_eq!(e01_extension(1), "E01");
        assert_eq!(e01_extension(99), "E99");
        assert_eq!(e01_extension(100), "F00");
        assert_eq!(e01_extension(2099), "Y99");
        assert_eq!(e01_extension(2199), "Z99");
        assert_eq!(e01_extension(2200), "E01_02200");
        assert_eq!(e01_extension(65535), "E01_65535");
        let mut b = [0u8; 13];
        b[9..11].copy_from_slice(&42u16.to_le_bytes());
        assert_eq!(e01_segment(&b), Some(42));
        assert_eq!(e01_segment(&[0u8; 9]), None);
    }
}
