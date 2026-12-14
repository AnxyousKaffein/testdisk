//! Puerto Rust de `src/file_evt.c`, `src/file_evtx.c`,
//! `src/file_exr.c` y `src/file_exs.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch16-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `evt`: firma LfLe; check exige size0==0x30 y size1>=8 en
//!   el segundo chunk; fija calc=0x30 + data/file Size si bs>=8.
//!   data_check acepta tags LfLe/0x11../0x22../0x33../0x44..
//! - `evtx`: firma ElfFile; check exige part1len/minor/major/
//!   headersize (packed 128B); calc=HSize+Chunks*64K + Size.
//! - `exr`: firma v/1\x01\x02; sin chequeo, min=0x20.
//! - `exs`: firma binaria; check exige TBOS@0x10; fija su
//!   file_rename (offset 0x14, ext "exs", force 0); max 1MiB.

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;
/// `DC_CONTINUE=1`, `DC_STOP=2` (`src/filegen.h:45`).
pub const DC_CONTINUE: i32 = 1;
pub const DC_STOP: i32 = 2;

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
    b.get(off..off + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}
fn le16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2)
        .map(|s| u16::from_le_bytes([s[0], s[1]]))
}

/// `file_hint_evt` (`src/file_evt.c:39`).
pub const EVT_HEADER: [u8; 8] = [0x30, 0x00, 0x00, 0x00, b'L', b'f', b'L', b'e'];
pub const HINT_EVT: FormatHint = FormatHint {
    extension: "evt",
    description: "Windows Event Log",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &EVT_HEADER,
};
/// `sizeof(struct evt_chunk)` packed: 4+4.
pub const EVT_CHUNK_SIZE: u64 = 8;
/// Tags de chunk aceptados por `data_check_evt` (4 bytes en +4).
pub const EVT_TAGS: [[u8; 4]; 5] = [
    *b"LfLe",
    [0x11, 0x11, 0x11, 0x11],
    [0x22, 0x22, 0x22, 0x22],
    [0x33, 0x33, 0x33, 0x33],
    [0x44, 0x44, 0x44, 0x44],
];

/// Aceptacion de `header_check_evt`: size0==0x30 y size en 0x30 >= 8.
pub fn evt_accept(buffer: &[u8]) -> bool {
    le32_at(buffer, 0) == Some(0x30)
        && le32_at(buffer, 0x30).is_some_and(|v| v >= 8)
}

/// `file_hint_evtx` (`src/file_evtx.c:54`).
pub const HINT_EVTX: FormatHint = FormatHint {
    extension: "evtx",
    description: "Microsoft Event Log",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"ElfFile\x00",
};
/// `sizeof(struct evtx_header)` packed = 128.
pub const EVTX_HEADER_SIZE: usize = 128;
/// Offsets packed medidos: part1@32, minor@36, major@38, hsize@40, chunks@42.
pub const EVTX_PART1_OFF: usize = 32;
pub const EVTX_MINOR_OFF: usize = 36;
pub const EVTX_MAJOR_OFF: usize = 38;
pub const EVTX_HSIZE_OFF: usize = 40;
pub const EVTX_CHUNKS_OFF: usize = 42;

/// Aceptacion de `header_check_evtx`: devuelve
/// `calc = HeaderSize + ChunkCount*64*1024` (128B de header).
pub fn evtx_accept(buffer: &[u8]) -> Option<u64> {
    if le32_at(buffer, EVTX_PART1_OFF) != Some(0x80)
        || le16_at(buffer, EVTX_MINOR_OFF) != Some(1)
        || le16_at(buffer, EVTX_MAJOR_OFF) != Some(3)
        || le16_at(buffer, EVTX_HSIZE_OFF) != Some(0x1000)
    {
        return None;
    }
    let chunks = u64::from(le16_at(buffer, EVTX_CHUNKS_OFF)?);
    Some(0x1000 + chunks * 64 * 1024)
}

/// `file_hint_exr` (`src/file_exr.c:37`).
pub const EXR_HEADER: [u8; 5] = [b'v', 0x2f, b'1', 0x01, 0x02];
pub const HINT_EXR: FormatHint = FormatHint {
    extension: "exr",
    description: "OpenEXR",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &EXR_HEADER,
};
/// `min_filesize=0x20` de `header_check_exr`.
pub const EXR_MIN: u64 = 0x20;

