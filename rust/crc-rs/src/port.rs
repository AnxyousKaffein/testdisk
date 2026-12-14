//! The Rust port of `src/crc.c`: safe Rust; `lib.rs` exports each function under its C name.
//!
//! Replace each `unimplemented!` with the port of the C function. C has no error channel:
//! return what the C code returns, and never panic (a panic aborts at the C boundary).

#![forbid(unsafe_code)]

/// Port of `unsigned int get_crc32(const void*buf, const unsigned int len, const uint32_t seed)` (`src/crc.c:88`).
///
/// `buf`: the bytes the C code reads, as long as its length parameter says.
pub fn get_crc32(buf: &[u8], seed: u32) -> std::ffi::c_uint {
    let mut crc32val = seed;
    for &b in buf {
        crc32val = CRC32_TAB[((crc32val ^ u32::from(b)) & 0xff) as usize] ^ (crc32val >> 8);
    }
    crc32val
}

const CRC32_TAB: [u32; 256] = make_crc32_table(0xEDB88320);

const fn make_crc32_table(poly: u32) -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut i = 0usize;
    while i < 256 {
        let mut r = i as u32;
        let mut j = 8;
        while j > 0 {
            r = if r & 1 != 0 { (r >> 1) ^ poly } else { r >> 1 };
            j -= 1;
        }
        table[i] = r;
        i += 1;
    }
    table
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_vector() {
        // CRC-32 of "123456789" with seed 0xFFFF_FFFF then final complement is 0xCBF43926,
        // the standard check value; here the C code does not complement, so seed ^ 0xFFFFFFFF.
        let v = get_crc32(b"123456789", 0xFFFF_FFFF);
        assert_eq!(v, 0xCBF4_3926u32 ^ 0xFFFF_FFFF);
    }

    #[test]
    fn empty_keeps_seed() {
        assert_eq!(get_crc32(b"", 42), 42);
    }
}
