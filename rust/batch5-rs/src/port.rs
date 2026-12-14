//! Puerto Rust de `src/file_cab.c`, `src/file_caf.c`,
//! `src/file_catdrawing.c` y `src/file_cdt.c`: safe Rust; `lib.rs`
//! exporta bajo los nombres C las hints con checks y el
//! `header_check_*` / `register_header_check_*` equivalentes para
//! verificacion contra el C enlazado (mismo patron que `batch4-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `cab`: firma `"MSCF"`; el check exige `cab_version==0x0103` y
//!   `filesize >= sizeof(cab_header)=36`; fija
//!   `calculated_file_size=filesize`, `data_check=&data_check_size`,
//!   `file_check=&file_check_size` (compartidos de `filegen.c`).
//! - `caf`: firma de 12 bytes `caff\0\1\0\0desc`; el check lee el
//!   `chunk_size` BE en offset 8...20 con `>= PHOTOREC_MAX` rechazo;
//!   fija `min_filesize=20` y, si `blocksize>=12`, activa su propio
//!   `data_check_caf` (bucle de chunks) + `file_check_size` con
//!   `calculated_file_size=8`.
//! - `catdrawing`: firma `"V5_CFV2\0\0"` (9B) en 0, sin chequeo.
//! - `cdt`: firma `"CONCEPT"` en offset 12; la extension sale del
//!   primer byte del buffer (ee->cdl, ef->cdd, f0->cdt, otro->cdt).

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;
/// `sizeof(struct cab_header)` packed (`src/file_cab.c:47`).
pub const CAB_HEADER_SIZE: u64 = 36;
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

/// `file_hint_cab` (`src/file_cab.c:37`).
pub const HINT_CAB: FormatHint = FormatHint {
    extension: "cab",
    description: "Microsoft Cabinet archive",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"MSCF",
};

fn le16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2)
        .map(|s| u16::from_le_bytes([s[0], s[1]]))
}
fn le32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

/// Campos de `struct cab_header` packed que usa el check:
/// `filesize` en offset 8 (le32), `cab_version` en offset 24 (le16).
pub fn cab_filesize(buffer: &[u8]) -> Option<u32> {
    le32_at(buffer, 8)
}
pub fn cab_version(buffer: &[u8]) -> Option<u16> {
    le16_at(buffer, 24)
}

/// Aceptacion de `header_check_cab`: version 0x0103 y tamano >= 36.
/// Devuelve el `calculated_file_size` a fijar, o `None` (rechazo sin tocar).
pub fn cab_accept(buffer: &[u8]) -> Option<u64> {
    let version = cab_version(buffer)?;
    let size = cab_filesize(buffer)?;
    if version == 0x0103 && u64::from(size) >= CAB_HEADER_SIZE {
        Some(u64::from(size))
    } else {
        None
    }
}

/// `file_hint_caf` (`src/file_caf.c:37`).
pub const CAF_HEADER: [u8; 12] = [
    b'c', b'a', b'f', b'f', 0x00, 0x01, 0x00, 0x00, b'd', b'e', b's', b'c',
];
pub const HINT_CAF: FormatHint = FormatHint {
    extension: "caf",
    description: "Core Audio Format",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &CAF_HEADER,
};

/// `be64` del `chunk_size` en `buffer[12..20]` (chunk en offset 8:
/// type 4B + size 8B BE). `None` si faltan bytes (en C seria UB /
/// lectura fuera del buffer del motor, que garantiza buffer_size).
pub fn caf_chunk_size(buffer: &[u8]) -> Option<u64> {
    buffer
        .get(12..20)
        .map(|s| u64::from_be_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]]))
}

/// Aceptacion de `header_check_caf`: `chunk_size < PHOTOREC_MAX`.
pub fn caf_accept(buffer: &[u8]) -> Option<u64> {
    let size = caf_chunk_size(buffer)?;
    if size >= PHOTOREC_MAX_FILE_SIZE {
        None
    } else {
        Some(size)
    }
}

/// `min_filesize=8+12` que fija `header_check_caf`.
pub const CAF_MIN_FILESIZE: u64 = 20;
/// `calculated_file_size=8` inicial si `blocksize>=12`.
pub const CAF_CALC_INIT: u64 = 8;

