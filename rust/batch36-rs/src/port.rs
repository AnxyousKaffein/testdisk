//! Puerto Rust de `src/file_mfa.c`, `src/file_mfg.c`,
//! `src/file_mft.c` y `src/file_mid.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch35-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `mfa`: firma MMF2+4ceros; footer propio (file_check con
//!   file_search_footer "!DNE!" + 0x84).
//! - `mfg`: firma "#UGC:2  MFG_ASSEM"; footer "#END_OF_UGC"
//!   + 1 byte extra.
//! - `mft`: firma FILE; check NTFS completo (usa_ofs+usa_count
//!   <= attrs_offset, >=42, %8==0, in_use<alloc, in_use<=alloc);
//!   calc = max(blocksize@2204, bytes_allocated); recover=0.
//!   rename_lizado: "record_%u" con le32@44.
//! - `mid`: firma MThd+len=6; check format<=2 && tracks!=0;
//!   max 50 MiB propio; bifurca por blocksize<8 (solo file_check)
//!   o calc=14 + data_check_midi; file_check_midi iterativo.
//!   Offsets medidos: usa_ofs@4, usa_count@6, attrs_offset@20,
//!   bytes_in_use@24, bytes_allocated@28, recnum@44 (48B packed).

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;
/// `max_filesize=50*1024*1024` de `file_hint_mid`.
pub const MID_MAX_FILESIZE: u64 = 50 * 1024 * 1024;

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
    b.get(off..off + 2)
        .map(|s| u16::from_le_bytes([s[0], s[1]]))
}
fn le32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}
fn be32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4)
        .map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}
fn be16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2)
        .map(|s| u16::from_be_bytes([s[0], s[1]]))
}

/// `file_hint_mfa` (`src/file_mfa.c:36`).
pub const MFA_HEADER: [u8; 8] = [b'M', b'M', b'F', b'2', 0x04, 0x00, 0x00, 0x00];
pub const HINT_MFA: FormatHint = FormatHint {
    extension: "mfa",
    description: "The Games Factory Multimedia Fusion Files",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &MFA_HEADER,
};
/// Footer de `file_check_mfa` con 0x84 extra.
pub const MFA_FOOTER: [u8; 5] = [b'!', b'D', b'N', b'E', b'!'];
pub const MFA_FOOTER_EXTRA: u32 = 0x84;

/// `file_hint_mfg` (`src/file_mfg.c:37`).
pub const MFG_HEADER: [u8; 16] = [
    b'#', b'U', b'G', b'C', b':', b'2', b' ', b'M', b'F', b'G', b'_', b'A',
    b'S', b'S', b'E', b'M',
];
pub const HINT_MFG: FormatHint = FormatHint {
    extension: "mfg",
    description: "Pro/ENGINEER Manufacturing",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &MFG_HEADER,
};
/// Footer de `file_check_mfg` con 1 extra.
pub const MFG_FOOTER: [u8; 11] = [
    b'#', b'E', b'N', b'D', b'_', b'O', b'F', b'_', b'U', b'G', b'C',
];
pub const MFG_FOOTER_EXTRA: u32 = 1;

/// `file_hint_mft` (`src/file_mft.c:39`); recover=0, no el usual 1.
pub const HINT_MFT: FormatHint = FormatHint {
    extension: "mft",
    description: "NTFS MFT record",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 0,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"FILE",
};
/// Offsets packed de `struct ntfs_mft_record` (48B, medidos).
pub const MFT_USA_OFS_OFF: usize = 4;
pub const MFT_USA_COUNT_OFF: usize = 6;
pub const MFT_ATTRS_OFF: usize = 20;
pub const MFT_IN_USE_OFF: usize = 24;
pub const MFT_ALLOC_OFF: usize = 28;
pub const MFT_RECNUM_OFF: usize = 44;

/// Aceptacion de `header_check_mft` (sin el magic, que cubre la
/// firma): usa_ofs+usa_count <= attrs_offset, attrs>=42, attrs%8==0,
/// attrs < bytes_in_use <= bytes_allocated. Devuelve alloc.
pub fn mft_accept(buffer: &[u8]) -> Option<u32> {
    let usa_ofs = u32::from(le16_at(buffer, MFT_USA_OFS_OFF)?);
    let usa_count = u32::from(le16_at(buffer, MFT_USA_COUNT_OFF)?);
    let attrs = u32::from(le16_at(buffer, MFT_ATTRS_OFF)?);
    let in_use = le32_at(buffer, MFT_IN_USE_OFF)?;
    let alloc = le32_at(buffer, MFT_ALLOC_OFF)?;
    if usa_ofs + usa_count <= attrs
        && attrs >= 42
        && attrs % 8 == 0
        && attrs < in_use
        && in_use <= alloc
    {
        Some(alloc)
    } else {
        None
    }
}

/// Numero de record para `file_rename_mft`: le32@44.
pub fn mft_record_number(buffer: &[u8]) -> u32 {
    le32_at(buffer, MFT_RECNUM_OFF).unwrap_or(0)
}

/// `file_hint_mid` (`src/file_mid.c:39`).
pub const MID_HEADER: [u8; 8] = [b'M', b'T', b'h', b'd', 0x00, 0x00, 0x00, 0x06];
pub const HINT_MID: FormatHint = FormatHint {
    extension: "mid",
    description: "MIDI Musical Instrument Digital Interface",
    max_filesize: MID_MAX_FILESIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &MID_HEADER,
};
/// `sizeof(struct midi_header)` packed = 4+4+2+2+2 = 14.
pub const MID_HEADER_SIZE: u64 = 14;

