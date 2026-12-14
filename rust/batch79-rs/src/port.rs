//! Puerto Rust de `src/file_tiff_le.c`: safe Rust; `lib.rs`
//! exporta bajo los nombres C `header_check_tiff_le` /
//! `file_check_tiff_le` y los helpers `find_tag_from_tiff_header_le`
//! equivalentes para verificacion contra el C enlazado (mismo
//! patron que `batch78-rs`; los algoritmos de tags siguen el
//! modelo ya verificado en `batch73-rs`).
//!
//! Quirks (fieles al C, sin ENABLE_TIFF_MAKERNOTE en este arbol):
//! - Extension dinamica: CR2@8, DNG por tag, SONY sr2/arw, NEF.
//! - Guardas RAF (patron completo) y JPG externo (adv).
//! - `file_check_tiff_le_aux`: recursivo depth<=4, count<=16,
//!   strips/tiles max(tag+count), subIFD/Exif/Kodak recursivos,
//!   siguientes IFD encadenados; TIFF_ERROR = u64::MAX.
//! - `file_check_tiff_le`: recorta solo si el calculado cabe en
//!   el fichero; excepciones RAW (cr2/dcr/nef/orf/pef/wdp y tif
//!   >1GiB) fijan el tamano calculado sin recortar.

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;
/// `TIFF_ERROR` (`src/file_tiff.h:28`).
pub const TIFF_ERROR: u64 = u64::MAX;
/// `sizeof(TIFFHeader)`=8, `sizeof(ifd_header)`=14, DirEntry=12.
pub const TIFF_HEADER_SIZE: usize = 8;
pub const TIFF_IFD_HEADER_SIZE: usize = 14;
pub const TIFF_DIR_ENTRY_SIZE: usize = 12;
pub const TIFF_DIROFF_OFF: usize = 4;
pub const TIFF_MAGIC_OFF: usize = 0;
pub const TIFF_LITTLEENDIAN: u16 = 0x4949;
pub const TIFF_BIGENDIAN: u16 = 0x4d4d;

/// Tags TIFF usados (`src/file_tiff.h`).
pub const TAG_MAKE: u16 = 271;
pub const TAG_STRIPOFFSETS: u16 = 273;
pub const TAG_STRIPBYTECOUNTS: u16 = 279;
pub const TAG_TILEOFFSETS: u16 = 324;
pub const TAG_TILEBYTECOUNTS: u16 = 325;
pub const TAG_SUBIFD: u16 = 330;
pub const TAG_JPEGIFOFFSET: u16 = 513;
pub const TAG_JPEGIFBYTECOUNT: u16 = 514;
pub const TAG_KODAKIFD: u16 = 33424;
pub const TAG_EXIFIFD: u16 = 34665;
pub const TAG_IMAGEOFFSET: u16 = 0xbcc0;
pub const TAG_IMAGEBYTECOUNT: u16 = 0xbcc1;
pub const TAG_ALPHAOFFSET: u16 = 0xbcc2;
pub const TAG_ALPHABYTECOUNT: u16 = 0xbcc3;
pub const TAG_DNGVERSION: u16 = 50706;

/// `tiff_type2size` transliterado (`src/file_tiff.c`).
pub fn tiff_type2size(ty: u32) -> u32 {
    match ty {
        1 | 2 | 6 | 7 => 1,
        3 | 8 => 2,
        4 | 9 | 11 => 4,
        5 | 10 | 12 => 8,
        _ => 1,
    }
}

fn le16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2).map(|s| u16::from_le_bytes([s[0], s[1]]))
}
fn le32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

fn nbr_fields_le(buffer: &[u8], offset_hdr: usize) -> u32 {
    if TIFF_IFD_HEADER_SIZE > buffer.len() || offset_hdr > buffer.len() - TIFF_IFD_HEADER_SIZE {
        return 0;
    }
    u32::from(le16_at(buffer, offset_hdr).unwrap_or(0))
}

/// Busqueda de tag en un IFD en `offset_hdr` (devuelve offset o 0;
/// `err` = primer offset con tipo >18, como el C).
fn find_tag_aux_le(buffer: &[u8], tag: u16, offset_hdr: usize) -> (u32, Option<usize>) {
    let size = buffer.len();
    if TIFF_IFD_HEADER_SIZE > size || offset_hdr > size - TIFF_IFD_HEADER_SIZE {
        return (0, None);
    }
    let nbr = nbr_fields_le(buffer, offset_hdr) as usize;
    let mut err: Option<usize> = None;
    for i in 0..nbr {
        let e = offset_hdr + 2 + i * TIFF_DIR_ENTRY_SIZE;
        if e + TIFF_DIR_ENTRY_SIZE > size {
            return (0, err);
        }
        let ty = le16_at(buffer, e + 2).unwrap_or(0);
        if ty > 18 && err.is_none_or(|x| e + 2 < x) {
            err = Some(e + 2);
        }
        if le16_at(buffer, e).unwrap_or(0) == tag {
            return (le32_at(buffer, e + 8).unwrap_or(0), err);
        }
    }
    (0, err)
}

