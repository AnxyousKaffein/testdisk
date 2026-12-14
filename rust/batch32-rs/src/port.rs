//! Puerto Rust de `src/file_lnk.c`, `src/file_logic.c`,
//! `src/file_lso.c` y `src/file_luks.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch31-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `lnk`: firma L+GUID; check exige reserved@0x42 a cero y
//!   `0x4c <= lnk_get_size <= 1048576`. El calculo recorre IDList,
//!   LinkInfo y las 6 cadenas opcionales + bloques extra.
//! - `logic`: firma binaria de 12B; sin chequeo.
//! - `lso`: firma de 14B; fija file_check propio (footer + 0x46).
//! - `luks`: firma LUKS\xba\xbe; check exige version 1..2 (be16@6)
//!   y cipherName[0] alfabetico; min=512.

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
fn le16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2)
        .map(|s| u16::from_le_bytes([s[0], s[1]]))
}
fn be16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2)
        .map(|s| u16::from_be_bytes([s[0], s[1]]))
}

/// `file_hint_lnk` (`src/file_lnk.c:41`).
pub const LNK_HEADER: [u8; 20] = [
    b'L', 0x00, 0x00, 0x00,
    0x01, 0x14, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00,
    0xc0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46,
];
pub const HINT_LNK: FormatHint = FormatHint {
    extension: "lnk",
    description: "MS Windows Link",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &LNK_HEADER,
};
/// Flags SLDF (`src/file_lnk.c:69`).
pub const SLDF_HAS_ID_LIST: u32 = 1;
pub const SLDF_HAS_LINK_INFO: u32 = 2;
pub const SLDF_HAS_NAME: u32 = 4;
pub const SLDF_HAS_RELPATH: u32 = 8;
pub const SLDF_HAS_WORKINGDIR: u32 = 0x10;
pub const SLDF_HAS_ARGS: u32 = 0x20;
pub const SLDF_HAS_ICONLOCATION: u32 = 0x40;
pub const SLDF_UNICODE: u32 = 0x80;
/// Cabecera .lnk = 0x4c; reservado en 0x42 (10 bytes a cero).
pub const LNK_HDR_SIZE: usize = 0x4c;
pub const LNK_RESERVED_OFF: usize = 0x42;
pub const LNK_MAX_SIZE: u64 = 1048576;

/// Transliteracion de `lnk_get_size` (`src/file_lnk.c:86`):
/// recorre las secciones opcionales y los bloques extra;
/// devuelve 0 si algun acceso saldria del buffer o len invalido.
pub fn lnk_get_size(buffer: &[u8]) -> u64 {
    let flags = le32_at(buffer, 0x14).unwrap_or(0);
    let buffer_size = buffer.len();
    let mut i: usize = LNK_HDR_SIZE;
    if i >= buffer_size.saturating_sub(4) {
        return 0;
    }
    if (flags & SLDF_HAS_ID_LIST) != 0 {
        let len = usize::from(le16_at(buffer, i).unwrap_or(0));
        i += 2 + len;
    }
    if i >= buffer_size.saturating_sub(4) {
        return 0;
    }
    if (flags & SLDF_HAS_LINK_INFO) != 0 {
        let len = le32_at(buffer, i).unwrap_or(0);
        if len >= 0x1000_0000 {
            return 0;
        }
        i += len as usize;
    }
    if i >= buffer_size.saturating_sub(2) {
        return 0;
    }
    // Seis cadenas opcionales con la misma forma (len u16, x2 si unicode).
    for flag in [
        SLDF_HAS_NAME,
        SLDF_HAS_RELPATH,
        SLDF_HAS_WORKINGDIR,
        SLDF_HAS_ARGS,
        SLDF_HAS_ICONLOCATION,
    ] {
        if (flags & flag) != 0 {
            let mut len = usize::from(le16_at(buffer, i).unwrap_or(0));
            if (flags & SLDF_UNICODE) != 0 {
                len *= 2;
            }
            i += 2 + len;
        }
        if i >= buffer_size.saturating_sub(2) {
            return 0;
        }
    }
    if i >= buffer_size.saturating_sub(4) {
        return 0;
    }
    loop {
        if i >= buffer_size.saturating_sub(4) {
            return 0;
        }
        let len = le32_at(buffer, i).unwrap_or(0) as usize;
        if len < 4 {
            return (i + 4) as u64;
        }
        if len >= buffer_size.saturating_sub(4) {
            return 0;
        }
        i += len;
        if i >= buffer_size.saturating_sub(4) {
            return 0;
        }
    }
}

/// Aceptacion de `header_check_lnk`: reserved@0x42 a cero y
/// tamano en [0x4c, 1048576]. Devuelve el calc a fijar.
pub fn lnk_accept(buffer: &[u8]) -> Option<u64> {
    if buffer.get(LNK_RESERVED_OFF..LNK_RESERVED_OFF + 10) != Some(&[0u8; 10][..]) {
        return None;
    }
    let len = lnk_get_size(buffer);
    if len < LNK_HDR_SIZE as u64 || len > LNK_MAX_SIZE {
        return None;
    }
    Some(len)
}

/// `file_hint_logic` (`src/file_logic.c:37`).
pub const LOGIC_HEADER: [u8; 12] = [
    0xab, 0xc0, 0x47, 0x13, 0x05, 0x17, 0x00, 0x15, 0x00, 0x04, 0x00, 0x24,
];
pub const HINT_LOGIC: FormatHint = FormatHint {
    extension: "logic",
    description: "Apple Logic Studio",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &LOGIC_HEADER,
};

