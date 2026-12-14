//! Puerto Rust de `src/file_ctg.c`, `src/file_cwk.c`,
//! `src/file_dar.c` y `src/file_dat.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch7-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `ctg`: firma `:\DCIM\` (7B) en offset 1; hint con
//!   `max_filesize=4634` y `recover=0` (solo cataloga, no recupera).
//! - `cwk`: firma `BOBO` en offset 4; check exige
//!   `reserved0(be64@12)==0` y `reserved1(be16@20)==1` (packed 50B);
//!   fija `file_check_cwk` (footer `f0f1f2f3` + 4).
//! - `dar`: firma `\0\0\0\x7b` en 0; check exige
//!   `buffer[0xe] in {N,T}` y `buffer[0xf] in {N,S}` (requiere >=16).
//! - `dat`: DOS checks con la misma extension: `dat` (min=8, sin
//!   chequeo) y `datIE` (size le32@0x1c >= 0x20, min=0x20). Dos
//!   registros: firma de 8B en 0 (dat) y de ? en 0x?? — ver lib.rs.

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

/// `file_hint_ctg` (`src/file_ctg.c:37`): max 4634, recover=0.
pub const CTG_HEADER: [u8; 7] = [b':', b'\\', b'D', b'C', b'I', b'M', b'\\'];
pub const HINT_CTG: FormatHint = FormatHint {
    extension: "ctg",
    description: "Canon catalog",
    max_filesize: 4634,
    recover: 0,
    enable_by_default: 1,
    sig_offset: 1,
    signature: &CTG_HEADER,
};

/// `file_hint_cwk` (`src/file_cwk.c:37`): max 200 MiB.
pub const HINT_CWK: FormatHint = FormatHint {
    extension: "cwk",
    description: "AppleWorks",
    max_filesize: 200 * 1024 * 1024,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 4,
    signature: b"BOBO",
};

fn be16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2)
        .map(|s| u16::from_be_bytes([s[0], s[1]]))
}
fn be64_at(b: &[u8], off: usize) -> Option<u64> {
    b.get(off..off + 8).map(|s| {
        u64::from_be_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]])
    })
}

/// Aceptacion de `header_check_cwk`: reserved0==0 y reserved1==1
/// (packed: r0 en 12, r1 en 20; requiere >=50B por contrato).
pub fn cwk_accept(buffer: &[u8]) -> bool {
    be64_at(buffer, 12) == Some(0) && be16_at(buffer, 20) == Some(1)
}

/// Footer de `file_check_cwk`: `{f0,f1,f2,f3}` con 4 extra.
pub const CWK_FOOTER: [u8; 4] = [0xf0, 0xf1, 0xf2, 0xf3];
pub const CWK_FOOTER_EXTRA: u32 = 4;

/// `file_hint_dar` (`src/file_dar.c:37`).
pub const DAR_HEADER: [u8; 4] = [0, 0, 0, 0x7b];
pub const HINT_DAR: FormatHint = FormatHint {
    extension: "dar",
    description: "dar archive",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &DAR_HEADER,
};

/// Aceptacion de `header_check_dar`: bytes 14/15 en {N,T}x{N,S}.
pub fn dar_accept(buffer: &[u8]) -> bool {
    buffer.len() >= 16
        && (buffer[0xe] == b'N' || buffer[0xe] == b'T')
        && (buffer[0xf] == b'N' || buffer[0xf] == b'S')
}

/// `file_hint_dat` (`src/file_dat.c:37`): max 2 MiB.
pub const HINT_DAT: FormatHint = FormatHint {
    extension: "dat",
    description: "IE History, Glavna Knjiga account data",
    max_filesize: 2 * 1024 * 1024,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &[], // la firma real va en lib.rs (doble registro)
};

/// `min_filesize` de `header_check_dat` (sin chequeo).
pub const DAT_MIN: u64 = 8;
/// `min_filesize` de `header_check_datIE`.
pub const DATIE_MIN: u64 = 0x20;

/// Aceptacion de `header_check_datIE`: size le32@0x1c >= 0x20.
pub fn datie_accept(buffer: &[u8]) -> Option<u64> {
    let size = buffer
        .get(0x1c..0x20)
        .map(|s| u64::from(u32::from_le_bytes([s[0], s[1], s[2], s[3]])))?;
    if size < 0x20 {
        None
    } else {
        Some(size)
    }
}

