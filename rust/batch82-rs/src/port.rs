//! Puerto Rust de `src/file_zip.c`: safe Rust; `lib.rs`
//! exporta bajo los nombres C la hint `file_hint_zip` y los
//! `header_check_zip` / `header_check_winzip` /
//! `file_check_zip` / `file_rename_zip` equivalentes para
//! verificacion contra el C enlazado (mismo patron que
//! `batch81-rs`).
//!
//! Quirks (fieles al C):
//! - Estado global: first_filename[256], expected_compressed_size,
//!   msoffice/sh3d/ext_msoffice (se resetean en file_nbr==0).
//! - Extension por mimetype (OpenDocument/EPUB/...) o [Content_Types].
//! - has_descriptor (flag bit3) con compression 8/9: busca el
//!   data descriptor PK0708 contando bytes.
//! - Kra especial: len 0x5a495343/0x5a495355 -> 19.

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;

/// Tabla pura de `file_hint_zip` (`src/file_zip.c:57`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormatHint {
    pub extension: &'static str,
    pub description: &'static str,
    pub max_filesize: u64,
    pub recover: i32,
    pub enable_by_default: u32,
}

/// `file_hint_zip`.
pub const HINT_ZIP: FormatHint = FormatHint {
    extension: "zip",
    description: "zip archive including OpenOffice and MSOffice 2007",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};

/// Firmas ZIP (`file_zip.c:100`).
pub const ZIP_HEADER: [u8; 4] = [b'P', b'K', 0x03, 0x04];
pub const ZIP_HEADER2: [u8; 8] = [b'P', b'K', b'0', b'0', b'P', b'K', 0x03, 0x04];
pub const ZIP_CENTRAL_DIR: u32 = 0x0201_4B50;
pub const ZIP_FILE_ENTRY: u32 = 0x0403_4B50;
pub const ZIP_SIGNATURE: u32 = 0x0505_4B50;
pub const ZIP_END_CENTRAL_DIR: u32 = 0x0605_4B50;
pub const ZIP_CENTRAL_DIR64: u32 = 0x0606_4B50;
pub const ZIP_END_CENTRAL_DIR64: u32 = 0x0706_4B50;
pub const ZIP_DATA_DESCRIPTOR: u32 = 0x0807_4B50;

/// `sizeof(zip_file_entry)`=26 (medido): version@0 flags@2
/// comp@4 time@6 date@8 crc@10 csz@14 usz@18 fnlen@22 extralen@24.
pub const ZIP_ENTRY_SIZE: usize = 26;
pub const ZIP_ENTRY_VERSION: usize = 0;
pub const ZIP_ENTRY_FLAGS: usize = 2;
pub const ZIP_ENTRY_COMPRESSION: usize = 4;
pub const ZIP_ENTRY_TIME: usize = 6;
pub const ZIP_ENTRY_DATE: usize = 8;
pub const ZIP_ENTRY_CRC: usize = 10;
pub const ZIP_ENTRY_CSIZE: usize = 14;
pub const ZIP_ENTRY_USIZE: usize = 18;
pub const ZIP_ENTRY_FNLEN: usize = 22;
pub const ZIP_ENTRY_EXTRALEN: usize = 24;
/// `sizeof(zip_desc)`=12, `sizeof(zip_end_central_dir)`=18
/// (comment@16), `sizeof(zip64_end_central_dir)`=52,
/// `sizeof(zip64_loc)`=16, `sizeof(zip_central_dir)`=14
/// (comment@0) — medidos con offsetof (mi 22/56/20/16 iniciales
/// eran sumas erroneas, cazadas por el harness).
pub const ZIP_DESC_SIZE: usize = 12;
pub const ZIP_ENDCD_SIZE: usize = 18;
pub const ZIP_ENDCD_COMMENT_OFF: usize = 16;
pub const ZIP64_ENDCD_SIZE: usize = 52;
pub const ZIP64_LOC_SIZE: usize = 16;
pub const ZIP_CENTRAL_DIR_SIZE: usize = 14;
/// `sizeof(zip64_extra_entry)`=32: tag@0 size@2 unc@4 comp@12 off@20.
pub const ZIP64_EXTRA_SIZE: usize = 32;

/// `zip_parse_parse_entry_mimetype` (`src/file_zip.c:283`).
pub fn zip_mimetype_ext(mime: &[u8]) -> &'static str {
    let len = mime.len();
    if len == 16 && &mime[..16] == b"image/openraster" {
        "ora"
    } else if (len == 20 || len == 22) && mime.len() >= 20 && &mime[..20] == b"application/epub+zip" {
        "epub"
    } else if len == 28 && &mime[..28.min(len)] == b"application/vnd.sun.xml.calc" {
        "sxc"
    } else if len == 28 && &mime[..28.min(len)] == b"application/vnd.sun.xml.draw" {
        "sxd"
    } else if len == 30 && &mime[..30.min(len)] == b"application/vnd.sun.xml.writer" {
        "sxw"
    } else if len == 31 && &mime[..31.min(len)] == b"application/vnd.sun.xml.impress" {
        "sxi"
    } else if len == 39 && &mime[..39.min(len)] == b"application/vnd.oasis.opendocument.text" {
        "odt"
    } else if len == 43 && &mime[..43.min(len)] == b"application/vnd.adobe.indesign-idml-package" {
        "indd"
    } else if len == 43 && &mime[..43.min(len)] == b"application/vnd.oasis.opendocument.graphics" {
        "odg"
    } else if len == 45 && &mime[..45.min(len)] == b"application/vnd.adobe.sparkler.project+dcxucf" {
        "xd"
    } else if len == 46 && &mime[..46.min(len)] == b"application/vnd.oasis.opendocument.spreadsheet" {
        "ods"
    } else if len == 47 && &mime[..47.min(len)] == b"application/vnd.oasis.opendocument.presentation" {
        "odp"
    } else if len >= 19 && &mime[..19] == b"application/x-krita" {
        "kra"
    } else {
        "sxw"
    }
}

/// `pos_in_mem` (`src/file_zip.c:1457`): fin de la aparicion.
pub fn pos_in_mem(haystack: &[u8], needle: &[u8]) -> usize {
    if haystack.len() < needle.len() || needle.is_empty() {
        return 0;
    }
    match haystack.windows(needle.len()).position(|w| w == needle) {
        Some(i) => i + needle.len(),
        None => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote82() {
        assert_eq!(HINT_ZIP.extension, "zip");
        assert_eq!(HINT_ZIP.description, "zip archive including OpenOffice and MSOffice 2007");
        assert_eq!(ZIP_ENTRY_SIZE, 26);
        assert_eq!(ZIP_CENTRAL_DIR, 0x02014B50);
        assert_eq!(ZIP_END_CENTRAL_DIR, 0x06054B50);
        assert_eq!(zip_mimetype_ext(b"image/openraster"), "ora");
        assert_eq!(zip_mimetype_ext(b"application/epub+zip"), "epub");
        assert_eq!(zip_mimetype_ext(b"application/vnd.oasis.opendocument.text"), "odt");
        assert_eq!(zip_mimetype_ext(b"application/x-krita;foo"), "kra");
        assert_eq!(zip_mimetype_ext(b"nada"), "sxw");
        assert_eq!(pos_in_mem(b"xxword/yy", b"word/"), 7);
        assert_eq!(pos_in_mem(b"nope", b"word/"), 0);
    }
}
