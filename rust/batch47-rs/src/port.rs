//! Puerto Rust de `src/file_prt.c`, `src/file_psf.c`,
//! `src/file_psp.c` y `src/file_ptb.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch46-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `prt`: firma "#UGC:2 PART "; footer propio ("#END_OF_UGC"
//!   + 1, igual que `file_mfg`).
//! - `psf`: firma "PSD5RDOC" en 12; size=be32@28+272 sin chequeo;
//!   guarda adv solo si el recovery viejo ya es psf. Size.
//! - `psp`: firma larga de 32B; exige "~BK\0"@0x24; ver_major
//!   le16@0x20; bifurca: ver>=4 y blocksize>=16 -> calc=0x24 +
//!   data_check_psp (cadena de chunks "~BK\0" de 10B+size le32).
//! - `ptb`: firma "ptab"; version le16@4 en 1..=4. max propio
//!   10 MiB en la hint.

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;
/// `max_filesize=10*1024*1024` de `file_hint_ptb`.
pub const PTB_MAX_FILESIZE: u64 = 10 * 1024 * 1024;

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
fn le16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2).map(|s| u16::from_le_bytes([s[0], s[1]]))
}
fn le32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

/// `file_hint_prt` (`src/file_prt.c:37`).
pub const PRT_HEADER: [u8; 12] = [
    b'#', b'U', b'G', b'C', b':', b'2', b' ', b'P', b'A', b'R', b'T', b' ',
];
pub const HINT_PRT: FormatHint = FormatHint {
    extension: "prt",
    description: "Pro/ENGINEER Model",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &PRT_HEADER,
};
/// Footer de `file_check_prt` con 1 extra.
pub const PRT_FOOTER: [u8; 11] = [
    b'#', b'E', b'N', b'D', b'_', b'O', b'F', b'_', b'U', b'G', b'C',
];
pub const PRT_FOOTER_EXTRA: u32 = 1;

/// `file_hint_psf` (`src/file_psf.c:37`).
pub const HINT_PSF: FormatHint = FormatHint {
    extension: "psf",
    description: "Print Shop",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 12,
    signature: b"PSD5RDOC",
};
/// Offset del tamano be32 en la cabecera (28); suma fija 272.
pub const PSF_SIZE_OFF: usize = 28;
pub const PSF_SIZE_ADD: u64 = 272;

/// Calc de `header_check_psf`: be32@28 + 272 (sin chequeo).
pub fn psf_calc(buffer: &[u8]) -> Option<u64> {
    Some(u64::from(be32_at(buffer, PSF_SIZE_OFF)?) + PSF_SIZE_ADD)
}

/// `file_hint_psp` (`src/file_psp.c:38`).
pub const PSP_HEADER: [u8; 32] = *b"Paint Shop Pro Image File\n\x1a\x00\x00\x00\x00\x00";
pub const HINT_PSP: FormatHint = FormatHint {
    extension: "psp",
    description: "Paint Shop Pro Image File",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &PSP_HEADER,
};
/// Marca de chunk PSP (`"~BK\0"`, 10B de cabecera + size le32).
pub const PSP_CHUNK_MAGIC: [u8; 4] = [b'~', b'B', b'K', 0x00];
pub const PSP_CHUNK_HDR: usize = 10;
/// Offset de la primera marca de chunk (0x24) y de la version.
pub const PSP_CHUNK_OFF: usize = 0x24;
pub const PSP_VER_OFF: usize = 0x20;

/// Resultado de `header_check_psp` puro: version mayor leida.
pub fn psp_major(buffer: &[u8]) -> Option<u16> {
    if buffer.get(PSP_CHUNK_OFF..PSP_CHUNK_OFF + 4) != Some(&PSP_CHUNK_MAGIC[..]) {
        return None;
    }
    le16_at(buffer, PSP_VER_OFF)
}

/// Tamano total de un chunk PSP en `buffer[i..]` (cabecera 10 +
/// size le32@i+6), como en `data_check_psp`. None si la marca no
/// casa o no hay bytes para la cabecera.
pub fn psp_chunk_size(buffer: &[u8], i: usize) -> Option<u64> {
    if buffer.get(i..i + 4) != Some(&PSP_CHUNK_MAGIC[..]) {
        return None;
    }
    let sz = le32_at(buffer, i + 6)?;
    Some(PSP_CHUNK_HDR as u64 + u64::from(sz))
}

