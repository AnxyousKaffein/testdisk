//! Puerto Rust de `src/file_wld.c`, `src/file_wmf.c`,
//! `src/file_wnk.c` y `src/file_woff.c`: safe Rust; `lib.rs`
//! exporta bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch65-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `wld`: firma en offset 1; byte@0xb en 1..=3 selecciona
//!   extension (map/wld+rename/plr).
//! - `wmf`: DOS checks (placeable con reserved==0@16 y
//!   cabecera en 0x16; directo). size=2*le32@6; calc+Size.
//! - `wnk`: sin chequeo.
//! - `woff`: length be32@8 >= 44; reserved be16@14 == 0;
//!   meta/priv dentro del length. calc+Size.

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;
/// `max_filesize=50*1024*1024` de `file_wmf.c:41`.
pub const WMF_MAX_FILESIZE: u64 = 50 * 1024 * 1024;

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

/// `file_hint_wld` (`src/file_wld.c:38`).
pub const WLD_HEADER: [u8; 10] = [
    0x00, 0x00, 0x00, b'r', b'e', b'l', b'o', b'g', b'i', b'c',
];
pub const HINT_WLD: FormatHint = FormatHint {
    extension: "wld",
    description: "Terraria world",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 1,
    signature: &WLD_HEADER,
};
/// Offset del byte de tipo (0xb) y extension resultante.
pub const WLD_TYPE_OFF: usize = 0xb;

/// Extension dinamica de `header_check_wld` segun buffer[0xb];
/// None si fuera de 1..=3 (rechazo) o buffer corto.
pub fn wld_extension(buffer: &[u8]) -> Option<&'static str> {
    match buffer.get(WLD_TYPE_OFF) {
        Some(1) => Some("map"),
        Some(2) => Some("wld"),
        Some(3) => Some("plr"),
        _ => None,
    }
}

/// `file_hint_wmf` (`src/file_wmf.c:38`).
pub const WMF_PLACEABLE_HEADER: [u8; 6] = [0xd7, 0xcd, 0xc6, 0x9a, 0x00, 0x00];
pub const WMF_HEADER: [u8; 6] = [0x01, 0x00, 0x09, 0x00, 0x00, 0x03];
pub const HINT_WMF: FormatHint = FormatHint {
    extension: "wmf",
    description: "Microsoft Windows Metafile",
    max_filesize: WMF_MAX_FILESIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &WMF_PLACEABLE_HEADER,
};
/// `sizeof(struct wmf_header)`=18 (size@6 le32, num_objects@10
/// le16, max_record@12 le32); placeable=22B (reserved@16 le32).
pub const WMF_HEADER_SIZE: usize = 18;
pub const WMF_SIZE_OFF: usize = 6;
pub const WMF_NUMOBJ_OFF: usize = 10;
pub const WMF_MAXREC_OFF: usize = 12;
pub const WMF_PLACEABLE_SIZE: usize = 22;
pub const WMF_PLACEABLE_RESERVED_OFF: usize = 16;

/// Transliteracion de `wmf_check_meta_header` (`src/file_wmf.c:72`):
/// devuelve size (2*le32@6) o 0 si invalido.
pub fn wmf_check_meta_header(hdr: &[u8]) -> u64 {
    let Some(size32) = le32_at(hdr, WMF_SIZE_OFF) else {
        return 0;
    };
    let size = 2 * u64::from(size32);
    if (size as usize) < WMF_HEADER_SIZE {
        return 0;
    }
    let num_objects = u64::from(le16_at(hdr, WMF_NUMOBJ_OFF).unwrap_or(0));
    if num_objects == 0 {
        return 0;
    }
    let max_record = u64::from(le32_at(hdr, WMF_MAXREC_OFF).unwrap_or(0));
    // (uint64_t)2 * max_record + num_objects - 1 >= size -> rechaza
    if 2 * max_record + num_objects - 1 >= size {
        return 0;
    }
    size
}

/// Aceptacion de `header_check_wmf` (directo): calc o None.
pub fn wmf_accept(buffer: &[u8]) -> Option<u64> {
    if buffer.len() < WMF_HEADER_SIZE {
        return None;
    }
    let size = wmf_check_meta_header(buffer);
    if size == 0 { None } else { Some(size) }
}