/// Firma historia de `dat` (`"NFPKDDAT"`, 8B) y texto a comparar.
pub const DAT_HISTORY_SIG: [u8; 8] = *b"NFPKDDAT";
pub const DAT_HISTORY_TEXT: &[u8] = b"BrowserVisit";
/// `min_filesize` de los checks de historia (4: 60, 10: 66).
pub const DAT_HISTORY4_MIN: u64 = 60;
pub const DAT_HISTORY10_MIN: u64 = 66;

/// Aceptacion de `header_check_dat_history4/10`: el texto
/// `"BrowserVisit"` (12B) en offset 0x30 (hist4) o 0x36 (hist10).
pub fn dat_history_ok(buffer: &[u8], text_off: usize) -> bool {
    buffer
        .get(text_off..text_off + 12)
        .is_some_and(|s| s == DAT_HISTORY_TEXT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hints_lote8() {
        assert_eq!(HINT_CTG.extension, "ctg");
        assert_eq!(HINT_CTG.description, "Canon catalog");
        assert_eq!(HINT_CTG.max_filesize, 4634);
        assert_eq!(HINT_CTG.recover, 0);
        assert_eq!(HINT_CTG.sig_offset, 1);
        assert_eq!(HINT_CTG.signature, &CTG_HEADER);
        assert_eq!(HINT_CWK.extension, "cwk");
        assert_eq!(HINT_CWK.description, "AppleWorks");
        assert_eq!(HINT_CWK.max_filesize, 200 * 1024 * 1024);
        assert_eq!(HINT_CWK.sig_offset, 4);
        assert_eq!(HINT_CWK.signature, b"BOBO");
        assert_eq!(CWK_FOOTER, [0xf0, 0xf1, 0xf2, 0xf3]);
        assert_eq!(CWK_FOOTER_EXTRA, 4);
        assert_eq!(HINT_DAR.extension, "dar");
        assert_eq!(HINT_DAR.description, "dar archive");
        assert_eq!(HINT_DAR.signature, &DAR_HEADER);
        assert_eq!(HINT_DAT.extension, "dat");
        assert_eq!(HINT_DAT.description, "IE History, Glavna Knjiga account data");
        assert_eq!(HINT_DAT.max_filesize, 2 * 1024 * 1024);
        assert_eq!(DAT_MIN, 8);
        assert_eq!(DATIE_MIN, 0x20);
    }

    #[test]
    fn checks_lote8() {
        let mut c = [0u8; 50];
        c[4..8].copy_from_slice(b"BOBO");
        c[20..22].copy_from_slice(&1u16.to_be_bytes());
        assert!(cwk_accept(&c));
        c[20..22].copy_from_slice(&2u16.to_be_bytes());
        assert!(!cwk_accept(&c));
        c[20..22].copy_from_slice(&1u16.to_be_bytes());
        c[12] = 1;
        assert!(!cwk_accept(&c));
        assert!(!cwk_accept(&[0u8; 20]));

        let mut d = [0u8; 16];
        d[0xe] = b'N';
        d[0xf] = b'S';
        assert!(dar_accept(&d));
        d[0xe] = b'T';
        d[0xf] = b'N';
        assert!(dar_accept(&d));
        d[0xe] = b'X';
        assert!(!dar_accept(&d));
        assert!(!dar_accept(&[0u8; 10]));

        let mut t = [0u8; 0x20];
        t[0x1c..0x20].copy_from_slice(&0x20u32.to_le_bytes());
        assert_eq!(datie_accept(&t), Some(0x20));
        t[0x1c..0x20].copy_from_slice(&0x1fu32.to_le_bytes());
        assert_eq!(datie_accept(&t), None);
        assert_eq!(datie_accept(&[0u8; 10]), None);

        let mut h = [0u8; 0x42];
        h[0x30..0x30 + 12].copy_from_slice(b"BrowserVisit");
        assert!(dat_history_ok(&h, 0x30));
        assert!(!dat_history_ok(&h, 0x36));
        h[0x36..0x36 + 12].copy_from_slice(b"BrowserVisit");
        assert!(dat_history_ok(&h, 0x36));
        assert_eq!(DAT_HISTORY4_MIN, 60);
        assert_eq!(DAT_HISTORY10_MIN, 66);
    }
}
