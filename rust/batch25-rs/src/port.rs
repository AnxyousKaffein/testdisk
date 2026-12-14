//! Puerto Rust de `src/file_gm6.c`, `src/file_gp2.c`,
//! `src/file_gp5.c` y `src/file_gpg.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch24-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `gm6`: ONCE firmas; el hint dice extension "gm*" pero cada
//!   versión fija su propia extension (gm81/gmk/gm6/gmd).
//! - `gp2`: footer `\0\0\0\x01END!`+0; check simple sin chequeo.
//! - `gp5`: check exige '.'@22; version '4' -> ext "gp4" SIN
//!   file_check; version '5' -> ext gp5 CON footer propio.
//! - `gpg`: parser OpenPGP completo transliterado (tag/length
//!   viejo y nuevo, partial bodies, validaciones por tag,
//!   header_check_gpg_aux con secuencia de tags conocida y
//!   file_check_gpg con relectura desde el handle).

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;
/// `DC_CONTINUE=1`, `DC_STOP=2`, `DC_ERROR=3` (`src/filegen.h:45`).
pub const DC_CONTINUE: i32 = 1;
pub const DC_STOP: i32 = 2;
pub const DC_ERROR: i32 = 3;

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

/// `file_hint_gm6` (`src/file_gm6.c:37`): extension literal "gm*".
pub const HINT_GM6: FormatHint = FormatHint {
    extension: "gm*",
    description: "Game Maker (4.3 - 8.1)",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &[0x91, 0xd5, 0x12, 0x00, 0x2a, 0x03, 0x00, 0x00],
};

/// Las 11 firmas Game Maker (`src/file_gm6.c:120`): (firma, extensión).
pub const GM6_SIGS: [([u8; 8], &str); 11] = [
    ([0x91, 0xd5, 0x12, 0x00, 0x2a, 0x03, 0x00, 0x00], "gm81"),
    ([0x91, 0xd5, 0x12, 0x00, 0x20, 0x03, 0x00, 0x00], "gmk"),
    ([0x91, 0xd5, 0x12, 0x00, 0xbe, 0x02, 0x00, 0x00], "gmk"),
    ([0x91, 0xd5, 0x12, 0x00, 0xbd, 0x02, 0x00, 0x00], "gmk"),
    ([0x91, 0xd5, 0x12, 0x00, 0x6c, 0x02, 0x00, 0x00], "gmk"),
    ([0x91, 0xd5, 0x12, 0x00, 0x58, 0x02, 0x00, 0x00], "gm6"),
    ([0x91, 0xd5, 0x12, 0x00, 0x12, 0x02, 0x00, 0x00], "gmd"),
    ([0x91, 0xd5, 0x12, 0x00, 0x08, 0x02, 0x00, 0x00], "gmd"),
    ([0x91, 0xd5, 0x12, 0x00, 0xfe, 0x01, 0x00, 0x00], "gmd"),
    ([0x91, 0xd5, 0x12, 0x00, 0xf4, 0x01, 0x00, 0x00], "gmd"),
    ([0x91, 0xd5, 0x12, 0x00, 0xae, 0x01, 0x00, 0x00], "gmd"),
];

/// `file_hint_gp2` (`src/file_gp2.c:37`).
pub const GP2_HEADER: &[u8] = b"GOBE SCOTT/01/02DOC!";
pub const HINT_GP2: FormatHint = FormatHint {
    extension: "gp2",
    description: "Gobe Productive Document",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: GP2_HEADER,
};
/// Footer de `file_check_gp2`: `\0\0\0\x01END!` (8B) con 0 extra.
pub const GP2_FOOTER: [u8; 8] = [0x00, 0x00, 0x00, 0x01, b'E', b'N', b'D', b'!'];

/// `file_hint_gp5` (`src/file_gp5.c:37`).
pub const GP5_HEADER: [u8; 21] = [
    0x18, b'F', b'I', b'C', b'H', b'I', b'E', b'R',
    b' ', b'G', b'U', b'I', b'T', b'A', b'R', b' ',
    b'P', b'R', b'O', b' ', b'v',
];
pub const HINT_GP5: FormatHint = FormatHint {
    extension: "gp5",
    description: "Guitar Pro 4 & 5",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &GP5_HEADER,
};
/// Footer de `file_check_gp5`: 13 bytes con 0 extra.
pub const GP5_FOOTER: [u8; 13] = [
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x40, 0x00, 0x00, 0x00, 0x00, 0x00,
];

