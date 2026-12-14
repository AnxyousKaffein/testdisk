//! Puerto Rust de `src/file_fbk.c`, `src/file_fbx.c`,
//! `src/file_fcp.c` y `src/file_fcs.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch18-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `fbk`/`fcp`: firma-only sin chequeo (TableData / KeyG).
//! - `fbx`: firma Kaydara de 20B (con NUL final implicito en el
//!   literal C de 20 chars incl. 2 espacios); fija `file_check_fbx`
//!   (footer de 11 ceros + 237 extra).
//! - `fcs`: firma FCS3.0; check con DOS parsers ASCII
//!   (`ascii2int` saturante y `ascii2int2` con delimitador) y
//!   exploracion del segmento TEXT buscando $ENDDATA/$ENDSTEXT/
//!   $ENDANALYSIS. min=58, calc=max(ends)+9.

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

/// `file_hint_fbk` (`src/file_fbk.c:37`).
pub const HINT_FBK: FormatHint = FormatHint {
    extension: "fbk",
    description: "Microsoft Dynamics NAV (MS Navision)",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"TableData ",
};

/// `file_hint_fbx` (`src/file_fbx.c:37`).
pub const HINT_FBX: FormatHint = FormatHint {
    extension: "fbx",
    description: "Kaydara 3D file",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"Kaydara FBX Binary  ",
};
/// Footer de `file_check_fbx`: 11 ceros con 237 extra.
pub const FBX_FOOTER: [u8; 11] = [0; 11];
pub const FBX_FOOTER_EXTRA: u32 = 237;

/// `file_hint_fcp` (`src/file_fcp.c:36`).
pub const FCP_HEADER: [u8; 5] = [0xA2, b'K', b'e', b'y', b'G'];
pub const HINT_FCP: FormatHint = FormatHint {
    extension: "fcp",
    description: "Final Cut Pro",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &FCP_HEADER,
};

/// `file_hint_fcs` (`src/file_fcs.c:40`).
pub const FCS_HEADER: [u8; 6] = [b'F', b'C', b'S', b'3', b'.', b'0'];
pub const HINT_FCS: FormatHint = FormatHint {
    extension: "fcs",
    description: "Flow Cytometry Standard 3.0",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &FCS_HEADER,
};
/// `sizeof(struct fcs_header)` packed = 58; `min_filesize=58`.
pub const FCS_HEADER_SIZE: usize = 58;
/// Limite de saturacion de los parsers (`0x1999999999999998`).
pub const FCS_SATURATION: u64 = 0x1999_9999_9999_9998;
/// Rechazo si algun fin >= 0x8000000000000000-9.
pub const FCS_END_LIMIT: u64 = 0x8000_0000_0000_0000 - 9;

/// Transliteracion de `ascii2int` (`src/file_fcs.c:66`): espacios
/// solo antes del primer digito; otro char -> 0; overflow ->
/// 0xffffffffffffffff.
pub fn fcs_ascii2int(s: &[u8]) -> u64 {
    let mut res: u64 = 0;
    for &c in s {
        if c.is_ascii_digit() {
            res = res.wrapping_mul(10).wrapping_add(u64::from(c - b'0'));
            if res > FCS_SATURATION {
                return u64::MAX;
            }
        } else if !(c == b' ' && res == 0) {
            return 0;
        }
    }
    res
}

/// Transliteracion de `ascii2int2` (`src/file_fcs.c:94`): para en
/// delimitador, o en espacio tras digitos; overflow devuelve el
/// valor acumulado (sin saturar a MAX).
pub fn fcs_ascii2int2(s: &[u8], delimiter: u8) -> u64 {
    let mut res: u64 = 0;
    for &c in s {
        if c.is_ascii_digit() {
            res = res.wrapping_mul(10).wrapping_add(u64::from(c - b'0'));
            if res > FCS_SATURATION {
                return res;
            }
        } else if c == delimiter {
            return res;
        } else if c == b' ' && res > 0 {
            return res;
        } else if c != b' ' {
            return 0;
        }
    }
    res
}

