//! Puerto Rust de `src/file_ps.c`, `src/file_pst.c`,
//! `src/file_ptf.c` y `src/file_pyc.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch47-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `ps`: firma "%!PS-Adobe-"; scan de version en bytes 11..20:
//!   '\n' -> ext ps (+data_check si blocksize>8); "EPSF-" en
//!   cualquier posicion -> ext eps (sin data_check); si nada,
//!   ps igualmente. min=11. file/data_check propios
//!   (footer "%%EOF", busqueda desde buffer_size/2-4).
//! - `pst`: TRES checks (pst/dbx/wab) y tres firmas; pst bifurca
//!   por indexType@0x0a (0e/0f -> size le32@0xa8 >= 0x1cd;
//!   otro -> size le64@0xb8 >= 0x201). dbx: size le32@0x7c.
//! - `ptf`: firma de 18B; byte@0x12: 1->ptf, 5->ptx, otro_no.
//! - `pyc`: CATORCE firmas de version Python; check exige
//!   TYPE_CODE 'c' + argcount<256 en 8..12; time=le32@4.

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

fn le32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}
fn le64_at(b: &[u8], off: usize) -> Option<u64> {
    b.get(off..off + 8).map(|s| {
        u64::from_le_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]])
    })
}

/// `file_hint_ps` (`src/file_ps.c:39`).
pub const PS_HEADER: [u8; 11] = *b"%!PS-Adobe-";
pub const HINT_PS: FormatHint = FormatHint {
    extension: "ps",
    description: "PostScript or Encapsulated PostScript document",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &PS_HEADER,
};
/// Footer de `file_check_ps` con 1 extra.
pub const PS_FOOTER: [u8; 5] = *b"%%EOF";
pub const PS_FOOTER_EXTRA: u32 = 1;
/// `min_filesize=sizeof(ps_header)` = 11.
pub const PS_MIN: u64 = 11;

/// Extension decidida por `header_check_ps`: recorre bytes
/// 11..19 (i<20): '\n' -> "ps" con data_check; "EPSF-" en i ->
/// "eps" sin data_check; por defecto "ps" con data_check.
/// Devuelve (extension, con_data_check).
pub fn ps_decide(buffer: &[u8]) -> (&'static str, bool) {
    for i in PS_HEADER.len()..20 {
        match buffer.get(i) {
            Some(b'\n') => return ("ps", true),
            Some(b'E') => {
                if buffer.get(i..i + 5) == Some(b"EPSF-") {
                    return ("eps", false);
                }
            }
            _ => {}
        }
    }
    ("ps", true)
}

/// `file_hint_pst` (`src/file_pst.c:38`).
pub const HINT_PST: FormatHint = FormatHint {
    extension: "pst",
    description: "Outlook (pst/wab/dbx)",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"!BDN",
};
/// Firmas dbx/wab registradas por `register_header_check_pst`.
pub const DBX_HEADER: [u8; 4] = [0xCF, 0xAD, 0x12, 0xFE];
pub const WAB_HEADER: [u8; 16] = [
    0x9c, 0xcb, 0xcb, 0x8d, 0x13, 0x75, 0xd2, 0x11, 0x91, 0x58, 0x00, 0xc0,
    0x4f, 0x79, 0x56, 0xa4,
];
/// Punteros de tamano PST/DBX (del comentario del C).
pub const PST_INDEX_TYPE_OFF: usize = 0x0A;
pub const PST_SIZE32_OFF: usize = 0xA8;
pub const PST_SIZE64_OFF: usize = 0xB8;
pub const DBX_SIZE_OFF: usize = 0x7C;

/// Aceptacion de `header_check_pst`: calc segun indexType.
pub fn pst_calc(buffer: &[u8]) -> Option<u64> {
    match buffer.get(PST_INDEX_TYPE_OFF).copied() {
        Some(0x0e) | Some(0x0f) => {
            let size = u64::from(le32_at(buffer, PST_SIZE32_OFF)?);
            if size < 0x1cd {
                return None;
            }
            Some(size)
        }
        _ => {
            let size = le64_at(buffer, PST_SIZE64_OFF)?;
            if size < 0x201 {
                return None;
            }
            Some(size)
        }
    }
}

/// Aceptacion de `header_check_dbx`: size le32@0x7c >= 0x7c+4.
pub fn dbx_calc(buffer: &[u8]) -> Option<u64> {
    let size = u64::from(le32_at(buffer, DBX_SIZE_OFF)?);
    if size < DBX_SIZE_OFF as u64 + 4 {
        return None;
    }
    Some(size)
}

/// `file_hint_ptf` (`src/file_ptf.c:42`).
pub const PTF_HEADER: [u8; 18] = [
    0x03, b'0', b'0', b'1', b'0', b'1', b'1', b'1', b'1', b'0', b'0', b'1',
    b'0', b'1', b'0', b'1', b'1', 0x00,
];
pub const HINT_PTF: FormatHint = FormatHint {
    extension: "ptf",
    description: "Pro Tools session File",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &PTF_HEADER,
};
/// Byte de tipo en 0x12: 1 -> ptf, 5 -> ptx.
pub const PTF_TYPE_OFF: usize = 0x12;

/// Extension de `header_check_ptf` segun buffer[0x12].
pub fn ptf_extension(buffer: &[u8]) -> Option<&'static str> {
    match buffer.get(PTF_TYPE_OFF).copied() {
        Some(1) => Some("ptf"),
        Some(5) => Some("ptx"),
        _ => None,
    }
}

