//! Puerto Rust de `src/file_reg.c`, `src/file_res.c`,
//! `src/file_rfp.c` y `src/file_rm.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch51-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `reg`: DOS checks (NT "regf" con file_type<=1 y fecha vía
//!   td_ntfs2utc externa; 9x "CREG" con bloque RGDB en
//!   rgdb_offset le32@8 dentro del buffer). min=0x1000 ambos.
//! - `res`: firma binaria de 14B; sin chequeo.
//! - `rfp`: firma "URL3:ver3:" de 10B; sin chequeo.
//! - `rm`: firma ".RMF..." de 9B; exige header_nbr be32@14 >= 3.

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
fn be32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4).map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}

/// `file_hint_reg` (`src/file_reg.c:38`).
pub const REG_NT_HEADER: [u8; 4] = [b'r', b'e', b'g', b'f'];
pub const REG_9X_HEADER: [u8; 4] = [b'C', b'R', b'E', b'G'];
pub const HINT_REG: FormatHint = FormatHint {
    extension: "reg",
    description: "Windows Registry",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &REG_NT_HEADER,
};
/// `sizeof(struct creg_file_header)`=32 con rgdb_offset@8;
/// `sizeof(struct regf_file_header)`=512 con modtime@12 y
/// file_type@28 (medidos con offsetof).
pub const CREG_HEADER_SIZE: usize = 32;
pub const CREG_RGDB_OFF: usize = 8;
pub const REGF_HEADER_SIZE: usize = 512;
pub const REGF_MODTIME_OFF: usize = 12;
pub const REGF_FILETYPE_OFF: usize = 28;
/// `min_filesize=0x1000` de ambos checks.
pub const REG_MIN: u64 = 0x1000;

/// Aceptacion de `header_check_reg_9x`: rgdb_offset dentro del
/// buffer y firma "RGDB" en ese offset.
pub fn reg9x_accept(buffer: &[u8]) -> bool {
    let Some(off) = le32_at(buffer, CREG_RGDB_OFF).map(|v| v as usize) else {
        return false;
    };
    if off > buffer.len().saturating_sub(4) {
        return false;
    }
    buffer.get(off..off + 4) == Some(b"RGDB")
}

/// Aceptacion de `header_check_reg_nt`: file_type le32@28 <= 1.
pub fn regnt_accept(buffer: &[u8]) -> bool {
    matches!(le32_at(buffer, REGF_FILETYPE_OFF), Some(0 | 1))
}

/// `file_hint_res` (`src/file_res.c:37`).
pub const RES_HEADER: [u8; 14] = [
    0x00, 0x00, 0x00, 0x00, 0x20, 0x00, 0x00, 0x00, 0xFF, 0xFF, 0, 0, 0xFF,
    0xFF,
];
pub const HINT_RES: FormatHint = FormatHint {
    extension: "res",
    description: "Microsoft Visual Studio Resource file",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &RES_HEADER,
};

/// `file_hint_rfp` (`src/file_rfp.c:37`).
pub const RFP_HEADER: [u8; 10] = [b'U', b'R', b'L', b'3', b':', b'v', b'e', b'r', b'3', b':'];
pub const HINT_RFP: FormatHint = FormatHint {
    extension: "rfp",
    description: "RoboForm",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &RFP_HEADER,
};

/// `file_hint_rm` (`src/file_rm.c:38`).
pub const RM_HEADER: [u8; 9] = [b'.', b'R', b'M', b'F', 0x00, 0x00, 0x00, 0x12, 0x00];
pub const HINT_RM: FormatHint = FormatHint {
    extension: "rm",
    description: "Real Audio",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &RM_HEADER,
};
/// `sizeof(struct rm_header)`=18; header_nbr be32@14 (medido).
pub const RM_HEADER_SIZE: usize = 18;
pub const RM_HDR_NBR_OFF: usize = 14;

/// Aceptacion de `header_check_rm`: header_nbr be32@14 >= 3.
pub fn rm_accept(buffer: &[u8]) -> bool {
    be32_at(buffer, RM_HDR_NBR_OFF).is_some_and(|n| n >= 3)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put32le(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }
    fn put32be(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_be_bytes());
    }

    #[test]
    fn hints_lote52() {
        assert_eq!(HINT_REG.extension, "reg");
        assert_eq!(HINT_REG.description, "Windows Registry");
        assert_eq!(HINT_REG.signature, &REG_NT_HEADER);
        assert_eq!(REG_9X_HEADER, *b"CREG");
        assert_eq!(CREG_HEADER_SIZE, 32);
        assert_eq!(CREG_RGDB_OFF, 8);
        assert_eq!(REGF_HEADER_SIZE, 512);
        assert_eq!(REGF_FILETYPE_OFF, 28);
        assert_eq!(REG_MIN, 0x1000);
        assert_eq!(HINT_RES.extension, "res");
        assert_eq!(HINT_RES.description, "Microsoft Visual Studio Resource file");
        assert_eq!(HINT_RES.signature, &RES_HEADER);
        assert_eq!(RES_HEADER.len(), 14);
        assert_eq!(HINT_RFP.extension, "rfp");
        assert_eq!(HINT_RFP.description, "RoboForm");
        assert_eq!(HINT_RFP.signature, &RFP_HEADER);
        assert_eq!(HINT_RM.extension, "rm");
        assert_eq!(HINT_RM.description, "Real Audio");
        assert_eq!(HINT_RM.signature, &RM_HEADER);
        assert_eq!(RM_HEADER_SIZE, 18);
        assert_eq!(RM_HDR_NBR_OFF, 14);
        for h in [HINT_REG, HINT_RES, HINT_RFP, HINT_RM] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    #[test]
    fn aceptaciones_lote52() {
        // reg 9x: RGDB en offset 32
        let mut c = vec![0u8; 64];
        c[0..4].copy_from_slice(&REG_9X_HEADER);
        put32le(&mut c, CREG_RGDB_OFF, 32);
        c[32..36].copy_from_slice(b"RGDB");
        assert!(reg9x_accept(&c));
        put32le(&mut c, CREG_RGDB_OFF, 1000);
        assert!(!reg9x_accept(&c));
        put32le(&mut c, CREG_RGDB_OFF, 32);
        c[32] = b'X';
        assert!(!reg9x_accept(&c));

        // reg nt: file_type <= 1
        let mut n = vec![0u8; 512];
        n[0..4].copy_from_slice(&REG_NT_HEADER);
        put32le(&mut n, REGF_FILETYPE_OFF, 0);
        assert!(regnt_accept(&n));
        put32le(&mut n, REGF_FILETYPE_OFF, 1);
        assert!(regnt_accept(&n));
        put32le(&mut n, REGF_FILETYPE_OFF, 2);
        assert!(!regnt_accept(&n));

        // rm
        let mut r = vec![0u8; 18];
        r[0..4].copy_from_slice(b".RMF");
        put32be(&mut r, RM_HDR_NBR_OFF, 3);
        assert!(rm_accept(&r));
        put32be(&mut r, RM_HDR_NBR_OFF, 2);
        assert!(!rm_accept(&r));
    }
}
