//! Puerto Rust de `src/file_rx2.c`, `src/file_save.c`,
//! `src/file_sdsk.c` y `src/file_sdw.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch53-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `rx2`: firma "CAT "; exige "REX2HEAD"@8 y size be32@4 >= 4;
//!   calc=size+8. Size compartidos.
//! - `save`: firma UTF-16 "A\0C\0I\0I\0" en offset 8; sin chequeo.
//! - `sdsk`: firma textual SafeHouse de 0x48B; min=0x1000.
//! - `sdw`: firma Jet System DB de 0x14B; sin chequeo.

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

/// `file_hint_rx2` (`src/file_rx2.c:38`).
pub const RX2_HEADER: [u8; 4] = [b'C', b'A', b'T', b' '];
pub const HINT_RX2: FormatHint = FormatHint {
    extension: "rx2",
    description: "Zotope RX 2, Audio Repair Software file",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &RX2_HEADER,
};
/// Segunda marca exigida en offset 8.
pub const RX2_HEAD: [u8; 8] = *b"REX2HEAD";
/// `sizeof(struct rx2_header)` = 8 (contrato del check).
pub const RX2_HEADER_SIZE: usize = 8;

/// Aceptacion de `header_check_rx2`: "REX2HEAD"@8 y
/// size be32@4 >= 4. Devuelve el calc (size+8).
pub fn rx2_accept(buffer: &[u8]) -> Option<u64> {
    if buffer.get(8..16) != Some(&RX2_HEAD[..]) {
        return None;
    }
    let size = be32_at(buffer, 4)?;
    if size < 4 {
        return None;
    }
    Some(u64::from(size) + 8)
}

/// `file_hint_save` (`src/file_save.c:37`).
pub const SAVE_HEADER: [u8; 8] = [b'A', 0x00, b'C', 0x00, b'I', 0x00, b'I', 0x00];
pub const HINT_SAVE: FormatHint = FormatHint {
    extension: "save",
    description: "Assassin's Creed II",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 8,
    signature: &SAVE_HEADER,
};

/// `file_hint_sdsk` (`src/file_sdsk.c:37`).
pub const SDSK_HEADER: [u8; 0x48] = *b"WARNING: This file is a SafeHouse virtual disk volume.\r\nheader version: ";
pub const HINT_SDSK: FormatHint = FormatHint {
    extension: "sdsk",
    description: "SafeHouse virtual disk",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &SDSK_HEADER,
};
/// `min_filesize=0x1000` de `header_check_sdsk`.
pub const SDSK_MIN: u64 = 0x1000;

/// `file_hint_sdw` (`src/file_sdw.c:37`).
pub const SDW_HEADER: [u8; 0x14] = [
    0x00, 0x01, 0x00, 0x00, b'J', b'e', b't', b' ', b'S', b'y', b's', b't',
    b'e', b'm', b' ', b'D', b'B', b' ', b' ', 0x00,
];
pub const HINT_SDW: FormatHint = FormatHint {
    extension: "sdw",
    description: "Microsoft Jet DB / Sage Simply Accounting database",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &SDW_HEADER,
};

#[cfg(test)]
mod tests {
    use super::*;

    fn put32be(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_be_bytes());
    }

    #[test]
    fn hints_lote54() {
        assert_eq!(HINT_RX2.extension, "rx2");
        assert_eq!(HINT_RX2.description, "Zotope RX 2, Audio Repair Software file");
        assert_eq!(HINT_RX2.signature, &RX2_HEADER);
        assert_eq!(RX2_HEAD, *b"REX2HEAD");
        assert_eq!(RX2_HEADER_SIZE, 8);
        assert_eq!(HINT_SAVE.extension, "save");
        assert_eq!(HINT_SAVE.description, "Assassin's Creed II");
        assert_eq!(HINT_SAVE.sig_offset, 8);
        assert_eq!(HINT_SAVE.signature, &SAVE_HEADER);
        assert_eq!(HINT_SDSK.extension, "sdsk");
        assert_eq!(HINT_SDSK.description, "SafeHouse virtual disk");
        assert_eq!(HINT_SDSK.signature, &SDSK_HEADER);
        assert_eq!(SDSK_HEADER.len(), 0x48);
        assert_eq!(SDSK_MIN, 0x1000);
        assert_eq!(HINT_SDW.extension, "sdw");
        assert_eq!(HINT_SDW.description, "Microsoft Jet DB / Sage Simply Accounting database");
        assert_eq!(HINT_SDW.signature, &SDW_HEADER);
        assert_eq!(SDW_HEADER.len(), 0x14);
        for h in [HINT_RX2, HINT_SAVE, HINT_SDSK, HINT_SDW] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    #[test]
    fn aceptaciones_lote54() {
        // rx2 valido: size 100 -> calc 108
        let mut r = vec![0u8; 16];
        r[0..4].copy_from_slice(&RX2_HEADER);
        put32be(&mut r, 4, 100);
        r[8..16].copy_from_slice(&RX2_HEAD);
        assert_eq!(rx2_accept(&r), Some(108));
        put32be(&mut r, 4, 3);
        assert_eq!(rx2_accept(&r), None);
        put32be(&mut r, 4, 100);
        r[8] = b'X';
        assert_eq!(rx2_accept(&r), None);
    }
}
