//! Puerto Rust de `src/file_doc.c`: safe Rust; `lib.rs`
//! exporta bajo los nombres C la hint `file_hint_doc` y los
//! `header_check_doc` / `file_check_doc` / `file_check_doc_aux`
//! / `file_rename_doc` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch82-rs`).
//!
//! Quirks (fieles al C):
//! - OLE: sector 512/4096 (shift 9/12), FAT via DIF, fat2size
//!   busca el ultimo bloque usado; dir entries validados con
//!   cutoff de mini-sector.
//! - Extension: por directorio (entry2ext UTF-16LE) o por
//!   SummaryInformation (software + title + filetime).
//! - `ole_dirty_get_file_extension`: busqueda de cadenas en el
//!   buffer (WordDocument/StarCalc/Workbook/Calc/Visio/...).

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;

/// Tabla pura de `file_hint_doc` (`src/file_doc.c:413`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormatHint {
    pub extension: &'static str,
    pub description: &'static str,
    pub max_filesize: u64,
    pub recover: i32,
    pub enable_by_default: u32,
}

/// `file_hint_doc`.
pub const HINT_DOC: FormatHint = FormatHint {
    extension: "doc",
    description: "Microsoft Office Document (doc/xls/ppt/vsd/...), 3ds Max, MetaStock, Wilcom ES",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};

/// Firma CFB (`file_doc.c:2046`).
pub const OLE_HEADER: [u8; 8] = [0xd0, 0xcf, 0x11, 0xe0, 0xa1, 0xb1, 0x1a, 0xe1];
/// Offsets OLE_HDR (`src/ole.h`, packed, desde el comentario).
pub const HDR_SECTORSHIFT: usize = 30;
pub const HDR_MINISHIFT: usize = 32;
pub const HDR_DLLVERSION: usize = 26;
pub const HDR_BYTEORDER: usize = 28;
pub const HDR_RESERVED: usize = 34;
pub const HDR_RESERVED1: usize = 36;
pub const HDR_CSECTDIR: usize = 40;
pub const HDR_NUMFAT: usize = 44;
pub const HDR_ROOTBLOCK: usize = 48;
pub const HDR_CUTOFF: usize = 56;
pub const HDR_MINIFATBLOCK: usize = 60;
pub const HDR_CSECTMINIFAT: usize = 64;
pub const HDR_FATNEXT: usize = 68;
pub const HDR_NUMEXTRA: usize = 72;
pub const HDR_FAT0: usize = 76;
/// Offsets OLE_DIR: name@0 (64B) namsiz@64 type@66 start@116 size@120.
pub const DIR_NAME: usize = 0;
pub const DIR_NAMSIZ: usize = 64;
pub const DIR_TYPE: usize = 66;
pub const DIR_START: usize = 116;
pub const DIR_SIZE: usize = 120;
pub const DIR_ENTRY_SIZE: usize = 128;
pub const NO_ENTRY: u8 = 0;

/// `is_valid_doc_header` (`src/file_doc.c:1884`).
pub fn is_valid_doc_header(header: &[u8]) -> bool {
    let g16 = |o: usize| -> u16 {
        header
            .get(o..o + 2)
            .map(|s| u16::from_le_bytes([s[0], s[1]]))
            .unwrap_or(0)
    };
    let g32 = |o: usize| -> u32 {
        header
            .get(o..o + 4)
            .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
            .unwrap_or(0)
    };
    if g16(HDR_BYTEORDER) != 0xFFFE {
        return false;
    }
    let dll = g16(HDR_DLLVERSION);
    if dll != 3 && dll != 4 {
        return false;
    }
    if g16(HDR_RESERVED) != 0 || g32(HDR_RESERVED1) != 0 {
        return false;
    }
    if g16(HDR_MINISHIFT) != 6 {
        return false;
    }
    if dll == 3 && g16(HDR_SECTORSHIFT) != 9 {
        return false;
    }
    if dll == 4 && g16(HDR_SECTORSHIFT) != 12 {
        return false;
    }
    if dll == 3 && g32(HDR_CSECTDIR) != 0 {
        return false;
    }
    if dll == 4 && g32(HDR_CSECTDIR) == 0 {
        return false;
    }
    let shift = g16(HDR_SECTORSHIFT) as u32;
    let nfat = g32(HDR_NUMFAT);
    let nextra = g32(HDR_NUMEXTRA);
    if nfat == 0 || nextra > 50 || nfat > 109 + nextra * (((1u32 << shift) / 4) - 1) {
        return false;
    }
    true
}