/// `file_hint_lso` (`src/file_lso.c:37`).
pub const LSO_HEADER: [u8; 14] = [
    0x13, b'G', 0xc0, 0xab, 0x17, 0x05, 0x15, 0x00,
    0x03, 0x00, 0x24, 0x00, 0x24, 0x00,
];
pub const HINT_LSO: FormatHint = FormatHint {
    extension: "lso",
    description: "Logic Platinum File",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &LSO_HEADER,
};
/// Footer de `file_check_lso` con 0x46 extra.
pub const LSO_FOOTER: [u8; 6] = [0xFF, 0xFF, 0xFF, 0x7F, 0x7F, 0x7F];
pub const LSO_FOOTER_EXTRA: u32 = 0x46;

/// `file_hint_luks` (`src/file_luks.c:40`).
pub const LUKS_HEADER: [u8; 6] = [b'L', b'U', b'K', b'S', 0xba, 0xbe];
pub const HINT_LUKS: FormatHint = FormatHint {
    extension: "luks",
    description: "LUKS encrypted file",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &LUKS_HEADER,
};
/// `sizeof(struct luks_phdr)` = 592 (contrato del check).
pub const LUKS_Phdr_SIZE: usize = 592;

/// Aceptacion de `header_check_luks`: version be16@6 en 1..=2 y
/// cipherName[0] (byte 8) alfabetico ASCII.
pub fn luks_accept(buffer: &[u8]) -> bool {
    let version = be16_at(buffer, 6).unwrap_or(0);
    if !(1..=2).contains(&version) {
        return false;
    }
    buffer.get(8).is_some_and(|b| b.is_ascii_alphabetic())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put32le(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }
    fn put16le(b: &mut [u8], off: usize, v: u16) {
        b[off..off + 2].copy_from_slice(&v.to_le_bytes());
    }
    fn put16be(b: &mut [u8], off: usize, v: u16) {
        b[off..off + 2].copy_from_slice(&v.to_be_bytes());
    }

    fn lnk_minimal() -> Vec<u8> {
        // header 0x4c sin flags + bloque terminal len=0 en 0x4c..0x50
        // (buffer 0x60 para pasar las guardas i<bs-4 del C)
        let mut b = vec![0u8; 0x60];
        b[0..4].copy_from_slice(b"L\0\0\0");
        b
    }

    #[test]
    fn hints_lote32() {
        assert_eq!(HINT_LNK.extension, "lnk");
        assert_eq!(HINT_LNK.description, "MS Windows Link");
        assert_eq!(HINT_LNK.signature, &LNK_HEADER);
        assert_eq!(HINT_LNK.signature.len(), 20);
        assert_eq!(LNK_HDR_SIZE, 0x4c);
        assert_eq!(LNK_MAX_SIZE, 1048576);
        assert_eq!(HINT_LOGIC.extension, "logic");
        assert_eq!(HINT_LOGIC.description, "Apple Logic Studio");
        assert_eq!(HINT_LOGIC.signature, &LOGIC_HEADER);
        assert_eq!(HINT_LSO.extension, "lso");
        assert_eq!(HINT_LSO.description, "Logic Platinum File");
        assert_eq!(HINT_LSO.signature, &LSO_HEADER);
        assert_eq!(LSO_FOOTER, [0xFF, 0xFF, 0xFF, 0x7F, 0x7F, 0x7F]);
        assert_eq!(LSO_FOOTER_EXTRA, 0x46);
        assert_eq!(HINT_LUKS.extension, "luks");
        assert_eq!(HINT_LUKS.description, "LUKS encrypted file");
        assert_eq!(HINT_LUKS.signature, &LUKS_HEADER);
        assert_eq!(LUKS_Phdr_SIZE, 592);
        for h in [HINT_LNK, HINT_LOGIC, HINT_LSO, HINT_LUKS] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    #[test]
    fn aceptaciones_lote32() {
        // lnk minimo: sin secciones -> terminal len 0 en 0x4c -> size 0x50
        let b = lnk_minimal();
        assert_eq!(lnk_get_size(&b), 0x50);
        assert_eq!(lnk_accept(&b), Some(0x50));
        // reserved no cero -> rechaza
        let mut b2 = lnk_minimal();
        b2[LNK_RESERVED_OFF] = 1;
        assert_eq!(lnk_accept(&b2), None);
        // con NAME: len 5 ("hola\0" 5 chars) en 0x4c, luego terminal
        let mut b3 = vec![0u8; 0x60];
        b3[0..4].copy_from_slice(b"L\0\0\0");
        put32le(&mut b3, 0x14, SLDF_HAS_NAME);
        put16le(&mut b3, 0x4c, 5);
        b3[0x4c + 2..0x4c + 7].copy_from_slice(b"hola\0");
        assert_eq!(lnk_accept(&b3), Some(0x4c + 2 + 5 + 4));
        // unicode duplica
        let mut b4 = vec![0u8; 0x70];
        b4[0..4].copy_from_slice(b"L\0\0\0");
        put32le(&mut b4, 0x14, SLDF_HAS_NAME | SLDF_UNICODE);
        put16le(&mut b4, 0x4c, 3);
        assert_eq!(lnk_get_size(&b4), 0x4c + 2 + 6 + 4);

        // luks
        let mut l = vec![0u8; 592];
        l[0..6].copy_from_slice(&LUKS_HEADER);
        put16be(&mut l, 6, 1);
        l[8] = b'a';
        assert!(luks_accept(&l));
        put16be(&mut l, 6, 3);
        assert!(!luks_accept(&l));
        put16be(&mut l, 6, 2);
        l[8] = b'5';
        assert!(!luks_accept(&l));
    }
}
