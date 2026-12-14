//! Puerto Rust de `src/file_jks.c`, `src/file_kdbx.c`,
//! `src/file_key.c` y `src/file_ldf.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch30-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `jks`: firma FEED... v2; check exige nbr_of_entries!=0 (be32@8);
//!   min=12+4+2+8=26.
//! - `kdbx`: firma KeePass; min=124, sin chequeo de contenido.
//! - `key`: firma hex ASCII de 16B; calc FIJO 32 + Size.
//! - `ldf`: firma cabecera SQL; check compara 28 bytes exactos
//!   (incluidos ceros y 02@0x16, 63@0x18); sin calc.
//! Nota: `file_jpg.c` (2923 lineas) tiene validador propio en el
//! carver Rust y va en bloque separado; `file_lnk.c` (264) en el
//! siguiente lote.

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

fn be32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4)
        .map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}

/// `file_hint_jks` (`src/file_jks.c:38`).
pub const JKS_HEADER: [u8; 8] = [0xfe, 0xed, 0xfe, 0xed, 0x00, 0x00, 0x00, 0x02];
pub const HINT_JKS: FormatHint = FormatHint {
    extension: "jks",
    description: "Java Keystore",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &JKS_HEADER,
};
/// `min_filesize = sizeof(jks_header)+4+2+8 = 26`.
pub const JKS_MIN: u64 = 26;

/// Aceptacion de `header_check_jks`: `be32(nbr_of_entries@8) != 0`.
pub fn jks_accept(buffer: &[u8]) -> bool {
    be32_at(buffer, 8).is_some_and(|v| v != 0)
}

/// `file_hint_kdbx` (`src/file_kdbx.c:37`).
pub const KDBX_HEADER: [u8; 8] = [0x03, 0xd9, 0xa2, 0x9a, 0x67, 0xfb, 0x4b, 0xb5];
pub const HINT_KDBX: FormatHint = FormatHint {
    extension: "kdbx",
    description: "KeePassX",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &KDBX_HEADER,
};
/// `min_filesize=124` de `header_check_kdbx`.
pub const KDBX_MIN: u64 = 124;

/// `file_hint_key` (`src/file_key.c:37`).
pub const HINT_KEY: FormatHint = FormatHint {
    extension: "key",
    description: "Synology AES key",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"323382b3c4f1c6d2",
};
/// `calculated_file_size=32` fijo de `header_check_key`.
pub const KEY_CALC: u64 = 32;

/// `file_hint_ldf` (`src/file_ldf.c:37`).
pub const LDF_HEADER: [u8; 4] = [0x01, 0x0f, 0x00, 0x00];
pub const HINT_LDF: FormatHint = FormatHint {
    extension: "ldf",
    description: "Microsoft SQL Server Log Data File",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &LDF_HEADER,
};

/// Patron completo de 28 bytes que exige `header_check_ldf`
/// (`src/file_ldf.c:55`).
pub const LDF_PATTERN: [u8; 0x1c] = [
    0x01, 0x0f, 0x00, 0x00, // 00..03 (04..07 libres en el C)
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00,
    0x63, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00,
];

/// Aceptacion de `header_check_ldf`: los 28 bytes del patron
/// (los offsets 4..8 no se comparan en el C).
pub fn ldf_accept(buffer: &[u8]) -> bool {
    let pat_ok = |off: usize, want: u8| buffer.get(off) == Some(&want);
    pat_ok(0x00, 0x01) && pat_ok(0x01, 0x0f) && pat_ok(0x02, 0x00) && pat_ok(0x03, 0x00)
        && pat_ok(0x08, 0x00) && pat_ok(0x09, 0x00) && pat_ok(0x0a, 0x00) && pat_ok(0x0b, 0x00)
        && pat_ok(0x0c, 0x00) && pat_ok(0x0d, 0x00) && pat_ok(0x0e, 0x00) && pat_ok(0x0f, 0x00)
        && pat_ok(0x10, 0x00) && pat_ok(0x11, 0x00) && pat_ok(0x12, 0x00) && pat_ok(0x13, 0x00)
        && pat_ok(0x14, 0x00) && pat_ok(0x15, 0x00) && pat_ok(0x16, 0x02) && pat_ok(0x17, 0x00)
        && pat_ok(0x18, 0x63) && pat_ok(0x19, 0x00) && pat_ok(0x1A, 0x00) && pat_ok(0x1B, 0x00)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put32be(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_be_bytes());
    }

    #[test]
    fn hints_lote31() {
        assert_eq!(HINT_JKS.extension, "jks");
        assert_eq!(HINT_JKS.description, "Java Keystore");
        assert_eq!(HINT_JKS.signature, &JKS_HEADER);
        assert_eq!(JKS_MIN, 26);
        assert_eq!(HINT_KDBX.extension, "kdbx");
        assert_eq!(HINT_KDBX.description, "KeePassX");
        assert_eq!(HINT_KDBX.signature, &KDBX_HEADER);
        assert_eq!(KDBX_MIN, 124);
        assert_eq!(HINT_KEY.extension, "key");
        assert_eq!(HINT_KEY.description, "Synology AES key");
        assert_eq!(HINT_KEY.signature, b"323382b3c4f1c6d2");
        assert_eq!(HINT_KEY.signature.len(), 16);
        assert_eq!(KEY_CALC, 32);
        assert_eq!(HINT_LDF.extension, "ldf");
        assert_eq!(HINT_LDF.description, "Microsoft SQL Server Log Data File");
        assert_eq!(HINT_LDF.signature, &LDF_HEADER);
        for h in [HINT_JKS, HINT_KDBX, HINT_KEY, HINT_LDF] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    #[test]
    fn aceptaciones_lote31() {
        let mut j = [0u8; 12];
        j[0..8].copy_from_slice(&JKS_HEADER);
        put32be(&mut j, 8, 3);
        assert!(jks_accept(&j));
        put32be(&mut j, 8, 0);
        assert!(!jks_accept(&j));
        assert!(!jks_accept(&[0u8; 8]));

        let mut l = vec![0xAAu8; 0x1c];
        l[0x00] = 0x01;
        l[0x01] = 0x0f;
        l[0x02] = 0x00;
        l[0x03] = 0x00;
        // 04..07 libres (quedan 0xAA): el C no los compara
        for i in 0x08..0x1c {
            l[i] = 0x00;
        }
        l[0x16] = 0x02;
        l[0x18] = 0x63;
        assert!(ldf_accept(&l));
        l[0x16] = 0x00;
        assert!(!ldf_accept(&l));
        l[0x16] = 0x02;
        l[0x18] = 0x00;
        assert!(!ldf_accept(&l));
    }
}
