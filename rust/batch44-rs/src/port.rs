//! Puerto Rust de `src/file_pcx.c`, `src/file_pdb.c`,
//! `src/file_pds.c` y `src/file_pf.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch43-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `pcx`: firma de 1 byte 0x0a; check completo de cabecera
//!   (128B medido): version<=5 !=1, encoding<=1, bpp en
//!   {1,4,8,24}, Reserved==0, ordenes, BytesPerLine par >0,
//!   Filler[0/1/54/55]==0. Sin calc.
//! - `pdb`: firma "HEADER    "; check de fecha y espacios;
//!   dos ramas por fin de linea (81 '\n' / 82 '\r\n') con
//!   data_checks propios (lineas de 81/82 bytes exactos).
//! - `pds`: firma binaria de 25B; sin chequeo.
//! - `pf`: firma SCCA en offset 1; size le32@12 >= 84 (sizeof
//!   pf_header medido); calc=size; rename unicode propio.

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

fn le16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2).map(|s| u16::from_le_bytes([s[0], s[1]]))
}
fn le32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

/// `file_hint_pcx` (`src/file_pcx.c:41`).
pub const HINT_PCX: FormatHint = FormatHint {
    extension: "pcx",
    description: "PCX bitmap image",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"\x0a",
};
/// `sizeof(struct pcx_file_entry)` packed = 128 (medido).
pub const PCX_HEADER_SIZE: usize = 128;
/// Offsets medidos: XMin@4, YMin@6, XMax@8, YMax@10,
/// Reserved@62, BytesPerLine@64, Filler@72.
pub const PCX_XMIN: usize = 4;
pub const PCX_YMIN: usize = 6;
pub const PCX_XMAX: usize = 8;
pub const PCX_YMAX: usize = 10;
pub const PCX_RESERVED: usize = 62;
pub const PCX_BPL: usize = 64;
pub const PCX_FILLER: usize = 72;

/// Aceptacion de `header_check_pcx`: validacion completa.
pub fn pcx_accept(buffer: &[u8]) -> bool {
    let Some(&manufacturer) = buffer.get(0) else { return false };
    let Some(&version) = buffer.get(1) else { return false };
    let Some(&encoding) = buffer.get(2) else { return false };
    let Some(&bpp) = buffer.get(3) else { return false };
    let (Some(xmin), Some(ymin), Some(xmax), Some(ymax), Some(bpl)) = (
        le16_at(buffer, PCX_XMIN),
        le16_at(buffer, PCX_YMIN),
        le16_at(buffer, PCX_XMAX),
        le16_at(buffer, PCX_YMAX),
        le16_at(buffer, PCX_BPL),
    ) else {
        return false;
    };
    manufacturer == 0x0a
        && version <= 5
        && version != 1
        && encoding <= 1
        && matches!(bpp, 1 | 4 | 8 | 24)
        && buffer.get(PCX_RESERVED) == Some(&0)
        && xmin <= xmax
        && ymin <= ymax
        && bpl > 0
        && bpl % 2 == 0
        && buffer.get(PCX_FILLER) == Some(&0)
        && buffer.get(PCX_FILLER + 1) == Some(&0)
        && buffer.get(PCX_FILLER + 54) == Some(&0)
        && buffer.get(PCX_FILLER + 55) == Some(&0)
}

/// `file_hint_pdb` (`src/file_pdb.c:37`).
pub const HINT_PDB: FormatHint = FormatHint {
    extension: "pdb",
    description: "Protein Data Bank data",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"HEADER    ",
};
/// Rama de fin de linea de `header_check_pdb`: (min, ancho).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PdbBranch {
    /// Lineas de 81 bytes terminadas en '\n' (byte 80).
    Lf81,
    /// Lineas de 82 bytes terminadas en '\r\n' (bytes 80/81).
    Crlf82,
}

/// Transliteracion de `header_check_pdb` (fecha + espacios +
/// fin de linea de la primera linea).
pub fn pdb_accept(buffer: &[u8]) -> Option<PdbBranch> {
    let digit = |o: usize| buffer.get(o).is_some_and(|b| b.is_ascii_digit());
    let upper = |o: usize| buffer.get(o).is_some_and(|b| b.is_ascii_uppercase());
    if !digit(0x32) || !digit(0x33) || buffer.get(0x34) != Some(&b'-') {
        return None;
    }
    if !upper(0x35) || !upper(0x36) || !upper(0x37) || buffer.get(0x38) != Some(&b'-') {
        return None;
    }
    if !digit(0x39) || !digit(0x3a) {
        return None;
    }
    for o in [59usize, 60, 61, 66, 67, 68, 69] {
        if buffer.get(o) != Some(&b' ') {
            return None;
        }
    }
    if buffer.get(80) == Some(&b'\r') && buffer.get(81) == Some(&b'\n') {
        return Some(PdbBranch::Crlf82);
    }
    if buffer.get(80) == Some(&b'\n') {
        return Some(PdbBranch::Lf81);
    }
    None
}

