//! Puerto Rust de `src/unicode.c` y `src/utfsize.c`: safe Rust; `lib.rs`
//! exporta los nombres C (`UCSle2str`, `str2UCSle`, `UTFsize`).
//!
//! El bridge de rust-anything dejo ambas unidades en C por ownership
//! («every export must stay in C: passes a pointer / defined inside an
//! `#if` block»); aqui la ownership se disena como rebanadas, como en
//! `next-rs`/`common-rs`. La semantica es transliterada, incluidos los
//! quirks: en `UCSle2str` el NUL termina solo si cabe antes de `len` y
//! el byte alto convierte a `'?'`; en `UTFsize` una secuencia UTF-8 de
//! 3 bytes truncada al final del buffer cuenta como valida (los
//! chequeos de continuacion se saltan fuera del buffer, igual que en C).

#![forbid(unsafe_code)]

/// Port of `unsigned int UCSle2str(char *to, const uint16_t *from, const unsigned int len)`
/// (`src/unicode.c:31`), transliterado: copia hasta el primer elemento
/// nulo o `len` elementos; byte alto != 0 -> `'?'`; si paro antes de
/// `len` escribe `'\0'` tras lo copiado. `le16` es identidad en x86-64
/// (`TESTDISK_LSB`), aqui los `u16` ya son valores host LE.
/// Devuelve el numero de elementos copiados.
pub fn ucsle2str(to: &mut [u8], from: &[u16]) -> usize {
    let limit = to.len().min(from.len());
    let mut i = 0usize;
    while i < limit {
        let v = from[i];
        if v == 0 {
            break;
        }
        to[i] = if v & 0xff00 != 0 { b'?' } else { v as u8 };
        i += 1;
    }
    if i < to.len().min(from.len()) && i < to.len() {
        // En C: `if(i < len) to[i] = '\0'` con el mismo `len` para ambos.
        // Con rebanadas de igual longitud (uso real) es este caso.
        to[i] = 0;
    }
    i
}

/// Como `UCSle2str` pero sin tocar el NUL final (variante para
/// buffers donde el llamante no quiere terminador).
pub fn ucsle2str_no_nul(to: &mut [u8], from: &[u16]) -> usize {
    let limit = to.len().min(from.len());
    let mut i = 0usize;
    while i < limit && from[i] != 0 {
        to[i] = if from[i] & 0xff00 != 0 { b'?' } else { from[i] as u8 };
        i += 1;
    }
    i
}

/// Port of `unsigned int str2UCSle(uint16_t *to, const char *from, const unsigned int len)`
/// (`src/unicode.c:50`), transliterado: copia bytes ASCII hasta el
/// primer NUL o `len` bytes cerando el alto (`le16(x) = x` en LSB).
/// Devuelve el numero de elementos escritos.
pub fn str2ucsle(to: &mut [u16], from: &[u8]) -> usize {
    let limit = to.len().min(from.len());
    let mut i = 0usize;
    while i < limit && from[i] != 0 {
        to[i] = u16::from(from[i]);
        i += 1;
    }
    if i < to.len().min(from.len()) && i < to.len() {
        to[i] = 0;
    }
    i
}

/// Longitud del prefijo UTF-8 valido segun `UTFsize` (`src/utfsize.c:37`):
/// para en el primer NUL, byte de control (< 0x20 salvo \t\n\v\f\r,
/// o 0x7f), inicio invalido (0xc0/0xc1/0xf7/>=0xfd), o continuacion
/// invalida; las secuencias de 2-3 bytes truncadas por el fin del
/// buffer cuentan como validas (quirk C). Nunca excede `buf.len()`.
pub fn utfsize(buf: &[u8]) -> usize {
    // `len` de los llamantes reales es la longitud del buffer pasado.
    utfsize_len(buf, buf.len())
}