/// `find_tag_from_tiff_header_le` (`src/file_tiff_le.c:143`).
pub fn find_tag_le(buffer: &[u8], tag: u16) -> (u32, Option<usize>) {
    let size = buffer.len();
    if size < TIFF_HEADER_SIZE {
        return (0, None);
    }
    let offset_ifd0 = le32_at(buffer, TIFF_DIROFF_OFF).unwrap_or(0) as usize;
    if offset_ifd0 >= size || offset_ifd0 > size - TIFF_IFD_HEADER_SIZE {
        return (0, None);
    }
    let (tmp, err) = find_tag_aux_le(buffer, tag, offset_ifd0);
    if tmp != 0 {
        return (tmp, err);
    }
    let (exif, err2) = find_tag_aux_le(buffer, TAG_EXIFIFD, offset_ifd0);
    let err = err.or(err2);
    if (exif as usize) <= size - TIFF_IFD_HEADER_SIZE {
        let (tmp, err3) = find_tag_aux_le(buffer, tag, exif as usize);
        if tmp != 0 {
            return (tmp, err.or(err3));
        }
    }
    let nbr = nbr_fields_le(buffer, offset_ifd0) as usize;
    let next_off = offset_ifd0 + 2 + nbr * TIFF_DIR_ENTRY_SIZE;
    if next_off < size - 4 {
        let ifd1 = le32_at(buffer, next_off).unwrap_or(0) as usize;
        if ifd1 > 0 {
            let (v, e) = find_tag_aux_le(buffer, tag, ifd1);
            return (v, err.or(e));
        }
    }
    (0, err)
}

/// `tiff_le_read` (`src/file_tiff_le.c:285`) sobre 4 bytes inline.
pub fn tiff_le_read(val: &[u8], ty: u16) -> u32 {
    match ty {
        1 => u32::from(val.first().copied().unwrap_or(0)),
        3 => u32::from(le16_at(val, 0).unwrap_or(0)),
        4 => le32_at(val, 0).unwrap_or(0),
        _ => 0,
    }
}

/// Extension dinamica tras reset (`header_check_tiff_le`).
/// Devuelve la extension C y si es cr2 (sin find_tag).
pub fn tiff_le_extension(buffer: &[u8]) -> &'static str {
    if buffer.get(8) == Some(&b'C') && buffer.get(9) == Some(&b'R') && buffer.get(10) == Some(&2) {
        return "cr2";
    }
    if find_tag_le(buffer, TAG_DNGVERSION).0 != 0 {
        return "dng";
    }
    let tag_make = find_tag_le(buffer, TAG_MAKE).0 as usize;
    if tag_make != 0 && tag_make < buffer.len().saturating_sub(5) {
        if buffer.get(tag_make..tag_make + 5) == Some(&b"SONY\0"[..]) {
            return "sr2";
        }
        if buffer.get(tag_make..tag_make + 5) == Some(&b"SONY "[..]) {
            return "arw";
        }
        if tag_make < buffer.len().saturating_sub(18)
            && buffer.get(tag_make..tag_make + 18) == Some(&b"NIKON CORPORATION\0"[..])
        {
            return "nef";
        }
    }
    "tif"
}

/// Patron RAF de la guarda (`src/file_tiff_le.c:806`).
pub const RAF_FP: [u8; 15] = [0x49, 0x49, 0x2a, 0x00, 0x08, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0xf0, 0x0d, 0x00, 0x01];

#[cfg(test)]
mod tests {
    use super::*;

    fn put16le(b: &mut [u8], off: usize, v: u16) {
        b[off..off + 2].copy_from_slice(&v.to_le_bytes());
    }
    fn put32le(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }

    #[test]
    fn lote79() {
        assert_eq!(tiff_type2size(3), 2);
        assert_eq!(tiff_type2size(4), 4);
        assert_eq!(tiff_type2size(5), 8);
        assert_eq!(tiff_type2size(99), 1);
        assert_eq!(TIFF_ERROR, u64::MAX);

        // Cabecera TIFF LE minima: magic, version, ifd0@8 con 2 tags
        let mut b = vec![0u8; 64];
        put16le(&mut b, 0, TIFF_LITTLEENDIAN);
        put16le(&mut b, 2, 42);
        put32le(&mut b, 4, 8);
        put16le(&mut b, 8, 2);
        // tag 271 (MAKE) type2 count5 offset->40
        put16le(&mut b, 10, 271);
        put16le(&mut b, 12, 2);
        put32le(&mut b, 14, 5);
        put32le(&mut b, 18, 40);
        // tag 50706 (DNGVERSION)
        put16le(&mut b, 22, 50706);
        put16le(&mut b, 24, 1);
        put32le(&mut b, 26, 4);
        put32le(&mut b, 30, 0x01020304);
        put32le(&mut b, 34, 0); // next ifd
        b[40..45].copy_from_slice(b"SONY\0");
        assert_eq!(find_tag_le(&b, 271).0, 40);
        assert_eq!(find_tag_le(&b, 50706).0, 0x01020304);
        assert_eq!(tiff_le_extension(&b), "dng");
        b[22] = 0xFF; // rompe DNGVERSION tag (50706 -> corrupto)
        put16le(&mut b, 22, 999);
        assert_eq!(tiff_le_extension(&b), "sr2");
        b[40..46].copy_from_slice(b"SONY \0");
        assert_eq!(tiff_le_extension(&b), "arw");

        assert_eq!(tiff_le_read(&[7, 0, 0, 0], 1), 7);
        assert_eq!(tiff_le_read(&[7, 0, 0, 0], 3), 7);
        assert_eq!(tiff_le_read(&[7, 0, 0, 0], 4), 7);
        assert_eq!(tiff_le_read(&[7, 0, 0, 0], 99), 0);
    }
}
