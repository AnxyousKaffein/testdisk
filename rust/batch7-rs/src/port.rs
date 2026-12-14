//! Puerto Rust de `src/file_compress.c`, `src/file_cow.c`,
//! `src/file_crw.c` y `src/file_csh.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch6-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `compress`: firma SZDD de 9B (`SZDD\x88\xf0\x27\x33A`), sin chequeo.
//! - `cow`: TRES firmas QFI\xfb en 0 (v1->qcow1, v2/v3->qcow2).
//!   qcow1: `time=be32(mtime@20)`, `min=max(be64(bfo@8), be64(l1@38))`
//!   (header packed de 46B). qcow2: `min=max` de 4 offsets BE
//!   (72B NO packed: bfo@8, l1@40, refcount@48, snapshots@64).
//! - `crw`: firmas II/MM en 0 (MM salvo FRAMAC); check exige
//!   `buffer[6..14]=="HEAPCCDR"`; fija `file_check_crw` (footer
//!   `\x0a0` + 12 extra via `file_search_footer`).
//! - `csh`: firma `cush\0\0\0\x02\0\0` (10B), sin chequeo.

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

/// `file_hint_compress` (`src/file_compress.c:37`).
pub const COMPRESS_HEADER: [u8; 9] = [b'S', b'Z', b'D', b'D', 0x88, 0xf0, 0x27, 0x33, b'A'];
pub const HINT_COMPRESS: FormatHint = FormatHint {
    extension: "cp_",
    description: "MS compress file (SZDD)",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &COMPRESS_HEADER,
};

/// `file_hint_cow` (`src/file_cow.c:37`).
pub const HINT_COW: FormatHint = FormatHint {
    extension: "cow",
    description: "Qemu Image",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"QFI\xfb", // prefijo comun; las firmas completas van en lib.rs
};

/// Firmas completas de `register_header_check_cow` (`src/file_cow.c:120`).
pub const COW_SIG_V1: [u8; 8] = [b'Q', b'F', b'I', 0xfb, 0, 0, 0, 1];
pub const COW_SIG_V2: [u8; 8] = [b'Q', b'F', b'I', 0xfb, 0, 0, 0, 2];
pub const COW_SIG_V3: [u8; 8] = [b'Q', b'F', b'I', 0xfb, 0, 0, 0, 3];

fn be32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4)
        .map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}
fn be64_at(b: &[u8], off: usize) -> Option<u64> {
    b.get(off..off + 8).map(|s| {
        u64::from_be_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]])
    })
}

/// `qcow1_to_min_size` (`src/file_cow.c:80`): max(bfo@8, l1@38) BE.
pub fn qcow1_min_size(buffer: &[u8]) -> Option<u64> {
    let bfo = be64_at(buffer, 8)?;
    let l1 = be64_at(buffer, 38)?;
    Some(bfo.max(l1))
}

/// `header_check_qcow1`: (time=be32@20, min_size). Requiere >=46B.
pub fn qcow1_info(buffer: &[u8]) -> Option<(u32, u64)> {
    Some((be32_at(buffer, 20)?, qcow1_min_size(buffer)?))
}

/// `qcow2_to_min_size` (`src/file_cow.c:106`): max de 4 offsets BE
/// (bfo@8, l1@40, refcount@48, snapshots@64). Requiere >=72B.
pub fn qcow2_min_size(buffer: &[u8]) -> Option<u64> {
    let mut m = be64_at(buffer, 8)?;
    for off in [40usize, 48, 64] {
        m = m.max(be64_at(buffer, off)?);
    }
    Some(m)
}

/// `file_hint_crw` (`src/file_crw.c:37`).
pub const HINT_CRW: FormatHint = FormatHint {
    extension: "crw",
    description: "Canon Raw picture",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"II", // + "MM" salvo FRAMAC (ver lib.rs)
};

/// Aceptacion de `header_check_crw`: endian II/MM y HEAPCCDR@6.
pub fn crw_accept(buffer: &[u8]) -> bool {
    buffer.len() >= 14
        && ((buffer[0] == 0x49 && buffer[1] == 0x49)
            || (buffer[0] == 0x4D && buffer[1] == 0x4D))
        && &buffer[6..14] == b"HEAPCCDR"
}

