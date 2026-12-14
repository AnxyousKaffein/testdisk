//! Puerto Rust de `src/file_mov.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints `file_hint_mov` /
//! `file_hint_mov_mdat` y los `header_check_mov` /
//! `data_check_mov` / `file_rename_mov` equivalentes para
//! verificacion contra el C enlazado (mismo patron que
//! `batch75-rs`).
//!
//! Quirks (fieles al C):
//! - `is_known_atom`: 18 tipos; `header_check_mov_aux`
//!   recorre atomos (size64 si size==1) distinguiendo
//!   pnot/wide/moov/ftyp/mdat con extensiones dinamicas.
//! - Guarda `header_check_mov` (viejo mov terminado ->adv)
//!   y guarda mdat interna (anim) con header_ignored.
//! - `data_check_mov`: mdat + conocidos avanzan; resto STOP.

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;

/// Tabla pura de un formato (campos de `file_hint_t`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormatHint {
    pub extension: &'static str,
    pub description: &'static str,
    pub max_filesize: u64,
    pub recover: i32,
    pub enable_by_default: u32,
}

/// `file_hint_mov` (`src/file_mov.c:45`).
pub const HINT_MOV: FormatHint = FormatHint {
    extension: "mov",
    description: "mov/mp4/3gp/3g2/jp2",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};

/// `file_hint_mov_mdat` (`src/file_mov.c:54`).
pub const HINT_MOV_MDAT: FormatHint = FormatHint {
    extension: "mov/mdat",
    description: "Recover mdat atom as a separate file",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 0,
};

/// `sizeof(atom_struct)`=8, `type@4`; `sizeof(atom64)`=16, `size@8`.
pub const ATOM_SIZE: usize = 8;
pub const ATOM_TYPE_OFF: usize = 4;
pub const ATOM64_SIZE: usize = 16;
pub const ATOM64_SIZE_OFF: usize = 8;

/// Tope atomos del C: `0x800000000000` (decimal enorme).
pub const MOV_ATOM_MAX: u64 = 0x8000_0000_0000;

/// `is_known_atom` (`src/file_mov.c:113`).
pub fn is_known_atom(atom: &[u8]) -> bool {
    atom.len() >= 4
        && (atom[0..4] == *b"cmov"
            || atom[0..4] == *b"cmvd"
            || atom[0..4] == *b"dcom"
            || atom[0..4] == *b"free"
            || atom[0..4] == *b"ftyp"
            || atom[0..4] == *b"jp2h"
            || atom[0..4] == *b"mdia"
            || atom[0..4] == *b"meta"
            || atom[0..4] == *b"moov"
            || atom[0..4] == *b"PICT"
            || atom[0..4] == *b"pnot"
            || atom[0..4] == *b"skip"
            || atom[0..4] == *b"stbl"
            || atom[0..4] == *b"thum"
            || atom[0..4] == *b"trak"
            || atom[0..4] == *b"uuid"
            || atom[0..4] == *b"wide"
            || atom[0..4] == *b"jP  ")
}

/// Extension tras `ftyp` segun major brand (`header_check_mov_aux`).
pub fn mov_ftyp_extension(brand: &[u8]) -> Option<&'static str> {
    if brand.starts_with(b"isom")
        || brand.starts_with(b"mp41")
        || brand.starts_with(b"mp42")
        || brand.starts_with(b"mmp4")
        || brand.starts_with(b"M4B")
        || brand.starts_with(b"M4P")
        || brand.starts_with(b"XAVC")
    {
        Some("mp4")
    } else if brand.starts_with(b"M4A ") {
        Some("m4a")
    } else if brand.starts_with(b"3gp") {
        Some("3gp")
    } else if brand.starts_with(b"3g2") {
        Some("3g2")
    } else if brand.starts_with(b"heic") {
        Some("heic")
    } else if brand.starts_with(b"jp2 ") {
        Some("jp2")
    } else if brand.starts_with(b"qt  ") {
        Some("mov")
    } else if brand.starts_with(b"crx ") {
        Some("cr3")
    } else {
        None
    }
}

fn be32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4).map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}
fn be64_at(b: &[u8], off: usize) -> Option<u64> {
    b.get(off..off + 8).map(|s| u64::from_be_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]]))
}

/// Tamano de atomo en `off` (be32, o be64 si ==1); None si <8/<16.
pub fn mov_atom_size(buffer: &[u8], off: usize) -> Option<u64> {
    let size32 = be32_at(buffer, off)?;
    if size32 == 1 {
        let size64 = be64_at(buffer, off + ATOM64_SIZE_OFF)?;
        if size64 < 16 {
            return None;
        }
        Some(size64)
    } else if size32 < 8 {
        None
    } else {
        Some(u64::from(size32))
    }
}

/// Resultado clasificado de un atomo candidato en el aux.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MovKind {
    /// pnot atom_size==20 -> "mov"+rename.
    Pnot,
    /// wide atom_size==8 -> "mov"+rename.
    Wide,
    /// moov atom_size<=256^3 -> "mov"+rename.
    Moov,
    /// ftyp con marca conocida -> extension dinamica.
    Ftyp(&'static str),
    /// mdat -> "mov"+rename (tras guardas).
    Mdat,
    /// Atomo desconocido: se salta.
    Skip,
}

