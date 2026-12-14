//! Puerto Rust de `src/file_tib.c` y `src/file_tiff.c`: safe
//! Rust; `lib.rs` exporta bajo los nombres C las hints y los
//! `header_check_*` / `register_header_check_*` equivalentes para
//! verificacion contra el C enlazado (mismo patron que
//! `batch72-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `tib`: dos checks; tib2 con data/file_check propios si
//!   blocksize>=512 tras el reset (footer de 7B por sectores).
//! - `tiff`: hint propia SIN registro en build normal (los
//!   checks viven en file_tiff_le/be, diferidos); se portan
//!   `tiff_type2size`, `find_tag_from_tiff_header` (dispatch
//!   por magic) y `get_date_from_tiff_header`.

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

fn le16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2).map(|s| u16::from_le_bytes([s[0], s[1]]))
}
fn le32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}
fn be16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2).map(|s| u16::from_be_bytes([s[0], s[1]]))
}
fn be32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4).map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}

/// `file_hint_tib` (`src/file_tib.c:41`).
pub const TIB_HEADER: [u8; 4] = [0xb4, 0x6e, 0x68, 0x44];
pub const TIB2_HEADER: [u8; 7] = [0xce, 0x24, 0xb9, 0xa2, 0x20, 0x00, 0x00];
/// Footer buscado por sectores de 512B (ultimos 7 bytes).
pub const TIB2_FOOTER: [u8; 7] = [0x00, 0x00, 0x20, 0xa2, 0xb9, 0x24, 0xce];
pub const HINT_TIB: FormatHint = FormatHint {
    extension: "tib",
    description: "Acronis True Image",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &TIB_HEADER,
};

/// Paso de `data_check_tib2`: nuevo calc si la posicion actual
/// cae en el buffer y el sector de 512B acaba con el footer;
/// None si aun no toca (CONTINUE sin avanzar).
pub fn tib2_step(buffer: &[u8], calc: u64, file_size: u64, half: u64) -> Option<(u64, bool)> {
    if calc + half < file_size || calc + 512 > file_size + half {
        return None;
    }
    let i = (calc + half - file_size) as usize;
    let new_calc = calc + 512;
    let found = buffer.get(i + 512 - TIB2_FOOTER.len()..i + 512) == Some(&TIB2_FOOTER[..]);
    Some((new_calc, found))
}

/// `file_hint_tiff` (`src/file_tiff.c:49`): max propio 1GiB.
pub const TIFF_MAX_FILESIZE: u64 = 1024 * 1024 * 1024;
pub const HINT_TIFF: FormatHint = FormatHint {
    extension: "tif",
    description: "Tag Image File Format and some raw file formats (pef/nef/dcr/sr2/cr2)",
    max_filesize: TIFF_MAX_FILESIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"MM\x00\x2a",
};
/// `sizeof(TIFFHeader)`=8 (magic@0, diroff@4);
/// `sizeof(struct ifd_header)`=14 (nbr@0, entries @+2);
/// `sizeof(TIFFDirEntry)`=12 (tag@0, type@2, count@4, off@8).
pub const TIFF_HEADER_SIZE: usize = 8;
pub const TIFF_MAGIC_OFF: usize = 0;
pub const TIFF_DIROFF_OFF: usize = 4;
pub const TIFF_IFD_HEADER_SIZE: usize = 14;
pub const TIFF_DIR_ENTRY_SIZE: usize = 12;
pub const TIFF_BIGENDIAN: u16 = 0x4d4d;
pub const TIFF_LITTLEENDIAN: u16 = 0x4949;
/// `TIFFTAG_EXIFIFD` = 34665.
pub const TIFFTAG_EXIFIFD: u16 = 34665;

/// Transliteracion de `tiff_type2size` (`src/file_tiff.c:58`).
pub fn tiff_type2size(ty: u32) -> u32 {
    match ty {
        1 | 2 | 6 | 7 => 1,
        3 | 8 => 2,
        4 | 9 | 11 | 13 => 4,
        5 | 10 | 12 | 16 | 17 | 18 => 8,
        _ => 1,
    }
}

