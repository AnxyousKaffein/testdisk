//! Puerto Rust de `src/file_dir.c`, `src/file_dmp.c`,
//! `src/file_dovecot.c` y `src/file_dpx.c`: safe Rust; `lib.rs`
//! exporta bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch10-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `dir`: firma `".          "` (11B); check delega en
//!   `is_fat_directory` (transliterado de `fat_common.c`) y fija
//!   data/file/rename + `time=date_dos2unix(...)` (externa).
//! - `dmp`: firma EXP:V + check `buffer[11]` digito.
//! - `dovecot`: firma de 48 ceros; check rechaza si ya viene de
//!   `data_check_dovecot`; fija min=0x14000 y su doble data_check
//!   con transicion (dovecot -> dovecot2 -> NULL).
//! - `dpx`: firmas SDPX/XPDS; check exige version V1.0 y
//!   file_size>=768; fija calc + Size + time via externa.

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;
/// `DC_CONTINUE=1`, `DC_STOP=2`, `DC_ERROR=3` (`src/filegen.h:45`).
pub const DC_CONTINUE: i32 = 1;
pub const DC_STOP: i32 = 2;
pub const DC_ERROR: i32 = 3;
/// `ATTR_DIR=16`, `ATTR_EXT=15` (`src/fat_common.h`).
pub const ATTR_DIR: u8 = 16;
pub const ATTR_EXT: u8 = 15;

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

/// `file_hint_dir` (`src/file_dir.c:42`): recover=0.
pub const HINT_DIR: FormatHint = FormatHint {
    extension: "fat",
    description: "FAT subdirectory",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 0,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b".          ",
};

/// Transliteracion pura de `is_fat_directory` (`src/fat_common.c:79`):
/// "." + ".." con ATTR_DIR sin ATTR_EXT en ambas entradas.
pub fn is_fat_directory(buffer: &[u8]) -> bool {
    buffer.len() >= 0x40
        && buffer[0] == b'.'
        && &buffer[..11] == b".          "
        && &buffer[0x20..0x20 + 11] == b"..         "
        && buffer[0x0B] != ATTR_EXT
        && (buffer[0x0B] & ATTR_DIR) != 0
        && buffer[0x20 + 0x0B] != ATTR_EXT
        && (buffer[0x20 + 0x0B] & ATTR_DIR) != 0
}

fn le16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2)
        .map(|s| u16::from_le_bytes([s[0], s[1]]))
}

/// `fat_get_cluster_from_entry` (`src/fat_common.c:69`): (hi<<16)|lo
/// con starthi@0x14 y start@0x1A le16.
pub fn fat_cluster(buffer: &[u8]) -> Option<u32> {
    let hi = le16_at(buffer, 0x14)? as u32;
    let lo = le16_at(buffer, 0x1A)? as u32;
    Some((hi << 16) | lo)
}

/// `file_hint_dmp` (`src/file_dmp.c:37`).
pub const DMP_HEADER: [u8; 11] = [
    0x03, 0x00, 0x01, b'E', b'X', b'P', b'O', b'R', b'T', b':', b'V',
];
pub const HINT_DMP: FormatHint = FormatHint {
    extension: "dmp",
    description: "Oracle Dump (export)",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &DMP_HEADER,
};

/// Aceptacion de `header_check_dmp`: `buffer[11]` digito ASCII.
pub fn dmp_accept(buffer: &[u8]) -> bool {
    buffer.get(11).is_some_and(|b| b.is_ascii_digit())
}

/// `file_hint_dovecot` (`src/file_dovecot.c:37`): enable_by_default=0.
pub const DOVECOT_HEADER: [u8; 0x30] = [0; 0x30];
pub const HINT_DOVECOT: FormatHint = FormatHint {
    extension: "dovecot",
    description: "dovecot encrypted files",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 0,
    sig_offset: 0,
    signature: &DOVECOT_HEADER,
};
/// `min_filesize=0x14000` y tope de la fase 1 (`src/file_dovecot.c:115`).
pub const DOVECOT_LIMIT: u64 = 0x14000;

/// `file_hint_dpx` (`src/file_dpx.c:41`): max literal 10 MiB.
pub const DPX_MAX: u64 = 10 * 1024 * 1024;
pub const HINT_DPX: FormatHint = FormatHint {
    extension: "dpx",
    description: "Cineon image file/SMTPE DPX",
    max_filesize: DPX_MAX,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"SDPX", // + "XPDS" salvo FRAMAC (ver lib.rs)
};
/// `sizeof(struct header_dpx)` packed.
pub const DPX_HEADER_SIZE: u64 = 768;
/// Offsets packed: vers@8, file_size@16 (be32), create_time@136.
pub const DPX_VERS_OFF: usize = 8;
pub const DPX_FILE_SIZE_OFF: usize = 16;
pub const DPX_CREATE_TIME_OFF: usize = 136;
pub const DPX_VER10: [u8; 8] = [b'V', b'1', b'.', b'0', 0, 0, 0, 0];

