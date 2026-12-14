//! Puerto Rust de `src/file_wpb.c`, `src/file_wpd.c`,
//! `src/file_wtv.c` y `src/file_wv.c`: safe Rust; `lib.rs`
//! exporta bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch66-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `wpb`: sin chequeo.
//! - `wpd`: tres ramas (WP6 minor==0 solo min>=20; WP6.1+
//!   calc=documentSize con guardas; WP5/MAC solo min>=20).
//! - `wtv`: block le32@0x5c != 0; calc=block<<12; guarda
//!   con header_ignored_adv si el recovery viejo es ttv.
//! - `wv`: block_index le32@16 == 0 y 32<=ckSize+8;
//!   min=ckSize+8; data propio si blocksize>=8.

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;
/// `max_filesize=100*1024*1024` de `file_wv.c:41`.
pub const WV_MAX_FILESIZE: u64 = 100 * 1024 * 1024;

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

/// `file_hint_wpb` (`src/file_wpb.c:37`).
pub const WPB_HEADER: [u8; 8] = [b'W', b'P', b'B', b'2', 0x00, 0x00, 0x00, 0x00];
pub const HINT_WPB: FormatHint = FormatHint {
    extension: "wpb",
    description: "OpenCanvas",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &WPB_HEADER,
};

/// `file_hint_wpd` (`src/file_wpd.c:38`).
pub const WPD_HEADER: [u8; 4] = [0xff, b'W', b'P', b'C'];
pub const HINT_WPD: FormatHint = FormatHint {
    extension: "wpd",
    description: "Corel Documents",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &WPD_HEADER,
};
/// `sizeof(struct wpd_hdr)`=24: documentOffset@4 le32,
/// productType@8, fileType@9, majorVersion@10, minorVersion@11,
/// documentSize@20 le32 (medidos con offsetof).
pub const WPD_HEADER_SIZE: usize = 24;
pub const WPD_DOC_OFFSET_OFF: usize = 4;
pub const WPD_FILE_TYPE_OFF: usize = 9;
pub const WPD_MAJOR_OFF: usize = 10;
pub const WPD_MINOR_OFF: usize = 11;
pub const WPD_DOC_SIZE_OFF: usize = 20;

/// Resultado de aceptar un WPD: solo min o calc+Size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WpdAccept {
    MinOnly(u64),
    Calc(u64),
}

/// Aceptacion de `header_check_wpd` (sin el reset, que vive en lib.rs).
pub fn wpd_accept(buffer: &[u8]) -> Option<WpdAccept> {
    if buffer.len() < WPD_HEADER_SIZE {
        return None;
    }
    let document_offset = le32_at(buffer, WPD_DOC_OFFSET_OFF)?;
    let file_type = buffer[WPD_FILE_TYPE_OFF];
    let major = buffer[WPD_MAJOR_OFF];
    let minor = buffer[WPD_MINOR_OFF];
    if file_type == 0x0a && major == 0x02 {
        if minor == 0 {
            /* WP 6 */
            if document_offset < 20 {
                return None;
            }
            return Some(WpdAccept::MinOnly(u64::from(document_offset)));
        }
        let document_size = le32_at(buffer, WPD_DOC_SIZE_OFF)?;
        if (document_offset as usize) < WPD_HEADER_SIZE || document_size < document_offset {
            return None;
        }
        return Some(WpdAccept::Calc(u64::from(document_size)));
    }
    if (file_type == 0x0a && major == 0x00)
        || (file_type == 0x2c && (0x02..=0x04).contains(&major))
    {
        /* WP5 / WP MAC */
        if document_offset < 20 {
            return None;
        }
        return Some(WpdAccept::MinOnly(u64::from(document_offset)));
    }
    None
}

/// `file_hint_wtv` (`src/file_wtv.c:38`).
pub const WTV_HEADER: [u8; 16] = [
    0xb7, 0xd8, 0x00, b' ', b'7', b'I', 0xda, 0x11, 0xa6, b'N', 0x00, 0x07,
    0xe9, 0x5e, 0xad, 0x8d,
];
pub const HINT_WTV: FormatHint = FormatHint {
    extension: "wtv",
    description: "Windows Media Center TV",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &WTV_HEADER,
};
/// Offset del bloque le32 (0x5c); calc = block << 12.
pub const WTV_BLOCK_OFF: usize = 0x5c;