/// Extension que fija `header_check_gp5` segun buffer[21]:
/// '4'->"gp4", '5'->"gp5"; `None` si buffer[22]!='.' u otro.
pub fn gp5_extension(buffer: &[u8]) -> Option<&'static str> {
    if buffer.get(22) != Some(&b'.') {
        return None;
    }
    match buffer.get(21) {
        Some(b'4') => Some("gp4"),
        Some(b'5') => Some("gp5"),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// OpenPGP (file_gpg.c)
// ---------------------------------------------------------------------------

/// Tags OpenPGP (`src/file_gpg.c:57`).
pub const TAG_PUBKEY_ENC_SESSION_KEY: u32 = 1;
pub const TAG_SIGNATURE: u32 = 2;
pub const TAG_SYMKEY_ENC_SESSION_KEY: u32 = 3;
pub const TAG_ONE_PASS_SIG: u32 = 4;
pub const TAG_SEC_KEY: u32 = 5;
pub const TAG_PUB_KEY: u32 = 6;
pub const TAG_SEC_SUBKEY: u32 = 7;
pub const TAG_SYM_ENC_DATA: u32 = 9;
pub const TAG_MARKER: u32 = 10;
pub const TAG_TRUST: u32 = 12;
pub const TAG_USER_ID: u32 = 13;
pub const TAG_PUB_SUBKEY: u32 = 14;
pub const TAG_SYM_ENC_INTEGRITY: u32 = 18;
/// Firma PGP de marcador (`pgp_header`).
pub const PGP_HEADER: [u8; 5] = [0xa8, 0x03, b'P', b'G', b'P'];
/// Extension alternativa para mensajes PGP.
pub const EXTENSION_PGP: &str = "pgp";

/// `openpgp_packet_tag` (`src/file_gpg.c:102`).
pub fn packet_tag(buf: u8) -> u32 {
    if (buf & 0x80) == 0 {
        0
    } else if (buf & 0x40) == 0 {
        u32::from((buf >> 2) & 0x0f)
    } else {
        u32::from(buf & 0x3f)
    }
}

fn be32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4)
        .map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}

/// `old_format_packet_length` (`src/file_gpg.c:118`):
/// (length, length_type, indeterminate).
pub fn old_format_length(buf: &[u8]) -> (u32, u32, bool) {
    match buf.first().copied().unwrap_or(0) & 0x3 {
        0 => (u32::from(buf.get(1).copied().unwrap_or(0)), 2, false),
        1 => (
            (u32::from(buf.get(1).copied().unwrap_or(0)) << 8)
                | u32::from(buf.get(2).copied().unwrap_or(0)),
            3,
            false,
        ),
        2 => (be32_at(buf, 1).unwrap_or(0), 5, false),
        _ => (0, 1, true),
    }
}

/// `new_format_packet_length` (`src/file_gpg.c:151`):
/// (length, length_type, partial_body_length).
pub fn new_format_length(buf: &[u8]) -> (u32, u32, bool) {
    let b0 = buf.first().copied().unwrap_or(0);
    if b0 <= 191 {
        (u32::from(b0), 1, false)
    } else if b0 <= 223 {
        let tmp = ((u32::from(b0) - 192) << 8) + u32::from(buf.get(1).copied().unwrap_or(0)) + 192;
        (tmp, 2, false)
    } else if b0 == 255 {
        (be32_at(buf, 1).unwrap_or(0), 5, false)
    } else {
        (1u32 << (b0 & 0x1f), 1, true)
    }
}

/// `is_valid_mpi` (`src/file_gpg.c:202`): bytes de MPI o -1.
pub fn valid_mpi(size_be: u16) -> i32 {
    let tmp = u32::from(size_be);
    if tmp <= 16384 {
        ((tmp + 7) / 8) as i32
    } else {
        -1
    }
}

fn be16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2)
        .map(|s| u16::from_be_bytes([s[0], s[1]]))
}

/// MPI en buffer[off..off+2] (be16) validado como el C.
pub fn mpi_len_at(buffer: &[u8], off: usize) -> i32 {
    match be16_at(buffer, off) {
        Some(v) => valid_mpi(v),
        None => -1,
    }
}

/// `is_valid_pubkey_algo` (`src/file_gpg.c:215`).
pub fn valid_pubkey_algo(algo: u8) -> bool {
    matches!(algo, 1 | 2 | 3 | 16 | 17 | 20)
}
/// `is_valid_sym_algo` (`src/file_gpg.c:247`).
pub fn valid_sym_algo(algo: u8) -> bool {
    matches!(algo, 1 | 2 | 3 | 4 | 7 | 8 | 9 | 10)
}
/// `is_valid_S2K` (`src/file_gpg.c:285`).
pub fn valid_s2k(algo: u8) -> bool {
    algo == 0 || algo == 1 || algo == 3
}