/// `file_hint_pds` (`src/file_pds.c:37`).
pub const PDS_HEADER: [u8; 25] = [
    0x0c, 0x00, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x02, 0x00, 0x00, 0x04, 0x5b, b'H', b'E', b'A', b'D', b'E', b'R',
    0x5d,
];
pub const HINT_PDS: FormatHint = FormatHint {
    extension: "pds",
    description: "Reson - Sonar Data",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &PDS_HEADER,
};

/// `file_hint_pf` (`src/file_pf.c:42`).
pub const PF_HEADER: [u8; 7] = [0x00, 0x00, 0x00, b'S', b'C', b'C', b'A'];
pub const HINT_PF: FormatHint = FormatHint {
    extension: "pf",
    description: "Windows prefetch file",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 1,
    signature: &PF_HEADER,
};
/// `sizeof(struct pf_header)` packed = 84 (medido): size@12,
/// name[60]@16.
pub const PF_HEADER_SIZE: usize = 84;
pub const PF_SIZE_OFF: usize = 12;
pub const PF_NAME_OFF: usize = 16;
pub const PF_NAME_SIZE: usize = 60;

/// Aceptacion de `header_check_pf`: size le32@12 >= 84.
pub fn pf_accept(buffer: &[u8]) -> Option<u64> {
    let size = u64::from(le32_at(buffer, PF_SIZE_OFF)?);
    if size < PF_HEADER_SIZE as u64 {
        return None;
    }
    Some(size)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put16le(b: &mut [u8], off: usize, v: u16) {
        b[off..off + 2].copy_from_slice(&v.to_le_bytes());
    }
    fn put32le(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }

    #[test]
    fn hints_lote44() {
        assert_eq!(HINT_PCX.extension, "pcx");
        assert_eq!(HINT_PCX.description, "PCX bitmap image");
        assert_eq!(HINT_PCX.signature, b"\x0a");
        assert_eq!(PCX_HEADER_SIZE, 128);
        assert_eq!(PCX_FILLER, 72);
        assert_eq!(HINT_PDB.extension, "pdb");
        assert_eq!(HINT_PDB.description, "Protein Data Bank data");
        assert_eq!(HINT_PDB.signature, b"HEADER    ");
        assert_eq!(HINT_PDB.signature.len(), 10);
        assert_eq!(HINT_PDS.extension, "pds");
        assert_eq!(HINT_PDS.description, "Reson - Sonar Data");
        assert_eq!(HINT_PDS.signature, &PDS_HEADER);
        assert_eq!(PDS_HEADER.len(), 25);
        assert_eq!(HINT_PF.extension, "pf");
        assert_eq!(HINT_PF.description, "Windows prefetch file");
        assert_eq!(HINT_PF.sig_offset, 1);
        assert_eq!(HINT_PF.signature, &PF_HEADER);
        assert_eq!(PF_HEADER_SIZE, 84);
        assert_eq!(PF_NAME_OFF, 16);
        assert_eq!(PF_NAME_SIZE, 60);
        for h in [HINT_PCX, HINT_PDB, HINT_PDS, HINT_PF] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    #[test]
    fn aceptaciones_lote44() {
        // pcx valido
        let mut x = vec![0u8; 128];
        x[0] = 0x0a;
        x[1] = 5;
        x[2] = 1;
        x[3] = 8;
        put16le(&mut x, PCX_XMAX, 100);
        put16le(&mut x, PCX_YMAX, 50);
        put16le(&mut x, PCX_BPL, 200);
        assert!(pcx_accept(&x));
        x[1] = 1;
        assert!(!pcx_accept(&x));
        x[1] = 5;
        x[3] = 2;
        assert!(!pcx_accept(&x));
        x[3] = 8;
        put16le(&mut x, PCX_BPL, 201);
        assert!(!pcx_accept(&x));

        // pdb: fecha 12-JAN-80 estilo + espacios + \n en 80
        let mut d = vec![b' '; 82];
        d[0..10].copy_from_slice(b"HEADER    ");
        d[0x32] = b'1';
        d[0x33] = b'2';
        d[0x34] = b'-';
        d[0x35] = b'J';
        d[0x36] = b'A';
        d[0x37] = b'N';
        d[0x38] = b'-';
        d[0x39] = b'8';
        d[0x3a] = b'0';
        d[80] = b'\n';
        assert_eq!(pdb_accept(&d), Some(PdbBranch::Lf81));
        d[80] = b'\r';
        d[81] = b'\n';
        assert_eq!(pdb_accept(&d), Some(PdbBranch::Crlf82));
        d[59] = b'X';
        assert_eq!(pdb_accept(&d), None);

        // pf
        let mut f = vec![0u8; 84];
        put32le(&mut f, PF_SIZE_OFF, 500);
        assert_eq!(pf_accept(&f), Some(500));
        put32le(&mut f, PF_SIZE_OFF, 83);
        assert_eq!(pf_accept(&f), None);
    }
}