/// Clasificacion de `header_check_mov_aux` para el atomo en `off`.
/// Devuelve None en los rechazos directos del C (return 0).
pub fn mov_classify(buffer: &[u8], off: usize) -> Option<(u64, MovKind)> {
    let atom_size = mov_atom_size(buffer, off)?;
    if atom_size >= MOV_ATOM_MAX {
        return None;
    }
    let t = buffer.get(off + 4..off + 8)?;
    if t == b"pnot" {
        if atom_size != 20 {
            return None;
        }
        return Some((atom_size, MovKind::Pnot));
    }
    if t == b"wide" {
        if atom_size != 8 {
            return None;
        }
        return Some((atom_size, MovKind::Wide));
    }
    if t == b"moov" {
        if atom_size > 256 * 256 * 256 {
            return None;
        }
        return Some((atom_size, MovKind::Moov));
    }
    if t == b"ftyp" {
        if atom_size < 20 || (atom_size & 3) != 0 || atom_size > 256 {
            return None;
        }
        let brand = buffer.get(off + 8..off + 12)?;
        return match mov_ftyp_extension(brand) {
            Some(ext) => Some((atom_size, MovKind::Ftyp(ext))),
            None => Some((atom_size, MovKind::Skip)),
        };
    }
    if t == b"mdat" {
        return Some((atom_size, MovKind::Mdat));
    }
    Some((atom_size, MovKind::Skip))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hints_lote76() {
        assert_eq!(HINT_MOV.extension, "mov");
        assert_eq!(HINT_MOV.description, "mov/mp4/3gp/3g2/jp2");
        assert_eq!(HINT_MOV_MDAT.extension, "mov/mdat");
        assert_eq!(HINT_MOV_MDAT.description, "Recover mdat atom as a separate file");
        assert_eq!(HINT_MOV.enable_by_default, 1);
        assert_eq!(HINT_MOV_MDAT.enable_by_default, 0);
        for h in [HINT_MOV, HINT_MOV_MDAT] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
        }
        assert_eq!(ATOM_SIZE, 8);
        assert_eq!(ATOM64_SIZE, 16);
        assert_eq!(MOV_ATOM_MAX, 0x8000_0000_0000);
    }

    #[test]
    fn aceptaciones_lote76() {
        assert!(is_known_atom(b"moov"));
        assert!(is_known_atom(b"jP  "));
        assert!(!is_known_atom(b"mdat"));
        assert!(!is_known_atom(b"zzzz"));

        assert_eq!(mov_ftyp_extension(b"isom"), Some("mp4"));
        assert_eq!(mov_ftyp_extension(b"M4A "), Some("m4a"));
        assert_eq!(mov_ftyp_extension(b"3gp5"), Some("3gp"));
        assert_eq!(mov_ftyp_extension(b"3g2x"), Some("3g2"));
        assert_eq!(mov_ftyp_extension(b"heic"), Some("heic"));
        assert_eq!(mov_ftyp_extension(b"jp2 "), Some("jp2"));
        assert_eq!(mov_ftyp_extension(b"qt  "), Some("mov"));
        assert_eq!(mov_ftyp_extension(b"crx "), Some("cr3"));
        assert_eq!(mov_ftyp_extension(b"zzzz"), None);

        // moov atom 100
        let mut b = vec![0u8; 32];
        b[0..4].copy_from_slice(&100u32.to_be_bytes());
        b[4..8].copy_from_slice(b"moov");
        assert_eq!(mov_atom_size(&b, 0), Some(100));
        assert_eq!(mov_classify(&b, 0), Some((100, MovKind::Moov)));

        // pnot !=20 -> None
        let mut p = vec![0u8; 32];
        p[0..4].copy_from_slice(&24u32.to_be_bytes());
        p[4..8].copy_from_slice(b"pnot");
        assert_eq!(mov_classify(&p, 0), None);

        // skip atom 12
        let mut s = vec![0u8; 32];
        s[0..4].copy_from_slice(&12u32.to_be_bytes());
        s[4..8].copy_from_slice(b"free");
        assert_eq!(mov_classify(&s, 0), Some((12, MovKind::Skip)));

        // atom64 size=24 mdat
        let mut q = vec![0u8; 32];
        q[0..4].copy_from_slice(&1u32.to_be_bytes());
        q[4..8].copy_from_slice(b"mdat");
        q[8..16].copy_from_slice(&24u64.to_be_bytes());
        assert_eq!(mov_atom_size(&q, 0), Some(24));
        assert_eq!(mov_classify(&q, 0), Some((24, MovKind::Mdat)));

        // size<8 -> None
        let mut r = vec![0u8; 32];
        r[0..4].copy_from_slice(&4u32.to_be_bytes());
        r[4..8].copy_from_slice(b"moov");
        assert_eq!(mov_atom_size(&r, 0), None);
    }
}