/// Aceptacion de `header_check_wtv` (sin la guarda, que vive en
/// lib.rs por identidad de hint): calc o None.
pub fn wtv_accept(buffer: &[u8]) -> Option<u64> {
    let block = le32_at(buffer, WTV_BLOCK_OFF)?;
    if block == 0 {
        return None;
    }
    Some(u64::from(block) << 12)
}

/// `file_hint_wv` (`src/file_wv.c:38`).
pub const WV_HEADER: [u8; 4] = [b'w', b'v', b'p', b'k'];
pub const HINT_WV: FormatHint = FormatHint {
    extension: "wv",
    description: "WavPack, Hybrid Lossless Wavefile Compressor",
    max_filesize: WV_MAX_FILESIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &WV_HEADER,
};
/// `sizeof(WavpackHeader)`=32: ckSize@4 le32, block_index@16 le32.
pub const WV_HEADER_SIZE: usize = 32;
pub const WV_CKSIZE_OFF: usize = 4;
pub const WV_BLOCK_INDEX_OFF: usize = 16;

/// Aceptacion de `header_check_wv`: min=ckSize+8 o None.
pub fn wv_accept(buffer: &[u8]) -> Option<u64> {
    if buffer.len() < WV_HEADER_SIZE {
        return None;
    }
    let ck_size = le32_at(buffer, WV_CKSIZE_OFF)?;
    if le32_at(buffer, WV_BLOCK_INDEX_OFF) != Some(0) {
        return None;
    }
    if (WV_HEADER_SIZE as u64) > u64::from(ck_size) + 8 {
        return None;
    }
    Some(u64::from(ck_size) + 8)
}