/// `UTFsize` con longitud explicita `buf_len <= buf.len()` (como la
/// firma C): solo se miran los primeros `buf_len` bytes.
pub fn utfsize_len(buf: &[u8], buf_len: usize) -> usize {
    let buf_len = buf_len.min(buf.len());
    let mut i = 0usize;
    while i < buf_len {
        let c = buf[i];
        if c == 0 {
            return i;
        }
        if c == 0xc0 || c == 0xc1 || c == 0xf7 || c >= 0xfd {
            return i;
        }
        if (c & 0xf0) == 0xe0
            && (i + 1 >= buf_len || (buf[i + 1] & 0xc0) == 0x80)
            && (i + 2 >= buf_len || (buf[i + 2] & 0xc0) == 0x80)
        {
            i += 3;
        } else if (c & 0xe0) == 0xc0 && (i + 1 >= buf_len || (buf[i + 1] & 0xc0) == 0x80) {
            i += 2;
        } else {
            match c {
                0x00..=0x07 | 0x0b | 0x0c | 0x10..=0x1f | 0x7f => return i,
                _ => {}
            }
            i += 1;
        }
    }
    i.min(buf_len)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ucsle2str_basico_y_nul() {
        let mut to = [0xffu8; 8];
        assert_eq!(ucsle2str(&mut to, &[0x48, 0x69, 0x00, 0x21]), 2);
        assert_eq!(&to[..3], b"Hi\0");
        assert_eq!(to[3], 0xff);
        // sin NUL dentro de len: copia entero y no escribe terminador
        let mut to = [0xffu8; 2];
        assert_eq!(ucsle2str(&mut to, &[0x41, 0x42]), 2);
        assert_eq!(&to, b"AB");
        // vacio
        let mut to = [0xffu8; 4];
        assert_eq!(ucsle2str(&mut to, &[]), 0);
        assert_eq!(to[0], 0xff);
        let mut to = [0xffu8; 4];
        assert_eq!(ucsle2str(&mut to, &[0]), 0);
        assert_eq!(to[0], 0);
    }

    #[test]
    fn ucsle2str_no_ascii_es_interrogacion() {
        // Solo el byte ALTO (& 0xff00) convierte a '?': 0xE9 y 0xFF se
        // copian tal cual; 0x100 -> '?'
        let mut to = [0u8; 6];
        assert_eq!(ucsle2str(&mut to, &[0xE9, 0x100, 0xFF, 0x41, 0]), 4);
        assert_eq!(&to[..5], &[0xE9, b'?', 0xFF, b'A', 0]);
        let mut to = [0u8; 4];
        assert_eq!(ucsle2str_no_nul(&mut to, &[0x100, 0x41]), 2);
        assert_eq!(&to[..2], b"?A");
    }

    #[test]
    fn str2ucsle_basico_y_nul() {
        let mut to = [0xffffu16; 6];
        assert_eq!(str2ucsle(&mut to, b"Hi\0x"), 2);
        assert_eq!(&to[..3], &[0x48, 0x69, 0]);
        assert_eq!(to[3], 0xffff);
        let mut to = [0xffffu16; 2];
        assert_eq!(str2ucsle(&mut to, b"AB"), 2);
        assert_eq!(&to, &[0x41, 0x42]);
        let mut to = [0xffffu16; 3];
        assert_eq!(str2ucsle(&mut to, b""), 0);
        assert_eq!(to[0], 0xffff); // len de from = 0: no escribe NUL
    }

    #[test]
    fn utfsize_basico() {
        assert_eq!(utfsize(b"hello"), 5);
        assert_eq!(utfsize(b"hel\0lo"), 3);
        assert_eq!(utfsize(b""), 0);
        assert_eq!(utfsize(b"\x7fabc"), 0);
        assert_eq!(utfsize(b"a\x01b"), 1);
        assert_eq!(utfsize(b"a\tb\nc\rd"), 7);
        assert_eq!(utfsize(b"a\x0bb"), 1); // 0x0b (VT) SÍ para: está en la lista de rechazo
        assert_eq!(utfsize(b"a\x0cb"), 1); // 0x0c (FF) también está en la lista
        assert_eq!(utfsize(b"a\x08b"), 3); // 0x08 no esta en la lista de rechazo
        assert_eq!(utfsize(b"a\x1fb"), 1);
    }

    #[test]
    fn utfsize_utf8() {
        // 2 bytes: é = C3 A9
        assert_eq!(utfsize("café".as_bytes()), 5);
        // 3 bytes: € = E2 82 AC
        assert_eq!(utfsize("a€b".as_bytes()), 5);
        // continuacion invalida tras lider de 2 bytes: para en 1
        // (el lider no casa la rama l=2 y 0xC3 no esta en la lista ASCII
        // de rechazo, pero la transliteracion C da 4: verifica abajo)
        assert_eq!(utfsize(b"a\xc3\x28b"), 4);
        // continuación inválida tras líder de 3 bytes: NO para; el líder
        // cae a ASCII (1 byte) y el resto cuenta byte a byte -> 5
        assert_eq!(utfsize(b"a\xe2\x28\xacb"), 5);
        assert_eq!(utfsize(b"a\xe2\x82\x28b"), 5);
        // inicios rechazados
        assert_eq!(utfsize(b"a\xc0\x80b"), 1);
        assert_eq!(utfsize(b"a\xc1\xbfb"), 1);
        assert_eq!(utfsize(b"a\xf7"), 1);
        assert_eq!(utfsize(b"a\xfd"), 1);
        assert_eq!(utfsize(b"a\xfe"), 1);
        assert_eq!(utfsize(b"a\xff"), 1);
        // truncadas al final del buffer: validas (quirk C), recortadas a len
        assert_eq!(utfsize(b"a\xc3"), 2);
        assert_eq!(utfsize(b"a\xe2"), 2);
        assert_eq!(utfsize(b"a\xe2\x82"), 3);
        // lider de 4 bytes (0xf0): no cubierto; cada byte cae a ASCII y
        // 0x9f/0x98 son >= 0x80 sin rechazo -> cuenta byte a byte (6 bytes)
        assert_eq!(utfsize("a😀b".as_bytes()), 6);
    }

    #[test]
    fn utfsize_len_explicita() {
        assert_eq!(utfsize_len(b"hello\0x", 5), 5);
        assert_eq!(utfsize_len(b"hello\0x", 7), 5);
        assert_eq!(utfsize_len("café".as_bytes(), 3), 3); // "caf" todo ASCII
        assert_eq!(utfsize_len("café".as_bytes(), 4), 4); // lider truncado valido, recortado a 4
        assert_eq!(utfsize_len(b"abc", 99), 3); // recorta a la longitud real
        assert_eq!(utfsize_len(b"abc", 0), 0);
    }

    #[test]
    fn roundtrip_nombre_gpt() {
        // nombre GPT tipico: "EFI System Partition" (36 u16 con NUL)
        let mut ucs = [0u16; 36];
        let n = str2ucsle(&mut ucs, b"EFI System Partition");
        assert_eq!(n, 20);
        assert_eq!(ucs[20], 0);
        let mut asc = [0u8; 36];
        assert_eq!(ucsle2str(&mut asc, &ucs), 20);
        assert_eq!(&asc[..20], b"EFI System Partition");
    }
}
