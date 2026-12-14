//! Puerto Rust de `src/file_wee.c`, `src/file_wim.c`,
//! `src/file_win.c` y `src/file_wks.c`: safe Rust; `lib.rs`
//! exporta bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch64-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `wee`: byte 0x1a == 0x0a y "onMetaData" en 0x1b; footer
//!   propio con extra 17.
//! - `wim`: cbSize le32@8 >= 208 (cabecera); calc por `wim_max`
//!   transliterado sobre 4 reshdr (size@+0 con mascara de
//!   7 bytes, offset@+8), 0 en offset>MAX rechaza.
//! - `win`: sin chequeo previo; data propio con `UTFsize`
//!   transliterado de `src/utfsize.c` (compartido `txt`/`win`).
//! - `wks`: DOS checks (wks/wk4); dos firmas.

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
    b.get(off..off + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}
fn le64_at(b: &[u8], off: usize) -> Option<u64> {
    b.get(off..off + 8)
        .map(|s| u64::from_le_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]]))
}

/// `file_hint_wee` (`src/file_wee.c:37`).
pub const WEE_HEADER: [u8; 7] = [b'W', b'E', b'E', b'X', 0x21, 0x01, 0x00];
pub const HINT_WEE: FormatHint = FormatHint {
    extension: "wee",
    description: "weecast",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &WEE_HEADER,
};
/// Footer de `file_check_wee` con 17 extra.
pub const WEE_FOOTER_EXTRA: u32 = 17;
/// Segunda marca: byte en 0x1a y texto en 0x1b.
pub const WEE_META_OFF: usize = 0x1b;
pub const WEE_META: [u8; 10] = *b"onMetaData";

/// Aceptacion de `header_check_wee`.
pub fn wee_accept(buffer: &[u8]) -> bool {
    buffer.get(0x1a) == Some(&0x0a)
        && buffer.get(WEE_META_OFF..WEE_META_OFF + WEE_META.len()) == Some(&WEE_META[..])
}

/// `file_hint_wim` (`src/file_wim.c:40`).
pub const WIM_HEADER: [u8; 8] = [b'M', b'S', b'W', b'I', b'M', 0x00, 0x00, 0x00];
pub const HINT_WIM: FormatHint = FormatHint {
    extension: "wim",
    description: "Windows imaging (WIM) image",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &WIM_HEADER,
};
/// `sizeof(struct _WIMHEADER_V1_PACKED)`=208; cbSize@8;
/// reshdr@48 (size@48, offset@56), rhXmlData@72, rhBoot@96,
/// rhIntegrity@124 (medidos con offsetof; reshdr=24B).
pub const WIM_HEADER_SIZE: usize = 208;
pub const WIM_CBSIZE_OFF: usize = 8;
pub const WIM_RH_OFFSET_TABLE: usize = 48;
pub const WIM_RH_XML_DATA: usize = 72;
pub const WIM_RH_BOOT_METADATA: usize = 96;
pub const WIM_RH_INTEGRITY: usize = 124;
/// `RESHDR_GET_SIZE`: 7 bytes bajos.
pub const RESHDR_SIZE_MASK: u64 = 0x00FF_FFFF_FFFF_FFFF;

/// Transliteracion de `wim_max` (`src/file_wim.c:85`).
pub fn wim_max(offset: u64, size: u64, max_size: u64) -> u64 {
    if size == 0 {
        return max_size;
    }
    if offset > PHOTOREC_MAX_FILE_SIZE {
        return 0;
    }
    let tmp = offset + size;
    if tmp > max_size { tmp } else { max_size }
}

fn reshdr_size(buffer: &[u8], base: usize) -> Option<u64> {
    Some(le64_at(buffer, base)? & RESHDR_SIZE_MASK)
}
fn reshdr_offset(buffer: &[u8], base: usize) -> Option<u64> {
    le64_at(buffer, base + 8)
}

