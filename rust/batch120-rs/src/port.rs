//! Puerto Rust de `filegen.c`: predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// `file_check_cmp` (sin FramaC): comparacion de checks.
pub fn file_check_cmp(
    a_len: u32,
    a_off: u32,
    a_val: &[u8],
    b_len: u32,
    b_off: u32,
    b_val: &[u8],
) -> i32 {
    if a_len == 0 && b_len != 0 {
        return -1;
    }
    if a_len != 0 && b_len == 0 {
        return 1;
    }
    let res = a_off as i32 - b_off as i32;
    if res != 0 {
        return res;
    }
    if a_len == 0 && b_len == 0 {
        return 0;
    }
    let min_len = a_len.min(b_len) as usize;
    let n = a_val.len().min(min_len).min(b_val.len());
    for i in 0..n {
        if a_val[i] != b_val[i] {
            return i32::from(a_val[i]) - i32::from(b_val[i]);
        }
    }
    b_len as i32 - a_len as i32
}

/// `data_check_size`.
pub fn data_check_size(file_size: u64, buffer_size: u32, calculated: u64) -> i32 {
    if file_size + (buffer_size / 2) as u64 >= calculated {
        2 // DC_STOP
    } else {
        1 // DC_CONTINUE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote120() {
        assert_eq!(file_check_cmp(0, 0, b"", 3, 0, b"abc"), -1);
        assert_eq!(file_check_cmp(3, 0, b"abc", 0, 0, b""), 1);
        assert_eq!(file_check_cmp(3, 5, b"abc", 3, 3, b"xyz"), 2);
        assert_eq!(file_check_cmp(2, 0, b"ab", 3, 0, b"abc"), 1);
        assert_eq!(data_check_size(100, 512, 1000), 1);
        assert_eq!(data_check_size(900, 512, 1000), 2);
    }
}
