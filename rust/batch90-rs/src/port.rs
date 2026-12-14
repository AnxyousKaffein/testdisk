//! Puerto Rust del lote gif/journal/jsonlz4/lit/m2ts:
//! predicados puros + pasos de data_check; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;
/// `PHOTOREC_MAX_SIZE_32` = `((uint64_t)1<<31)-1` (`src/filegen.h`).
pub const PHOTOREC_MAX_SIZE_32: u64 = 0x7fff_ffff;

/// Tabla pura de una hint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormatHint {
    pub extension: &'static str,
    pub description: &'static str,
    pub max_filesize: u64,
    pub recover: i32,
    pub enable_by_default: u32,
}

/// `file_hint_gif`.
pub const HINT_GIF: FormatHint = FormatHint {
    extension: "gif",
    description: "Graphic Interchange Format",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_journal`.
pub const HINT_JOURNAL: FormatHint = FormatHint {
    extension: "journal",
    description: "Systemd journal",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_jsonlz4` (max 31 bits).
pub const HINT_JSONLZ4: FormatHint = FormatHint {
    extension: "jsonlz4",
    description: "Mozilla bookmarks",
    max_filesize: PHOTOREC_MAX_SIZE_32,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_lit`.
pub const HINT_LIT: FormatHint = FormatHint {
    extension: "lit",
    description: "Microsoft ITOL/ITLS",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_m2ts`.
pub const HINT_M2TS: FormatHint = FormatHint {
    extension: "m2ts",
    description: "Blu-ray MPEG-2",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_ts` (enable=0).
pub const HINT_TS: FormatHint = FormatHint {
    extension: "ts",
    description: "MPEG transport stream (TS)",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 0,
};

/// Firmas registradas.
pub const SIG_GIF87: [u8; 6] = [b'G', b'I', b'F', b'8', b'7', b'a'];
pub const SIG_GIF89: [u8; 6] = [b'G', b'I', b'F', b'8', b'9', b'a'];
pub const SIG_JOURNAL: [u8; 8] = [b'L', b'P', b'K', b'S', b'H', b'H', b'R', b'H'];
pub const SIG_LIT: [u8; 12] = [b'I', b'T', b'O', b'L', b'I', b'T', b'L', b'S', 0x01, 0x00, 0x00, 0x00];
pub const SIG_HDMV: [u8; 4] = [b'H', b'D', b'M', b'V'];
pub const SIG_HDPR: [u8; 4] = [b'H', b'D', b'P', b'R'];
pub const SIG_TSHV: [u8; 4] = [b'T', b'S', b'H', b'V'];
pub const SIG_SDVS: [u8; 4] = [b'S', b'D', b'V', b'S'];
/// Offsets journal (header_size@88 arena@96 realtime@176 — medidos por estructura).
pub const JOURNAL_HDR_SIZE_OFF: usize = 88;
pub const JOURNAL_ARENA_OFF: usize = 96;
pub const JOURNAL_HEAD_RT_OFF: usize = 184;
pub const JOURNAL_HEADER_MIN: u64 = 272;

fn le64_at(b: &[u8], off: usize) -> Option<u64> {
    b.get(off..off + 8)
        .map(|s| u64::from_le_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]]))
}
fn le32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

/// `gif_size_before_image` (`src/file_gif.c:250`).
pub fn gif_size_before_image(buffer10: u8) -> u64 {
    let mut offset = 6u64 + 7;
    if buffer10 & 0x80 == 0x80 {
        let tmp = u64::from(buffer10 & 7);
        offset += 6 << tmp;
    }
    offset
}

/// `image_separator_size` (`src/file_gif.c:76`).
pub fn image_separator_size(buffer9: u8) -> u64 {
    if buffer9 & 0x80 == 0x80 {
        let tmp = u64::from(buffer9 & 7);
        11 + (6 << tmp)
    } else {
        11
    }
}

/// `header_check_gif` puro: offset si plausible.
pub fn accept_gif(buffer: &[u8]) -> Option<u64> {
    let packed = *buffer.get(10)?;
    let offset = gif_size_before_image(packed);
    let o = offset as usize;
    if (o) < buffer.len() && buffer[o] != 0x21 && buffer[o] != 0x2c {
        return None;
    }
    Some(offset)
}

/// `header_check_journal` puro: (minfs, calc, time).
pub fn accept_journal(buffer: &[u8]) -> Option<(u64, u64, i64)> {
    let header_size = le64_at(buffer, JOURNAL_HDR_SIZE_OFF)?;
    let arena_size = le64_at(buffer, JOURNAL_ARENA_OFF)?;
    if header_size < JOURNAL_HEADER_MIN || header_size > PHOTOREC_MAX_FILE_SIZE {
        return None;
    }
    if arena_size > PHOTOREC_MAX_FILE_SIZE {
        return None;
    }
    if buffer.get(9) != Some(&0) || buffer.get(10) != Some(&0) || buffer.get(11) != Some(&0) {
        return None;
    }
    let time = (le64_at(buffer, JOURNAL_HEAD_RT_OFF).unwrap_or(0) / 1_000_000) as i64;
    Some((header_size, header_size + arena_size, time))
}

/// `header_check_jsonlz4` puro: tamano en 8 (le32) != 0.
pub fn accept_jsonlz4(buffer: &[u8]) -> Option<u64> {
    let size = le32_at(buffer, 8)?;
    if size == 0 {
        return None;
    }
    Some(u64::from(size))
}

/// Extensión m2ts segun HDMV/HDPR/SDVS en 0xd7 (header_m2ts).
pub fn m2ts_extension(buffer: &[u8]) -> &'static str {
    let at = |off: usize| buffer.get(off..off + 4);
    let sig = at(0xd7);
    if at(0xd7) == at(0xe8) {
        if sig == Some(&SIG_HDMV[..]) || sig == Some(&SIG_HDPR[..]) {
            "m2ts"
        } else if sig == Some(&SIG_SDVS[..]) {
            "tod"
        } else {
            "ts"
        }
    } else {
        "ts"
    }
}

/// Sync 192 valida en i (buffer[i+4]==0x47).
pub fn ts192_ok(buffer: &[u8], i: usize) -> bool {
    buffer.get(i + 4) == Some(&0x47)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote90() {
        assert_eq!(HINT_JSONLZ4.max_filesize, 0x7fff_ffff);
        assert_eq!(HINT_TS.enable_by_default, 0);
        assert_eq!(gif_size_before_image(0x00), 13);
        assert_eq!(gif_size_before_image(0x80), 19);
        assert_eq!(image_separator_size(0x87), 11 + (6 << 7));
        assert_eq!(image_separator_size(0x00), 11);

        let mut g = vec![0u8; 64];
        g[0..6].copy_from_slice(b"GIF89a");
        g[10] = 0x00;
        g[13] = 0x21;
        assert_eq!(accept_gif(&g), Some(13));

        let mut j = vec![0u8; 272];
        j[88..96].copy_from_slice(&272u64.to_le_bytes());
        j[96..104].copy_from_slice(&1000u64.to_le_bytes());
        j[184..192].copy_from_slice(&1_700_000_000_000_000u64.to_le_bytes());
        assert_eq!(accept_journal(&j), Some((272, 1272, 1_700_000_000)));

        let mut m = vec![0u8; 16];
        m[8..12].copy_from_slice(&77u32.to_le_bytes());
        assert_eq!(accept_jsonlz4(&m), Some(77));
    }
}
