//! Puerto Rust de `src/file_filevault.c`, `src/file_fit.c`,
//! `src/file_fits.c` y `src/file_flac.c`: safe Rust; `lib.rs`
//! exporta bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch20-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `filevault`: firma encrcdsa (8B); sin chequeo. extension
//!   "sparseimage" (salvo DJGPP="img").
//! - `fit`: firma .FIT en 8; check exige header_size>=12; calc =
//!   le32(data_size)+header_size (+2 si header>=14). Packed 12B.
//! - `fits`: firma SIMPLE; check parsea tarjetas de 80 chars
//!   (BITPIX/NAXIS/NAXISn/CREA_DAT) con `fits_info` transliterado
//!   y min=2880 (o calc por bloques de 2880 si hay datos).
//! - `flac`: firmas fLaC\x00 / fLaC\x80; check fija min=4+size
//!   (be32@4 & 0xffffff) y metadata iterativa si bs>=4.
//!   max literal 1500MiB.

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

/// `file_hint_filevault` (`src/file_filevault.c:37`).
pub const FILEVAULT_HEADER: [u8; 8] = [b'e', b'n', b'c', b'r', b'c', b'd', b's', b'a'];
pub const HINT_FILEVAULT: FormatHint = FormatHint {
    extension: "sparseimage",
    description: "Filevault",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &FILEVAULT_HEADER,
};

/// `file_hint_fit` (`src/file_fit.c:39`).
pub const HINT_FIT: FormatHint = FormatHint {
    extension: "fit",
    description: "Flexible & Interoperable Data Transfer / Garmin track file",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 8,
    signature: b".FIT",
};

fn le32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

/// Aceptacion de `header_check_fit` (`src/file_fit.c:64`): packed
/// header_size@0, data_size le32@4. Devuelve el calc a fijar.
pub fn fit_accept(buffer: &[u8]) -> Option<u64> {
    let header_size = *buffer.get(0)?;
    if header_size < 12 {
        return None;
    }
    let mut calc = u64::from(le32_at(buffer, 4)?) + u64::from(header_size);
    if header_size >= 14 {
        calc += 2;
    }
    Some(calc)
}

/// `file_hint_fits` (`src/file_fits.c:43`).
pub const HINT_FITS: FormatHint = FormatHint {
    extension: "fits",
    description: "Flexible Image Transport System",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"SIMPLE  =",
};
/// Bloque FITS de 2880 bytes y min_filesize del check.
pub const FITS_BLOCK: u64 = 2880;
pub const FITS_MIN: u64 = 2880;
/// `sizeof` logico del header: hasta "END " en tarjetas de 80.
pub const FITS_CARD: usize = 80;

/// Transliteracion de `fits_get_val` (`src/file_fits.c:61`): busca
/// '=', salta espacios y un '-', acumula digitos con corte en
/// PHOTOREC_MAX_FILE_SIZE (devuelve el valor acumulado).
pub fn fits_get_val(card: &[u8]) -> u64 {
    let card = &card[..card.len().min(80)];
    let mut i = 0usize;
    while i < card.len() && card[i] != b'=' {
        i += 1;
    }
    i += 1;
    while i < card.len() && card[i] == b' ' {
        i += 1;
    }
    if i < card.len() && card[i] == b'-' {
        i += 1;
    }
    let mut val: u64 = 0;
    while i < card.len() && card[i].is_ascii_digit() {
        val = val.wrapping_mul(10).wrapping_add(u64::from(card[i] - b'0'));
        if val >= PHOTOREC_MAX_FILE_SIZE {
            return val;
        }
        i += 1;
    }
    val
}

/// Resultado de `fits_info` puro: (naxis_size, i_final, crea_dat_off).
/// `crea_dat_off = Some(offset)` si hay tarjeta CREA_DAT con comilla
/// (para que la frontera fije time via la externa, como el C).
pub struct FitsInfo {
    pub naxis_size: u64,
    pub end_i: usize,
    pub crea_dat: Option<usize>,
}

/// Transliteracion de `fits_info` (`src/file_fits.c:102`) sin el
/// side-effect de time (se devuelve el offset para la frontera).
pub fn fits_info_pure(buffer: &[u8], start_i: usize) -> (u64, usize, Option<usize>) {
    let buffer_size = buffer.len();
    let mut naxis_size: u64 = 1;
    let mut i = start_i;
    let mut crea_dat: Option<usize> = None;
    if i + 80 >= buffer_size {
        return (1, i, None);
    }
    while i + 80 < buffer_size && &buffer[i..i + 4] != b"END " {
        if naxis_size > PHOTOREC_MAX_FILE_SIZE {
            naxis_size = 0;
        }
        let card = &buffer[i..i + 80];
        if &card[..6] == b"BITPIX" {
            let tmp = fits_get_val(card);
            if tmp > PHOTOREC_MAX_FILE_SIZE {
                naxis_size = 0;
            } else if tmp > 0 {
                naxis_size = naxis_size.wrapping_mul((tmp + 8 - 1) / 8);
            }
        } else if &card[..6] == b"NAXIS " {
            if fits_get_val(card) == 0 {
                naxis_size = 0;
            }
        } else if &card[..5] == b"NAXIS" {
            let v = fits_get_val(card);
            if v > PHOTOREC_MAX_FILE_SIZE {
                naxis_size = 0;
            } else {
                naxis_size = naxis_size.wrapping_mul(v);
            }
        } else if &card[..9] == b"CREA_DAT=" {
            let mut j = 0usize;
            while j < 80 && card[j] != b'\'' {
                j += 1;
            }
            if j < 60 && j < card.len() && card[j] == b'\'' {
                crea_dat = Some(i + j + 1);
            }
        }
        i += 80;
    }
    (naxis_size, i, crea_dat)
}

