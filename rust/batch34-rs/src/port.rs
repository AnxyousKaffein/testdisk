//! Puerto Rust de `src/file_mat.c`, `src/file_max.c`,
//! `src/file_maxis.c` y `src/file_mb.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch33-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `mat`: firma "MATLAB "; check exige endian u32@0x7c
//!   (le 00 01 'I' 'M' / be 01 00 'M' 'I'). Buffer >= 0x80.
//!   max_filesize propio: 10*1024*1024 (10 MiB, no PHOTOREC_MAX).
//! - `max`: firma "ViGFk"; sin chequeo.
//! - `maxis`: firma "DBPF"; exige ceros en 5,6,7; min=0x60.
//! - `mb`: firma en offset 8 ("MayaFOR4"/"MAYAFOR4" -> mb con
//!   calc=be32@4+8 Size, exige FOR4@0 y size>=8;
//!   "MPLEFOR4" -> ext "mp" sin calc). min=16.

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;
/// `max_filesize=10*1024*1024` de `file_hint_mat`.
pub const MAT_MAX_FILESIZE: u64 = 10 * 1024 * 1024;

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

/// `file_hint_mat` (`src/file_mat.c:37`).
pub const HINT_MAT: FormatHint = FormatHint {
    extension: "mat",
    description: "Matlab",
    max_filesize: MAT_MAX_FILESIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"MATLAB ",
};
/// Endianess MATLAB en 0x7c (IM roman).
pub const MAT_LE: [u8; 4] = [0x00, 0x01, b'I', b'M'];
pub const MAT_BE: [u8; 4] = [0x01, 0x00, b'M', b'I'];
pub const MAT_ENDIAN_OFF: usize = 0x7c;

/// Aceptacion de `header_check_mat_aux`: endian le o be en 0x7c.
pub fn mat_accept(buffer: &[u8]) -> bool {
    let slice = buffer.get(MAT_ENDIAN_OFF..MAT_ENDIAN_OFF + 4);
    slice == Some(&MAT_LE[..]) || slice == Some(&MAT_BE[..])
}

/// `file_hint_max` (`src/file_max.c:39`).
pub const HINT_MAX: FormatHint = FormatHint {
    extension: "max",
    description: "PaperPort",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"ViGFk",
};

/// `file_hint_maxis` (`src/file_maxis.c:37`).
pub const HINT_MAXIS: FormatHint = FormatHint {
    extension: "maxis",
    description: "Maxis games (ie. The Sims)",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"DBPF",
};
/// `min_filesize=0x60` de `header_check_maxis`.
pub const MAXIS_MIN: u64 = 0x60;

/// Aceptacion de `header_check_maxis`: ceros en bytes 5,6,7.
pub fn maxis_accept(buffer: &[u8]) -> bool {
    buffer.get(5) == Some(&0) && buffer.get(6) == Some(&0) && buffer.get(7) == Some(&0)
}

/// `file_hint_mb` (`src/file_mb.c:38`).
pub const HINT_MB: FormatHint = FormatHint {
    extension: "mb",
    description: "Maya",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 8,
    signature: b"MayaFOR4",
};
/// `min_filesize=16` de ambos checks de `file_mb.c`.
pub const MB_MIN: u64 = 16;

/// Aceptacion de `header_check_mb`: magic FOR4@0 y size be32@4 >= 8.
/// Devuelve calc = size + 8.
pub fn mb_accept(buffer: &[u8]) -> Option<u64> {
    if buffer.get(..4) != Some(b"FOR4") {
        return None;
    }
    let size = u64::from(be32_at(buffer, 4)?);
    if size < 8 {
        return None;
    }
    Some(size + 8)
}

/// Aceptacion de `header_check_mp`: magic FOR4@0.
pub fn mp_accept(buffer: &[u8]) -> bool {
    buffer.get(..4) == Some(b"FOR4")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put32be(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_be_bytes());
    }

    #[test]
    fn hints_lote34() {
        assert_eq!(HINT_MAT.extension, "mat");
        assert_eq!(HINT_MAT.description, "Matlab");
        assert_eq!(HINT_MAT.signature, b"MATLAB ");
        assert_eq!(HINT_MAT.signature.len(), 7);
        assert_eq!(MAT_MAX_FILESIZE, 10 * 1024 * 1024);
        assert_eq!(MAT_ENDIAN_OFF, 0x7c);
        assert_eq!(HINT_MAX.extension, "max");
        assert_eq!(HINT_MAX.description, "PaperPort");
        assert_eq!(HINT_MAX.signature, b"ViGFk");
        assert_eq!(HINT_MAXIS.extension, "maxis");
        assert_eq!(HINT_MAXIS.description, "Maxis games (ie. The Sims)");
        assert_eq!(HINT_MAXIS.signature, b"DBPF");
        assert_eq!(MAXIS_MIN, 0x60);
        assert_eq!(HINT_MB.extension, "mb");
        assert_eq!(HINT_MB.description, "Maya");
        assert_eq!(HINT_MB.sig_offset, 8);
        assert_eq!(HINT_MB.signature, b"MayaFOR4");
        assert_eq!(MB_MIN, 16);
        for h in [HINT_MAX, HINT_MAXIS, HINT_MB] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
        assert_eq!(HINT_MAT.recover, 1);
        assert_eq!(HINT_MAT.enable_by_default, 1);
    }

    #[test]
    fn aceptaciones_lote34() {
        // mat: endian le y be en 0x7c
        let mut m = vec![0u8; 0x80];
        m[MAT_ENDIAN_OFF..MAT_ENDIAN_OFF + 4].copy_from_slice(&MAT_LE);
        assert!(mat_accept(&m));
        m[MAT_ENDIAN_OFF..MAT_ENDIAN_OFF + 4].copy_from_slice(&MAT_BE);
        assert!(mat_accept(&m));
        m[MAT_ENDIAN_OFF] = 0x02;
        assert!(!mat_accept(&m));
        assert!(!mat_accept(&[0u8; 0x10]));

        // maxis
        let mut x = vec![0u8; 0x60];
        x[0..4].copy_from_slice(b"DBPF");
        assert!(maxis_accept(&x));
        x[6] = 1;
        assert!(!maxis_accept(&x));

        // mb / mp
        let mut mb = vec![0u8; 16];
        mb[0..4].copy_from_slice(b"FOR4");
        put32be(&mut mb, 4, 100);
        assert_eq!(mb_accept(&mb), Some(108));
        put32be(&mut mb, 4, 7);
        assert_eq!(mb_accept(&mb), None);
        mb[0..4].copy_from_slice(b"XXXX");
        assert_eq!(mb_accept(&mb), None);
        assert!(!mp_accept(&mb));
        mb[0..4].copy_from_slice(b"FOR4");
        assert!(mp_accept(&mb));
    }
}