/// `ole_dirty_get_file_extension` (`src/file_doc.c:1922`).
pub fn ole_dirty_extension(buffer: &[u8]) -> &'static str {
    let has = |s: &[u8]| buffer.windows(s.len()).any(|w| w == s);
    if has(b"WordDocument") {
        "doc"
    } else if has(b"StarDraw") {
        "sda"
    } else if has(b"StarCalc") {
        "sdc"
    } else if has(b"StarImpress") {
        "sdd"
    } else if has(b"Worksheet") || has(b"Book") || has(b"Workbook") || has(b"Calc") {
        "xls"
    } else if has(b"Power") {
        "ppt"
    } else if has(b"AccessObjSiteData") {
        "mdb"
    } else if has(b"Visio") {
        "vsd"
    } else if has(b"SfxDocument") {
        "sdw"
    } else if has(b"CPicPage") {
        "fla"
    } else if has(b"Microsoft Publisher") {
        "pub"
    } else if has(b"Microsoft Works Database") || has(b"MSWorksDBDoc") {
        "wdb"
    } else if has(b"MetaStock") {
        "mws"
    } else {
        "doc"
    }
}

/// `software2ext` (`src/file_doc.c:902`): devuelve la nueva
/// extensión o la actual si no casa.
pub fn software2ext(current: Option<&'static str>, software: &[u8]) -> Option<&'static str> {
    let count = software.len();
    if count >= 12 && &software[..12] == b"MicroStation" {
        return Some("dgn");
    }
    if count >= 14 && &software[..14] == b"Microsoft Word" {
        return Some("doc");
    }
    if count >= 15 && &software[..15] == b"Microsoft Excel" {
        if current != Some("sldprt") {
            return Some("xls");
        }
        return current;
    }
    if count >= 20 && &software[..20] == b"Microsoft PowerPoint" {
        return Some("ppt");
    }
    if count >= 21 && &software[..21] == b"Microsoft Office Word" {
        return Some("doc");
    }
    if count == 21 && &software[..21] == b"TurboCAD for Windows" {
        return Some("tcw");
    }
    if count == 22 && &software[..22] == b"TurboCAD pour Windows" {
        return Some("tcw");
    }
    current
}

/// `software_uni2ext` (`src/file_doc.c:989`): count en caracteres.
pub fn software_uni2ext(software: &[u8], count_chars: usize) -> Option<&'static str> {
    if count_chars >= 15
        && software.len() >= 30
        && &software[..30] == b"M\0i\0c\0r\0o\0s\0o\0f\0t\0 \0E\0x\0c\0e\0l\0"
    {
        return Some("et");
    }
    if count_chars >= 17
        && software.len() >= 34
        && &software[..34] == b"D\0e\0l\0c\0a\0m\0 \0P\0o\0w\0e\0r\0S\0H\0A\0P\0E\0"
    {
        return Some("psmodel");
    }
    None
}

/// Nombre utf16le (con NULs intermedios) de una entrada de directorio.
fn name_is(entry: &[u8], pat: &[u8]) -> bool {
    entry.len() >= pat.len() && &entry[..pat.len()] == pat
}