/// `file_hint_flac` (`src/file_flac.c:40`): max literal 1500 MiB.
pub const FLAC_MAX: u64 = 1500 * 1024 * 1024;
pub const HINT_FLAC: FormatHint = FormatHint {
    extension: "flac",
    description: "FLAC audio",
    max_filesize: FLAC_MAX,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"fLaC\x00", // + \x80 (ver lib.rs)
};

fn be32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4)
        .map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}

/// `be32(size@4) & 0xffffff` de `header_check_flac` (`src/file_flac.c:99`).
pub fn flac_first_size(buffer: &[u8]) -> Option<u64> {
    be32_at(buffer, 4).map(|v| u64::from(v & 0x00ff_ffff))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put32le(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }
    fn put32be(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_be_bytes());
    }
    fn card(s: &str) -> Vec<u8> {
        let mut c = vec![b' '; 80];
        c[..s.len()].copy_from_slice(s.as_bytes());
        c
    }

    #[test]
    fn hints_lote21() {
        assert_eq!(HINT_FILEVAULT.extension, "sparseimage");
        assert_eq!(HINT_FILEVAULT.description, "Filevault");
        assert_eq!(HINT_FILEVAULT.signature, &FILEVAULT_HEADER);
        assert_eq!(HINT_FIT.extension, "fit");
        assert_eq!(HINT_FIT.sig_offset, 8);
        assert_eq!(HINT_FIT.signature, b".FIT");
        assert_eq!(HINT_FITS.extension, "fits");
        assert_eq!(HINT_FITS.description, "Flexible Image Transport System");
        assert_eq!(HINT_FITS.signature, b"SIMPLE  =");
        assert_eq!(HINT_FITS.signature.len(), 9);
        assert_eq!(FITS_BLOCK, 2880);
        assert_eq!(HINT_FLAC.extension, "flac");
        assert_eq!(HINT_FLAC.description, "FLAC audio");
        assert_eq!(HINT_FLAC.max_filesize, 1500 * 1024 * 1024);
        assert_eq!(HINT_FLAC.signature, b"fLaC\0");
        for h in [HINT_FILEVAULT, HINT_FIT, HINT_FITS, HINT_FLAC] {
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
        assert_eq!(HINT_FILEVAULT.max_filesize, PHOTOREC_MAX_FILE_SIZE);
        assert_eq!(HINT_FIT.max_filesize, PHOTOREC_MAX_FILE_SIZE);
        assert_eq!(HINT_FITS.max_filesize, PHOTOREC_MAX_FILE_SIZE);
    }

    #[test]
    fn fit_y_flac() {
        let mut f = [0u8; 12];
        f[0] = 12;
        put32le(&mut f, 4, 1000);
        assert_eq!(fit_accept(&f), Some(1012));
        f[0] = 14;
        assert_eq!(fit_accept(&f), Some(1016)); // +2 CRC
        f[0] = 11;
        assert_eq!(fit_accept(&f), None);
        assert_eq!(fit_accept(&[0u8; 4]), None);

        let mut l = [0u8; 8];
        l[0..4].copy_from_slice(b"fLaC");
        put32be(&mut l, 4, 0x80_00_10_00);
        // & 0xffffff -> 0x1000 = 4096
        assert_eq!(flac_first_size(&l), Some(4096));
        put32be(&mut l, 4, 34);
        assert_eq!(flac_first_size(&l), Some(34));
    }

    #[test]
    fn fits_cards() {
        assert_eq!(fits_get_val(&card("BITPIX  =                   16")), 16);
        assert_eq!(fits_get_val(&card("NAXIS   =                    2")), 2);
        assert_eq!(fits_get_val(&card("NAXIS1  =                  100")), 100);
        assert_eq!(fits_get_val(&card("sin igual"),), 0);
        assert_eq!(fits_get_val(&card("X       = -42")), 42); // '-' se salta, valor positivo

        // header completo: BITPIX 16 (factor 2), NAXIS 2, NAXIS1 100, NAXIS2 50 -> 2*100*50=10000
        let mut b = Vec::new();
        b.extend(card("SIMPLE  =                    T"));
        b.extend(card("BITPIX  =                   16"));
        b.extend(card("NAXIS   =                    2"));
        b.extend(card("NAXIS1  =                  100"));
        b.extend(card("NAXIS2  =                   50"));
        b.extend(card("END"));
        b.extend(vec![b' '; 80]);
        let (size, end_i, crea) = fits_info_pure(&b, 0);
        assert_eq!(size, 10000);
        assert_eq!(end_i, 400);
        assert_eq!(crea, None);

        // NAXIS=0 anula
        let mut b2 = Vec::new();
        b2.extend(card("SIMPLE  =                    T"));
        b2.extend(card("NAXIS   =                    0"));
        b2.extend(card("END"));
        b2.extend(vec![b' '; 80]);
        assert_eq!(fits_info_pure(&b2, 0).0, 0);

        // CREA_DAT detectada (offset de la comilla+1)
        let mut b3 = Vec::new();
        b3.extend(card("SIMPLE  =                    T"));
        b3.extend(card("CREA_DAT= '2024-06-15T12:00:00'"));
        b3.extend(card("END"));
        b3.extend(vec![b' '; 80]);
        let (_, _, crea3) = fits_info_pure(&b3, 0);
        let off = crea3.expect("crea_dat");
        assert_eq!(&b3[off..off + 4], b"2024");
    }
}
