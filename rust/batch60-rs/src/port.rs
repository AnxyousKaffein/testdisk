//! Puerto Rust de `src/file_tar.c`, `src/file_tg.c`,
//! `src/file_tivo.c` y `src/file_torrent.c`: safe Rust; `lib.rs`
//! exporta bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch59-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `tar`: DOS firmas en 0x101 (gnu/posix); check completo con
//!   `is_valid_checksum_format` transliterado tal cual (incl. su
//!   condicion rara `>= '0' || <= '7'` que siempre es cierta para
//!   bytes <= 0x7e… fiel al fuente); rechaza si el recovery
//!   viejo ya es tar. min=512. Offsets: chksum@148, magic@257.
//! - `tg`: firma UTF-16 de 0x38B; sin chequeo.
//! - `tivo`: firma de 7B; exige "<?xml " en 0x1c; footer propio.
//!   Extension de hint "TiVo" (mayusculas, fiel al C).
//! - `torrent`: firma "d8:announce"; exige digito en 11; sin
//!   chequeo adicional.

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

/// `file_hint_tar` (`src/file_tar.c:41`).
pub const TAR_GNU: [u8; 6] = [b'u', b's', b't', b'a', b'r', 0x00];
pub const TAR_POSIX: [u8; 8] = [b'u', b's', b't', b'a', b'r', b' ', b' ', 0x00];
pub const HINT_TAR: FormatHint = FormatHint {
    extension: "tar",
    description: "tar archive",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0x101,
    signature: &TAR_GNU,
};
/// `sizeof(struct tar_posix_header)` = 512; magic@257,
/// chksum@148 (de `file_tar.h`).
pub const TAR_HEADER_SIZE: usize = 512;
pub const TAR_MAGIC_OFF: usize = 257;
pub const TAR_CHKSUM_OFF: usize = 148;
/// `min_filesize=512` de `header_check_tar`.
pub const TAR_MIN: u64 = 512;

/// Transliteracion de `is_valid_checksum_format`
/// (`src/file_tar.c:55`), incluidos sus quirks literales.
pub fn tar_checksum_ok(chksum: &[u8]) -> bool {
    // seq: todos NUL -> valido (sin checksum)
    let mut all_null = true;
    for i in 0..8 {
        if chksum.get(i) != Some(&0) {
            all_null = false;
        }
    }
    if all_null {
        return true;
    }
    let mut space_allowed = true;
    for i in 0..6 {
        let c = chksum.get(i).copied().unwrap_or(0);
        // Ojo: la condicion del C es `c>='0' || c<='7'` (siempre
        // cierta salvo c en ('7','0') imposible: c<='7' cubre
        // 0..='7' y c>='0' cubre '0'..=255; union = todo byte).
        // Se transliterada tal cual.
        if c >= b'0' || c <= b'7' {
            space_allowed = false;
            continue;
        }
        if c == b' ' {
            if !space_allowed {
                return false;
            }
        } else {
            return false;
        }
    }
    let c6 = chksum.get(6).copied().unwrap_or(0);
    let c7 = chksum.get(7).copied().unwrap_or(0);
    if c6 == 0 || c7 == b' ' {
        return true;
    }
    if (c6 >= b'0' || c6 <= b'7') && c7 == b' ' {
        return true;
    }
    false
}

/// Aceptacion de `header_check_tar` (sin la guarda de recovery
/// viejo, que vive en lib.rs por identidad de hint).
pub fn tar_accept(buffer: &[u8]) -> bool {
    let magic_ok = buffer.get(TAR_MAGIC_OFF..TAR_MAGIC_OFF + 6) == Some(&TAR_GNU[..])
        || buffer.get(TAR_MAGIC_OFF..TAR_MAGIC_OFF + 8) == Some(&TAR_POSIX[..]);
    if !magic_ok {
        return false;
    }
    let Some(chk) = buffer.get(TAR_CHKSUM_OFF..TAR_CHKSUM_OFF + 8) else {
        return false;
    };
    tar_checksum_ok(chk)
}

/// `file_hint_tg` (`src/file_tg.c:37`).
pub const TG_HEADER: [u8; 0x38] = [
    0x1b, 0x00, b'T', 0x00, b'u', 0x00, b'x', 0x00, b'G', 0x00, b'u', 0x00,
    b'i', 0x00, b't', 0x00, b'a', 0x00, b'r', 0x00, b' ', 0x00, b'F', 0x00,
    b'i', 0x00, b'l', 0x00, b'e', 0x00, b' ', 0x00, b'F', 0x00, b'o', 0x00,
    b'r', 0x00, b'm', 0x00, b'a', 0x00, b't', 0x00, b' ', 0x00, 0x2d, 0x00,
    b' ', 0x00, b'1', 0x00, b'.', 0x00, b'2', 0x00,
];
pub const HINT_TG: FormatHint = FormatHint {
    extension: "tg",
    description: "Tux Guitar 1.2",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &TG_HEADER,
};

