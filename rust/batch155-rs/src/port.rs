//! Puerto Rust de `file_a.c`, `file_bin.c` y
//! `file_kdb.c`: safe Rust; `lib.rs` exporta bajo los
//! nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para
//! verificacion contra el C enlazado (mismo patron
//! que `batch31-rs`).
//!
//! `file_list.c` (registro central `array_file_enable`)
//! es tabla de datos pura: se verifica por contenido
//! enlazado en el harness (orden y terminador NULL),
//! sin puerto Rust duplicado.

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

/// `file_hint_a` (`src/file_a.c:37`).
pub const A_HEADER: [u8; 8] = [b'!', b'<', b'a', b'r', b'c', b'h', b'>', b'\n'];
pub const A_HEADER_DEBIAN: [u8; 14] = [
    b'!', b'<', b'a', b'r', b'c', b'h', b'>', b'\n', b'd', b'e', b'b', b'i', b'a', b'n',
];
pub const A_MAGIC: [u8; 2] = [0x60, 0x0A];
pub const HINT_A: FormatHint = FormatHint {
    extension: "a",
    description: "Unix Archive/Debian package",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &A_HEADER,
};

/// Aceptacion de `header_check_a`: magic ar en offset 8+58=66.
pub fn a_accept(buffer: &[u8]) -> bool {
    buffer.get(66..68) == Some(&A_MAGIC)
}

/// `file_hint_bin` (`src/file_bin.c:38`).
pub const BIN_HEADER: [u8; 13] = [
    0x07, 0x00, 0x07, 0x09, b'T', b'a', b'T', b'i', b'c', b'k', b'e', b't', b's',
];
pub const HINT_BIN: FormatHint = FormatHint {
    extension: "bin",
    description: "DINO",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 6,
    signature: &BIN_HEADER,
};
/// `min_filesize=65` de `header_check_bin`.
pub const BIN_MIN: u64 = 65;

/// Aceptacion de `header_check_bin`: size le32@2 >= 65.
pub fn bin_accept(buffer: &[u8]) -> Option<u32> {
    let b = buffer.get(2..6)?;
    let size = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    if size < 65 {
        None
    } else {
        Some(size)
    }
}

/// `file_hint_kdb` (`src/file_kdb.c:37`).
pub const KDB_HEADER: [u8; 8] = [0x03, 0xd9, 0xa2, 0x9a, 0x65, 0xfb, 0x4b, 0xb5];
pub const HINT_KDB: FormatHint = FormatHint {
    extension: "kdb",
    description: "KeePassX",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &KDB_HEADER,
};
/// `min_filesize=124` de `header_check_kdb` (sin chequeo de contenido).
pub const KDB_MIN: u64 = 124;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hints_lote155() {
        assert_eq!(HINT_A.extension, "a");
        assert_eq!(HINT_A.description, "Unix Archive/Debian package");
        assert_eq!(HINT_A.signature, &A_HEADER);
        assert_eq!(HINT_BIN.extension, "bin");
        assert_eq!(HINT_BIN.description, "DINO");
        assert_eq!(HINT_BIN.sig_offset, 6);
        assert_eq!(HINT_BIN.signature, &BIN_HEADER);
        assert_eq!(HINT_KDB.extension, "kdb");
        assert_eq!(HINT_KDB.description, "KeePassX");
        assert_eq!(HINT_KDB.signature, &KDB_HEADER);
        assert_eq!(KDB_MIN, 124);
        assert_eq!(BIN_MIN, 65);
        for h in [HINT_A, HINT_BIN, HINT_KDB] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    #[test]
    fn aceptaciones_lote155() {
        let mut a = [0u8; 128];
        a[66] = 0x60;
        a[67] = 0x0A;
        assert!(a_accept(&a));
        a[66] = 0;
        assert!(!a_accept(&a));
        let mut b = [0u8; 32];
        b[2..6].copy_from_slice(&100u32.to_le_bytes());
        assert_eq!(bin_accept(&b), Some(100));
        b[2..6].copy_from_slice(&10u32.to_le_bytes());
        assert_eq!(bin_accept(&b), None);
    }
}
