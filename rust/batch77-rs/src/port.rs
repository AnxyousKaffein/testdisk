//! Puerto Rust de `src/file_sig.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C la hint `file_hint_sig` y el
//! `header_check_sig` equivalente para verificacion contra
//! el C enlazado (mismo patron que `batch76-rs`).
//!
//! Quirks (fieles al C):
//! - `signature_cmp`: sig_size 0 va primero; luego offset;
//!   luego memcmp del menor con desempate +1/-1.
//! - `str_uint_hex/dec`: tope `>=0x10000000` para en el ultimo
//!   digito consumido (sin avanzar al siguiente).
//! - `load_signature`: comillas simple/doble con escapes,
//!   `0x` en pares hex, separadores espacio/tab/CR/coma.
//! - `parse_signature_file`: comentarios `#` y lineas vacias;
//!   linea valida -> insert + register_header_check.

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;
/// `PHOTOREC_MAX_SIG_OFFSET` / `PHOTOREC_MAX_SIG_SIZE`.
pub const PHOTOREC_MAX_SIG_OFFSET: u32 = 65535;
pub const PHOTOREC_MAX_SIG_SIZE: usize = 4095;

/// Tabla pura de `file_hint_sig` (`src/file_sig.c:113`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormatHint {
    pub extension: &'static str,
    pub description: &'static str,
    pub max_filesize: u64,
    pub recover: i32,
    pub enable_by_default: u32,
}

/// `file_hint_sig`.
pub const HINT_SIG: FormatHint = FormatHint {
    extension: "custom",
    description: "Own custom signatures",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};

/// `sizeof(signature_t)`=40 (medido): list 16B, ext@16, sig@24,
/// sig_size@32, offset@36.
pub const SIG_STRUCT_SIZE: usize = 40;
pub const SIG_LIST_SIZE: usize = 16;
pub const SIG_EXT_OFF: usize = 16;
pub const SIG_SIG_OFF: usize = 24;
pub const SIG_SIZE_OFF: usize = 32;
pub const SIG_OFFSET_OFF: usize = 36;
/// `sizeof(struct td_list_head)`=16 (next@0, prev@8).
pub const LIST_HEAD_SIZE: usize = 16;
pub const LIST_NEXT_OFF: usize = 0;
pub const LIST_PREV_OFF: usize = 8;

/// `escaped_char` (`src/file_sig.c:424`).
pub fn escaped_char(c: u8) -> u8 {
    match c {
        b'b' => 8,
        b'n' => b'\n',
        b't' => b'\t',
        b'r' => b'\r',
        b'0' => 0,
        _ => c,
    }
}

/// `load_hex1` (`src/file_sig.c:448`): 0x10 si no hex.
pub fn load_hex1(c: u8) -> u32 {
    match c {
        b'0'..=b'9' => u32::from(c - b'0'),
        b'A'..=b'F' => u32::from(c - b'A' + 10),
        b'a'..=b'f' => u32::from(c - b'a' + 10),
        _ => 0x10,
    }
}

/// `load_hex2` (`src/file_sig.c:464`): 0x100 si invalido.
pub fn load_hex2(c1: u8, c2: u8) -> u32 {
    let v1 = load_hex1(c1);
    let v2 = load_hex1(c2);
    if v1 >= 0x10 || v2 >= 0x10 {
        0x100
    } else {
        v1 * 16 + v2
    }
}

/// `str_uint_hex` (`src/file_sig.c:342`): devuelve (valor, nuevo
/// indice). Para en el primer no-hex o al superar 0x10000000
/// (sin consumir el siguiente caracter).
pub fn str_uint_hex(s: &[u8], mut i: usize) -> (u32, usize) {
    let mut res: u32 = 0;
    loop {
        if i >= s.len() {
            return (res, i);
        }
        let c = s[i];
        let d = match c {
            b'0'..=b'9' => u32::from(c - b'0'),
            b'A'..=b'F' => u32::from(c - b'A' + 10),
            b'a'..=b'f' => u32::from(c - b'a' + 10),
            _ => return (res, i),
        };
        res = res.wrapping_mul(16).wrapping_add(d);
        if res >= 0x1000_0000 {
            return (res, i);
        }
        i += 1;
    }
}