/// `file_hint_catdrawing` (`src/file_catdrawing.c:37`).
pub const CATDRAWING_HEADER: [u8; 9] = [
    b'V', b'5', b'_', b'C', b'F', b'V', b'2', 0x00, 0x00,
];
pub const HINT_CATDRAWING: FormatHint = FormatHint {
    extension: "catdrawing",
    description: "CATIA",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &CATDRAWING_HEADER,
};

/// `file_hint_cdt` (`src/file_cdt.c:37`): firma en offset 12.
pub const HINT_CDT: FormatHint = FormatHint {
    extension: "cdt",
    description: "cdl/cdt/cdd Concept Draw",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 12,
    signature: b"CONCEPT",
};

/// Extension segun `buffer[0]` (`src/file_cdt.c:52`): ee->cdl,
/// ef->cdd, f0->cdt, cualquier otro->cdt (el del hint).
pub fn cdt_extension(first: u8) -> &'static str {
    match first {
        0xee => "cdl",
        0xef => "cdd",
        0xf0 => "cdt",
        _ => "cdt",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cab_buf(version: u16, size: u32) -> [u8; 36] {
        let mut b = [0u8; 36];
        b[8..12].copy_from_slice(&size.to_le_bytes());
        b[24..26].copy_from_slice(&version.to_le_bytes());
        b
    }

    #[test]
    fn hints_lote5() {
        assert_eq!(HINT_CAB.extension, "cab");
        assert_eq!(HINT_CAB.description, "Microsoft Cabinet archive");
        assert_eq!(HINT_CAB.signature, b"MSCF");
        assert_eq!(HINT_CAF.extension, "caf");
        assert_eq!(HINT_CAF.description, "Core Audio Format");
        assert_eq!(HINT_CAF.signature, &CAF_HEADER);
        assert_eq!(CAF_HEADER.len(), 12);
        assert_eq!(HINT_CATDRAWING.extension, "catdrawing");
        assert_eq!(HINT_CATDRAWING.description, "CATIA");
        assert_eq!(HINT_CATDRAWING.signature, &CATDRAWING_HEADER);
        assert_eq!(HINT_CDT.extension, "cdt");
        assert_eq!(HINT_CDT.description, "cdl/cdt/cdd Concept Draw");
        assert_eq!(HINT_CDT.signature, b"CONCEPT");
        assert_eq!(HINT_CDT.sig_offset, 12);
        for h in [HINT_CAB, HINT_CAF, HINT_CATDRAWING, HINT_CDT] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
        assert_eq!(CAB_HEADER_SIZE, 36);
    }

    #[test]
    fn cab_acepta() {
        assert_eq!(cab_accept(&cab_buf(0x0103, 36)), Some(36));
        assert_eq!(cab_accept(&cab_buf(0x0103, 1000)), Some(1000));
        assert_eq!(cab_accept(&cab_buf(0x0103, 35)), None);
        assert_eq!(cab_accept(&cab_buf(0x0102, 1000)), None);
        assert_eq!(cab_accept(&cab_buf(0x0000, 0)), None);
        assert_eq!(cab_accept(&[0u8; 10]), None);
        assert_eq!(cab_filesize(&cab_buf(0x0103, 777)), Some(777));
        assert_eq!(cab_version(&cab_buf(0x0103, 777)), Some(0x0103));
    }

    #[test]
    fn caf_acepta() {
        let mut b = [0u8; 20];
        b[12..20].copy_from_slice(&100u64.to_be_bytes());
        assert_eq!(caf_chunk_size(&b), Some(100));
        assert_eq!(caf_accept(&b), Some(100));
        b[12..20].copy_from_slice(&PHOTOREC_MAX_FILE_SIZE.to_be_bytes());
        assert_eq!(caf_accept(&b), None);
        b[12..20].copy_from_slice(&(PHOTOREC_MAX_FILE_SIZE - 1).to_be_bytes());
        assert_eq!(caf_accept(&b), Some(PHOTOREC_MAX_FILE_SIZE - 1));
        assert_eq!(caf_accept(&[0u8; 12]), None);
        assert_eq!(CAF_MIN_FILESIZE, 20);
        assert_eq!(CAF_CALC_INIT, 8);
    }

    #[test]
    fn cdt_extensiones() {
        assert_eq!(cdt_extension(0xee), "cdl");
        assert_eq!(cdt_extension(0xef), "cdd");
        assert_eq!(cdt_extension(0xf0), "cdt");
        assert_eq!(cdt_extension(0x00), "cdt");
        assert_eq!(cdt_extension(0xed), "cdt");
    }
}
