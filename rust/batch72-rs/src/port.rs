//! Puerto Rust de `src/file_psd.c` y `src/file_psb.c`: safe
//! Rust; `lib.rs` exporta bajo los nombres C las hints y los
//! `header_check_*` / `register_header_check_*` equivalentes para
//! verificacion contra el C enlazado (mismo patron que
//! `batch71-rs`).
//!
//! Quirks por formato (fieles al C):
//! - Ambos: cabecera 26B (channels@12 be16, height@14 be32,
//!   width@18 be32, depth@22 be16); canales 1..=56, depth en
//!   {1,8,16,32}; PSD max 30000, PSB max 300000; min=70.
//! - Si blocksize>=16: calc=0x1a y cadena de data_checks
//!   (color_mode -> image_resources -> layer_info ->
//!   image_data) con longitudes be (PSD be32; PSB layer be64).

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

fn be16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2).map(|s| u16::from_be_bytes([s[0], s[1]]))
}
fn be32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4).map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}
fn be64_at(b: &[u8], off: usize) -> Option<u64> {
    b.get(off..off + 8)
        .map(|s| u64::from_le_bytes([s[7], s[6], s[5], s[4], s[3], s[2], s[1], s[0]]))
}

/// `file_hint_psd` (`src/file_psd.c:44`).
pub const PSD_HEADER: [u8; 6] = [b'8', b'B', b'P', b'S', 0x00, 0x01];
pub const HINT_PSD: FormatHint = FormatHint {
    extension: "psd",
    description: "Adobe Photoshop Image",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &PSD_HEADER,
};

/// `file_hint_psb` (`src/file_psb.c:44`).
pub const PSB_HEADER: [u8; 6] = [b'8', b'B', b'P', b'S', 0x00, 0x02];
pub const HINT_PSB: FormatHint = FormatHint {
    extension: "psb",
    description: "Adobe Photoshop Image",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &PSB_HEADER,
};
/// `sizeof(struct psd_file_header)`=26 (packed): channels@12
/// be16, height@14 be32, width@18 be32, depth@22 be16.
pub const PSD_HEADER_SIZE: usize = 26;
pub const PSD_CHANNELS_OFF: usize = 12;
pub const PSD_HEIGHT_OFF: usize = 14;
pub const PSD_WIDTH_OFF: usize = 18;
pub const PSD_DEPTH_OFF: usize = 22;
/// `min_filesize=70` y `calculated_file_size=0x1a` iniciales.
pub const PSD_MIN: u64 = 70;
pub const PSD_INIT_CALC: u64 = 0x1a;

/// Aceptacion de cabecera: canales/dimensiones/profundidad.
pub fn ps_header_ok(buffer: &[u8], max_dim: u32) -> bool {
    if buffer.len() < PSD_HEADER_SIZE {
        return false;
    }
    let channels = u32::from(be16_at(buffer, PSD_CHANNELS_OFF).unwrap_or(0));
    let depth = u32::from(be16_at(buffer, PSD_DEPTH_OFF).unwrap_or(0));
    let height = be32_at(buffer, PSD_HEIGHT_OFF).unwrap_or(0);
    let width = be32_at(buffer, PSD_WIDTH_OFF).unwrap_or(0);
    !(channels == 0
        || channels > 56
        || height == 0
        || height > max_dim
        || width == 0
        || width > max_dim
        || !matches!(depth, 1 | 8 | 16 | 32))
}

/// Paso de salto en la cadena: si calc cubre la posicion en el
/// buffer actual, lee la longitud be32/be64 en calc y la suma
/// (+4/+8); si no, None (CONTINUE sin tocar).
pub fn ps_skip_len(buffer: &[u8], calc: u64, file_size: u64, half: u64, is64: bool) -> Option<u64> {
    if calc + half < file_size {
        return None;
    }
    let need = if is64 { 8 } else { 4 };
    if !(calc + need < file_size + half) {
        return None;
    }
    let i = (calc + half - file_size) as usize;
    if is64 {
        be64_at(buffer, i)
    } else {
        be32_at(buffer, i).map(u64::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put16be(b: &mut [u8], off: usize, v: u16) {
        b[off..off + 2].copy_from_slice(&v.to_be_bytes());
    }
    fn put32be(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_be_bytes());
    }
    fn put64be(b: &mut [u8], off: usize, v: u64) {
        b[off..off + 8].copy_from_slice(&v.to_be_bytes());
    }

    fn hdr(ch: u16, h: u32, w: u32, d: u16) -> Vec<u8> {
        let mut b = vec![0u8; 26];
        b[0..4].copy_from_slice(b"8BPS");
        put16be(&mut b, PSD_CHANNELS_OFF, ch);
        put32be(&mut b, PSD_HEIGHT_OFF, h);
        put32be(&mut b, PSD_WIDTH_OFF, w);
        put16be(&mut b, PSD_DEPTH_OFF, d);
        b
    }

    #[test]
    fn hints_lote72() {
        assert_eq!(HINT_PSD.extension, "psd");
        assert_eq!(HINT_PSD.description, "Adobe Photoshop Image");
        assert_eq!(HINT_PSD.signature, &PSD_HEADER);
        assert_eq!(HINT_PSB.extension, "psb");
        assert_eq!(HINT_PSB.description, "Adobe Photoshop Image");
        assert_eq!(HINT_PSB.signature, &PSB_HEADER);
        assert_eq!(PSD_HEADER_SIZE, 26);
        assert_eq!(PSD_CHANNELS_OFF, 12);
        assert_eq!(PSD_HEIGHT_OFF, 14);
        assert_eq!(PSD_WIDTH_OFF, 18);
        assert_eq!(PSD_DEPTH_OFF, 22);
        assert_eq!(PSD_MIN, 70);
        assert_eq!(PSD_INIT_CALC, 0x1a);
        for h in [HINT_PSD, HINT_PSB] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    #[test]
    fn aceptaciones_lote72() {
        assert!(ps_header_ok(&hdr(3, 100, 200, 8), 30000));
        assert!(ps_header_ok(&hdr(1, 30000, 30000, 1), 30000));
        assert!(!ps_header_ok(&hdr(57, 100, 200, 8), 30000));
        assert!(!ps_header_ok(&hdr(0, 100, 200, 8), 30000));
        assert!(!ps_header_ok(&hdr(3, 30001, 200, 8), 30000));
        assert!(ps_header_ok(&hdr(3, 30001, 200, 8), 300000));
        assert!(!ps_header_ok(&hdr(3, 400000, 200, 8), 300000));
        assert!(!ps_header_ok(&hdr(3, 100, 200, 7), 30000));

        // skip: calc=26, file_size=1000, half=512 -> i=26+512-1000 <0 no
        // calc=600, file_size=1000, half=512 -> i=112
        let mut b = vec![0u8; 512];
        put32be(&mut b, 112, 100);
        assert_eq!(ps_skip_len(&b, 600, 1000, 512, false), Some(100));
        put64be(&mut b, 112, 70000);
        assert_eq!(ps_skip_len(&b, 600, 1000, 512, true), Some(70000));
        // aun no toca: calc+half < file_size
        assert_eq!(ps_skip_len(&b, 400, 1000, 512, false), None);
        // borde: calc+4 == file_size+half -> no salta
        assert_eq!(ps_skip_len(&b, 1008, 1000, 512, true), None);
    }
}
