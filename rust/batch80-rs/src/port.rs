//! Puerto Rust de `src/file_tiff_be.c`: safe Rust; `lib.rs`
//! exporta bajo los nombres C `header_check_tiff_be` /
//! `file_check_tiff_be` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch79-rs`).
//!
//! Diferencias frente a LE (fieles al C):
//! - Extension: pef (PENTAX, 20B), nef (NIKON, 18B), dcr
//!   (Kodak, 6B con NUL) y dng; sin cr2/sr2/arw.
//! - `file_check_tiff_be_aux`: dos tags desordenados seguidos
//!   -> TIFF_ERROR (en LE solo se marca el flag).
//! - SUBIFD siempre recursivo (sin excepcion arw).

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
        4 | 9 | 11 | 13 => 4,
        5 | 10 | 12 | 16 | 17 | 18 => 8,
        _ => 1,
    }
}

fn be16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2).map(|s| u16::from_be_bytes([s[0], s[1]]))
}
fn be32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4).map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}

fn nbr_fields_be(buffer: &[u8], offset_hdr: usize) -> u32 {
    if TIFF_IFD_HEADER_SIZE > buffer.len() || offset_hdr > buffer.len() - TIFF_IFD_HEADER_SIZE {
        return 0;
    }
    u32::from(be16_at(buffer, offset_hdr).unwrap_or(0))
}

fn find_tag_aux_be(buffer: &[u8], tag: u16, offset_hdr: usize) -> (u32, Option<usize>) {
    let size = buffer.len();
    if TIFF_IFD_HEADER_SIZE > size || offset_hdr > size - TIFF_IFD_HEADER_SIZE {
        return (0, None);
    }
    let nbr = nbr_fields_be(buffer, offset_hdr) as usize;
    let mut err: Option<usize> = None;
    for i in 0..nbr {
        let e = offset_hdr + 2 + i * TIFF_DIR_ENTRY_SIZE;
        if e + TIFF_DIR_ENTRY_SIZE > size {
            return (0, err);
        }
        let ty = be16_at(buffer, e + 2).unwrap_or(0);
        if ty > 18 && err.is_none_or(|x| e + 2 < x) {
            err = Some(e + 2);
        }
        if be16_at(buffer, e).unwrap_or(0) == tag {
            return (be32_at(buffer, e + 8).unwrap_or(0), err);
        }
    }
    (0, err)
}

/// `find_tag_from_tiff_header_be` (`src/file_tiff_be.c:140`).
pub fn find_tag_be(buffer: &[u8], tag: u16) -> (u32, Option<usize>) {
    let size = buffer.len();
    if size < TIFF_HEADER_SIZE {
        return (0, None);
    }
    let offset_ifd0 = be32_at(buffer, TIFF_DIROFF_OFF).unwrap_or(0) as usize;
    if offset_ifd0 >= size || offset_ifd0 > size - TIFF_IFD_HEADER_SIZE {
        return (0, None);
    }
    let (tmp, err) = find_tag_aux_be(buffer, tag, offset_ifd0);
    if tmp != 0 {
        return (tmp, err);
    }
    let (exif, err2) = find_tag_aux_be(buffer, TAG_EXIFIFD, offset_ifd0);
    let err = err.or(err2);
    if (exif as usize) <= size - TIFF_IFD_HEADER_SIZE {
        let (tmp, err3) = find_tag_aux_be(buffer, tag, exif as usize);
        if tmp != 0 {
            return (tmp, err.or(err3));
        }
    }
    let nbr = nbr_fields_be(buffer, offset_ifd0) as usize;
    let next_off = offset_ifd0 + 2 + nbr * TIFF_DIR_ENTRY_SIZE;
    if next_off < size - 4 {
        let ifd1 = be32_at(buffer, next_off).unwrap_or(0) as usize;
        if ifd1 > 0 {
            let (v, e) = find_tag_aux_be(buffer, tag, ifd1);
            return (v, err.or(e));
        }
    }
    (0, err)
}

/// `tiff_be_read` (`src/file_tiff_be.c:282`) sobre 4 bytes inline.
pub fn tiff_be_read(val: &[u8], ty: u16) -> u32 {
    match ty {
        1 => u32::from(val.first().copied().unwrap_or(0)),
        3 => u32::from(be16_at(val, 0).unwrap_or(0)),
        4 => be32_at(val, 0).unwrap_or(0),
        _ => 0,
    }
}

/// Extension dinamica (`header_check_tiff_be`): memcmp C con los
/// literales (incluyen NUL: 20/18/6 bytes).
pub fn tiff_be_extension(buffer: &[u8]) -> &'static str {
    if find_tag_be(buffer, TAG_DNGVERSION).0 != 0 {
        return "dng";
    }
    let tag_make = find_tag_be(buffer, TAG_MAKE).0 as usize;
    if tag_make != 0 && tag_make < buffer.len().saturating_sub(20) {
        if buffer.get(tag_make..tag_make + 20) == Some(&b"PENTAX Corporation \0"[..])
            || buffer.get(tag_make..tag_make + 20) == Some(&b"PENTAX             \0"[..])
        {
            return "pef";
        }
        if buffer.get(tag_make..tag_make + 18) == Some(&b"NIKON CORPORATION\0"[..]) {
            return "nef";
        }
        if buffer.get(tag_make..tag_make + 6) == Some(&b"Kodak\0"[..]) {
            return "dcr";
        }
    }
    "tif"
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put16be(b: &mut [u8], off: usize, v: u16) {
        b[off..off + 2].copy_from_slice(&v.to_be_bytes());
    }
    fn put32be(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_be_bytes());
    }

    #[test]
    fn lote80() {
        assert_eq!(tiff_type2size(13), 4);
        assert_eq!(tiff_type2size(16), 8);
        assert_eq!(tiff_type2size(99), 1);

        let mut b = vec![0u8; 64];
        put16be(&mut b, 0, TIFF_BIGENDIAN);
        put16be(&mut b, 2, 42);
        put32be(&mut b, 4, 8);
        put16be(&mut b, 8, 1);
        put16be(&mut b, 10, 271);
        put16be(&mut b, 12, 2);
        put32be(&mut b, 14, 20);
        put32be(&mut b, 18, 40);
        b[40..60].copy_from_slice(b"PENTAX Corporation \0");
        assert_eq!(find_tag_be(&b, 271).0, 40);
        assert_eq!(tiff_be_extension(&b), "pef");
        b[40..46].copy_from_slice(b"Kodak\0");
        assert_eq!(tiff_be_extension(&b), "dcr");
        b[40..58].copy_from_slice(b"NIKON CORPORATION\0");
        assert_eq!(tiff_be_extension(&b), "nef");

        assert_eq!(tiff_be_read(&[0, 7, 0, 0], 3), 7);
        assert_eq!(tiff_be_read(&[0, 0, 0, 7], 4), 7);
    }
}