/// Validacion por tag comun a header_check_gpg_aux y file_check_gpg
/// (la parte sin lecturas de fichero). `body` empieza en el primer
/// byte tras el header de longitud; `prev_tags` son los tags ya
/// vistos (para SYM_ENC_DATA/INTEGRITY). Devuelve false = rechazar.
/// OJO: usa indices relativos a `body` FIJOS como el C (i+...);
/// aqui `body_off` es el desplazamiento absoluto en `buffer`.
pub fn gpg_tag_body_ok(buffer: &[u8], body_off: usize, buffer_size: usize, tag: u32, prev_tags: &[u32]) -> bool {
    let b = |k: usize| buffer.get(body_off + k).copied().unwrap_or(0);
    let has_session = prev_tags
        .iter()
        .any(|&t| t == TAG_PUBKEY_ENC_SESSION_KEY || t == TAG_SYMKEY_ENC_SESSION_KEY);
    match tag {
        TAG_PUBKEY_ENC_SESSION_KEY => {
            // mpi en body+10 (1+8+1), algo en body+9
            let len = mpi_len_at(buffer, body_off + 10);
            if !(b(0) == 3 && valid_pubkey_algo(b(9)) && len > 0) {
                return false;
            }
            let tmp2 = 1 + 8 + 1 + 2 + len as u32;
            let algo = b(9);
            if algo == 16 || algo == 20 {
                let len2 = mpi_len_at(buffer, body_off + tmp2 as usize);
                if len2 <= 0 {
                    return false;
                }
                if 1 + 8 + 1 + 2 + len as u32 + 2 + len2 as u32 > 0xFFFF_FFFF {
                    return false;
                }
            }
            true
        }
        TAG_SIGNATURE => {
            if b(0) == 3 && b(1) == 5 && valid_pubkey_algo(b(15)) {
                true
            } else if b(0) == 4 && valid_pubkey_algo(b(2)) {
                true
            } else {
                false
            }
        }
        TAG_SYMKEY_ENC_SESSION_KEY => {
            b(0) == 4 && valid_sym_algo(b(1)) && valid_s2k(b(2))
        }
        TAG_ONE_PASS_SIG => b(0) == 3 && valid_sym_algo(b(1)),
        TAG_SYM_ENC_DATA => has_session,
        TAG_MARKER => prev_tags.is_empty(),
        TAG_SYM_ENC_INTEGRITY => b(0) == 1 && has_session,
        TAG_PUB_KEY | TAG_PUB_SUBKEY | TAG_SEC_KEY | TAG_SEC_SUBKEY => {
            ((b(0) == 2 || b(0) == 3) && valid_pubkey_algo(b(7)))
                || (b(0) == 4 && valid_pubkey_algo(b(5)))
        }
        _ => true,
    }
}