/// Aceptacion de `header_check_wim`: calc final o None (rechazo).
pub fn wim_accept(buffer: &[u8]) -> Option<u64> {
    if buffer.len() < WIM_HEADER_SIZE {
        return None;
    }
    let mut size = u64::from(le32_at(buffer, WIM_CBSIZE_OFF)?);
    if (size as usize) < WIM_HEADER_SIZE {
        return None;
    }
    for base in [
        WIM_RH_OFFSET_TABLE,
        WIM_RH_XML_DATA,
        WIM_RH_BOOT_METADATA,
        WIM_RH_INTEGRITY,
    ] {
        let s = reshdr_size(buffer, base)?;
        let o = reshdr_offset(buffer, base)?;
        size = wim_max(o, s, size);
        if size == 0 {
            return None;
        }
    }
    Some(size)
}

/// `file_hint_win` (`src/file_win.c:42`).
pub const WIN_HEADER: [u8; 31] = [
    0xef, 0xbb, 0xbf, b'O', b'p', b'e', b'r', b'a', b' ', b'P', b'r', b'e',
    b'f', b'e', b'r', b'e', b'n', b'c', b'e', b's', b' ', b'v', b'e', b'r',
    b's', b'i', b'o', b'n', b' ', b'2', b'.',
];
pub const HINT_WIN: FormatHint = FormatHint {
    extension: "win",
    description: "Opera preferences",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &WIN_HEADER,
};

/// Transliteracion de `UTFsize` (`src/utfsize.c:37`): longitud
/// del prefijo UTF-8 valido (para en NUL, secuencia invalida o
/// control prohibido). Devuelve `buf_len` si llega al final.
pub fn utfsize(buffer: &[u8]) -> usize {
    let buf_len = buffer.len();
    let mut i = 0usize;
    while i < buf_len {
        let c = buffer[i];
        if c == 0 {
            return i;
        }
        // Reject some invalid UTF-8 sequences
        if c == 0xc0 || c == 0xc1 || c == 0xf7 || c >= 0xfd {
            return i;
        }
        if (c & 0xf0) == 0xe0
            && (i + 1 >= buf_len || (buffer[i + 1] & 0xc0) == 0x80)
            && (i + 2 >= buf_len || (buffer[i + 2] & 0xc0) == 0x80)
        {
            // UTF8 l=3
            i += 3;
        } else if (c & 0xe0) == 0xc0 && (i + 1 >= buf_len || (buffer[i + 1] & 0xc0) == 0x80) {
            // UTF8 l=2
            i += 2;
        } else {
            // Ascii UCS: controles prohibidos cortan
            match c {
                0x00..=0x07 | 0x0b | 0x0c | 0x10..=0x1f | 0x7f => return i,
                _ => {}
            }
            i += 1;
        }
    }
    if i < buf_len { i } else { buf_len }
}

/// `file_hint_wks` (`src/file_wks.c:37`).
pub const WKS_HEADER: [u8; 10] = [0x00, 0x00, 0x02, 0x00, 0x04, 0x04, 0x06, 0x00, 0x08, 0x00];
pub const WK4_HEADER: [u8; 8] = [0x00, 0x00, 0x1a, 0x00, 0x02, 0x10, 0x04, 0x00];
pub const HINT_WKS: FormatHint = FormatHint {
    extension: "wks",
    description: "Lotus 1-2-3",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &WKS_HEADER,
};

#[cfg(test)]
mod tests {
    use super::*;

    fn put32le(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }
    fn put64le(b: &mut [u8], off: usize, v: u64) {
        b[off..off + 8].copy_from_slice(&v.to_le_bytes());
    }