/// Aux de busqueda de tag endian `le`: devuelve
/// (tdir_offset, primer type>18). Como el C, registra en
/// `potential_error` la direccion del primer campo type>18.
fn find_tag_aux_le(buffer: &[u8], tag: u16, offset_hdr: usize) -> (u32, Option<usize>) {
    let size = buffer.len();
    if size < TIFF_IFD_HEADER_SIZE || offset_hdr > size - TIFF_IFD_HEADER_SIZE {
        return (0, None);
    }
    let Some(nbr) = le16_at(buffer, offset_hdr) else {
        return (0, None);
    };
    let mut err: Option<usize> = None;
    for i in 0..nbr {
        let off = offset_hdr + 2 + i as usize * TIFF_DIR_ENTRY_SIZE;
        if off + TIFF_DIR_ENTRY_SIZE > size {
            return (0, err);
        }
        if le16_at(buffer, off + 2).is_some_and(|t| t > 18)
            && err.is_none_or(|e| off + 2 < e)
        {
            err = Some(off + 2);
        }
        if le16_at(buffer, off) == Some(tag) {
            return (le32_at(buffer, off + 8).unwrap_or(0), err);
        }
    }
    (0, err)
}

/// Aux de busqueda de tag endian `be` (idem `le`).
fn find_tag_aux_be(buffer: &[u8], tag: u16, offset_hdr: usize) -> (u32, Option<usize>) {
    let size = buffer.len();
    if size < TIFF_IFD_HEADER_SIZE || offset_hdr > size - TIFF_IFD_HEADER_SIZE {
        return (0, None);
    }
    let Some(nbr) = be16_at(buffer, offset_hdr) else {
        return (0, None);
    };
    let mut err: Option<usize> = None;
    for i in 0..nbr {
        let off = offset_hdr + 2 + i as usize * TIFF_DIR_ENTRY_SIZE;
        if off + TIFF_DIR_ENTRY_SIZE > size {
            return (0, err);
        }
        if be16_at(buffer, off + 2).is_some_and(|t| t > 18)
            && err.is_none_or(|e| off + 2 < e)
        {
            err = Some(off + 2);
        }
        if be16_at(buffer, off) == Some(tag) {
            return (be32_at(buffer, off + 8).unwrap_or(0), err);
        }
    }
    (0, err)
}

fn nbr_fields_le(buffer: &[u8], offset_hdr: usize) -> u32 {
    let size = buffer.len();
    if size < TIFF_IFD_HEADER_SIZE || offset_hdr > size - TIFF_IFD_HEADER_SIZE {
        return 0;
    }
    u32::from(le16_at(buffer, offset_hdr).unwrap_or(0))
}
fn nbr_fields_be(buffer: &[u8], offset_hdr: usize) -> u32 {
    let size = buffer.len();
    if size < TIFF_IFD_HEADER_SIZE || offset_hdr > size - TIFF_IFD_HEADER_SIZE {
        return 0;
    }
    u32::from(be16_at(buffer, offset_hdr).unwrap_or(0))
}

/// `find_tag_from_tiff_header_le` transliterado; devuelve
/// (valor, primer_error_opcional).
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
    let (exif, err2) = find_tag_aux_le(buffer, TIFFTAG_EXIFIFD, offset_ifd0);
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

/// `find_tag_from_tiff_header_be` transliterado.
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
    let (exif, err2) = find_tag_aux_be(buffer, TIFFTAG_EXIFIFD, offset_ifd0);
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

/// `find_tag_from_tiff_header` transliterado (dispatch por magic).
pub fn find_tag(buffer: &[u8], tag: u16) -> (u32, Option<usize>) {
    if buffer.len() < TIFF_IFD_HEADER_SIZE {
        return (0, None);
    }
    match le16_at(buffer, TIFF_MAGIC_OFF) {
        Some(TIFF_BIGENDIAN) => find_tag_be(buffer, tag),
        Some(TIFF_LITTLEENDIAN) => find_tag_le(buffer, tag),
        _ => (0, None),
    }
}