/// Suma de un bloque WavPack en `buffer[i..]`: 8+ckSize si
/// "wvpk", APEv2 (le32@i+12 + 32), ID3v1 128, o None.
pub fn wv_block_add(buffer: &[u8], i: usize) -> Option<u64> {
    if buffer.get(i..i + 4) == Some(&WV_HEADER[..]) {
        let ck = u64::from(le32_at(buffer, i + WV_CKSIZE_OFF)?);
        return Some(8 + ck);
    }
    if buffer.get(i..i + 8) == Some(&b"APETAGEX"[..]) {
        let size = le32_at(buffer, i + 12)?;
        return Some(u64::from(size) + 32);
    }
    if buffer.get(i..i + 3) == Some(&b"TAG"[..]) {
        return Some(128);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put32le(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }

    fn wpd_buf(file_type: u8, major: u8, minor: u8, doc_off: u32, doc_size: u32) -> Vec<u8> {
        let mut b = vec![0u8; 24];
        b[0..4].copy_from_slice(&WPD_HEADER);
        put32le(&mut b, WPD_DOC_OFFSET_OFF, doc_off);
        b[WPD_FILE_TYPE_OFF] = file_type;
        b[WPD_MAJOR_OFF] = major;
        b[WPD_MINOR_OFF] = minor;
        put32le(&mut b, WPD_DOC_SIZE_OFF, doc_size);
        b
    }

    #[test]
    fn hints_lote67() {
        assert_eq!(HINT_WPB.extension, "wpb");
        assert_eq!(HINT_WPB.description, "OpenCanvas");
        assert_eq!(HINT_WPB.signature, &WPB_HEADER);
        assert_eq!(HINT_WPD.extension, "wpd");
        assert_eq!(HINT_WPD.description, "Corel Documents");
        assert_eq!(HINT_WPD.signature, &WPD_HEADER);
        assert_eq!(WPD_HEADER_SIZE, 24);
        assert_eq!(WPD_DOC_OFFSET_OFF, 4);
        assert_eq!(WPD_FILE_TYPE_OFF, 9);
        assert_eq!(WPD_MAJOR_OFF, 10);
        assert_eq!(WPD_MINOR_OFF, 11);
        assert_eq!(WPD_DOC_SIZE_OFF, 20);
        assert_eq!(HINT_WTV.extension, "wtv");
        assert_eq!(HINT_WTV.description, "Windows Media Center TV");
        assert_eq!(HINT_WTV.signature, &WTV_HEADER);
        assert_eq!(WTV_BLOCK_OFF, 0x5c);
        assert_eq!(HINT_WV.extension, "wv");
        assert_eq!(HINT_WV.description, "WavPack, Hybrid Lossless Wavefile Compressor");
        assert_eq!(HINT_WV.max_filesize, WV_MAX_FILESIZE);
        assert_eq!(HINT_WV.signature, &WV_HEADER);
        assert_eq!(WV_HEADER_SIZE, 32);
        assert_eq!(WV_CKSIZE_OFF, 4);
        assert_eq!(WV_BLOCK_INDEX_OFF, 16);
        for h in [HINT_WPB, HINT_WPD, HINT_WTV] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    #[test]
    fn aceptaciones_lote67() {
        // wpd WP6 minor=0: solo min si doc_off>=20
        assert_eq!(
            wpd_accept(&wpd_buf(0x0a, 0x02, 0x00, 20, 0)),
            Some(WpdAccept::MinOnly(20))
        );
        assert_eq!(wpd_accept(&wpd_buf(0x0a, 0x02, 0x00, 19, 0)), None);
        // wpd WP6.1+: calc=documentSize (doc_off>=24 y doc_size>=doc_off)
        assert_eq!(
            wpd_accept(&wpd_buf(0x0a, 0x02, 0x01, 24, 1000)),
            Some(WpdAccept::Calc(1000))
        );
        assert_eq!(wpd_accept(&wpd_buf(0x0a, 0x02, 0x01, 23, 1000)), None);
        assert_eq!(wpd_accept(&wpd_buf(0x0a, 0x02, 0x01, 24, 23)), None);
        // wpd WP5: solo min
        assert_eq!(
            wpd_accept(&wpd_buf(0x0a, 0x00, 0x00, 20, 0)),
            Some(WpdAccept::MinOnly(20))
        );
        // wpd MAC: fileType 0x2c major 2..=4
        assert_eq!(
            wpd_accept(&wpd_buf(0x2c, 0x04, 0x00, 42, 0)),
            Some(WpdAccept::MinOnly(42))
        );
        assert_eq!(wpd_accept(&wpd_buf(0x2c, 0x05, 0x00, 42, 0)), None);
        assert_eq!(wpd_accept(&wpd_buf(0x0a, 0x01, 0x00, 42, 0)), None);

        // wtv
        let mut t = vec![0u8; 0x60];
        t[0..16].copy_from_slice(&WTV_HEADER);
        assert_eq!(wtv_accept(&t), None);
        put32le(&mut t, WTV_BLOCK_OFF, 3);
        assert_eq!(wtv_accept(&t), Some(3 << 12));

        // wv
        let mut v = vec![0u8; 32];
        v[0..4].copy_from_slice(&WV_HEADER);
        put32le(&mut v, WV_CKSIZE_OFF, 24); // 24+8=32 ok
        assert_eq!(wv_accept(&v), Some(32));
        put32le(&mut v, WV_CKSIZE_OFF, 23); // 31 < 32
        assert_eq!(wv_accept(&v), None);
        put32le(&mut v, WV_CKSIZE_OFF, 24);
        put32le(&mut v, WV_BLOCK_INDEX_OFF, 1);
        assert_eq!(wv_accept(&v), None);

        // wv_block_add
        let mut a = vec![0u8; 32];
        a[0..4].copy_from_slice(&WV_HEADER);
        put32le(&mut a, WV_CKSIZE_OFF, 100);
        assert_eq!(wv_block_add(&a, 0), Some(108));
        let mut p = vec![0u8; 16];
        p[0..8].copy_from_slice(b"APETAGEX");
        put32le(&mut p, 12, 68);
        assert_eq!(wv_block_add(&p, 0), Some(100));
        let mut g = vec![0u8; 3];
        g[0..3].copy_from_slice(b"TAG");
        assert_eq!(wv_block_add(&g, 0), Some(128));
        assert_eq!(wv_block_add(&[0u8; 8], 0), None);
    }
}
