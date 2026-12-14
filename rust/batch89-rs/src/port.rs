//! Puerto Rust del lote fp5/fp7/frm/fs/fxp/gpg: predicados
//! puros + parseo OpenPGP; `lib.rs` con la frontera C.

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;

/// Tabla pura de una hint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormatHint {
    pub extension: &'static str,
    pub description: &'static str,
    pub max_filesize: u64,
    pub recover: i32,
    pub enable_by_default: u32,
}

/// `file_hint_fp5`.
pub const HINT_FP5: FormatHint = FormatHint {
    extension: "fp5",
    description: "File Maker Pro",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_fp7`.
pub const HINT_FP7: FormatHint = FormatHint {
    extension: "fp7",
    description: "File Maker Pro",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_frm`.
pub const HINT_FRM: FormatHint = FormatHint {
    extension: "frm",
    description: "Pro/ENGINEER Drawing Form",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_fs` (max propio 200MiB).
pub const HINT_FS: FormatHint = FormatHint {
    extension: "fs",
    description: "Zope",
    max_filesize: 200 * 1024 * 1024,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_fxp`.
pub const HINT_FXP: FormatHint = FormatHint {
    extension: "fxp",
    description: "FX Preset files",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_gpg`.
pub const HINT_GPG: FormatHint = FormatHint {
    extension: "gpg",
    description: "OpenPGP/GPG (Partial support)",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};

/// Firmas registradas.
pub const SIG_FP5: [u8; 16] = [
    0x00, 0x01, 0x00, 0x00, 0x00, 0x02, 0x00, 0x01, 0x00, 0x05, 0x00, 0x02, 0x00, 0x02, 0xc0, 0x00,
];
pub const SIG_FP7: [u8; 20] = [
    0x00, 0x01, 0x00, 0x00, 0x00, 0x02, 0x00, 0x01, 0x00, 0x05, 0x00, 0x02, 0x00, 0x02, 0xc0,
    b'H', b'B', b'A', b'M', b'7',
];
pub const SIG_FRM: [u8; 14] = [b'#', b'U', b'G', b'C', b':', b'2', b' ', b'D', b'W', b'G', b'F', b'O', b'R', b'M'];
pub const FRM_FOOTER: [u8; 11] = [b'#', b'E', b'N', b'D', b'_', b'O', b'F', b'_', b'U', b'G', b'C'];
pub const SIG_FS: [u8; 4] = [b'F', b'S', b'2', b'1'];
pub const SIG_FXP: [u8; 4] = [b'C', b'c', b'n', b'K'];
/// `sizeof(struct fxp_header)` packed = 56 (size@4 fxmagic@8).
pub const FXP_HEADER_SIZE: usize = 56;
pub const FXP_SIZE_OFF: usize = 4;
pub const FXP_FXMAGIC_OFF: usize = 8;
/// `sizeof(struct transaction_header)` packed = 8+8+1+2+2+2 = 23.
pub const FS_TXHDR_SIZE: usize = 23;
/// Cabeceras PGP de 1 byte por registro.
pub const SIG_GPG_SECKEY: u8 = 0x95;
pub const SIG_GPG_SYMKEY: u8 = 0x8c;
pub const SIG_GPG_PKEYENC: u8 = 0x85;
pub const SIG_GPG_PKEY: u8 = 0x99;
pub const SIG_PGP: [u8; 5] = [0xa8, 0x03, b'P', b'G', b'P'];

fn be32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4).map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}
fn be64_at(b: &[u8], off: usize) -> Option<u64> {
    b.get(off..off + 8)
        .map(|s| u64::from_be_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]]))
}

/// `header_check_fp7` puro: HBAM en 0x20d si buffer >= 0x230.
pub fn accept_fp7(buffer: &[u8]) -> Option<&'static str> {
    if buffer.len() < 0x230 || buffer.get(0x20d..0x20d + 4) != Some(&b"HBAM"[..]) {
        return None;
    }
    if buffer.get(0x21e..0x21e + 6) == Some(&b"Pro 12"[..]) {
        Some("fmp12")
    } else {
        Some("fp7")
    }
}

/// `header_check_frm` puro: isprint en 14..18.
pub fn accept_frm(buffer: &[u8]) -> bool {
    (14..18).all(|i| {
        buffer
            .get(i)
            .is_some_and(|b| b.is_ascii_graphic() || *b == b' ')
    })
}

/// `transaction_header` valido para fs: (len_be64, status).
/// Cabecera en `off`: id@0 len@8 status@16.
pub fn fs_tx_valid(buffer: &[u8], off: usize) -> Option<u64> {
    if off + FS_TXHDR_SIZE > buffer.len() {
        return None;
    }
    let len = be64_at(buffer, off + 8)?;
    if len < (FS_TXHDR_SIZE - 8) as u64 {
        return None;
    }
    let status = buffer[off + 16];
    if !matches!(status, b' ' | b'p' | b'c' | b'u') {
        return None;
    }
    if len > PHOTOREC_MAX_FILE_SIZE {
        return None;
    }
    Some(len)
}

/// `header_check_fxp` puro: size be32@4 >= 56 y fxmagic FPCh@8.
pub fn accept_fxp(buffer: &[u8]) -> Option<u64> {
    let size = be32_at(buffer, FXP_SIZE_OFF)?;
    if (size as usize) < FXP_HEADER_SIZE {
        return None;
    }
    if buffer.get(FXP_FXMAGIC_OFF..FXP_FXMAGIC_OFF + 4) != Some(&b"FPCh"[..]) {
        return None;
    }
    Some(u64::from(size))
}

// ---------------------------------------------------------------------------
// OpenPGP (file_gpg.c)
// ---------------------------------------------------------------------------

/// `openpgp_packet_tag` (`src/file_gpg.c:102`).
pub fn openpgp_packet_tag(buf: u8) -> u32 {
    if buf & 0x80 == 0 {
        return 0;
    }
    if buf & 0x40 == 0 {
        u32::from((buf >> 2) & 0x0f)
    } else {
        u32::from(buf & 0x3f)
    }
}

/// `old_format_packet_length`: (length, length_type, indeterminate).
pub fn old_format_packet_length(buf: &[u8]) -> (u32, u32, bool) {
    let b0 = buf.first().copied().unwrap_or(0);
    match b0 & 0x3 {
        0 => (u32::from(buf.get(1).copied().unwrap_or(0)), 2, false),
        1 => (
            (u32::from(buf.get(1).copied().unwrap_or(0)) << 8)
                | u32::from(buf.get(2).copied().unwrap_or(0)),
            3,
            false,
        ),
        2 => (
            buf.get(1..5)
                .map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
                .unwrap_or(0),
            5,
            false,
        ),
        _ => (0, 1, true),
    }
}

/// `new_format_packet_length`: (length, length_type, partial).
pub fn new_format_packet_length(buf: &[u8]) -> (u32, u32, bool) {
    let buf0 = buf.first().copied().unwrap_or(0);
    if buf0 <= 191 {
        (u32::from(buf0), 1, false)
    } else if buf0 <= 223 {
        let tmp = ((u32::from(buf0) - 192) << 8) + u32::from(buf.get(1).copied().unwrap_or(0)) + 192;
        (tmp, 2, false)
    } else if buf0 == 255 {
        (
            buf.get(1..5)
                .map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
                .unwrap_or(0),
            5,
            false,
        )
    } else {
        let tmp = buf0 & 0x1f;
        (1u32 << tmp, 1, true)
    }
}

/// `is_valid_mpi` (`src/file_gpg.c:232`): bytes de mpi o -1.
pub fn is_valid_mpi(size_be: u16) -> i32 {
    if size_be <= 16384 {
        ((size_be as i32) + 7) / 8
    } else {
        -1
    }
}

/// `is_valid_pubkey_algo` (`src/file_gpg.c:242`).
pub fn is_valid_pubkey_algo(algo: u8) -> bool {
    matches!(algo, 1 | 2 | 3 | 16 | 17 | 20)
}

/// `is_valid_sym_algo` (`src/file_gpg.c:247`).
pub fn is_valid_sym_algo(algo: u8) -> bool {
    matches!(algo, 1 | 2 | 3 | 4 | 7 | 8 | 9 | 10)
}

/// `is_valid_S2K` (`src/file_gpg.c:285`).
pub fn is_valid_s2k(algo: u8) -> bool {
    matches!(algo, 0 | 1 | 3)
}

const TAG_PUBKEY_ENC: u32 = 1;
const TAG_SIGNATURE: u32 = 2;
const TAG_SYMKEY_ENC: u32 = 3;
const TAG_ONE_PASS: u32 = 4;
const TAG_SEC_KEY: u32 = 5;
const TAG_PUB_KEY: u32 = 6;
const TAG_SEC_SUBKEY: u32 = 7;
const TAG_SYM_ENC_DATA: u32 = 9;
const TAG_MARKER: u32 = 10;
const TAG_TRUST: u32 = 12;
const TAG_USER_ID: u32 = 13;
const TAG_PUB_SUBKEY: u32 = 14;
const TAG_SYM_ENC_INTEGRITY: u32 = 18;

fn be16_at(b: &[u8], off: usize) -> u16 {
    b.get(off..off + 2)
        .map(|s| u16::from_be_bytes([s[0], s[1]]))
        .unwrap_or(0)
}

/// Validacion por tag del cuerpo (compartida aux/file_check):
/// `body` = bytes tras la cabecera de longitud en `i`.
/// Devuelve true si el paquete es valido (o keep-alive).
fn gpg_tag_valid(
    tag: u32,
    body: &[u8],
    buffer: &[u8],
    body_off: usize,
    nbr: usize,
    packet_tag: &[u32],
    length: u32,
    gpgoff_mode: bool,
) -> bool {
    let at = |idx: usize| body.get(idx).copied().unwrap_or(0);
    match tag {
        TAG_PUBKEY_ENC => {
            // version 3, pubkey_algo, mpi
            let mpi_bits = be16_at(buffer, body_off + 1 + 8 + 1);
            let len = is_valid_mpi(mpi_bits);
            let algo = at(1 + 8);
            if at(0) != 3 || !is_valid_pubkey_algo(algo) || len <= 0 {
                return false;
            }
            let tmp2 = 1 + 8 + 1 + 2 + len as u32;
            if tmp2 > length {
                return false;
            }
            if algo == 16 || algo == 20 {
                let mpi2_at = body_off + tmp2 as usize;
                if gpgoff_mode {
                    // file_check: lee del handle (fuera de esta funcion)
                    return true;
                }
                if mpi2_at + 2 > buffer.len() {
                    // en aux tambien exige dentro del buffer si cabe
                    if mpi2_at + 2 > buffer.len() {
                        return false;
                    }
                }
                let len2 = is_valid_mpi(be16_at(buffer, mpi2_at));
                if len2 <= 0 {
                    return false;
                }
                if 1 + 8 + 1 + 2 + len as u32 + 2 + len2 as u32 > length {
                    return false;
                }
            }
            true
        }
        TAG_SIGNATURE => {
            if at(0) == 3 && at(1) == 5 {
                is_valid_pubkey_algo(at(1 + 1 + 5 + 8))
            } else if at(0) == 4 {
                is_valid_pubkey_algo(at(2))
            } else {
                false
            }
        }
        TAG_SYMKEY_ENC => at(0) == 4 && is_valid_sym_algo(at(1)) && is_valid_s2k(at(2)),
        TAG_ONE_PASS => at(0) == 3 && is_valid_sym_algo(at(1)),
        TAG_SYM_ENC_DATA => {
            packet_tag[..nbr].iter().any(|t| *t == TAG_PUBKEY_ENC || *t == TAG_SYMKEY_ENC)
        }
        TAG_MARKER => nbr == 0,
        TAG_SYM_ENC_INTEGRITY => {
            at(0) == 1
                && packet_tag[..nbr]
                    .iter()
                    .any(|t| *t == TAG_PUBKEY_ENC || *t == TAG_SYMKEY_ENC)
        }
        TAG_PUB_KEY | TAG_PUB_SUBKEY | TAG_SEC_KEY | TAG_SEC_SUBKEY => {
            (matches!(at(0), 2 | 3) && is_valid_pubkey_algo(at(1 + 4 + 2)))
                || (at(0) == 4 && is_valid_pubkey_algo(at(1 + 4)))
        }
        _ => true,
    }
}

/// `header_check_gpg_aux` (`src/file_gpg.c:540`): devuelve nbr y
/// los tags (hasta 16). None-equivalente = 0 paquetes validos
/// con retorno anticipado 0 del C (tambien 0).
pub fn gpg_aux(buffer: &[u8]) -> (u32, [u32; 16]) {
    let mut packet_tag = [0u32; 16];
    let buffer_size = buffer.len();
    if buffer_size < 23 {
        return (0, packet_tag);
    }
    let mut nbr = 0usize;
    let mut partial = false;
    let mut stop = false;
    let mut i = 0usize;
    while nbr < 16 && i + 23 < buffer_size && !stop {
        let old_partial = partial;
        let (length, length_type) = if !old_partial {
            let b0 = buffer[i];
            if b0 & 0x80 == 0 {
                break;
            }
            packet_tag[nbr] = openpgp_packet_tag(b0);
            if b0 & 0x40 == 0 {
                let (l, lt, ind) = old_format_packet_length(&buffer[i..]);
                stop = ind;
                (l, lt)
            } else {
                let (l, lt, pb) = new_format_packet_length(&buffer[i + 1..]);
                partial = pb;
                (l, lt + 1)
            }
        } else {
            let (l, lt, pb) = new_format_packet_length(&buffer[i..]);
            partial = pb;
            (l, lt)
        };
        if length_type == 0 {
            break;
        }
        i += length_type as usize;
        let tag = packet_tag[nbr];
        if !old_partial
            && !gpg_tag_valid(tag, &buffer[i..], buffer, i, nbr, &packet_tag, length, false)
        {
            return (0, packet_tag);
        }
        if !partial {
            nbr += 1;
        }
        i += length as usize;
    }
    (nbr as u32, packet_tag)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w32be(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_be_bytes());
    }

    #[test]
    fn lote89() {
        assert_eq!(HINT_FP5.extension, "fp5");
        assert_eq!(HINT_FS.max_filesize, 200 * 1024 * 1024);
        assert_eq!(FXP_HEADER_SIZE, 56);
        assert_eq!(FS_TXHDR_SIZE, 23);

        let mut b = vec![0u8; 0x230];
        b[0x20d..0x20d + 4].copy_from_slice(b"HBAM");
        assert_eq!(accept_fp7(&b), Some("fp7"));

        let mut f = vec![0u8; 64];
        f[8..12].copy_from_slice(b"FPCh");
        w32be(&mut f, 4, 60);
        assert_eq!(accept_fxp(&f), Some(60));

        assert_eq!(openpgp_packet_tag(0x85), 1);
        assert_eq!(openpgp_packet_tag(0x99), 6);
        assert_eq!(openpgp_packet_tag(0x00), 0);
        assert_eq!(new_format_packet_length(&[100]), (100, 1, false));
        assert_eq!(new_format_packet_length(&[224]), (1, 1, true));
        assert_eq!(old_format_packet_length(&[0, 42]), (42, 2, false));
        assert_eq!(is_valid_mpi(2048), 256);
        assert!(is_valid_pubkey_algo(1));
        assert!(!is_valid_pubkey_algo(7));

        // aux minimo: marcador PGP
        let mut g = vec![0u8; 64];
        g[0] = 0xa8; g[1] = 3; g[2] = b'P'; g[3] = b'G'; g[4] = b'P';
        let (nbr, _tags) = gpg_aux(&g);
        assert!(nbr >= 1);
    }
}
