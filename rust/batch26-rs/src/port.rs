//! Puerto Rust de `src/file_gsm.c`, `src/file_hdf5.c`,
//! `src/file_hdf.c` y `src/file_hdr.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch25-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `gsm`: DIECISEIS firmas de 1 byte 0xd0..0xdf; check exige >=3
//!   bloques validos completos dentro de blocksize y guarda de
//!   continuacion (header_ignored). enable_by_default=0.
//! - `hdf5`: check bifurca por offsets_size==8 (solo 64-bit);
//!   calc desde dos offsets segun version 0/otra.
//! - `hdf`: file_check escanea DDHs encadenados con relectura;
//!   max_filesize = PHOTOREC_MAX_SIZE_32 ((1<<31)-1).
//! - `hdr`: bifurca cab (unk2==0 y filesize==0x200) / hdr.

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;
/// `PHOTOREC_MAX_SIZE_32` (`src/filegen.h:38`).
pub const PHOTOREC_MAX_SIZE_32: u64 = (1u64 << 31) - 1;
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

/// `file_hint_gsm` (`src/file_gsm.c:39`): enable_by_default=0.
pub const HINT_GSM: FormatHint = FormatHint {
    extension: "gsm",
    description: "Group Speciale Mobile GSM 06.10",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 0,
    sig_offset: 0,
    signature: &[0xd0],
};
/// `sizeof(struct block_header)` = 1 + 32 = 33.
pub const GSM_BLOCK_SIZE: usize = 33;

/// Aceptacion de `header_check_gsm` (parte pura): todos los
/// bloques de `blocksize` bytes tienen marker en 0xd0..=0xdf y
/// hay al menos 3 bloques completos.
pub fn gsm_accept(buffer: &[u8], blocksize: u64) -> bool {
    let bs = blocksize as usize;
    let nblocks = bs / GSM_BLOCK_SIZE;
    if nblocks < 3 {
        return false;
    }
    (0..nblocks).all(|i| {
        buffer
            .get(i * GSM_BLOCK_SIZE)
            .is_some_and(|&m| (0xd0..=0xdf).contains(&m))
    })
}

/// `file_hint_hdf5` (`src/file_hdf5.c:43`).
pub const HDF5_HEADER: [u8; 8] = [0x89, b'H', b'D', b'F', b'\r', b'\n', 0x1a, b'\n'];
pub const HINT_HDF5: FormatHint = FormatHint {
    extension: "h5",
    description: "Hierarchical Data Format 5",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &HDF5_HEADER,
};
/// `sizeof(struct hdf5_superblock)` packed = 16 (8+8 campos de 1B).
pub const HDF5_SB_SIZE: usize = 16;

fn le64_at(b: &[u8], off: usize) -> Option<u64> {
    b.get(off..off + 8).map(|s| {
        u64::from_le_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]])
    })
}

/// Resultado de `header_check_hdf5` puro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hdf5Accept {
    /// Rechazo (version>2, offsets<1, o calc<0x1c+24 con offsets==8).
    Reject,
    /// Acepta con calc (offsets_size==8).
    WithCalc(u64),
    /// Acepta sin calc (offsets_size != 8).
    Plain,
}

/// Transliteracion de `header_check_hdf5` (`src/file_hdf5.c:71`):
/// version@8, offsets_size@13 (lengths_size@14 no se usa);
/// calc le64@0x28 (v0) o le64@0x2c.
pub fn hdf5_accept(buffer: &[u8]) -> Hdf5Accept {
    let version = buffer.get(8).copied().unwrap_or(0);
    if version > 2 {
        return Hdf5Accept::Reject;
    }
    let offsets_size = buffer.get(13).copied().unwrap_or(0);
    if offsets_size < 1 {
        return Hdf5Accept::Reject;
    }
    if offsets_size == 8 {
        let off = if version == 0 { 0x18 + 2 * 8 } else { 0x1C + 2 * 8 };
        let Some(calc) = le64_at(buffer, off) else {
            return Hdf5Accept::Reject;
        };
        if calc < 0x1C + 3 * 8 {
            return Hdf5Accept::Reject;
        }
        return Hdf5Accept::WithCalc(calc);
    }
    Hdf5Accept::Plain
}

/// `file_hint_hdf` (`src/file_hdf.c:44`): max = MAX_SIZE_32.
pub const HINT_HDF: FormatHint = FormatHint {
    extension: "hdf",
    description: "Hierarchical Data Format 4",
    max_filesize: PHOTOREC_MAX_SIZE_32,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &[0x0e, 0x03, 0x13, 0x01],
};

fn be16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2)
        .map(|s| u16::from_be_bytes([s[0], s[1]]))
}

/// Aceptacion de `header_check_hdf`: `be16(size@4) != 0`.
pub fn hdf_accept(buffer: &[u8]) -> bool {
    be16_at(buffer, 4).is_some_and(|v| v != 0)
}

/// `file_hint_hdr` (`src/file_hdr.c:41`).
pub const HINT_HDR: FormatHint = FormatHint {
    extension: "hdr",
    description: "InstallShield",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"ISc(",
};

fn le32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}
fn le16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2)
        .map(|s| u16::from_le_bytes([s[0], s[1]]))
}