/// Aceptacion de `header_check_wmf_placeable`: reserved le32@16
/// == 0 y cabecera valida en 0x16; calc = 0x16 + size.
pub fn wmf_placeable_accept(buffer: &[u8]) -> Option<u64> {
    if buffer.len() < WMF_PLACEABLE_SIZE + WMF_HEADER_SIZE {
        return None;
    }
    if le32_at(buffer, WMF_PLACEABLE_RESERVED_OFF) != Some(0) {
        return None;
    }
    let size = wmf_check_meta_header(buffer.get(0x16..)?);
    if size == 0 {
        return None;
    }
    Some(0x16 + size)
}

/// `file_hint_wnk` (`src/file_wnk.c:37`).
pub const WNK_HEADER: [u8; 6] = [b'R', b'P', b'K', b'W', b'I', 0x02];
pub const HINT_WNK: FormatHint = FormatHint {
    extension: "wnk",
    description: "Wink",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &WNK_HEADER,
};

/// `file_hint_woff` (`src/file_woff.c:38`).
pub const HINT_WOFF: FormatHint = FormatHint {
    extension: "woff",
    description: "Web Open Font Format",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"wOFF",
};
/// `sizeof(struct WOFFHeader)`=44 (packed): length@8 be32,
/// reserved@14 be16, metaOffset@24, metaLength@28,
/// privOffset@36, privLength@40 (todos be32).
pub const WOFF_HEADER_SIZE: usize = 44;
pub const WOFF_LENGTH_OFF: usize = 8;
pub const WOFF_RESERVED_OFF: usize = 14;
pub const WOFF_META_OFFSET_OFF: usize = 24;
pub const WOFF_META_LENGTH_OFF: usize = 28;
pub const WOFF_PRIV_OFFSET_OFF: usize = 36;
pub const WOFF_PRIV_LENGTH_OFF: usize = 40;

