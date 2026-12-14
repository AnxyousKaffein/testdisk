//! Puerto Rust de `src/file_mp3.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C la hint `file_hint_mp3` y los
//! `header_check_id3` / `header_check_mp3` /
//! `data_check_mp3` / `data_check_id3` equivalentes para
//! verificacion contra el C enlazado (mismo patron que
//! `batch77-rs`).
//!
//! Quirks (fieles al C):
//! - Tablas sample-rate/bit-rate transliteradas; layer L1
//!   (0x03) siempre rechaza en checks (frame len via else).
//! - `pos_in_mem` devuelve fin (i+needle), 0 si no halla.
//! - `search_MMT` MusicMatch: cabecera opcional 256B, imagen
//!   le32, pad+version, meta 7868/7936/8004/8132, footer 48
//!   o TAG 0x80.
//! - Guardas header_check_mp3 contra hints externas mkv
//!   (header_ignored) y tiff (header_ignored_adv==0 -> 0).

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;

/// Tabla pura de `file_hint_mp3` (`src/file_mp3.c:47`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormatHint {
    pub extension: &'static str,
    pub description: &'static str,
    pub max_filesize: u64,
    pub recover: i32,
    pub enable_by_default: u32,
}

/// `file_hint_mp3`.
pub const HINT_MP3: FormatHint = FormatHint {
    extension: "mp3",
    description: "MP3 audio (MPEG ADTS, layer III, v1)",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};

/// `sample_rate_table` [version][key] (`file_mp3.c:63`).
pub const SAMPLE_RATE_TABLE: [[u32; 4]; 4] = [
    [11025, 12000, 8000, 0],
    [0, 0, 0, 0],
    [22050, 24000, 16000, 0],
    [44100, 48000, 32000, 0],
];