/// Aceptacion de `header_check_mid`: format be16@8 <= 2 y tracks
/// be16@10 != 0.
pub fn mid_accept(buffer: &[u8]) -> bool {
    let format = be16_at(buffer, 8).unwrap_or(0xffff);
    let tracks = be16_at(buffer, 10).unwrap_or(0);
    format <= 2 && tracks != 0
}

/// Transliteracion pura de `file_check_midi` sobre bytes de
/// fichero: devuelve el tamaño final o `None` si no cuadra
/// (error de seek/lectura/track/admisible como `return` del C).
pub fn midi_file_size(data: &[u8], fs_org: u64) -> Option<u64> {
    let tracks = be16_at(data, 10)? as u64;
    let mut fs: u64 = 14;
    for _ in 0..tracks {
        let start = usize::try_from(fs).ok()?;
        let track = data.get(start..start + 8)?;
        if track.get(..4) != Some(b"MTrk") {
            return None;
        }
        fs += 8 + u64::from(be32_at(track, 4)?);
    }
    if fs_org < fs {
        return None;
    }
    Some(fs)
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
    fn put16be(b: &mut [u8], off: usize, v: u16) {
        b[off..off + 2].copy_from_slice(&v.to_be_bytes());
    }
    fn put32be(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_be_bytes());
    }

    #[test]
    fn hints_lote36() {
        assert_eq!(HINT_MFA.extension, "mfa");
        assert_eq!(HINT_MFA.description, "The Games Factory Multimedia Fusion Files");
        assert_eq!(HINT_MFA.signature, &MFA_HEADER);
        assert_eq!(MFA_FOOTER, *b"!DNE!");
        assert_eq!(MFA_FOOTER_EXTRA, 0x84);
        assert_eq!(HINT_MFG.extension, "mfg");
        assert_eq!(HINT_MFG.description, "Pro/ENGINEER Manufacturing");
        assert_eq!(HINT_MFG.signature, &MFG_HEADER);
        assert_eq!(MFG_HEADER.len(), 16);
        assert_eq!(MFG_FOOTER, *b"#END_OF_UGC");
        assert_eq!(HINT_MFT.extension, "mft");
        assert_eq!(HINT_MFT.description, "NTFS MFT record");
        assert_eq!(HINT_MFT.recover, 0);
        assert_eq!(HINT_MFT.signature, b"FILE");
        assert_eq!(MFT_ATTRS_OFF, 20);
        assert_eq!(MFT_RECNUM_OFF, 44);
        assert_eq!(HINT_MID.extension, "mid");
        assert_eq!(HINT_MID.description, "MIDI Musical Instrument Digital Interface");
        assert_eq!(HINT_MID.signature, &MID_HEADER);
        assert_eq!(MID_MAX_FILESIZE, 50 * 1024 * 1024);
        assert_eq!(MID_HEADER_SIZE, 14);
        for h in [HINT_MFA, HINT_MFG] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
        assert_eq!(HINT_MID.recover, 1);
        assert_eq!(HINT_MID.enable_by_default, 1);
        assert_eq!(HINT_MFT.enable_by_default, 1);
    }

    #[test]
    fn aceptaciones_lote36() {
        // mft valido: usa 48+3 <= attrs 56, alloc 1024
        let mut r = vec![0u8; 48];
        r[0..4].copy_from_slice(b"FILE");
        put16le(&mut r, MFT_USA_OFS_OFF, 48);
        put16le(&mut r, MFT_USA_COUNT_OFF, 3);
        put16le(&mut r, MFT_ATTRS_OFF, 56);
        put32le(&mut r, MFT_IN_USE_OFF, 100);
        put32le(&mut r, MFT_ALLOC_OFF, 1024);
        put32le(&mut r, MFT_RECNUM_OFF, 42);
        assert_eq!(mft_accept(&r), Some(1024));
        assert_eq!(mft_record_number(&r), 42);
        put16le(&mut r, MFT_ATTRS_OFF, 40); // < 42
        assert_eq!(mft_accept(&r), None);
        put16le(&mut r, MFT_ATTRS_OFF, 50); // no %8
        assert_eq!(mft_accept(&r), None);
        put16le(&mut r, MFT_ATTRS_OFF, 56);
        put16le(&mut r, MFT_USA_OFS_OFF, 54); // 54+3 > 56
        assert_eq!(mft_accept(&r), None);

        // mid: format/tracks
        let mut m = vec![0u8; 14];
        m[0..4].copy_from_slice(b"MThd");
        put32be(&mut m, 4, 6);
        put16be(&mut m, 8, 1);
        put16be(&mut m, 10, 1);
        assert!(mid_accept(&m));
        put16be(&mut m, 8, 3);
        assert!(!mid_accept(&m));
        put16be(&mut m, 8, 0);
        put16be(&mut m, 10, 0);
        assert!(!mid_accept(&m));

        // midi_file_size: 1 track de 10 bytes
        let mut f = m.clone();
        put16be(&mut f, 8, 1);
        put16be(&mut f, 10, 1);
        f.extend_from_slice(b"MTrk");
        f.extend_from_slice(&10u32.to_be_bytes());
        f.extend_from_slice(&[0u8; 10]);
        assert_eq!(midi_file_size(&f, 100), Some(14 + 8 + 10));
        assert_eq!(midi_file_size(&f, 20), None); // fs_org < fs
        let mut bad = f.clone();
        bad[14] = b'X';
        assert_eq!(midi_file_size(&bad, 100), None);
    }
}