    #[test]
    fn hints_lote65() {
        assert_eq!(HINT_WEE.extension, "wee");
        assert_eq!(HINT_WEE.description, "weecast");
        assert_eq!(HINT_WEE.signature, &WEE_HEADER);
        assert_eq!(WEE_FOOTER_EXTRA, 17);
        assert_eq!(WEE_META, *b"onMetaData");
        assert_eq!(HINT_WIM.extension, "wim");
        assert_eq!(HINT_WIM.description, "Windows imaging (WIM) image");
        assert_eq!(HINT_WIM.signature, &WIM_HEADER);
        assert_eq!(WIM_HEADER_SIZE, 208);
        assert_eq!(WIM_CBSIZE_OFF, 8);
        assert_eq!(WIM_RH_OFFSET_TABLE, 48);
        assert_eq!(WIM_RH_XML_DATA, 72);
        assert_eq!(WIM_RH_BOOT_METADATA, 96);
        assert_eq!(WIM_RH_INTEGRITY, 124);
        assert_eq!(RESHDR_SIZE_MASK, 0x00FF_FFFF_FFFF_FFFF);
        assert_eq!(HINT_WIN.extension, "win");
        assert_eq!(HINT_WIN.description, "Opera preferences");
        assert_eq!(HINT_WIN.signature, &WIN_HEADER);
        assert_eq!(WIN_HEADER.len(), 31);
        assert_eq!(HINT_WKS.extension, "wks");
        assert_eq!(HINT_WKS.description, "Lotus 1-2-3");
        assert_eq!(HINT_WKS.signature, &WKS_HEADER);
        assert_eq!(WK4_HEADER.len(), 8);
        for h in [HINT_WEE, HINT_WIM, HINT_WIN, HINT_WKS] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    #[test]
    fn aceptaciones_lote65() {
        // wee
        let mut e = vec![0u8; 0x25];
        e[0] = b'W';
        e[0x1a] = 0x0a;
        e[WEE_META_OFF..WEE_META_OFF + 10].copy_from_slice(&WEE_META);
        assert!(wee_accept(&e));
        e[0x1a] = 0x00;
        assert!(!wee_accept(&e));

        // wim: cbSize=208, todos size=0 -> calc=208
        let mut w = vec![0u8; 208];
        w[0..8].copy_from_slice(&WIM_HEADER);
        put32le(&mut w, WIM_CBSIZE_OFF, 208);
        assert_eq!(wim_accept(&w), Some(208));
        // offset table: off 1000 size 50 -> max(208, 1050)=1050
        put64le(&mut w, WIM_RH_OFFSET_TABLE, 50);
        put64le(&mut w, WIM_RH_OFFSET_TABLE + 8, 1000);
        assert_eq!(wim_accept(&w), Some(1050));
        // size con byte alto (flags): mascara 7B -> sigue 1050
        put64le(&mut w, WIM_RH_OFFSET_TABLE, 50 | (0xffu64 << 56));
        assert_eq!(wim_accept(&w), Some(1050));
        // offset > MAX -> rechaza
        put64le(&mut w, WIM_RH_XML_DATA, 10);
        put64le(&mut w, WIM_RH_XML_DATA + 8, PHOTOREC_MAX_FILE_SIZE + 1);
        assert_eq!(wim_accept(&w), None);
        // cbSize < 208 -> rechaza
        let mut w2 = vec![0u8; 208];
        put32le(&mut w2, WIM_CBSIZE_OFF, 207);
        assert_eq!(wim_accept(&w2), None);

        // wim_max directo
        assert_eq!(wim_max(100, 0, 208), 208);
        assert_eq!(wim_max(PHOTOREC_MAX_FILE_SIZE + 1, 1, 208), 0);
        assert_eq!(wim_max(1000, 50, 208), 1050);
        assert_eq!(wim_max(10, 5, 208), 208);

        // utfsize
        assert_eq!(utfsize(b"abc\0def"), 3);
        assert_eq!(utfsize(b"abc"), 3);
        assert_eq!(utfsize(&[0xc0, 0x80]), 0);
        assert_eq!(utfsize(b"a\x01b"), 1);
        assert_eq!(utfsize(b"a\xc3\xa9b"), 4);
        assert_eq!(utfsize(b"a\xe2\x82\xacb"), 5);
        // 0xe2 con continuacion invalida cae a ASCII (l=1): consume los 3
        assert_eq!(utfsize(&[0xe2, 0x41, 0x42]), 3);
    }
}
