//! Puerto Rust de `src/file_lxo.c`, `src/file_lz.c`,
//! `src/file_lzh.c` y `src/file_lzo.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch32-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `lxo`: firma FORM; check bifurca LXO ("lxo")/LWO ("lwo") en
//!   offset 8; calc=be32(size@4)+8 >= sizeof(lxo_header)=11. Size.
//! - `lz`: firma LZIP\x01, sin chequeo.
//! - `lzh`: ONCE firmas de metodo en offset 2; check por nivel en
//!   buffer[20]: 0 exige header_size==22+filename_len (y fija el
//!   rename), 1 exige reserved_20==0x20, 2 acepta siempre; otros
//!   niveles (3..: solo por firma) rechazan por el switch.
//! - `lzo`: firma \x89LZO... de 9B; sin chequeo.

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

fn be32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4)
        .map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}

/// `file_hint_lxo` (`src/file_lxo.c:38`).
pub const HINT_LXO: FormatHint = FormatHint {
    extension: "lxo",
    description: "lxo/lwo 3d model",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"FORM",
};
/// `sizeof(struct lxo_header)` packed = 4+4+3 = 11.
pub const LXO_HEADER_SIZE: u64 = 11;

/// Extension+calc de `header_check_lxo`: "lxo" si type=="LXO",
/// "lwo" si "LWO"; calc=be32(size@4)+8 (exige >=11).
pub fn lxo_accept(buffer: &[u8]) -> Option<(&'static str, u64)> {
    let size = u64::from(be32_at(buffer, 4)?) + 8;
    if size < LXO_HEADER_SIZE {
        return None;
    }
    match buffer.get(8..11) {
        Some(b"LXO") => Some(("lxo", size)),
        Some(b"LWO") => Some(("lwo", size)),
        _ => None,
    }
}

/// `file_hint_lz` (`src/file_lz.c:37`).
pub const LZ_HEADER: [u8; 5] = [b'L', b'Z', b'I', b'P', 0x01];
pub const HINT_LZ: FormatHint = FormatHint {
    extension: "lz",
    description: "lzip compressed file",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &LZ_HEADER,
};

/// `file_hint_lzo` (`src/file_lzo.c:37`).
pub const LZO_HEADER: [u8; 9] = [0x89, b'L', b'Z', b'O', 0x00, 0x0d, 0x0a, 0x1a, 0x0a];
pub const HINT_LZO: FormatHint = FormatHint {
    extension: "lzo",
    description: "lzo archive",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &LZO_HEADER,
};

/// `file_hint_lzh` (`src/file_lzh.c:39`).
pub const HINT_LZH: FormatHint = FormatHint {
    extension: "lzh",
    description: "lzh/LArc archive",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 2,
    signature: b"-lh0-",
};
/// Las once firmas de metodo LZH en offset 2 (`src/file_lzh.c:181`).
pub const LZH_METHODS: [&[u8]; 11] = [
    b"-lh0-", b"-lh1-", b"-lh2-", b"-lh3-", b"-lh4-", b"-lh5-",
    b"-lh6-", b"-lh7-", b"-lhd-", b"-lzs-", b"-lz4-",
];
/// `sizeof(struct lzh_level0/1)` = 22 (packed, medido).
pub const LZH_LEVEL0_SIZE: usize = 22;
pub const LZH_LEVEL1_SIZE: usize = 22;
/// Offset de filename_len en level0/1 = 21; reserved_20 en 19.
pub const LZH_FN_LEN_OFF: usize = 21;
pub const LZH_RES20_OFF: usize = 19;

/// Nivel aceptado de `header_check_lzh` segun buffer[20]:
/// 0 (con rename), 1, 2; `None` si rechaza.
pub fn lzh_accept(buffer: &[u8]) -> Option<u8> {
    match buffer.get(20).copied().unwrap_or(0xff) {
        0 => {
            let hs = usize::from(*buffer.get(0)?);
            let fl = usize::from(*buffer.get(LZH_FN_LEN_OFF)?);
            if hs != 22 + fl {
                return None;
            }
            Some(0)
        }
        1 => {
            if buffer.get(LZH_RES20_OFF) != Some(&0x20) {
                return None;
            }
            Some(1)
        }
        2 => Some(2),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put32be(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_be_bytes());
    }

    #[test]
    fn hints_lote33() {
        assert_eq!(HINT_LXO.extension, "lxo");
        assert_eq!(HINT_LXO.description, "lxo/lwo 3d model");
        assert_eq!(HINT_LXO.signature, b"FORM");
        assert_eq!(LXO_HEADER_SIZE, 11);
        assert_eq!(HINT_LZ.extension, "lz");
        assert_eq!(HINT_LZ.description, "lzip compressed file");
        assert_eq!(HINT_LZ.signature, &LZ_HEADER);
        assert_eq!(HINT_LZO.extension, "lzo");
        assert_eq!(HINT_LZO.description, "lzo archive");
        assert_eq!(HINT_LZO.signature, &LZO_HEADER);
        assert_eq!(HINT_LZO.signature.len(), 9);
        assert_eq!(HINT_LZH.extension, "lzh");
        assert_eq!(HINT_LZH.description, "lzh/LArc archive");
        assert_eq!(HINT_LZH.sig_offset, 2);
        assert_eq!(HINT_LZH.signature, b"-lh0-");
        assert_eq!(LZH_METHODS.len(), 11);
        assert_eq!(LZH_METHODS[10], b"-lz4-");
        assert_eq!(LZH_LEVEL0_SIZE, 22);
        for h in [HINT_LXO, HINT_LZ, HINT_LZO, HINT_LZH] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    #[test]
    fn aceptaciones_lote33() {
        let mut x = vec![0u8; 11];
        x[0..4].copy_from_slice(b"FORM");
        put32be(&mut x, 4, 100);
        x[8..11].copy_from_slice(b"LXO");
        assert_eq!(lxo_accept(&x), Some(("lxo", 108)));
        x[8..11].copy_from_slice(b"LWO");
        assert_eq!(lxo_accept(&x), Some(("lwo", 108)));
        x[8..11].copy_from_slice(b"XXX");
        assert_eq!(lxo_accept(&x), None);
        put32be(&mut x, 4, 0); // size=8 < 11
        x[8..11].copy_from_slice(b"LXO");
        assert_eq!(lxo_accept(&x), None);

        // lzh nivel 0: header_size == 22+filename_len
        let mut l = vec![0u8; 64];
        l[0] = 27;
        l[2..7].copy_from_slice(b"-lh0-");
        l[LZH_FN_LEN_OFF] = 5;
        l[20] = 0;
        assert_eq!(lzh_accept(&l), Some(0));
        l[0] = 26;
        assert_eq!(lzh_accept(&l), None);
        // nivel 1: reserved_20 == 0x20 (byte 19), level en 20
        l[0] = 22;
        l[19] = 0x20;
        l[20] = 1;
        assert_eq!(lzh_accept(&l), Some(1));
        l[19] = 0x00;
        assert_eq!(lzh_accept(&l), None);
        // nivel 2: acepta siempre
        l[20] = 2;
        assert_eq!(lzh_accept(&l), Some(2));
        l[20] = 3;
        assert_eq!(lzh_accept(&l), None);
    }
}