/// `file_hint_exs` (`src/file_exs.c:37`): max literal 1 MiB.
pub const EXS_MAX: u64 = 1024 * 1024;
pub const EXS_HEADER: [u8; 8] = [0x01, 0x01, 0x00, 0x00, 0x28, 0x00, 0x00, 0x00];
pub const HINT_EXS: FormatHint = FormatHint {
    extension: "exs",
    description: "Apple Logic",
    max_filesize: EXS_MAX,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &EXS_HEADER,
};

/// Aceptacion de `header_check_exs`: `TBOS` en offset 0x10.
pub fn exs_accept(buffer: &[u8]) -> bool {
    buffer.get(0x10..0x14) == Some(b"TBOS")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put32le(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }
    fn put16le(b: &mut [u8], off: usize, v: u16) {
        b[off..off + 2].copy_from_slice(&v.to_le_bytes());
    }

    #[test]
    fn hints_lote17() {
        assert_eq!(HINT_EVT.extension, "evt");
        assert_eq!(HINT_EVT.description, "Windows Event Log");
        assert_eq!(HINT_EVT.signature, &EVT_HEADER);
        assert_eq!(EVT_CHUNK_SIZE, 8);
        assert_eq!(EVT_TAGS[0], *b"LfLe");
        assert_eq!(EVT_TAGS[4], [0x44; 4]);
        assert_eq!(HINT_EVTX.extension, "evtx");
        assert_eq!(HINT_EVTX.description, "Microsoft Event Log");
        assert_eq!(HINT_EVTX.signature, b"ElfFile\0");
        assert_eq!(HINT_EVTX.signature.len(), 8);
        assert_eq!(EVTX_HEADER_SIZE, 128);
        assert_eq!(HINT_EXR.extension, "exr");
        assert_eq!(HINT_EXR.description, "OpenEXR");
        assert_eq!(HINT_EXR.signature, &EXR_HEADER);
        assert_eq!(EXR_MIN, 0x20);
        assert_eq!(HINT_EXS.extension, "exs");
        assert_eq!(HINT_EXS.description, "Apple Logic");
        assert_eq!(HINT_EXS.max_filesize, 1024 * 1024);
        assert_eq!(HINT_EXS.signature, &EXS_HEADER);
        for h in [HINT_EVT, HINT_EVTX, HINT_EXR] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
        assert_eq!(HINT_EXS.recover, 1);
        assert_eq!(HINT_EXS.enable_by_default, 1);
    }

    #[test]
    fn aceptaciones_lote17() {
        let mut e = vec![0u8; 0x38];
        put32le(&mut e, 0, 0x30);
        put32le(&mut e, 0x30, 8);
        assert!(evt_accept(&e));
        put32le(&mut e, 0x30, 7);
        assert!(!evt_accept(&e));
        put32le(&mut e, 0, 0x31);
        put32le(&mut e, 0x30, 8);
        assert!(!evt_accept(&e));
        assert!(!evt_accept(&[0u8; 8]));

        let mut x = vec![0u8; 128];
        x[0..8].copy_from_slice(b"ElfFile\0");
        put32le(&mut x, EVTX_PART1_OFF, 0x80);
        put16le(&mut x, EVTX_MINOR_OFF, 1);
        put16le(&mut x, EVTX_MAJOR_OFF, 3);
        put16le(&mut x, EVTX_HSIZE_OFF, 0x1000);
        put16le(&mut x, EVTX_CHUNKS_OFF, 3);
        assert_eq!(evtx_accept(&x), Some(0x1000 + 3 * 64 * 1024));
        put16le(&mut x, EVTX_MAJOR_OFF, 2);
        assert_eq!(evtx_accept(&x), None);
        assert_eq!(evtx_accept(&[0u8; 40]), None);

        let mut s = [0u8; 0x14];
        s[0x10..0x14].copy_from_slice(b"TBOS");
        assert!(exs_accept(&s));
        s[0x10] = b'X';
        assert!(!exs_accept(&s));
        assert!(!exs_accept(&[0u8; 8]));
    }
}
