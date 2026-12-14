//! Puerto Rust de `src/file_indd.c`, `src/file_iso.c`,
//! `src/file_it.c` y `src/file_itu.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch29-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `indd`: firma DOCUMENT; check compara dos MasterPages (en 0 y
//!   en 4096) por fSequenceNumber, exige endian 1/2 y pages!=0;
//!   guarda adv por hint. file_check escanea objetos contiguos.
//! - `iso`: firma CD001 en 0x8000; SIEMPRE acepta si buffer>=0x8200
//!   (con o sin descriptor valido): con descriptor fija calc+Size,
//!   sin el solo min. Ambas ramas resetean.
//! - `it`: firma IMPM; check exige Reserved==0 (u32 en offset
//!   medido, packed 192B con MsgLgth/MsgOff le16 en el camino).
//! - `itu`: firma mhbd; check exige size le32@8>=0x68; calc=size.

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

fn le32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}
fn le64_at(b: &[u8], off: usize) -> Option<u64> {
    b.get(off..off + 8).map(|s| {
        u64::from_le_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]])
    })
}
fn le16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2)
        .map(|s| u16::from_le_bytes([s[0], s[1]]))
}
fn be32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4)
        .map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}
fn be16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2)
        .map(|s| u16::from_be_bytes([s[0], s[1]]))
}

/// `file_hint_indd` (`src/file_indd.c:40`).
pub const INDD_HEADER: [u8; 24] = [
    0x06, 0x06, 0xed, 0xf5, 0xd8, 0x1d, 0x46, 0xe5,
    0xbd, 0x31, 0xef, 0xe7, 0xfe, 0x74, 0xb7, 0x1d,
    0x44, 0x4f, 0x43, 0x55, 0x4d, 0x45, 0x4e, 0x54,
];
pub const HINT_INDD: FormatHint = FormatHint {
    extension: "indd",
    description: "InDesign File",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &INDD_HEADER,
};
/// GUID de objeto contiguo (`kINDDContigObjHeaderGUID`).
pub const INDD_CONTIG_GUID: [u8; 16] = [
    0xDE, 0x39, 0x39, 0x79, 0x51, 0x88, 0x4B, 0x6C,
    0x8E, 0x63, 0xEE, 0xF8, 0xAE, 0xE0, 0xDD, 0x38,
];
/// Offsets packed en InDesignMasterPage: endian@24, seq@264
/// (16+8+1+239), pages@280 (tras seq8+irr8).
pub const INDD_ENDIAN_OFF: usize = 24;
pub const INDD_SEQ_OFF: usize = 264;
pub const INDD_PAGES_OFF: usize = 280;
/// `sizeof(InDesignContigObjMarker)` = 16+4+4+4+4 = 32.
pub const INDD_MARKER_SIZE: usize = 32;

/// Pagina elegida por el check: la de mayor fSequenceNumber
/// (en empate gana la segunda, como el ternario del C).
/// Devuelve (calc = pages*4096) o None si rechaza.
pub fn indd_accept(buffer: &[u8]) -> Option<u64> {
    let seq = |off: usize| le64_at(buffer, off + INDD_SEQ_OFF).unwrap_or(0);
    let base = if seq(0) > seq(4096) { 0 } else { 4096 };
    let endian = buffer.get(base + INDD_ENDIAN_OFF).copied().unwrap_or(0);
    if endian != 1 && endian != 2 {
        return None;
    }
    let pages = le32_at(buffer, base + INDD_PAGES_OFF)?;
    if pages == 0 {
        return None;
    }
    Some(u64::from(pages) * 4096)
}

/// `file_hint_iso` (`src/file_iso.c:39`).
pub const ISO_HEADER: [u8; 6] = [0x01, b'C', b'D', b'0', b'0', b'1'];
pub const HINT_ISO: FormatHint = FormatHint {
    extension: "iso",
    description: "ISO",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0x8000,
    signature: &ISO_HEADER,
};
/// Descriptor primario en 0x8000: vol_space le32@80/be32@84,
/// logical_block u16le@128/u16be@130 (relativos al descriptor).
pub const ISO_DESC_OFF: usize = 0x8000;
pub const ISO_VOL_LE: usize = 80;
pub const ISO_VOL_BE: usize = 84;
pub const ISO_LBS_LE: usize = 128;
pub const ISO_LBS_BE: usize = 130;
/// Minimo exigido: 0x8000+512.
pub const ISO_MIN: u64 = 0x8000 + 512;

/// Resultado de `header_check_iso` puro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IsoAccept {
    Reject,
    WithCalc(u64),
    Plain,
}

/// Transliteracion de `header_check_iso` (`src/file_iso.c:54`):
/// exige buffer_size>=0x8200; con descriptor valido fija calc.
pub fn iso_accept(buffer: &[u8]) -> IsoAccept {
    if buffer.len() < 0x8000 + 512 {
        return IsoAccept::Reject;
    }
    let d = ISO_DESC_OFF;
    let vol_le = le32_at(buffer, d + ISO_VOL_LE).unwrap_or(0);
    let vol_be = be32_at(buffer, d + ISO_VOL_BE).unwrap_or(0);
    let lbs_le = le16_at(buffer, d + ISO_LBS_LE).unwrap_or(0);
    let lbs_be = be16_at(buffer, d + ISO_LBS_BE).unwrap_or(0);
    if vol_le == vol_be && lbs_le == lbs_be {
        let size = u64::from(vol_le) * u64::from(lbs_le);
        if size < ISO_MIN {
            return IsoAccept::Reject;
        }
        return IsoAccept::WithCalc(size);
    }
    IsoAccept::Plain
}