/// `entry2ext` (`src/file_doc.c:472`).
pub fn entry2ext(entry: &[u8]) -> Option<&'static str> {
    let namsiz = u16::from_le_bytes([entry[DIR_NAMSIZ], entry[DIR_NAMSIZ + 1]]);
    let name = &entry[DIR_NAME..];
    match namsiz {
        10 if name_is(name, b".\0Q\0D\0F\0\0\0") => Some("qdf-backup"),
        12 if name_is(name, b"S\0c\0e\0n\0e\0\0\0") => Some("max"),
        12 if name_is(name, b"L\0i\0c\0o\0m\0\0\0") => Some("amb"),
        16 if name_is(name, b"U\0G\0_\0P\0A\0R\0T\0\0\0") => Some("prt"),
        18 if name_is(name, b"C\0O\0N\0T\0E\0N\0T\0S\0\0\0") => Some("wps"),
        20 if name_is(name, b"P\0a\0g\0e\0M\0a\0k\0e\0r\0\0\0") => Some("p65"),
        22 if name_is(name, b"J\0N\0B\0V\0e\0r\0s\0i\0o\0n\0\0\0") => Some("jnb"),
        22 if name_is(name, b"R\0S\0e\0S\0t\0o\0r\0a\0g\0e\0\0\0") => Some("ipt"),
        24 if name_is(name, b"I\0m\0a\0g\0e\0s\0S\0t\0o\0r\0e\0\0\0") => Some("albm"),
        24 if name_is(name, b"A\0p\0p\0r\0o\0a\0c\0h\0D\0o\0c\0\0\0") => Some("apr"),
        28 if name_is(name, b"W\0k\0s\0S\0S\0W\0o\0r\0k\0B\0o\0o\0k\0\0\0") => Some("xlr"),
        28 if name_is(name, b"V\0i\0s\0i\0o\0D\0o\0c\0u\0m\0e\0n\0t\0\0\0") => Some("vsd"),
        28 if name_is(name, b"s\0w\0X\0m\0l\0C\0o\0n\0t\0e\0n\0t\0s\0\0\0") => Some("sldprt"),
        32 if name_is(name, b"m\0a\0n\0i\0f\0e\0s\0t\0.\0c\0a\0m\0x\0m\0l\0\0\0") => Some("camrec"),
        32 if name_is(name, b"R\0e\0v\0i\0t\0P\0r\0e\0v\0i\0e\0w\0004\0.\0000\0\0") => Some("rvt"),
        34 if name_is(name, b"S\0t\0a\0r\0C\0a\0l\0c\0D\0o\0c\0u\0m\0e\0n\0t\0\0\0") => Some("sdc"),
        36 if name_is(name, b"f\0i\0l\0e\0_\0C\0O\0M\0P\0A\0N\0Y\0_\0F\0I\0L\0E\0\0\0") => Some("qbb"),
        38 if name_is(name, b"N\0a\0t\0i\0v\0e\0C\0o\0n\0t\0e\0n\0t\0_\0M\0A\0I\0N\0\0\0") => Some("qpw"),
        38 if name_is(name, b"S\0t\0a\0r\0W\0r\0i\0t\0e\0r\0D\0o\0c\0u\0m\0e\0n\0t\0\0\0") => Some("sdw"),
        40 if name_is(name, b"P\0o\0w\0e\0r\0P\0o\0i\0n\0t\0 \0D\0o\0c\0u\0m\0e\0n\0t\0\0\0") => Some("ppt"),
        40 if name_is(name, b"_\0_\0n\0a\0m\0e\0i\0d\0_\0v\0e\0r\0s\0i\0o\0n\0001\0.\0000\0\0\0") => Some("msg"),
        46 if name_is(name, b"I\0S\0o\0l\0i\0d\0W\0o\0r\0k\0s\0I\0n\0f\0o\0r\0m\0a\0t\0i\0o\0n\0\0\0") => Some("sldprt"),
        56 => {
            const WILCOM: [u8; 56] = [
                0x05, 0, b'W', 0, b'i', 0, b'l', 0, b'c', 0, b'o', 0, b'm', 0, b'D', 0,
                b'e', 0, b's', 0, b'i', 0, b'g', 0, b'n', 0, b'I', 0, b'n', 0, b'f', 0,
                b'o', 0, b'r', 0, b'm', 0, b'a', 0, b't', 0, b'i', 0, b'o', 0, b'n', 0,
                b'D', 0, b'D', 0, b'D', 0, 0, 0,
            ];
            if name_is(name, &WILCOM) {
                Some("emb")
            } else {
                None
            }
        }
        _ => None,
    }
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

    #[test]
    fn lote83() {
        assert_eq!(HINT_DOC.extension, "doc");
        assert_eq!(OLE_HEADER.len(), 8);
        assert_eq!(DIR_ENTRY_SIZE, 128);

        let mut h = vec![0u8; 512];
        h[..8].copy_from_slice(&OLE_HEADER);
        put16le(&mut h, HDR_BYTEORDER, 0xFFFE);
        put16le(&mut h, HDR_DLLVERSION, 3);
        put16le(&mut h, HDR_MINISHIFT, 6);
        put16le(&mut h, HDR_SECTORSHIFT, 9);
        put32le(&mut h, HDR_NUMFAT, 1);
        assert!(is_valid_doc_header(&h));
        put16le(&mut h, HDR_DLLVERSION, 4);
        assert!(!is_valid_doc_header(&h));
        put16le(&mut h, HDR_DLLVERSION, 3);
        put16le(&mut h, HDR_SECTORSHIFT, 12);
        assert!(!is_valid_doc_header(&h));

        assert_eq!(ole_dirty_extension(b"xxWordDocumentyy"), "doc");
        assert_eq!(ole_dirty_extension(b"xxWorkbookyy"), "xls");
        assert_eq!(ole_dirty_extension(b"xxVisioyy"), "vsd");
        assert_eq!(ole_dirty_extension(b"nada"), "doc");

        assert_eq!(software2ext(None, b"Microsoft Word 2000"), Some("doc"));
        assert_eq!(software2ext(None, b"Microsoft Excel"), Some("xls"));
        assert_eq!(software2ext(Some("sldprt"), b"Microsoft Excel"), Some("sldprt"));
        assert_eq!(software_uni2ext(b"M\0i\0c\0r\0o\0s\0o\0f\0t\0 \0E\0x\0c\0e\0l\0", 15), Some("et"));

        // entrada de directorio "Workbook" -> xls via entry2ext? no: es de ole_get (namsiz 18)
        let mut e = vec![0u8; 128];
        let nm = b"W\0o\0r\0k\0b\0o\0o\0k\0\0\0";
        e[..18].copy_from_slice(nm);
        put16le(&mut e, DIR_NAMSIZ, 18);
        // entry2ext no devuelve xls (lo hace ole_get_file_extension), debe ser None
        assert_eq!(entry2ext(&e), None);
        let mut e2 = vec![0u8; 128];
        e2[..12].copy_from_slice(b"S\0c\0e\0n\0e\0\0\0");
        put16le(&mut e2, DIR_NAMSIZ, 12);
        assert_eq!(entry2ext(&e2), Some("max"));
    }
}