/// `file_hint_tivo` (`src/file_tivo.c:37`), extension "TiVo".
pub const TIVO_HEADER: [u8; 7] = [b'T', b'i', b'V', b'o', 0x00, 0x04, 0x00];
pub const HINT_TIVO: FormatHint = FormatHint {
    extension: "TiVo",
    description: "TiVo video record",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &TIVO_HEADER,
};
/// Footer de `file_check_tivo` sin extra.
pub const TIVO_FOOTER: [u8; 8] = [0x00, 0x00, 0x01, 0xb7, 0x00, 0x00, 0x01, 0xb9];
/// Segunda marca exigida en 0x1c.
pub const TIVO_XML_OFF: usize = 0x1c;
pub const TIVO_XML: [u8; 6] = [b'<', b'?', b'x', b'm', b'l', b' '];

/// Aceptacion de `header_check_tivo`: "<?xml " en 0x1c.
pub fn tivo_accept(buffer: &[u8]) -> bool {
    buffer.get(TIVO_XML_OFF..TIVO_XML_OFF + 6) == Some(&TIVO_XML[..])
}

/// `file_hint_torrent` (`src/file_torrent.c:37`).
pub const HINT_TORRENT: FormatHint = FormatHint {
    extension: "torrent",
    description: "Torrent",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"d8:announce",
};

/// Aceptacion de `header_check_torrent`: digito en 11.
pub fn torrent_accept(buffer: &[u8]) -> bool {
    buffer.get(11).is_some_and(|b| b.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hints_lote60() {
        assert_eq!(HINT_TAR.extension, "tar");
        assert_eq!(HINT_TAR.description, "tar archive");
        assert_eq!(HINT_TAR.sig_offset, 0x101);
        assert_eq!(HINT_TAR.signature, &TAR_GNU);
        assert_eq!(TAR_GNU, *b"ustar\0");
        assert_eq!(TAR_POSIX, *b"ustar  \0");
        assert_eq!(TAR_HEADER_SIZE, 512);
        assert_eq!(TAR_MAGIC_OFF, 257);
        assert_eq!(TAR_CHKSUM_OFF, 148);
        assert_eq!(TAR_MIN, 512);
        assert_eq!(HINT_TG.extension, "tg");
        assert_eq!(HINT_TG.description, "Tux Guitar 1.2");
        assert_eq!(HINT_TG.signature, &TG_HEADER);
        assert_eq!(TG_HEADER.len(), 0x38);
        assert_eq!(HINT_TIVO.extension, "TiVo");
        assert_eq!(HINT_TIVO.description, "TiVo video record");
        assert_eq!(HINT_TIVO.signature, &TIVO_HEADER);
        assert_eq!(TIVO_FOOTER.len(), 8);
        assert_eq!(TIVO_XML, *b"<?xml ");
        assert_eq!(HINT_TORRENT.extension, "torrent");
        assert_eq!(HINT_TORRENT.description, "Torrent");
        assert_eq!(HINT_TORRENT.signature, b"d8:announce");
        for h in [HINT_TAR, HINT_TG, HINT_TIVO, HINT_TORRENT] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    #[test]
    fn aceptaciones_lote60() {
        // tar gnu con checksum todo-NUL (valido) y tipico octal
        let mut t = vec![0u8; 512];
        t[TAR_MAGIC_OFF..TAR_MAGIC_OFF + 6].copy_from_slice(&TAR_GNU);
        assert!(tar_accept(&t));
        t[TAR_CHKSUM_OFF..TAR_CHKSUM_OFF + 8].copy_from_slice(b"012345\0 ");
        assert!(tar_accept(&t));
        t[TAR_MAGIC_OFF] = b'X';
        assert!(!tar_accept(&t));
        // checksum invalido: 6 digitos + 'X''X' -> rechaza
        let mut u = vec![0u8; 512];
        u[TAR_MAGIC_OFF..TAR_MAGIC_OFF + 8].copy_from_slice(&TAR_POSIX);
        u[TAR_CHKSUM_OFF..TAR_CHKSUM_OFF + 8].copy_from_slice(b"012345XX");
        assert!(!tar_accept(&u));

        // tivo
        let mut v = vec![0u8; 0x22];
        v[TIVO_XML_OFF..TIVO_XML_OFF + 6].copy_from_slice(&TIVO_XML);
        assert!(tivo_accept(&v));
        assert!(!tivo_accept(&[0u8; 0x22]));

        // torrent
        let mut r = vec![b' '; 12];
        r[0..11].copy_from_slice(b"d8:announce");
        r[11] = b'5';
        assert!(torrent_accept(&r));
        r[11] = b'x';
        assert!(!torrent_accept(&r));
    }
}