/// `str_uint_dec` (`src/file_sig.c:380`).
pub fn str_uint_dec(s: &[u8], mut i: usize) -> (u32, usize) {
    let mut res: u32 = 0;
    while i < s.len() && s[i].is_ascii_digit() {
        res = res.wrapping_mul(10).wrapping_add(u32::from(s[i] - b'0'));
        if res >= 0x1000_0000 {
            return (res, i);
        }
        i += 1;
    }
    (res, i)
}

/// `str_uint` (`src/file_sig.c:409`): `0x` -> hex, si no dec.
pub fn str_uint(s: &[u8], i: usize) -> (u32, usize) {
    if i + 1 < s.len() && s[i] == b'0' && (s[i + 1] == b'x' || s[i + 1] == b'X') {
        str_uint_hex(s, i + 2)
    } else {
        str_uint_dec(s, i)
    }
}

/// `memcmp` como int en [-255,255] (primer byte distinto).
pub fn memcmp_int(a: &[u8], b: &[u8], n: usize) -> i32 {
    let n = n.min(a.len()).min(b.len());
    for k in 0..n {
        if a[k] != b[k] {
            return i32::from(a[k]) - i32::from(b[k]);
        }
    }
    0
}

/// `signature_cmp` sobre tuplas (offset, sig_size, sig).
/// Orden: size 0 primero; luego offset; luego memcmp del
/// menor con +/-1 de desempate.
pub fn signature_cmp_pure(
    a_off: u32,
    a_size: u32,
    a_sig: &[u8],
    b_off: u32,
    b_size: u32,
    b_sig: &[u8],
) -> i32 {
    if a_size == 0 && b_size != 0 {
        return -1;
    }
    if a_size != 0 && b_size == 0 {
        return 1;
    }
    let res = a_off as i32 - b_off as i32;
    if res != 0 {
        return res;
    }
    if a_size <= b_size {
        let r = memcmp_int(a_sig, b_sig, a_size as usize);
        if r != 0 {
            return r;
        }
        1
    } else {
        let r = memcmp_int(a_sig, b_sig, b_size as usize);
        if r != 0 {
            return r;
        }
        -1
    }
}