/// Transliteracion de `header_check_gpg_aux` sobre buffer en memoria
/// (sin file_check_gpg_pubkey: la rama lo hace inline como el C).
/// Devuelve los tags vistos (hasta 16) o `None` si rechaza.
pub fn gpg_aux_tags(buffer: &[u8]) -> Option<Vec<u32>> {
    let buffer_size = buffer.len();
    let mut tags: Vec<u32> = Vec::new();
    let mut i: usize = 0;
    let mut nbr: usize = 0;
    let mut partial = false;
    let mut stop = false;
    while nbr < 16 && i + 23 < buffer_size && !stop {
        let old_partial = partial;
        let (mut length, mut length_type, tag): (u32, u32, u32);
        if !old_partial {
            if (buffer[i] & 0x80) == 0 {
                break;
            }
            tag = packet_tag(buffer[i]);
            if (buffer[i] & 0x40) == 0 {
                let (l, lt, ind) = old_format_length(&buffer[i..]);
                length = l;
                length_type = lt;
                stop = ind;
            } else {
                let (l, lt, p) = new_format_length(&buffer[i + 1..]);
                length = l;
                length_type = lt + 1;
                partial = p;
            }
        } else {
            tag = *tags.last().unwrap_or(&0);
            let (l, lt, p) = new_format_length(&buffer[i..]);
            length = l;
            length_type = lt;
            partial = p;
        }
        if length_type == 0 {
            break;
        }
        i += length_type as usize;
        if !old_partial {
            // Validaciones con indices absolutos como el C (body=i).
            let body = i;
            match tag {
                TAG_PUBKEY_ENC_SESSION_KEY => {
                    let len = mpi_len_at(buffer, body + 10);
                    if !(buffer.get(body) == Some(&3)
                        && valid_pubkey_algo(buffer.get(body + 9).copied().unwrap_or(0))
                        && len > 0)
                    {
                        return None;
                    }
                    let offset_mpi = body + 1 + 8 + 1 + 2 + len as usize;
                    if offset_mpi + 2 > length as usize + body {
                        // C: offset_mpi+2 > length (relativo al body)
                        if offset_mpi + 2 - body > length as usize {
                            return None;
                        }
                    }
                    if (buffer.get(body + 9).copied().unwrap_or(0) == 16
                        || buffer.get(body + 9).copied().unwrap_or(0) == 20)
                        && offset_mpi + 2 <= buffer_size
                    {
                        let len2 = mpi_len_at(buffer, offset_mpi);
                        if len2 <= 0 {
                            return None;
                        }
                        if (1 + 8 + 1 + 2 + len as usize + 2 + len2 as usize) > length as usize {
                            return None;
                        }
                    }
                }
                TAG_SIGNATURE => {
                    let ok = (buffer.get(body) == Some(&3)
                        && buffer.get(body + 1) == Some(&5)
                        && valid_pubkey_algo(buffer.get(body + 15).copied().unwrap_or(0)))
                        || (buffer.get(body) == Some(&4)
                            && valid_pubkey_algo(buffer.get(body + 2).copied().unwrap_or(0)));
                    if !ok {
                        return None;
                    }
                }
                TAG_SYMKEY_ENC_SESSION_KEY => {
                    if !(buffer.get(body) == Some(&4)
                        && valid_sym_algo(buffer.get(body + 1).copied().unwrap_or(0))
                        && valid_s2k(buffer.get(body + 2).copied().unwrap_or(0)))
                    {
                        return None;
                    }
                }
                TAG_ONE_PASS_SIG => {
                    if !(buffer.get(body) == Some(&3)
                        && valid_sym_algo(buffer.get(body + 1).copied().unwrap_or(0)))
                    {
                        return None;
                    }
                }
                TAG_SYM_ENC_DATA => {
                    if !tags
                        .iter()
                        .any(|&t| t == TAG_PUBKEY_ENC_SESSION_KEY || t == TAG_SYMKEY_ENC_SESSION_KEY)
                    {
                        return None;
                    }
                }
                TAG_MARKER => {
                    if nbr != 0 {
                        return None;
                    }
                }
                TAG_SYM_ENC_INTEGRITY => {
                    if buffer.get(body) != Some(&1) {
                        return None;
                    }
                    if !tags
                        .iter()
                        .any(|&t| t == TAG_PUBKEY_ENC_SESSION_KEY || t == TAG_SYMKEY_ENC_SESSION_KEY)
                    {
                        return None;
                    }
                }
                TAG_PUB_KEY | TAG_PUB_SUBKEY | TAG_SEC_KEY | TAG_SEC_SUBKEY => {
                    let ok = ((buffer.get(body) == Some(&2) || buffer.get(body) == Some(&3))
                        && valid_pubkey_algo(buffer.get(body + 7).copied().unwrap_or(0)))
                        || (buffer.get(body) == Some(&4)
                            && valid_pubkey_algo(buffer.get(body + 5).copied().unwrap_or(0)));
                    if !ok {
                        return None;
                    }
                }
                _ => {}
            }
        }
        if !partial {
            if nbr < tags.len() {
                tags[nbr] = tag;
            } else {
                tags.push(tag);
            }
            nbr += 1;
        }
        i += length as usize;
    }
    Some(tags)
}

/// Extension que fija `header_check_gpg` (`src/file_gpg.c:783`):
/// `pgp` si la firma PGP casa; `gpg` si la secuencia de tags casa.
pub fn gpg_extension(buffer: &[u8], tags: &[u32]) -> Option<&'static str> {
    if buffer.starts_with(&PGP_HEADER) {
        return Some(EXTENSION_PGP);
    }
    let t = |k: usize| tags.get(k).copied();
    let enc = (t(0) == Some(TAG_PUBKEY_ENC_SESSION_KEY)
        || t(0) == Some(TAG_SYMKEY_ENC_SESSION_KEY))
        && (t(1) == Some(TAG_SYM_ENC_DATA) || t(1) == Some(TAG_SYM_ENC_INTEGRITY));
    let pubring = t(0) == Some(TAG_PUB_KEY)
        && t(1) == Some(TAG_USER_ID)
        && t(2) == Some(TAG_SIGNATURE)
        && (t(3) == Some(TAG_TRUST) || t(3) == Some(TAG_PUB_SUBKEY));
    let secring = t(0) == Some(TAG_SEC_KEY)
        && t(1) == Some(TAG_USER_ID)
        && t(2) == Some(TAG_SIGNATURE)
        && t(3) == Some(TAG_TRUST);
    let sec61 = t(0) == Some(TAG_SEC_KEY) && t(1) == Some(61) && t(2) == Some(61) && t(3) == Some(61);
    if enc || pubring || secring || sec61 {
        Some("gpg")
    } else {
        None
    }
}