/// Aceptacion de `header_check_woff`: calc=length o None.
pub fn woff_accept(buffer: &[u8]) -> Option<u64> {
    if buffer.len() < WOFF_HEADER_SIZE {
        return None;
    }
    let length = be32_at(buffer, WOFF_LENGTH_OFF)?;
    if (length as usize) < WOFF_HEADER_SIZE {
        return None;
    }
    let meta_offset = be32_at(buffer, WOFF_META_OFFSET_OFF)?;
    let meta_length = be32_at(buffer, WOFF_META_LENGTH_OFF)?;
    let priv_offset = be32_at(buffer, WOFF_PRIV_OFFSET_OFF)?;
    let priv_length = be32_at(buffer, WOFF_PRIV_LENGTH_OFF)?;
    if meta_offset > 0 && (meta_offset as usize) < WOFF_HEADER_SIZE {
        return None;
    }
    if priv_offset > 0 && (priv_offset as usize) < WOFF_HEADER_SIZE {
        return None;
    }
    if u64::from(meta_offset) + u64::from(meta_length) > u64::from(length)
        || u64::from(priv_offset) + u64::from(priv_length) > u64::from(length)
    {
        return None;
    }
    if be16_at(buffer, WOFF_RESERVED_OFF) != Some(0) {
        return None;
    }
    Some(u64::from(length))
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

    fn wmf_buf() -> Vec<u8> {
        // size=50 -> 100; num_objects=4; max_record=10:
        // 2*10+4-1=23 < 100 -> valido
        let mut b = vec![0u8; 18];
        b[0] = 0x01;
        b[0x04] = 0x09;
        b[0x05] = 0x03;
        put32le(&mut b, WMF_SIZE_OFF, 50);
        put16le(&mut b, WMF_NUMOBJ_OFF, 4);
        put32le(&mut b, WMF_MAXREC_OFF, 10);
        b
    }

    #[test]
    fn hints_lote66() {
        assert_eq!(HINT_WLD.extension, "wld");
        assert_eq!(HINT_WLD.description, "Terraria world");
        assert_eq!(HINT_WLD.sig_offset, 1);
        assert_eq!(HINT_WLD.signature, &WLD_HEADER);
        assert_eq!(WLD_TYPE_OFF, 0xb);
        assert_eq!(HINT_WMF.extension, "wmf");
        assert_eq!(HINT_WMF.description, "Microsoft Windows Metafile");
        assert_eq!(HINT_WMF.max_filesize, WMF_MAX_FILESIZE);
        assert_eq!(WMF_HEADER_SIZE, 18);
        assert_eq!(WMF_SIZE_OFF, 6);
        assert_eq!(WMF_NUMOBJ_OFF, 10);
        assert_eq!(WMF_MAXREC_OFF, 12);
        assert_eq!(WMF_PLACEABLE_SIZE, 22);
        assert_eq!(WMF_PLACEABLE_RESERVED_OFF, 16);
        assert_eq!(WMF_PLACEABLE_HEADER[0], 0xd7);
        assert_eq!(HINT_WNK.extension, "wnk");
        assert_eq!(HINT_WNK.description, "Wink");
        assert_eq!(HINT_WNK.signature, &WNK_HEADER);
        assert_eq!(HINT_WOFF.extension, "woff");
        assert_eq!(HINT_WOFF.description, "Web Open Font Format");
        assert_eq!(HINT_WOFF.signature, b"wOFF");
        assert_eq!(WOFF_HEADER_SIZE, 44);
        assert_eq!(WOFF_LENGTH_OFF, 8);
        assert_eq!(WOFF_RESERVED_OFF, 14);
        assert_eq!(WOFF_META_OFFSET_OFF, 24);
        assert_eq!(WOFF_PRIV_OFFSET_OFF, 36);
        for h in [HINT_WLD, HINT_WNK, HINT_WOFF] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    #[test]
    fn aceptaciones_lote66() {
        // wld: extensiones por byte@0xb
        let mut w = vec![0u8; 0xc];
        w[1..11].copy_from_slice(&WLD_HEADER);
        w[0xb] = 1;
        assert_eq!(wld_extension(&w), Some("map"));
        w[0xb] = 2;
        assert_eq!(wld_extension(&w), Some("wld"));
        w[0xb] = 3;
        assert_eq!(wld_extension(&w), Some("plr"));
        w[0xb] = 0;
        assert_eq!(wld_extension(&w), None);
        w[0xb] = 4;
        assert_eq!(wld_extension(&w), None);

        // wmf directo
        assert_eq!(wmf_accept(&wmf_buf()), Some(100));
        let mut b = wmf_buf();
        put16le(&mut b, WMF_NUMOBJ_OFF, 0);
        assert_eq!(wmf_accept(&b), None);
        let mut c = wmf_buf();
        put32le(&mut c, WMF_MAXREC_OFF, 60); // 2*60+4-1=123 >= 100
        assert_eq!(wmf_accept(&c), None);
        let mut d = wmf_buf();
        put32le(&mut d, WMF_SIZE_OFF, 8); // size=16 < 18
        assert_eq!(wmf_accept(&d), None);

        // wmf placeable: calc = 0x16 + 100 = 122
        let mut p = vec![0u8; 0x16 + 18];
        p[0..6].copy_from_slice(&WMF_PLACEABLE_HEADER);
        p[0x16..0x16 + 18].copy_from_slice(&wmf_buf());
        assert_eq!(wmf_placeable_accept(&p), Some(122));
        put32le(&mut p, WMF_PLACEABLE_RESERVED_OFF, 1);
        assert_eq!(wmf_placeable_accept(&p), None);

        // woff
        let mut f = vec![0u8; 44];
        f[0..4].copy_from_slice(b"wOFF");
        put32be(&mut f, WOFF_LENGTH_OFF, 1000);
        put16be(&mut f, WOFF_RESERVED_OFF, 0);
        assert_eq!(woff_accept(&f), Some(1000));
        put16be(&mut f, WOFF_RESERVED_OFF, 1);
        assert_eq!(woff_accept(&f), None);
        put16be(&mut f, WOFF_RESERVED_OFF, 0);
        put32be(&mut f, WOFF_META_OFFSET_OFF, 20); // 0<20<44
        assert_eq!(woff_accept(&f), None);
        put32be(&mut f, WOFF_META_OFFSET_OFF, 44);
        put32be(&mut f, WOFF_META_LENGTH_OFF, 2000); // 44+2000 > 1000
        assert_eq!(woff_accept(&f), None);
    }
}