/// Offset de fecha de `get_date_from_tiff_header` o None (0).
pub fn tiff_date_offset(buffer: &[u8]) -> u32 {
    if buffer.len() < TIFF_IFD_HEADER_SIZE || buffer.len() < 19 {
        return 0;
    }
    let limit = (buffer.len() - 19) as u32;
    let mut d = find_tag(buffer, 0x9003).0;
    if d == 0 || d > limit {
        d = find_tag(buffer, 0x9004).0;
    }
    if d == 0 || d > limit {
        d = find_tag(buffer, 0x132).0;
    }
    if d == 0 || d > limit {
        return 0;
    }
    d
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put16le(b: &mut [u8], off: usize, v: u16) {
        b[off..off + 2].copy_from_slice(&v.to_le_bytes());
    }
    fn put32le(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }
    fn put16be(b: &mut [u8], off: usize, v: u16) {
        b[off..off + 2].copy_from_slice(&v.to_be_bytes());
    }
    fn put32be(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_be_bytes());
    }

    #[test]
    fn hints_lote73() {
        assert_eq!(HINT_TIB.extension, "tib");
        assert_eq!(HINT_TIB.description, "Acronis True Image");
        assert_eq!(HINT_TIB.signature, &TIB_HEADER);
        assert_eq!(TIB2_HEADER.len(), 7);
        assert_eq!(TIB2_FOOTER.len(), 7);
        assert_eq!(HINT_TIFF.extension, "tif");
        assert_eq!(HINT_TIFF.max_filesize, TIFF_MAX_FILESIZE);
        assert_eq!(TIFF_HEADER_SIZE, 8);
        assert_eq!(TIFF_IFD_HEADER_SIZE, 14);
        assert_eq!(TIFF_DIR_ENTRY_SIZE, 12);
        assert_eq!(TIFFTAG_EXIFIFD, 34665);
        assert_eq!(tiff_type2size(1), 1);
        assert_eq!(tiff_type2size(3), 2);
        assert_eq!(tiff_type2size(4), 4);
        assert_eq!(tiff_type2size(11), 4);
        assert_eq!(tiff_type2size(5), 8);
        assert_eq!(tiff_type2size(18), 8);
        assert_eq!(tiff_type2size(0), 1);
        assert_eq!(tiff_type2size(99), 1);
        assert_eq!(HINT_TIB.max_filesize, PHOTOREC_MAX_FILE_SIZE);
        assert_eq!(HINT_TIFF.recover, 1);
    }

    #[test]
    fn aceptaciones_lote73() {
        // tib2_step: calc=1500 file=2000 half=512 -> i=12; footer en i+505
        let mut b = vec![0u8; 1024];
        b[12 + 512 - 7..12 + 512].copy_from_slice(&TIB2_FOOTER);
        assert_eq!(tib2_step(&b, 1500, 2000, 512), Some((2012, true)));
        assert_eq!(tib2_step(&vec![0u8; 1024], 1500, 2000, 512), Some((2012, false)));
        assert_eq!(tib2_step(&b, 100, 2000, 512), None);

        // tiff LE: IFD0@8 con 1 entrada tag 0x9003 -> offset 40
        let mut t = vec![0u8; 80];
        t[0] = b'I';
        t[1] = b'I';
        put16le(&mut t, 2, 42);
        put32le(&mut t, TIFF_DIROFF_OFF, 8);
        put16le(&mut t, 8, 1);
        put16le(&mut t, 10, 0x9003);
        put16le(&mut t, 12, 2);
        put32le(&mut t, 14, 20);
        put32le(&mut t, 18, 40);
        assert_eq!(find_tag(&t, 0x9003), (40, None));
        assert_eq!(find_tag(&t, 0x9004), (0, None));
        assert_eq!(tiff_date_offset(&t), 40);

        // tiff BE: IFD0@8 tag 0x132 -> offset 50
        let mut u = vec![0u8; 80];
        u[0] = b'M';
        u[1] = b'M';
        put16be(&mut u, 2, 42);
        put32be(&mut u, TIFF_DIROFF_OFF, 8);
        put16be(&mut u, 8, 1);
        put16be(&mut u, 10, 0x132);
        put16be(&mut u, 12, 2);
        put32be(&mut u, 14, 20);
        put32be(&mut u, 18, 50);
        assert_eq!(find_tag(&u, 0x132), (50, None));
        assert_eq!(find_tag(&u, 0x9003), (0, None));
    }
}