/// Extension+calc de `header_check_hdr`:
/// `Some(("cab", None))` si unk2==0 y filesize==0x200;
/// `Some(("hdr", Some(filesize)))` en caso contrario;
/// `None` si val0100!=0x100 o val00000000!=0.
pub fn hdr_accept(buffer: &[u8]) -> Option<(&'static str, Option<u64>)> {
    if le16_at(buffer, 6) != Some(0x100) {
        return None;
    }
    if le32_at(buffer, 8) != Some(0) {
        return None;
    }
    let unk2 = le16_at(buffer, 16)?;
    let filesize = le32_at(buffer, 20)?;
    if unk2 == 0 && filesize == 0x200 {
        Some(("cab", None))
    } else {
        Some(("hdr", Some(u64::from(filesize))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put32le(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }
    fn put16le(b: &mut [u8], off: usize, v: u16) {
        b[off..off + 2].copy_from_slice(&v.to_le_bytes());
    }
    fn put64le(b: &mut [u8], off: usize, v: u64) {
        b[off..off + 8].copy_from_slice(&v.to_le_bytes());
    }

    #[test]
    fn hints_lote26() {
        assert_eq!(HINT_GSM.extension, "gsm");
        assert_eq!(HINT_GSM.description, "Group Speciale Mobile GSM 06.10");
        assert_eq!(HINT_GSM.enable_by_default, 0);
        assert_eq!(HINT_GSM.signature, &[0xd0]);
        assert_eq!(GSM_BLOCK_SIZE, 33);
        assert_eq!(HINT_HDF5.extension, "h5");
        assert_eq!(HINT_HDF5.description, "Hierarchical Data Format 5");
        assert_eq!(HINT_HDF5.signature, &HDF5_HEADER);
        assert_eq!(HDF5_SB_SIZE, 16);
        assert_eq!(HINT_HDF.extension, "hdf");
        assert_eq!(HINT_HDF.description, "Hierarchical Data Format 4");
        assert_eq!(HINT_HDF.max_filesize, PHOTOREC_MAX_SIZE_32);
        assert_eq!(PHOTOREC_MAX_SIZE_32, (1u64 << 31) - 1);
        assert_eq!(HINT_HDR.extension, "hdr");
        assert_eq!(HINT_HDR.description, "InstallShield");
        assert_eq!(HINT_HDR.signature, b"ISc(");
        for h in [HINT_GSM, HINT_HDF5, HINT_HDF, HINT_HDR] {
            assert_eq!(h.recover, 1);
        }
        assert_eq!(HINT_HDF5.enable_by_default, 1);
        assert_eq!(HINT_HDF.enable_by_default, 1);
        assert_eq!(HINT_HDR.enable_by_default, 1);
    }

    #[test]
    fn aceptaciones_lote26() {
        let mut g = vec![0u8; 33 * 4];
        for i in 0..4 {
            g[i * 33] = 0xd0 + i as u8;
        }
        assert!(gsm_accept(&g, 33 * 4));
        assert!(gsm_accept(&g, 33 * 3));
        assert!(!gsm_accept(&g, 33 * 2));
        g[33] = 0xc0;
        assert!(!gsm_accept(&g, 33 * 4));
        g[33] = 0xdf;
        assert!(gsm_accept(&g, 33 * 4));

        let mut h = vec![0u8; 64];
        h[0..8].copy_from_slice(&HDF5_HEADER);
        h[8] = 0; // version 0
        h[13] = 8; // offsets_size
        put64le(&mut h, 0x18 + 16, 1000);
        assert_eq!(hdf5_accept(&h), Hdf5Accept::WithCalc(1000));
        h[8] = 1;
        put64le(&mut h, 0x1C + 16, 2000);
        assert_eq!(hdf5_accept(&h), Hdf5Accept::WithCalc(2000));
        h[8] = 3;
        assert_eq!(hdf5_accept(&h), Hdf5Accept::Reject);
        h[8] = 1;
        h[13] = 0;
        assert_eq!(hdf5_accept(&h), Hdf5Accept::Reject);
        h[13] = 4;
        assert_eq!(hdf5_accept(&h), Hdf5Accept::Plain);
        h[13] = 8;
        put64le(&mut h, 0x1C + 16, 0x1C + 24 - 1);
        assert_eq!(hdf5_accept(&h), Hdf5Accept::Reject);

        let mut d = [0u8; 6];
        d[4] = 0;
        d[5] = 1;
        assert!(hdf_accept(&d));
        d[5] = 0;
        assert!(!hdf_accept(&d));

        let mut r = vec![0u8; 24];
        r[0..4].copy_from_slice(b"ISc(");
        put16le(&mut r, 6, 0x100);
        put32le(&mut r, 8, 0);
        put16le(&mut r, 16, 0);
        put32le(&mut r, 20, 0x200);
        assert_eq!(hdr_accept(&r), Some(("cab", None)));
        put32le(&mut r, 20, 5000);
        assert_eq!(hdr_accept(&r), Some(("hdr", Some(5000))));
        put16le(&mut r, 6, 0x101);
        assert_eq!(hdr_accept(&r), None);
        put16le(&mut r, 6, 0x100);
        put32le(&mut r, 8, 1);
        assert_eq!(hdr_accept(&r), None);
    }
}
