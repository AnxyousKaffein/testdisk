//! Puerto Rust de `dir.c`: predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// Meses abreviados (`monstr`).
pub const MONSTR: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// `ftypelet`: letra de tipo segun bits de modo.
pub fn ftypelet(bits: u32) -> u8 {
    if bits & 0o170000 == 0o060000 {
        b'b'
    } else if bits & 0o170000 == 0o020000 {
        b'c'
    } else if bits & 0o170000 == 0o040000 {
        b'd'
    } else if bits & 0o170000 == 0o100000 {
        b'-'
    } else if bits & 0o170000 == 0o010000 {
        b'p'
    } else if bits & 0o170000 == 0o120000 {
        b'l'
    } else if bits & 0o170000 == 0o140000 {
        b's'
    } else {
        b'?'
    }
}

/// `mode_string`: 10 caracteres + NUL (devuelve 10 bytes).
pub fn mode_string(mode: u32) -> [u8; 11] {
    let mut s = [b'-'; 11];
    s[0] = ftypelet(mode);
    s[1] = if mode & 0o400 != 0 { b'r' } else { b'-' };
    s[2] = if mode & 0o200 != 0 { b'w' } else { b'-' };
    s[3] = if mode & 0o100 != 0 { b'x' } else { b'-' };
    s[4] = if mode & 0o040 != 0 { b'r' } else { b'-' };
    s[5] = if mode & 0o020 != 0 { b'w' } else { b'-' };
    s[6] = if mode & 0o010 != 0 { b'x' } else { b'-' };
    s[7] = if mode & 0o004 != 0 { b'r' } else { b'-' };
    s[8] = if mode & 0o002 != 0 { b'w' } else { b'-' };
    s[9] = if mode & 0o001 != 0 { b'x' } else { b'-' };
    s[10] = 0;
    if mode & 0o4000 != 0 {
        s[3] = if s[3] != b'x' { b'S' } else { b's' };
    }
    if mode & 0o2000 != 0 {
        s[6] = if s[6] != b'x' { b'S' } else { b's' };
    }
    if mode & 0o1000 != 0 {
        s[9] = if s[9] != b'x' { b'T' } else { b't' };
    }
    s
}

/// `strip_fn` sobre un buffer mutable (Linux la usa en fopen_local).
pub fn strip_fn(buf: &mut [u8]) {
    let mut i = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    while i > 0 && (buf[i - 1] == b' ' || buf[i - 1] == b'.') {
        i -= 1;
    }
    if i == 0 && i < buf.len() && (buf[i] == b' ' || buf[i] == b'.') {
        buf[i] = b'_';
        i += 1;
    }
    if i < buf.len() {
        buf[i] = 0;
    }
}

/// `filename_convert` (variante Linux: copia directa).
pub fn filename_convert(dst: &mut [u8], src: &[u8], n: usize) -> usize {
    let mut i = 0usize;
    while i < n && i < src.len() && src[i] != 0 {
        dst[i] = src[i];
        i += 1;
    }
    if i < dst.len() {
        dst[i] = 0;
    }
    i
}

/// Comparador de `filesort`: devuelve >0/<0/0 como strcmp (signo).
pub fn filesort_cmp(
    a_mode: u32,
    a_name: &[u8],
    b_mode: u32,
    b_name: &[u8],
) -> i32 {
    let res = ((b_mode & 0o040000) as i32) - ((a_mode & 0o040000) as i32);
    if res != 0 {
        return res;
    }
    let a_is_dir = a_mode & 0o040000 != 0;
    let b_is_dir = b_mode & 0o040000 != 0;
    if a_is_dir && a_name == b"." {
        return -1;
    }
    if a_is_dir && a_name == b".." && b_name != b"." {
        return -1;
    }
    if b_is_dir && b_name == b"." {
        return 1;
    }
    if b_is_dir && b_name == b".." && a_name != b"." {
        return 1;
    }
    // strcmp
    let mut i = 0usize;
    loop {
        let ca = if i < a_name.len() { a_name[i] } else { 0 };
        let cb = if i < b_name.len() { b_name[i] } else { 0 };
        if ca != cb {
            return i32::from(ca) - i32::from(cb);
        }
        if ca == 0 {
            return 0;
        }
        i += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote118() {
        assert_eq!(ftypelet(0o100644), b'-');
        assert_eq!(ftypelet(0o040755), b'd');
        let m = mode_string(0o100644);
        assert_eq!(&m[..10], b"-rw-r--r--");
        let m2 = mode_string(0o104755);
        assert_eq!(m2[3], b's');
        let mut buf = *b"file.txt...";
        strip_fn(&mut buf);
        assert_eq!(&buf[..8], b"file.txt");
        assert_eq!(filesort_cmp(0o040000, b"zzzz", 0o100000, b"aaaa") < 0, true);
    }
}