/// `load_signature` (`src/file_sig.c:483`): parsea hasta `\n`
/// o fin. Devuelve (size, nuevo indice) o (0, indice) si error
/// (el C devuelve 0 sin actualizar *ptr en error).
pub fn load_signature(s: &[u8], mut i: usize) -> (usize, usize, Vec<u8>) {
    let mut tmp: Vec<u8> = Vec::new();
    while i < s.len() && s[i] != b'\n' && s[i] != 0 {
        if tmp.len() >= PHOTOREC_MAX_SIG_SIZE {
            return (0, i, Vec::new());
        }
        match s[i] {
            b' ' | b'\t' | b'\r' | b',' => {
                i += 1;
            }
            b'\'' => {
                i += 1;
                if i >= s.len() || s[i] == 0 {
                    return (0, i, Vec::new());
                }
                if s[i] == b'\\' {
                    i += 1;
                    if i >= s.len() || s[i] == 0 {
                        return (0, i, Vec::new());
                    }
                    tmp.push(escaped_char(s[i]));
                } else {
                    tmp.push(s[i]);
                }
                i += 1;
                if i >= s.len() || s[i] != b'\'' {
                    return (0, i, Vec::new());
                }
                i += 1;
            }
            b'"' => {
                i += 1;
                loop {
                    if i >= s.len() || s[i] == 0 {
                        return (0, i, Vec::new());
                    }
                    if s[i] == b'"' {
                        break;
                    }
                    if tmp.len() >= PHOTOREC_MAX_SIG_SIZE {
                        return (0, i, Vec::new());
                    }
                    if s[i] == b'\\' {
                        i += 1;
                        if i >= s.len() || s[i] == 0 {
                            return (0, i, Vec::new());
                        }
                        tmp.push(escaped_char(s[i]));
                    } else {
                        tmp.push(s[i]);
                    }
                    i += 1;
                }
                i += 1; // saltar comilla de cierre
            }
            b'0' => {
                if i + 1 < s.len() && (s[i + 1] == b'x' || s[i + 1] == b'X') {
                    i += 2;
                    while i + 1 < s.len() && s[i].is_ascii_hexdigit() && s[i + 1].is_ascii_hexdigit() {
                        if tmp.len() >= PHOTOREC_MAX_SIG_SIZE {
                            return (0, i, Vec::new());
                        }
                        let val = load_hex2(s[i], s[i + 1]);
                        if val >= 0x100 {
                            break;
                        }
                        i += 2;
                        tmp.push(val as u8);
                    }
                } else {
                    return (0, i, Vec::new());
                }
            }
            _ => {
                return (0, i, Vec::new());
            }
        }
    }
    let size = tmp.len();
    (size, i, tmp)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hints_lote77() {
        assert_eq!(HINT_SIG.extension, "custom");
        assert_eq!(HINT_SIG.description, "Own custom signatures");
        assert_eq!(HINT_SIG.max_filesize, PHOTOREC_MAX_FILE_SIZE);
        assert_eq!(PHOTOREC_MAX_SIG_OFFSET, 65535);
        assert_eq!(PHOTOREC_MAX_SIG_SIZE, 4095);
        assert_eq!(SIG_STRUCT_SIZE, 40);
        assert_eq!(SIG_EXT_OFF, 16);
        assert_eq!(SIG_SIG_OFF, 24);
        assert_eq!(SIG_SIZE_OFF, 32);
        assert_eq!(SIG_OFFSET_OFF, 36);
    }

    #[test]
    fn aceptaciones_lote77() {
        assert_eq!(escaped_char(b'n'), b'\n');
        assert_eq!(escaped_char(b'x'), b'x');
        assert_eq!(escaped_char(b'0'), 0);
        assert_eq!(load_hex1(b'F'), 15);
        assert_eq!(load_hex1(b'G'), 0x10);
        assert_eq!(load_hex2(b'1', b'a'), 0x1a);
        assert_eq!(load_hex2(b'z', b'a'), 0x100);

        let (v, i) = str_uint(b"0x1A ", 0);
        assert_eq!((v, i), (26, 4));
        let (v, i) = str_uint(b"42 ", 0);
        assert_eq!((v, i), (42, 2));
        let (v, _) = str_uint(b"268435456", 0);
        assert_eq!(v, 0x1000_0000);

        assert_eq!(signature_cmp_pure(0, 0, b"", 5, 4, b"zzzz"), -1);
        assert_eq!(signature_cmp_pure(5, 4, b"zzzz", 0, 0, b""), 1);
        assert_eq!(signature_cmp_pure(3, 4, b"aaaa", 5, 4, b"zzzz"), -2);
        assert_eq!(signature_cmp_pure(5, 2, b"ab", 5, 4, b"abcd"), 1);
        assert_eq!(signature_cmp_pure(5, 4, b"abcd", 5, 2, b"ab"), -1);
        assert_eq!(signature_cmp_pure(5, 4, b"abce", 5, 4, b"abcd"), 1);

        let (sz, ni, tmp) = load_signature(b"0x41 0x42\n", 0);
        assert_eq!(sz, 2);
        assert_eq!(tmp, vec![b'A', b'B']);
        assert_eq!(ni, 9);
        let (sz, _, tmp) = load_signature(b"'a' \"bc\" 0x00\n", 0);
        assert_eq!(tmp, vec![b'a', b'b', b'c', 0]);
        assert_eq!(sz, 4);
        let (sz, _, _) = load_signature(b"zz\n", 0);
        assert_eq!(sz, 0);
    }
}