/// `file_hint_pyc` (`src/file_pyc.c:41`).
pub const HINT_PYC: FormatHint = FormatHint {
    extension: "pyc",
    description: "Python Compiled Script",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"\x99\x4e\r\n",
};
/// Las catorce firmas magicas de version (2.0 .. 3.4 en el C,
/// con la 1.5 primero; todas seguidas de '\r\n').
pub const PYC_MAGICS: [[u8; 4]; 14] = [
    [0x99, 0x4e, b'\r', b'\n'],
    [0x87, 0xc6, b'\r', b'\n'],
    [0x2a, 0xeb, b'\r', b'\n'],
    [0x2d, 0xed, b'\r', b'\n'],
    [0x3b, 0xf2, b'\r', b'\n'],
    [0x6d, 0xf2, b'\r', b'\n'],
    [0xb3, 0xf2, b'\r', b'\n'],
    [0xd1, 0xf2, b'\r', b'\n'],
    [0x03, 0xf3, b'\r', b'\n'],
    [0x3b, 0x0c, b'\r', b'\n'],
    [0x4f, 0x0c, b'\r', b'\n'],
    [0x6c, 0x0c, b'\r', b'\n'],
    [0x9e, 0x0c, b'\r', b'\n'],
    [0xee, 0x0c, b'\r', b'\n'],
];

/// Aceptacion de `header_check_pyc`: TYPE_CODE en 8 y
/// argcount<256 en 9..12. Devuelve el time (le32@4).
pub fn pyc_accept(buffer: &[u8]) -> Option<u32> {
    if buffer.get(8) != Some(&b'c')
        || buffer.get(9) != Some(&0)
        || buffer.get(10) != Some(&0)
        || buffer.get(11) != Some(&0)
    {
        return None;
    }
    le32_at(buffer, 4)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put32le(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }
    fn put64le(b: &mut [u8], off: usize, v: u64) {
        b[off..off + 8].copy_from_slice(&v.to_le_bytes());
    }

    #[test]
    fn hints_lote48() {
        assert_eq!(HINT_PS.extension, "ps");
        assert_eq!(HINT_PS.description, "PostScript or Encapsulated PostScript document");
        assert_eq!(HINT_PS.signature, &PS_HEADER);
        assert_eq!(PS_HEADER.len(), 11);
        assert_eq!(PS_FOOTER, *b"%%EOF");
        assert_eq!(PS_MIN, 11);
        assert_eq!(HINT_PST.extension, "pst");
        assert_eq!(HINT_PST.description, "Outlook (pst/wab/dbx)");
        assert_eq!(HINT_PST.signature, b"!BDN");
        assert_eq!(DBX_HEADER, [0xCF, 0xAD, 0x12, 0xFE]);
        assert_eq!(WAB_HEADER.len(), 16);
        assert_eq!(HINT_PTF.extension, "ptf");
        assert_eq!(HINT_PTF.description, "Pro Tools session File");
        assert_eq!(HINT_PTF.signature, &PTF_HEADER);
        assert_eq!(PTF_HEADER.len(), 18);
        assert_eq!(HINT_PYC.extension, "pyc");
        assert_eq!(HINT_PYC.description, "Python Compiled Script");
        assert_eq!(HINT_PYC.signature, b"\x99\x4e\r\n");
        assert_eq!(PYC_MAGICS.len(), 14);
        assert_eq!(PYC_MAGICS[13], [0xee, 0x0c, b'\r', b'\n']);
        for h in [HINT_PS, HINT_PST, HINT_PTF, HINT_PYC] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    #[test]
    fn aceptaciones_lote48() {
        // ps: version con \n -> ps; EPSF- -> eps sin dc; nada -> ps con dc
        let mut s = vec![0u8; 32];
        s[0..11].copy_from_slice(&PS_HEADER);
        s[14] = b'\n';
        assert_eq!(ps_decide(&s), ("ps", true));
        s[14] = 0;
        s[12..17].copy_from_slice(b"EPSF-");
        assert_eq!(ps_decide(&s), ("eps", false));
        let mut s2 = vec![0u8; 20];
        s2[0..11].copy_from_slice(&PS_HEADER);
        assert_eq!(ps_decide(&s2), ("ps", true));

        // pst 2000 (indexType 0x0e, size32@0xa8)
        let mut p = vec![0u8; 0xc0];
        p[0x0a] = 0x0e;
        put32le(&mut p, PST_SIZE32_OFF, 1000);
        assert_eq!(pst_calc(&p), Some(1000));
        put32le(&mut p, PST_SIZE32_OFF, 0x100);
        assert_eq!(pst_calc(&p), None);
        // pst 2003 (otro indexType, size64@0xb8)
        let mut q = vec![0u8; 0xc0];
        q[0x0a] = 0x15;
        put64le(&mut q, PST_SIZE64_OFF, 5000);
        assert_eq!(pst_calc(&q), Some(5000));
        // dbx
        let mut d = vec![0u8; 0x80];
        put32le(&mut d, DBX_SIZE_OFF, 200);
        assert_eq!(dbx_calc(&d), Some(200));
        put32le(&mut d, DBX_SIZE_OFF, 10);
        assert_eq!(dbx_calc(&d), None);

        // ptf
        let mut t = vec![0u8; 0x13];
        t[0x12] = 1;
        assert_eq!(ptf_extension(&t), Some("ptf"));
        t[0x12] = 5;
        assert_eq!(ptf_extension(&t), Some("ptx"));
        t[0x12] = 2;
        assert_eq!(ptf_extension(&t), None);

        // pyc
        let mut c = vec![0u8; 12];
        put32le(&mut c, 4, 1700000000);
        c[8] = b'c';
        assert_eq!(pyc_accept(&c), Some(1700000000));
        c[9] = 1;
        assert_eq!(pyc_accept(&c), None);
    }
}