/// Footer de `file_check_crw`: `{0x0A, 0x30}` con 12 bytes extra.
pub const CRW_FOOTER: [u8; 2] = [0x0A, 0x30];
pub const CRW_FOOTER_EXTRA: u32 = 12;

/// `file_hint_csh` (`src/file_csh.c:37`).
pub const CSH_HEADER: [u8; 10] = [
    b'c', b'u', b's', b'h', 0x00, 0x00, 0x00, 0x02, 0x00, 0x00,
];
pub const HINT_CSH: FormatHint = FormatHint {
    extension: "csh",
    description: "Adobe Custom shapes",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &CSH_HEADER,
};

#[cfg(test)]
mod tests {
    use super::*;

    fn put64be(b: &mut [u8], off: usize, v: u64) {
        b[off..off + 8].copy_from_slice(&v.to_be_bytes());
    }
    fn put32be(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_be_bytes());
    }

    #[test]
    fn hints_lote7() {
        assert_eq!(HINT_COMPRESS.extension, "cp_");
        assert_eq!(HINT_COMPRESS.description, "MS compress file (SZDD)");
        assert_eq!(HINT_COMPRESS.signature, &COMPRESS_HEADER);
        assert_eq!(COMPRESS_HEADER.len(), 9);
        assert_eq!(HINT_COW.extension, "cow");
        assert_eq!(HINT_COW.description, "Qemu Image");
        assert_eq!(COW_SIG_V1, [b'Q', b'F', b'I', 0xfb, 0, 0, 0, 1]);
        assert_eq!(COW_SIG_V2[7], 2);
        assert_eq!(COW_SIG_V3[7], 3);
        assert_eq!(HINT_CRW.extension, "crw");
        assert_eq!(HINT_CRW.description, "Canon Raw picture");
        assert_eq!(CRW_FOOTER, [0x0A, 0x30]);
        assert_eq!(CRW_FOOTER_EXTRA, 12);
        assert_eq!(HINT_CSH.extension, "csh");
        assert_eq!(HINT_CSH.description, "Adobe Custom shapes");
        assert_eq!(HINT_CSH.signature, &CSH_HEADER);
        assert_eq!(CSH_HEADER.len(), 10);
        for h in [HINT_COMPRESS, HINT_COW, HINT_CRW, HINT_CSH] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    #[test]
    fn qcow_infos() {
        let mut q1 = [0u8; 46];
        put64be(&mut q1, 8, 100);
        put32be(&mut q1, 20, 0x01020304);
        put64be(&mut q1, 38, 250);
        assert_eq!(qcow1_min_size(&q1), Some(250));
        assert_eq!(qcow1_info(&q1), Some((0x01020304, 250)));
        put64be(&mut q1, 8, 300);
        assert_eq!(qcow1_min_size(&q1), Some(300));

        let mut q2 = [0u8; 72];
        put64be(&mut q2, 8, 10);
        put64be(&mut q2, 40, 20);
        put64be(&mut q2, 48, 30);
        put64be(&mut q2, 64, 40);
        assert_eq!(qcow2_min_size(&q2), Some(40));
        put64be(&mut q2, 48, 99);
        assert_eq!(qcow2_min_size(&q2), Some(99));
        assert_eq!(qcow1_min_size(&[0u8; 20]), None);
        assert_eq!(qcow2_min_size(&[0u8; 40]), None);
    }

    #[test]
    fn crw_acepta() {
        let mut b = [0u8; 14];
        b[0] = b'I';
        b[1] = b'I';
        b[6..14].copy_from_slice(b"HEAPCCDR");
        assert!(crw_accept(&b));
        b[0] = b'M';
        b[1] = b'M';
        assert!(crw_accept(&b));
        b[1] = b'X';
        assert!(!crw_accept(&b));
        b[0] = b'I';
        b[1] = b'I';
        b[13] = b'X';
        assert!(!crw_accept(&b));
        assert!(!crw_accept(&[0u8; 10]));
    }
}