fn be32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4)
        .map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}

/// Aceptacion de `header_check_dpx`: version V1.0 y
/// `be32(file_size) >= 768`; devuelve el calc a fijar.
pub fn dpx_accept(buffer: &[u8]) -> Option<u64> {
    if buffer.get(DPX_VERS_OFF..DPX_VERS_OFF + 8) != Some(&DPX_VER10[..]) {
        return None;
    }
    let size = be32_at(buffer, DPX_FILE_SIZE_OFF)?;
    if u64::from(size) < DPX_HEADER_SIZE {
        None
    } else {
        Some(u64::from(size))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir_buf(attr0: u8, attr1: u8) -> Vec<u8> {
        let mut b = vec![0u8; 64];
        b[..11].copy_from_slice(b".          ");
        b[0x20..0x20 + 11].copy_from_slice(b"..         ");
        b[0x0B] = attr0;
        b[0x20 + 0x0B] = attr1;
        b
    }

    #[test]
    fn hints_lote11() {
        assert_eq!(HINT_DIR.extension, "fat");
        assert_eq!(HINT_DIR.description, "FAT subdirectory");
        assert_eq!(HINT_DIR.recover, 0);
        assert_eq!(HINT_DIR.signature, b".          ");
        assert_eq!(HINT_DIR.signature.len(), 11);
        assert_eq!(HINT_DMP.extension, "dmp");
        assert_eq!(HINT_DMP.description, "Oracle Dump (export)");
        assert_eq!(HINT_DMP.signature, &DMP_HEADER);
        assert_eq!(HINT_DOVECOT.extension, "dovecot");
        assert_eq!(HINT_DOVECOT.description, "dovecot encrypted files");
        assert_eq!(HINT_DOVECOT.enable_by_default, 0);
        assert_eq!(HINT_DOVECOT.signature.len(), 0x30);
        assert!(HINT_DOVECOT.signature.iter().all(|&b| b == 0));
        assert_eq!(DOVECOT_LIMIT, 0x14000);
        assert_eq!(HINT_DPX.extension, "dpx");
        assert_eq!(HINT_DPX.description, "Cineon image file/SMTPE DPX");
        assert_eq!(HINT_DPX.max_filesize, 10 * 1024 * 1024);
        assert_eq!(HINT_DPX.signature, b"SDPX");
        assert_eq!(DPX_HEADER_SIZE, 768);
        for h in [HINT_DIR, HINT_DMP, HINT_DOVECOT] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.sig_offset, 0);
        }
        assert_eq!(HINT_DMP.recover, 1);
        assert_eq!(HINT_DOVECOT.recover, 1);
    }

    #[test]
    fn aceptaciones_lote11() {
        assert!(is_fat_directory(&dir_buf(ATTR_DIR, ATTR_DIR)));
        assert!(is_fat_directory(&dir_buf(ATTR_DIR | 0x20, ATTR_DIR)));
        assert!(!is_fat_directory(&dir_buf(ATTR_EXT, ATTR_DIR)));
        assert!(!is_fat_directory(&dir_buf(ATTR_DIR, 0)));
        assert!(!is_fat_directory(&[0u8; 32]));

        let mut e = dir_buf(ATTR_DIR, ATTR_DIR);
        e[0x14..0x16].copy_from_slice(&7u16.to_le_bytes());
        e[0x1A..0x1C].copy_from_slice(&42u16.to_le_bytes());
        assert_eq!(fat_cluster(&e), Some((7 << 16) | 42));

        let mut d = [0u8; 12];
        d[11] = b'5';
        assert!(dmp_accept(&d));
        d[11] = b'x';
        assert!(!dmp_accept(&d));
        assert!(!dmp_accept(&[0u8; 11]));

        let mut p = vec![0u8; 768];
        p[DPX_VERS_OFF..DPX_VERS_OFF + 8].copy_from_slice(&DPX_VER10);
        p[DPX_FILE_SIZE_OFF..DPX_FILE_SIZE_OFF + 4]
            .copy_from_slice(&768u32.to_be_bytes());
        assert_eq!(dpx_accept(&p), Some(768));
        p[DPX_FILE_SIZE_OFF..DPX_FILE_SIZE_OFF + 4]
            .copy_from_slice(&767u32.to_be_bytes());
        assert_eq!(dpx_accept(&p), None);
        p[DPX_FILE_SIZE_OFF + 3] = 0xFF;
        assert_eq!(dpx_accept(&p), None);
        p[DPX_VERS_OFF] = b'X';
        assert_eq!(dpx_accept(&p), None);
    }
}