/// `file_hint_it` (`src/file_it.c:37`).
pub const HINT_IT: FormatHint = FormatHint {
    extension: "it",
    description: "Impulse Tracker",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"IMPM",
};
/// `sizeof(struct impulse_header)` packed = 190 y offset de
/// Reserved = 58 (medidos con offsetof; MsgOff esta en 56).
pub const IT_HEADER_SIZE: usize = 190;
pub const IT_RESERVED_OFF: usize = 58;

/// Aceptacion de `header_check_it`: `Reserved(u32@56)==0` (crudo).
pub fn it_accept(buffer: &[u8]) -> bool {
    le32_at(buffer, IT_RESERVED_OFF) == Some(0)
}

/// `file_hint_itunes` (`src/file_itu.c:37`).
pub const ITU_HEADER: [u8; 8] = [b'm', b'h', b'b', b'd', 0x68, 0x00, 0x00, 0x00];
pub const HINT_ITU: FormatHint = FormatHint {
    extension: "itu",
    description: "iTunes",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &ITU_HEADER,
};

/// Aceptacion de `header_check_itunes` (`src/file_itu.c:53`):
/// `size = buffer[8]+buffer[9]<<8+...` (le32@8) >= 0x68.
pub fn itu_accept(buffer: &[u8]) -> Option<u64> {
    let size = u64::from(le32_at(buffer, 8)?);
    if size < 0x68 {
        None
    } else {
        Some(size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put32le(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }
    fn put64le(b: &mut [u8], off: usize, v: u64) {
        b[off..off + 8].copy_from_slice(&v.to_le_bytes());
    }
    fn put32be(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_be_bytes());
    }
    fn put16le(b: &mut [u8], off: usize, v: u16) {
        b[off..off + 2].copy_from_slice(&v.to_le_bytes());
    }
    fn put16be(b: &mut [u8], off: usize, v: u16) {
        b[off..off + 2].copy_from_slice(&v.to_be_bytes());
    }

    #[test]
    fn hints_lote30() {
        assert_eq!(HINT_INDD.extension, "indd");
        assert_eq!(HINT_INDD.description, "InDesign File");
        assert_eq!(HINT_INDD.signature, &INDD_HEADER);
        assert_eq!(HINT_INDD.signature.len(), 24);
        assert_eq!(INDD_CONTIG_GUID.len(), 16);
        assert_eq!(INDD_MARKER_SIZE, 32);
        assert_eq!(HINT_ISO.extension, "iso");
        assert_eq!(HINT_ISO.description, "ISO");
        assert_eq!(HINT_ISO.sig_offset, 0x8000);
        assert_eq!(HINT_ISO.signature, &ISO_HEADER);
        assert_eq!(ISO_MIN, 0x8000 + 512);
        assert_eq!(HINT_IT.extension, "it");
        assert_eq!(HINT_IT.description, "Impulse Tracker");
        assert_eq!(HINT_IT.signature, b"IMPM");
        assert_eq!(IT_HEADER_SIZE, 190);
        assert_eq!(IT_RESERVED_OFF, 58);
        assert_eq!(HINT_ITU.extension, "itu");
        assert_eq!(HINT_ITU.description, "iTunes");
        assert_eq!(HINT_ITU.signature, &ITU_HEADER);
        for h in [HINT_INDD, HINT_ISO, HINT_IT, HINT_ITU] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    #[test]
    fn aceptaciones_lote30() {
        // indd: pagina 1 con seq mayor
        let mut b = vec![0u8; 8192];
        b[4096 + INDD_ENDIAN_OFF] = 1;
        put64le(&mut b, 4096 + INDD_SEQ_OFF, 10);
        put64le(&mut b, INDD_SEQ_OFF, 5);
        put32le(&mut b, 4096 + INDD_PAGES_OFF, 3);
        assert_eq!(indd_accept(&b), Some(3 * 4096));
        b[4096 + INDD_ENDIAN_OFF] = 9;
        assert_eq!(indd_accept(&b), None);
        b[4096 + INDD_ENDIAN_OFF] = 1;
        put32le(&mut b, 4096 + INDD_PAGES_OFF, 0);
        assert_eq!(indd_accept(&b), None);

        // iso: descriptor valido e invalido
        let mut iso = vec![0u8; 0x8200];
        iso[0x8000] = 1;
        iso[0x8001..0x8006].copy_from_slice(b"CD001");
        put32le(&mut iso, 0x8000 + ISO_VOL_LE, 100);
        put32be(&mut iso, 0x8000 + ISO_VOL_BE, 100);
        put16le(&mut iso, 0x8000 + ISO_LBS_LE, 2048);
        put16be(&mut iso, 0x8000 + ISO_LBS_BE, 2048);
        assert_eq!(iso_accept(&iso), IsoAccept::WithCalc(100 * 2048));
        put32be(&mut iso, 0x8000 + ISO_VOL_BE, 99);
        assert_eq!(iso_accept(&iso), IsoAccept::Plain);
        assert_eq!(iso_accept(&[0u8; 100]), IsoAccept::Reject);

        // it
        let mut t = vec![0u8; 192];
        t[0..4].copy_from_slice(b"IMPM");
        assert!(it_accept(&t));
        t[IT_RESERVED_OFF] = 1;
        assert!(!it_accept(&t));

        // itu
        let mut u = [0u8; 12];
        u[0..4].copy_from_slice(b"mhbd");
        put32le(&mut u, 8, 0x100);
        assert_eq!(itu_accept(&u), Some(0x100));
        put32le(&mut u, 8, 0x67);
        assert_eq!(itu_accept(&u), None);
    }
}