/// `bit_rate_table` [version][layer][key] (`file_mp3.c:69`).
pub const BIT_RATE_TABLE: [[[u32; 16]; 4]; 4] = [
    // MPEG_V25
    [
        [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        [0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160, 0],
        [0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160, 0],
        [0, 32, 48, 56, 64, 80, 96, 112, 128, 144, 160, 176, 192, 224, 256, 0],
    ],
    // MPEG_V_INVALID
    [
        [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    ],
    // MPEG_V2
    [
        [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        [0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160, 0],
        [0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160, 0],
        [0, 32, 48, 56, 64, 80, 96, 112, 128, 144, 160, 176, 192, 224, 256, 0],
    ],
    // MPEG_V1
    [
        [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        [0, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320, 0],
        [0, 32, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320, 384, 0],
        [0, 32, 64, 96, 128, 160, 192, 224, 256, 288, 320, 352, 294, 416, 448, 0],
    ],
];

/// MPEG version/layer keys de la cabecera en `off` (bytes 1-2).
pub fn mp3_hdr_keys(b: &[u8], off: usize) -> Option<(usize, usize, usize, usize, usize)> {
    let b1 = *b.get(off + 1)?;
    let b2 = *b.get(off + 2)?;
    let version = ((b1 >> 3) & 0x03) as usize;
    let layer = ((b1 >> 1) & 0x03) as usize;
    let brk = ((b2 >> 4) & 0x0F) as usize;
    let srk = ((b2 >> 2) & 0x03) as usize;
    let padding = ((b2 >> 1) & 0x01) as usize;
    Some((version, layer, brk, srk, padding))
}

/// `frameLengthInBytes` del C (0 si sr/br==0 o layer L1);
/// formula segun layer/version. El else cubre L1/L_INVALID
/// aunque en la practica los checks cortan antes.
pub fn mp3_frame_length(version: usize, layer: usize, br_key: usize, sr_key: usize, padding: usize) -> u32 {
    let sample_rate = SAMPLE_RATE_TABLE[version][sr_key];
    let bit_rate = BIT_RATE_TABLE[version][layer][br_key];
    if sample_rate == 0 || bit_rate == 0 || layer == 0x03 {
        return 0;
    }
    let br = bit_rate as u64;
    let sr = sample_rate as u64;
    let p = padding as u64;
    let len = if layer == 0x01 {
        // MPEG_L3
        if version == 0x03 {
            144000 * br / sr + p
        } else {
            72000 * br / sr + p
        }
    } else if layer == 0x02 {
        144000 * br / sr + p
    } else {
        (12000 * br / sr + p) * 4
    };
    len as u32
}

/// `pos_in_mem` (`src/file_mp3.c:125`): fin de la primera
/// aparicion (i+needle), 0 si ausente.
pub fn pos_in_mem(haystack: &[u8], needle: &[u8]) -> usize {
    if haystack.len() < needle.len() || needle.is_empty() {
        return 0;
    }
    match haystack.windows(needle.len()).position(|w| w == needle) {
        Some(i) => i + needle.len(),
        None => 0,
    }
}

const MM_HEADER: [u8; 10] = [b'1', b'8', b'2', b'7', b'3', b'6', b'4', b'5', 0x00, 0x00];
const MM_PAD_VERSION: [u8; 14] = [0, 0, 0, 0, b'1', b'8', b'2', b'7', b'3', b'6', b'4', b'5', 0, 0];
const MM_FOOTER: &[u8] = b"Brava Software Inc.";
const MM_FOOTER_TAG: &[u8] = b"TAG";

fn starts_with_at(haystack: &[u8], off: usize, needle: &[u8]) -> bool {
    haystack.get(off..off + needle.len()) == Some(needle)
}

/// `search_MMT` (`src/file_mp3.c:149`) transliterado.
pub fn search_mmt(buffer: &[u8], i: usize) -> usize {
    let buffer_size = buffer.len();
    let mut size: usize = 0;
    if i + 10 > buffer_size {
        return 0;
    }
    if starts_with_at(buffer, i, &MM_HEADER) {
        size = 256;
    } else if !(starts_with_at(buffer, i, b"    ")
        || starts_with_at(buffer, i, b"bmp ")
        || starts_with_at(buffer, i, b"jpg "))
    {
        return 0;
    }
    {
        let tmp = i + size;
        if tmp + 8 > buffer_size {
            return 0;
        }
        let image_size = u32::from_le_bytes([
            buffer[tmp + 4],
            buffer[tmp + 5],
            buffer[tmp + 6],
            buffer[tmp + 7],
        ]) as usize;
        if image_size > buffer_size {
            return 0;
        }
        size += 8 + image_size;
    }
    {
        let tmp = i + size;
        if tmp + 14 > buffer_size {
            return 0;
        }
        if !starts_with_at(buffer, tmp, &MM_PAD_VERSION) {
            return 0;
        }
    }
    size += 4 + 256;
    size += 20;
    {
        let tmp = i + size;
        if tmp + 8132 + MM_FOOTER.len() > buffer_size {
            return 0;
        }
        let footer_variants = [7868usize, 7936, 8004, 8132];
        let mut ok = false;
        for v in footer_variants {
            if starts_with_at(buffer, tmp + v, &MM_FOOTER[..MM_FOOTER.len() - 1])
                || starts_with_at(buffer, tmp + v, &MM_FOOTER_TAG[..MM_FOOTER_TAG.len() - 1])
            {
                size += v;
                ok = true;
                break;
            }
        }
        if !ok {
            return 0;
        }
    }
    {
        let tmp = i + size;
        if tmp + MM_FOOTER.len() > buffer_size {
            return 0;
        }
        if starts_with_at(buffer, tmp, &MM_FOOTER[..MM_FOOTER.len() - 1]) {
            size += 48;
        } else {
            size += 0x80;
        }
    }
    size
}

/// Tamano ID3v2 (`header_check_id3`): con footer si v4+0x10.
pub fn mp3_id3_offset(buffer: &[u8]) -> u64 {
    let mut off: u32 = 0;
    if buffer.get(3) == Some(&4) && (buffer[5] & 0x10) == 0x10 {
        off = 10;
    }
    off += ((u32::from(buffer[6] & 0x7f)) << 21)
        + ((u32::from(buffer[7] & 0x7f)) << 14)
        + ((u32::from(buffer[8] & 0x7f)) << 7)
        + u32::from(buffer[9] & 0x7f)
        + 10;
    u64::from(off)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hints_lote78() {
        assert_eq!(HINT_MP3.extension, "mp3");
        assert_eq!(HINT_MP3.description, "MP3 audio (MPEG ADTS, layer III, v1)");
        assert_eq!(HINT_MP3.max_filesize, PHOTOREC_MAX_FILE_SIZE);
        assert_eq!(SAMPLE_RATE_TABLE[3][0], 44100);
        assert_eq!(SAMPLE_RATE_TABLE[0][1], 12000);
        assert_eq!(BIT_RATE_TABLE[3][1][9], 128);
        assert_eq!(BIT_RATE_TABLE[3][3][12], 294);
    }

    #[test]
    fn aceptaciones_lote78() {
        // MPEG-1 L3 128k 44100 pad0 -> 144000*128/44100 = 417
        assert_eq!(mp3_frame_length(3, 1, 9, 0, 0), 417);
        // MPEG-2 L3 64k 22050 -> 72000*64/22050=208
        assert_eq!(mp3_frame_length(2, 1, 8, 0, 0), 208);
        // L1 -> 0
        assert_eq!(mp3_frame_length(3, 3, 9, 0, 0), 0);
        // version invalida -> 0
        assert_eq!(mp3_frame_length(1, 1, 9, 0, 0), 0);

        assert_eq!(pos_in_mem(b"xxLYRICS200yy", b"LYRICS200"), 11);
        assert_eq!(pos_in_mem(b"nope", b"TAG"), 0);

        // id3: v2.3, size synchsafe 0x10 -> 10+16=26
        let mut b = vec![0u8; 16];
        b[0..3].copy_from_slice(b"ID3");
        b[3] = 3;
        b[9] = 0x10;
        assert_eq!(mp3_id3_offset(&b), 26);
        // v2.4 con footer (0x10 en byte5) -> +10 extra
        b[3] = 4;
        b[5] = 0x10;
        assert_eq!(mp3_id3_offset(&b), 36);

        // MMT minimo: header(256) + ext(4)+imgsize(0) le + pad/version + meta 7868 + footer
        let mut m = vec![0u8; 256 + 8 + 14 + 4 + 256 + 20 + 7868 + 48 + 8132];
        m[0..10].copy_from_slice(&MM_HEADER);
        // image_size le32 @256+4 = 0
        m[256 + 8..256 + 8 + 14].copy_from_slice(&MM_PAD_VERSION);
        let footer_at = 256 + 8 + 4 + 256 + 20 + 7868;
        m[footer_at..footer_at + MM_FOOTER.len() - 1].copy_from_slice(&MM_FOOTER[..MM_FOOTER.len() - 1]);
        assert_eq!(search_mmt(&m, 0), 256 + 8 + 260 + 20 + 7868 + 48);
        assert_eq!(search_mmt(&[0u8; 64], 0), 0);
    }
}
