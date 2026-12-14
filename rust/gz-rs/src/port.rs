//! Puerto Rust de `src/file_gz.c` (variante compilada en este arbol:
//! `HAVE_ZLIB_H=1` pero `HAVE_LIBZ` off, asi que la rama activa es
//! la simple sin inflado): safe Rust; `lib.rs` exporta bajo los
//! nombres C la hint y los `header_check_*` / `register_*`
//! equivalentes para verificacion contra el C enlazado.
//!
//! Quirks fieles (variante compilada):
//! - Firma `\x1f\x8b\x08` en 0; check exige flags reservados a cero
//!   enmascarados con 0xe0, recorre FEXTRA/FNAME/FCOMMENT/FHCRC y
//!   exige off<512 y off<buffer_size.
//! - Guarda doc: si el viejo ya es doc, header_ignored_adv; si
//!   devuelve 0, rechaza (antes del reset).
//! - Fija min=22, time=le32(mtime@4), rename propio y ext "gz".
//! - `file_rename_gz`: lee 512B, valida cabecera, salta FEXTRA y
//!   renombra con el FNAME (offset calculado) si hay FNAME.
//! - La rama con inflado (bgzf/bam/bai/csi/pvp/xoj/als/prproj/
//!   gnucash/kmy/RData/xml.gz/schematic/sla.gz/html.gz/tar.gz)
//!   NO compila aqui (HAVE_LIBZ off): queda como unidad separada
//!   tras la feature `zlib`.

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;
/// Flags gzip (`src/file_gz.c:81`).
pub const GZ_FHCRC: u8 = 2;
pub const GZ_FEXTRA: u8 = 4;
pub const GZ_FNAME: u8 = 8;
pub const GZ_FCOMMENT: u8 = 0x10;

/// Tabla pura de la hint (campos de `file_hint_t` + firma registrada).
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

/// `file_hint_gz` (`src/file_gz.c:52`).
pub const GZ_HEADER: [u8; 3] = [0x1F, 0x8B, 0x08];
pub const HINT_GZ: FormatHint = FormatHint {
    extension: "gz",
    description: "gzip compressed data",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &GZ_HEADER,
};

/// Resultado parcial del escaneo de cabecera gzip (variante simple).
pub struct GzScan {
    /// `off` final tras FEXTRA/FNAME/FCOMMENT/FHCRC (<512 exigido).
    pub off: usize,
    /// `time` le32 en offset 4.
    pub mtime: u32,
    /// `true` si la cabecera es valida (magia + off<512 + off<buflen).
    pub valid: bool,
    /// Offset del FNAME para el rename (`None` si no hay FNAME).
    pub fname_off: Option<usize>,
}

fn le32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}
fn le16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2)
        .map(|s| u16::from_le_bytes([s[0], s[1]]))
}

/// Escaneo puro de la cabecera (`header_check_gz` sin la parte zlib
/// ni la guarda doc, que van en la frontera).
pub fn gz_scan(buffer: &[u8]) -> GzScan {
    let invalid = GzScan {
        off: 10,
        mtime: 0,
        valid: false,
        fname_off: None,
    };
    if buffer.len() < 4
        || buffer[0] != 0x1F
        || buffer[1] != 0x8B
        || buffer[2] != 0x08
        || (buffer[3] & 0xe0) != 0
    {
        return invalid;
    }
    let flags = buffer[3];
    let mtime = le32_at(buffer, 4).unwrap_or(0);
    let mut off: usize = 10;
    let mut fname_off: Option<usize> = None;
    if (flags & GZ_FEXTRA) != 0 {
        off += 2;
        off += usize::from(le16_at(buffer, 10).unwrap_or(0));
    }
    if (flags & GZ_FNAME) != 0 {
        fname_off = Some(off);
        while off < buffer.len() && buffer[off] != 0 {
            off += 1;
        }
        off += 1;
    }
    if (flags & GZ_FCOMMENT) != 0 {
        while off < buffer.len() && buffer[off] != 0 {
            off += 1;
        }
        off += 1;
    }
    if (flags & GZ_FHCRC) != 0 {
        off += 2;
    }
    GzScan {
        off,
        mtime,
        valid: off < 512 && off < buffer.len(),
        fname_off,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put32le(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }

    #[test]
    fn hints_gz() {
        assert_eq!(HINT_GZ.extension, "gz");
        assert_eq!(HINT_GZ.description, "gzip compressed data");
        assert_eq!(HINT_GZ.signature, &GZ_HEADER);
        assert_eq!(HINT_GZ.max_filesize, PHOTOREC_MAX_FILE_SIZE);
        assert_eq!(HINT_GZ.recover, 1);
        assert_eq!(HINT_GZ.enable_by_default, 1);
    }

    #[test]
    fn gz_scans() {
        // sin opcionales, flags=0
        let mut b = vec![0u8; 64];
        b[0] = 0x1F;
        b[1] = 0x8B;
        b[2] = 0x08;
        put32le(&mut b, 4, 1_700_000_000);
        let s = gz_scan(&b);
        assert!(s.valid);
        assert_eq!(s.off, 10);
        assert_eq!(s.mtime, 1_700_000_000);
        assert_eq!(s.fname_off, None);
        // flags reservados -> invalido
        b[3] = 0xE0;
        assert!(!gz_scan(&b).valid);
        b[3] = 0x00;
        // FEXTRA de 6 bytes: off = 10+2+6 = 18
        b[3] = GZ_FEXTRA;
        b[10] = 6;
        b[11] = 0;
        let s = gz_scan(&b);
        assert!(s.valid);
        assert_eq!(s.off, 18);
        // FNAME: off apunta al nombre tras FEXTRA
        b[3] = GZ_FEXTRA | GZ_FNAME;
        b[18..22].copy_from_slice(b"abc\0");
        let s = gz_scan(&b);
        assert_eq!(s.fname_off, Some(18));
        assert_eq!(s.off, 22);
        // FHCRC solo: off = 10+2 = 12
        b[3] = GZ_FHCRC;
        assert_eq!(gz_scan(&b).off, 12);
        // buffer corto -> invalido por off>=len
        let short = vec![0x1Fu8, 0x8B, 0x08, 0x00, 0, 0, 0, 0, 0, 0];
        assert!(!gz_scan(&short).valid);
    }
}
