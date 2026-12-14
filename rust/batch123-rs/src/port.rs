//! Puerto Rust de `hpa_dco.c`: predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// Flags de capacidad ATA.
pub const DISK_HAS_48_SUPPORT: u32 = 0x01;
/// DISK_HAS_HPA_SUPPORT.
pub const DISK_HAS_HPA_SUPPORT: u32 = 0x02;
/// DISK_HAS_REMOVABLE_SUPPORT.
pub const DISK_HAS_REMOVABLE_SUPPORT: u32 = 0x04;
/// DISK_HAS_DCO_SUPPORT.
pub const DISK_HAS_DCO_SUPPORT: u32 = 0x08;

/// Decodifica el maximo nativo desde el sense buffer SG
/// (como sg_read_native_max_ext).
pub fn decode_native_max_ext(word2: u16, word3: u16, word4: u16) -> u64 {
    ((word2 >> 8) as u64)
        | (((word3 >> 8) as u64) << 8)
        | (((word4 >> 8) as u64) << 16)
        | (((word2 & 0xff) as u64) << 24)
        | (((word3 & 0xff) as u64) << 32)
        | (((word4 & 0xff) as u64) << 48)
}

/// Extrae hdsize del buffer DCO (tras byteswap, firma 0xA5 y checksum 0).
pub fn dco_hdsize(words: &[u16; 256]) -> u64 {
    (words[3] as u64)
        | ((words[4] as u64) << 16)
        | ((words[5] as u64) << 32)
        | ((words[6] as u64) << 48)
}

/// user_max 48 bits desde id_val[100..104].
pub fn user_max_48(w: &[u16]) -> u64 {
    ((w[103] as u64) << 48)
        | ((w[102] as u64) << 32)
        | ((w[101] as u64) << 16)
        | (w[100] as u64)
}

/// user_max 28 bits desde id_val[60..62].
pub fn user_max_28(w: &[u16]) -> u64 {
    ((w[61] as u64) << 16) | (w[60] as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote123() {
        assert_eq!(decode_native_max_ext(0x0100, 0x0200, 0x0300), 0x30201);
        let mut w = [0u16; 256];
        w[3] = 0x1111;
        w[4] = 0x2222;
        w[5] = 0x3333;
        w[6] = 0x4444;
        assert_eq!(dco_hdsize(&w), 0x4444333322221111);
        let mut idw = [0u16; 104];
        idw[100] = 1;
        idw[101] = 2;
        idw[102] = 3;
        idw[103] = 4;
        assert_eq!(user_max_48(&idw), 0x0004_0003_0002_0001);
        idw[60] = 0xAAAA;
        idw[61] = 0xBBBB;
        assert_eq!(user_max_28(&idw), 0xBBBBAAAA);
    }
}
