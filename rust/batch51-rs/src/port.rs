//! Puerto Rust de `src/file_raf.c`, `src/file_rar.c`,
//! `src/file_raw.c` y `src/file_rdc.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch50-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `raf`: firma FUJIFILMCCD-RAW; check completo (maximo de
//!   jpg/cfa/cfa_header con offsets >= cabecera 108 medido);
//!   calc=maximo; file_check_size_min (externo compartido).
//! - `rar`: DOS checks (1.5/5.0) con footers propios; password
//!   en buffer[0xa] bit 0x80 suprime el file_check; min 70/60.
//! - `raw`: firma ARECOYK en 25; sin chequeo.
//! - `rdc`: firma DSC-Image; sin chequeo.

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

/// `file_hint_raf` (`src/file_raf.c:38`).
pub const RAF_HEADER: [u8; 16] = *b"FUJIFILMCCD-RAW ";
pub const HINT_RAF: FormatHint = FormatHint {
    extension: "raf",
    description: "Raw Fujifilm picture",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &RAF_HEADER,
};
/// `sizeof(struct header_raf)` packed = 108 (medido); offsets
/// jpg@84/88, cfa_header@92/96, cfa@100/104.
pub const RAF_HEADER_SIZE: usize = 108;
pub const RAF_JPG_OFF: usize = 84;
pub const RAF_JPG_SIZE: usize = 88;
pub const RAF_CFAH_OFF: usize = 92;
pub const RAF_CFAH_SIZE: usize = 96;
pub const RAF_CFA_OFF: usize = 100;
pub const RAF_CFA_SIZE: usize = 104;

/// Aceptacion de `header_check_raf`: maximo de los tres tramos,
/// cada uno con offset >= 108 si su tamano > 0.
pub fn raf_accept(buffer: &[u8]) -> Option<u64> {
    let mut size: u64 = 0;
    let mut consider = |off: usize, sz_off: usize, size: &mut u64| -> Option<()> {
        let sz = be32_at(buffer, sz_off)?;
        if sz > 0 {
            let o = be32_at(buffer, off)?;
            if o < RAF_HEADER_SIZE as u32 {
                return None;
            }
            let tmp = u64::from(o) + u64::from(sz);
            if tmp > *size {
                *size = tmp;
            }
        }
        Some(())
    };
    consider(RAF_JPG_OFF, RAF_JPG_SIZE, &mut size)?;
    consider(RAF_CFA_OFF, RAF_CFA_SIZE, &mut size)?;
    consider(RAF_CFAH_OFF, RAF_CFAH_SIZE, &mut size)?;
    if size < RAF_HEADER_SIZE as u64 {
        return None;
    }
    Some(size)
}

/// `file_hint_rar` (`src/file_rar.c:38`).
pub const RAR15_HEADER: [u8; 7] = [0x52, 0x61, 0x72, 0x21, 0x1a, 0x07, 0x00];
pub const RAR50_HEADER: [u8; 8] = [0x52, 0x61, 0x72, 0x21, 0x1a, 0x07, 0x01, 0x00];
pub const HINT_RAR: FormatHint = FormatHint {
    extension: "rar",
    description: "Rar archive",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &RAR15_HEADER,
};
/// `MHD_PASSWORD` (flag de contrasena en buffer[0xa]).
pub const RAR_PASSWORD_FLAG: u8 = 0x80;
/// Footers de los file_check propios (sin extra).
pub const RAR15_FOOTER: [u8; 7] = [0xc4, 0x3d, 0x7b, 0x00, 0x40, 0x07, 0x00];
pub const RAR50_FOOTER: [u8; 8] = [0x1d, 0x77, 0x56, 0x51, 0x03, 0x05, 0x04, 0x00];
/// `min_filesize` de cada check (70 el 1.5, 60 el 5.0).
pub const RAR15_MIN: u64 = 70;
pub const RAR50_MIN: u64 = 60;

/// `file_hint_raw` (`src/file_raw.c:37`).
pub const RAW_HEADER: [u8; 7] = [b'A', b'R', b'E', b'C', b'O', b'Y', b'K'];
pub const HINT_RAW: FormatHint = FormatHint {
    extension: "raw",
    description: "Contax picture RAW",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 25,
    signature: &RAW_HEADER,
};

/// `file_hint_rdc` (`src/file_rdc.c:37`).
pub const RDC_HEADER: [u8; 9] = [b'D', b'S', b'C', b'-', b'I', b'm', b'a', b'g', b'e'];
pub const HINT_RDC: FormatHint = FormatHint {
    extension: "rdc",
    description: "Rollei picture",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &RDC_HEADER,
};

#[cfg(test)]
mod tests {
    use super::*;

    fn put32be(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_be_bytes());
    }

    #[test]
    fn hints_lote51() {
        assert_eq!(HINT_RAF.extension, "raf");
        assert_eq!(HINT_RAF.description, "Raw Fujifilm picture");
        assert_eq!(HINT_RAF.signature, &RAF_HEADER);
        assert_eq!(RAF_HEADER.len(), 16);
        assert_eq!(RAF_HEADER_SIZE, 108);
        assert_eq!(RAF_JPG_OFF, 84);
        assert_eq!(RAF_CFA_SIZE, 104);
        assert_eq!(HINT_RAR.extension, "rar");
        assert_eq!(HINT_RAR.description, "Rar archive");
        assert_eq!(HINT_RAR.signature, &RAR15_HEADER);
        assert_eq!(RAR50_HEADER.len(), 8);
        assert_eq!(RAR15_FOOTER.len(), 7);
        assert_eq!(RAR50_FOOTER.len(), 8);
        assert_eq!(RAR_PASSWORD_FLAG, 0x80);
        assert_eq!(RAR15_MIN, 70);
        assert_eq!(RAR50_MIN, 60);
        assert_eq!(HINT_RAW.extension, "raw");
        assert_eq!(HINT_RAW.description, "Contax picture RAW");
        assert_eq!(HINT_RAW.sig_offset, 25);
        assert_eq!(HINT_RAW.signature, &RAW_HEADER);
        assert_eq!(HINT_RDC.extension, "rdc");
        assert_eq!(HINT_RDC.description, "Rollei picture");
        assert_eq!(HINT_RDC.signature, &RDC_HEADER);
        for h in [HINT_RAF, HINT_RAR, HINT_RAW, HINT_RDC] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    #[test]
    fn aceptaciones_lote51() {
        // raf: jpg 200+1000=1200 manda sobre cfa 300+100
        let mut f = vec![0u8; 108];
        f[0..16].copy_from_slice(&RAF_HEADER);
        put32be(&mut f, RAF_JPG_OFF, 200);
        put32be(&mut f, RAF_JPG_SIZE, 1000);
        put32be(&mut f, RAF_CFA_OFF, 300);
        put32be(&mut f, RAF_CFA_SIZE, 100);
        assert_eq!(raf_accept(&f), Some(1200));
        // offset jpg < 108 -> rechaza
        put32be(&mut f, RAF_JPG_OFF, 50);
        assert_eq!(raf_accept(&f), None);
        // sin tramos -> size 0 < 108 -> rechaza
        assert_eq!(raf_accept(&vec![0u8; 108]), None);
    }
}