/// Aceptacion + calc de `header_check_fcs` (parte pura): parsea los
/// 6 campos ASCII, exige orden, explora TEXT si data/analysis end
/// son 0, rechaza ends gigantes y devuelve max(ends)+9.
pub fn fcs_calculated(buffer: &[u8]) -> Option<u64> {
    if buffer.len() < FCS_HEADER_SIZE {
        return None;
    }
    let text_start = fcs_ascii2int(&buffer[10..18]);
    let text_end = fcs_ascii2int(&buffer[18..26]);
    let mut data_start = fcs_ascii2int(&buffer[26..34]);
    let mut data_end = fcs_ascii2int(&buffer[34..42]);
    let mut analysis_start = fcs_ascii2int(&buffer[42..50]);
    let mut analysis_end = fcs_ascii2int(&buffer[50..58]);
    let _ = (&mut data_start, &mut analysis_start);
    if !(text_start <= text_end && data_start <= data_end && analysis_start <= analysis_end) {
        return None;
    }
    let mut stext_end: u64 = 0;
    if (data_end == 0 || analysis_end == 0) && text_start < buffer.len() as u64 {
        let delimiter = buffer[text_start as usize];
        let smallest = (buffer.len() as u64).min(text_end) as usize;
        let mut i = 0usize;
        while i < smallest {
            if buffer[i] == delimiter {
                if i + 1 + 8 + 1 < smallest
                    && &buffer[i + 1..i + 1 + 8] == b"$ENDDATA"
                    && buffer[i + 1 + 8] == delimiter
                {
                    data_end = fcs_ascii2int2(&buffer[i + 1 + 8 + 1..smallest], delimiter);
                } else if i + 1 + 9 + 1 < smallest
                    && &buffer[i + 1..i + 1 + 9] == b"$ENDSTEXT"
                    && buffer[i + 1 + 9] == delimiter
                {
                    stext_end = fcs_ascii2int2(&buffer[i + 1 + 9 + 1..smallest], delimiter);
                } else if i + 1 + 12 + 1 < smallest
                    && &buffer[i + 1..i + 1 + 12] == b"$ENDANALYSIS"
                    && buffer[i + 1 + 12] == delimiter
                {
                    analysis_end =
                        fcs_ascii2int2(&buffer[i + 1 + 12 + 1..smallest], delimiter);
                }
            }
            i += 1;
        }
    }
    if data_end >= FCS_END_LIMIT || analysis_end >= FCS_END_LIMIT || stext_end >= FCS_END_LIMIT {
        return None;
    }
    let mut calc = data_end + 9;
    if calc < analysis_end + 9 {
        calc = analysis_end + 9;
    }
    if calc < stext_end + 9 {
        calc = stext_end + 9;
    }
    Some(calc)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fcs_buf(text: (&str, &str), data: (&str, &str), ana: (&str, &str), extra: &[u8]) -> Vec<u8> {
        // Campos ASCII rellenos con espacios (como el formato real).
        let mut b = vec![b' '; 58 + extra.len()];
        b[0..6].copy_from_slice(&FCS_HEADER);
        // reserved[4] en 6..10 a ceros, como en un FCS real
        b[6..10].copy_from_slice(&[0, 0, 0, 0]);
        // Relleno a la izquierda con espacios (el formato FCS real;
        // `ascii2int` rechaza espacios tras los digitos).
        let put = |b: &mut [u8], off: usize, s: &str| {
            let end = off + 8;
            b[end - s.len()..end].copy_from_slice(s.as_bytes());
        };
        put(&mut b, 10, text.0);
        put(&mut b, 18, text.1);
        put(&mut b, 26, data.0);
        put(&mut b, 34, data.1);
        put(&mut b, 42, ana.0);
        put(&mut b, 50, ana.1);
        b[58..].copy_from_slice(extra);
        b
    }

    #[test]
    fn hints_lote19() {
        assert_eq!(HINT_FBK.extension, "fbk");
        assert_eq!(HINT_FBK.description, "Microsoft Dynamics NAV (MS Navision)");
        assert_eq!(HINT_FBK.signature, b"TableData ");
        assert_eq!(HINT_FBX.extension, "fbx");
        assert_eq!(HINT_FBX.description, "Kaydara 3D file");
        assert_eq!(HINT_FBX.signature, b"Kaydara FBX Binary  ");
        assert_eq!(HINT_FBX.signature.len(), 20);
        assert_eq!(FBX_FOOTER, [0; 11]);
        assert_eq!(FBX_FOOTER_EXTRA, 237);
        assert_eq!(HINT_FCP.extension, "fcp");
        assert_eq!(HINT_FCP.description, "Final Cut Pro");
        assert_eq!(HINT_FCP.signature, &FCP_HEADER);
        assert_eq!(HINT_FCS.extension, "fcs");
        assert_eq!(HINT_FCS.description, "Flow Cytometry Standard 3.0");
        assert_eq!(HINT_FCS.signature, &FCS_HEADER);
        assert_eq!(FCS_HEADER_SIZE, 58);
        for h in [HINT_FBK, HINT_FBX, HINT_FCP, HINT_FCS] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    #[test]
    fn fcs_parsers() {
        assert_eq!(fcs_ascii2int(b"  123"), 123);
        assert_eq!(fcs_ascii2int(b"12a"), 0);
        assert_eq!(fcs_ascii2int(b"12 "), 0); // espacio tras digitos -> 0 en ascii2int
        assert_eq!(fcs_ascii2int(b"9999999999999999999"), u64::MAX); // overflow satura
        assert_eq!(fcs_ascii2int(b"        "), 0);
        assert_eq!(fcs_ascii2int2(b"456/", b'/'), 456);
        assert_eq!(fcs_ascii2int2(b"456 ", b'/'), 456); // espacio tras digitos para
        assert_eq!(fcs_ascii2int2(b"  12/", b'/'), 12); // espacios iniciales tolerados
        assert_eq!(fcs_ascii2int2(b"12x/", b'/'), 0);
        // overflow en ascii2int2 devuelve el acumulado (sin saturar)
        assert!(fcs_ascii2int2(b"9999999999999999999/", b'/') > FCS_SATURATION);
    }

    #[test]
    fn fcs_header_checks() {
        // campos directos validos
        let b = fcs_buf(("58", "100"), ("101", "1000"), ("0", "0"), &[]);
        assert_eq!(fcs_calculated(&b), Some(1009));
        // orden invalido -> None
        let b = fcs_buf(("100", "58"), ("0", "0"), ("0", "0"), &[]);
        assert_eq!(fcs_calculated(&b), None);
        // exploracion TEXT: $ENDDATA/$ENDSTEXT/$ENDANALYSIS con '/'
        let txt = b"/$ENDDATA/12345/$ENDSTEXT/2222/$ENDANALYSIS/333/";
        let mut c = fcs_buf(("58", "200"), ("0", "0"), ("0", "0"), &vec![b' '; 200][..]);
        c[58..58 + txt.len()].copy_from_slice(txt);
        // gana el mayor: data_end=12345 (+9)
        assert_eq!(fcs_calculated(&c), Some(12345 + 9));
        // sin $END*: ends 0 -> calc=9
        let c2 = fcs_buf(("58", "200"), ("0", "0"), ("0", "0"), &[]);
        assert_eq!(fcs_calculated(&c2), Some(9));
    }
}