/// `file_hint_ptb` (`src/file_ptb.c:37`).
pub const HINT_PTB: FormatHint = FormatHint {
    extension: "ptb",
    description: "PowerTab",
    max_filesize: PTB_MAX_FILESIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"ptab",
};
/// Offset de la version le16 (4); rango valido 1..=4.
pub const PTB_VER_OFF: usize = 4;

/// Aceptacion de `header_check_ptb`: version le16@4 en 1..=4.
pub fn ptb_accept(buffer: &[u8]) -> bool {
    matches!(le16_at(buffer, PTB_VER_OFF), Some(1..=4))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put32be(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_be_bytes());
    }
    fn put16le(b: &mut [u8], off: usize, v: u16) {
        b[off..off + 2].copy_from_slice(&v.to_le_bytes());
    }
    fn put32le(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }

    #[test]
    fn hints_lote47() {
        assert_eq!(HINT_PRT.extension, "prt");
        assert_eq!(HINT_PRT.description, "Pro/ENGINEER Model");
        assert_eq!(HINT_PRT.signature, &PRT_HEADER);
        assert_eq!(PRT_HEADER.len(), 12);
        assert_eq!(PRT_FOOTER, *b"#END_OF_UGC");
        assert_eq!(PRT_FOOTER_EXTRA, 1);
        assert_eq!(HINT_PSF.extension, "psf");
        assert_eq!(HINT_PSF.description, "Print Shop");
        assert_eq!(HINT_PSF.sig_offset, 12);
        assert_eq!(HINT_PSF.signature, b"PSD5RDOC");
        assert_eq!(PSF_SIZE_OFF, 28);
        assert_eq!(PSF_SIZE_ADD, 272);
        assert_eq!(HINT_PSP.extension, "psp");
        assert_eq!(HINT_PSP.description, "Paint Shop Pro Image File");
        assert_eq!(HINT_PSP.signature, &PSP_HEADER);
        assert_eq!(PSP_HEADER.len(), 32);
        assert_eq!(PSP_CHUNK_MAGIC, [b'~', b'B', b'K', 0x00]);
        assert_eq!(PSP_CHUNK_HDR, 10);
        assert_eq!(HINT_PTB.extension, "ptb");
        assert_eq!(HINT_PTB.description, "PowerTab");
        assert_eq!(HINT_PTB.max_filesize, PTB_MAX_FILESIZE);
        assert_eq!(PTB_MAX_FILESIZE, 10 * 1024 * 1024);
        assert_eq!(HINT_PTB.signature, b"ptab");
        for h in [HINT_PRT, HINT_PSF, HINT_PSP] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
        assert_eq!(HINT_PTB.recover, 1);
        assert_eq!(HINT_PTB.enable_by_default, 1);
    }

    #[test]
    fn aceptaciones_lote47() {
        // psf: be32@28 + 272
        let mut s = vec![0u8; 32];
        put32be(&mut s, PSF_SIZE_OFF, 1000);
        assert_eq!(psf_calc(&s), Some(1272));
        assert_eq!(psf_calc(&[0u8; 8]), None);

        // psp: marca en 0x24 + version le16@0x20
        let mut p = vec![0u8; 0x28];
        p[0x24..0x28].copy_from_slice(&PSP_CHUNK_MAGIC);
        put16le(&mut p, PSP_VER_OFF, 7);
        assert_eq!(psp_major(&p), Some(7));
        p[0x24] = b'X';
        assert_eq!(psp_major(&p), None);
        // chunk: "~BK\0" + id(2) + size le32@+6
        let mut ch = vec![0u8; 10];
        ch[0..4].copy_from_slice(&PSP_CHUNK_MAGIC);
        put32le(&mut ch, 6, 100);
        assert_eq!(psp_chunk_size(&ch, 0), Some(110));
        ch[0] = b'X';
        assert_eq!(psp_chunk_size(&ch, 0), None);

        // ptb
        let mut t = vec![0u8; 6];
        t[0..4].copy_from_slice(b"ptab");
        put16le(&mut t, PTB_VER_OFF, 2);
        assert!(ptb_accept(&t));
        put16le(&mut t, PTB_VER_OFF, 5);
        assert!(!ptb_accept(&t));
        put16le(&mut t, PTB_VER_OFF, 0);
        assert!(!ptb_accept(&t));
    }
}