/// `file_hint_gpg` (`src/file_gpg.c:45`).
pub const HINT_GPG: FormatHint = FormatHint {
    extension: "gpg",
    description: "OpenPGP/GPG (Partial support)",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &[0x95],
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hints_lote25() {
        assert_eq!(HINT_GM6.extension, "gm*");
        assert_eq!(HINT_GM6.description, "Game Maker (4.3 - 8.1)");
        assert_eq!(GM6_SIGS.len(), 11);
        assert_eq!(GM6_SIGS[0].1, "gm81");
        assert_eq!(GM6_SIGS[10].1, "gmd");
        assert_eq!(HINT_GP2.extension, "gp2");
        assert_eq!(HINT_GP2.signature, GP2_HEADER);
        assert_eq!(HINT_GP2.signature.len(), 20);
        assert_eq!(GP2_FOOTER, [0, 0, 0, 1, b'E', b'N', b'D', b'!']);
        assert_eq!(HINT_GP5.extension, "gp5");
        assert_eq!(HINT_GP5.signature, &GP5_HEADER);
        assert_eq!(HINT_GP5.signature.len(), 21);
        assert_eq!(GP5_FOOTER.len(), 13);
        assert_eq!(HINT_GPG.extension, "gpg");
        assert_eq!(HINT_GPG.description, "OpenPGP/GPG (Partial support)");
        for h in [HINT_GM6, HINT_GP2, HINT_GP5, HINT_GPG] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    #[test]
    fn gp5_version() {
        let mut b = vec![0u8; 23];
        b[21] = b'4';
        b[22] = b'.';
        assert_eq!(gp5_extension(&b), Some("gp4"));
        b[21] = b'5';
        assert_eq!(gp5_extension(&b), Some("gp5"));
        b[21] = b'6';
        assert_eq!(gp5_extension(&b), None);
        b[21] = b'5';
        b[22] = b'X';
        assert_eq!(gp5_extension(&b), None);
    }

    #[test]
    fn pgp_pure() {
        assert_eq!(packet_tag(0x85), 1); // old, len type 1
        assert_eq!(packet_tag(0x99), 6); // old
        assert_eq!(packet_tag(0xC2), 2); // new
        assert_eq!(packet_tag(0x00), 0);
        assert_eq!(old_format_length(&[0x04, 7]), (7, 2, false));
        assert_eq!(old_format_length(&[0x05, 1, 0]), (256, 3, false));
        assert_eq!(new_format_length(&[191]), (191, 1, false));
        assert_eq!(new_format_length(&[192, 0]), (192, 2, false));
        assert_eq!(new_format_length(&[224]), (1, 1, true)); // parcial 2^0
        assert_eq!(valid_mpi(8), 1);
        assert_eq!(valid_mpi(16385), -1);
        assert!(valid_pubkey_algo(1) && !valid_pubkey_algo(4));
        assert!(valid_sym_algo(9) && !valid_sym_algo(0));
        assert!(valid_s2k(3) && !valid_s2k(2));
        // secuencia enc: SYMKEY(3) + SYM_ENC_DATA(9)
        let mut buf = vec![0u8; 128];
        // paquete viejo tipo1: tag byte 0x8c (old format, len 1 octet),
        // version 4, algo 9, s2k 0, luego datos rellenando hasta length
        buf[0] = 0x8c;
        buf[1] = 40;
        buf[2] = 4;
        buf[3] = 9;
        buf[4] = 0;
        // datos del paquete hasta offset 42; segundo paquete en 42:
        buf[42] = 0xd2; // new format tag 18? usamos tag 9: 0xc9
        buf[42] = 0xc9;
        buf[43] = 10;
        assert_eq!(gpg_aux_tags(&buf).map(|v| v.len()), Some(2));
        assert_eq!(gpg_extension(&buf, &[3, 9]), Some("gpg"));
        assert_eq!(gpg_extension(&buf, &[6, 13, 2, 12]), Some("gpg"));
        assert_eq!(gpg_extension(&buf, &[6, 13]), None);
        assert_eq!(gpg_extension(&PGP_HEADER, &[]), Some("pgp"));
    }
}
