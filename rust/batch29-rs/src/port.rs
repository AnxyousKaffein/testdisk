//! Puerto Rust de `src/file_ico.c`, `src/file_idx.c`,
//! `src/file_ifo.c` y `src/file_imb.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch28-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `ico`: NUEVE firmas (count 1..9); check valida cada entrada
//!   del directorio (reserved 0/255, planes<=1, cuadrado, bpp en
//!   lista, offset tras el directorio) y calcula el tamano maximo.
//! - `idx`: firma RT60; check exige RT60@0x18 y no-continuacion
//!   (data_check propio); data_check avanza de 0x30 en 0x30.
//! - `ifo`: firmas VMG/VTS; calc=(be32(ls_IFO@28)+1)*2048 + Size.
//! - `imb`: firma Incredimail en offset 1; min=16, sin chequeo.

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
fn be32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4)
        .map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}

/// `file_hint_ico` (`src/file_ico.c:39`).
pub const HINT_ICO: FormatHint = FormatHint {
    extension: "ico",
    description: "Windows Icon",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &[0x00, 0x00, 0x01, 0x00, 0x01, 0x00],
};
/// Las nueve firmas ICO (count 1..9) (`src/file_ico.c:48`).
pub const ICO_SIGS: [[u8; 6]; 9] = [
    [0x00, 0x00, 0x01, 0x00, 0x01, 0x00],
    [0x00, 0x00, 0x01, 0x00, 0x02, 0x00],
    [0x00, 0x00, 0x01, 0x00, 0x03, 0x00],
    [0x00, 0x00, 0x01, 0x00, 0x04, 0x00],
    [0x00, 0x00, 0x01, 0x00, 0x05, 0x00],
    [0x00, 0x00, 0x01, 0x00, 0x06, 0x00],
    [0x00, 0x00, 0x01, 0x00, 0x07, 0x00],
    [0x00, 0x00, 0x01, 0x00, 0x08, 0x00],
    [0x00, 0x00, 0x01, 0x00, 0x09, 0x00],
];
/// `sizeof(struct ico_directory)` packed = 16; header = 6.
pub const ICO_DIR_SIZE: usize = 16;
pub const ICO_HDR_SIZE: u64 = 6;

/// Aceptacion de `header_check_ico`: devuelve el calc (max de
/// offset+size de cada entrada) o `None` si rechaza. Replica el
/// bucle del C incluido el corte por buffer_size.
pub fn ico_accept(buffer: &[u8]) -> Option<u64> {
    if le16_at(buffer, 0) != Some(0) || le16_at(buffer, 2) != Some(1) {
        return None;
    }
    let count = le16_at(buffer, 4)?;
    if count == 0 {
        return None;
    }
    let mut fs: u64 = 0;
    let mut i: u32 = 0;
    while i < u32::from(count) {
        let base = 6 + (i as usize) * ICO_DIR_SIZE;
        // (ico_dir+1) <= buffer+buffer_size
        if base + ICO_DIR_SIZE > buffer.len() {
            break;
        }
        let reserved = buffer[base + 3];
        if reserved != 0 && reserved != 255 {
            return None;
        }
        let planes = le16_at(buffer, base + 4)?;
        if planes > 1 {
            return None;
        }
        let width = buffer[base];
        let height = buffer[base + 1];
        if width != height {
            return None;
        }
        if !matches!(width, 16 | 24 | 32 | 48 | 64 | 128 | 0) {
            return None;
        }
        let bpp = le16_at(buffer, base + 6)?;
        if !matches!(bpp, 0 | 1 | 4 | 8 | 16 | 24 | 32) {
            return None;
        }
        let bsize = le32_at(buffer, base + 8)?;
        if bsize == 0 {
            return None;
        }
        let boff = le32_at(buffer, base + 12)?;
        if u64::from(boff) < ICO_HDR_SIZE + u64::from(count) * ICO_DIR_SIZE as u64 {
            return None;
        }
        let end = u64::from(bsize) + u64::from(boff);
        if fs < end {
            fs = end;
        }
        i += 1;
    }
    Some(fs)
}

/// `file_hint_idx` (`src/file_idx.c:37`).
pub const HINT_IDX: FormatHint = FormatHint {
    extension: "idx",
    description: "RT60",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"RT60",
};
/// Paso del bucle de `data_check_idx` (0x30).
pub const IDX_STEP: u64 = 0x30;

/// Aceptacion (parte pura) de `header_check_idx`: RT60@0x18.
pub fn idx_accept(buffer: &[u8]) -> bool {
    buffer.get(0x18..0x18 + 4) == Some(b"RT60")
}

/// `file_hint_ifo` (`src/file_ifo.c:38`).
pub const HINT_IFO: FormatHint = FormatHint {
    extension: "ifo",
    description: "DVD Video manager or title set",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"VIDEO_TS", // placeholder; firmas reales abajo
};
/// Firmas VMG/VTS (`src/file_ifo.c:76`).
pub const IFO_SIG_VMG: &[u8; 12] = b"DVDVIDEO-VMG";
pub const IFO_SIG_VTS: &[u8; 12] = b"DVDVIDEO-VTS";
/// `sizeof(struct ifo_hdr)` packed = 12+16+4 = 32; ls_IFO@28.
pub const IFO_LS_OFF: usize = 28;

/// Calc de `header_check_ifo`: `(be32(ls_IFO)+1)*2048`.
pub fn ifo_calculated(buffer: &[u8]) -> Option<u64> {
    be32_at(buffer, IFO_LS_OFF).map(|v| (u64::from(v) + 1) * 2048)
}

/// `file_hint_imb` (`src/file_imb.c:37`).
pub const IMB_HEADER: [u8; 15] = [
    0x00, 0x00, 0x00, b'I', b'n', b'c', b'r', b'e', b'd', b'i', b'm', b'a', b'i', b'l', b' ',
];
pub const HINT_IMB: FormatHint = FormatHint {
    extension: "imb",
    description: "Incredimail",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 1,
    signature: &IMB_HEADER,
};
/// `min_filesize=16` de `header_check_imb`.
pub const IMB_MIN: u64 = 16;

#[cfg(test)]
mod tests {
    use super::*;

    fn put32le(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }
    fn put16le(b: &mut [u8], off: usize, v: u16) {
        b[off..off + 2].copy_from_slice(&v.to_le_bytes());
    }
    fn put32be(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_be_bytes());
    }

    fn ico_buf(count: u16, entries: &[(u8, u16, u32, u32)]) -> Vec<u8> {
        // (width, bpp, size, offset) por entrada; height=width
        let mut b = vec![0u8; 6 + 16 * entries.len()];
        put16le(&mut b, 2, 1);
        put16le(&mut b, 4, count);
        for (i, &(w, bpp, size, off)) in entries.iter().enumerate() {
            let base = 6 + i * 16;
            b[base] = w;
            b[base + 1] = w;
            put16le(&mut b, base + 6, bpp);
            put32le(&mut b, base + 8, size);
            put32le(&mut b, base + 12, off);
        }
        b
    }

    #[test]
    fn hints_lote29() {
        assert_eq!(HINT_ICO.extension, "ico");
        assert_eq!(HINT_ICO.description, "Windows Icon");
        assert_eq!(ICO_SIGS.len(), 9);
        assert_eq!(ICO_SIGS[0], [0, 0, 1, 0, 1, 0]);
        assert_eq!(ICO_SIGS[8], [0, 0, 1, 0, 9, 0]);
        assert_eq!(ICO_DIR_SIZE, 16);
        assert_eq!(HINT_IDX.extension, "idx");
        assert_eq!(HINT_IDX.description, "RT60");
        assert_eq!(HINT_IDX.signature, b"RT60");
        assert_eq!(IDX_STEP, 0x30);
        assert_eq!(HINT_IFO.extension, "ifo");
        assert_eq!(HINT_IFO.description, "DVD Video manager or title set");
        assert_eq!(IFO_SIG_VMG, b"DVDVIDEO-VMG");
        assert_eq!(IFO_SIG_VTS, b"DVDVIDEO-VTS");
        assert_eq!(IFO_LS_OFF, 28);
        assert_eq!(HINT_IMB.extension, "imb");
        assert_eq!(HINT_IMB.description, "Incredimail");
        assert_eq!(HINT_IMB.sig_offset, 1);
        assert_eq!(HINT_IMB.signature, &IMB_HEADER);
        assert_eq!(HINT_IMB.signature.len(), 15);
        assert_eq!(IMB_MIN, 16);
        for h in [HINT_ICO, HINT_IDX, HINT_IFO, HINT_IMB] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    #[test]
    fn aceptaciones_lote29() {
        // ico: 1 entrada valida 32x32 bpp32 size100 off22 -> calc 122
        let b = ico_buf(1, &[(32, 32, 100, 22)]);
        assert_eq!(ico_accept(&b), Some(122));
        // 2 entradas: max(offset+size)
        let b = ico_buf(2, &[(16, 8, 50, 38), (48, 24, 200, 88)]);
        assert_eq!(ico_accept(&b), Some(288));
        // ancho invalido
        let b = ico_buf(1, &[(40, 32, 100, 22)]);
        assert_eq!(ico_accept(&b), None);
        // bpp invalido
        let b = ico_buf(1, &[(32, 15, 100, 22)]);
        assert_eq!(ico_accept(&b), None);
        // size cero
        let b = ico_buf(1, &[(32, 32, 0, 22)]);
        assert_eq!(ico_accept(&b), None);
        // offset dentro del directorio
        let b = ico_buf(1, &[(32, 32, 100, 10)]);
        assert_eq!(ico_accept(&b), None);
        // count cero
        let mut b = ico_buf(0, &[]);
        assert_eq!(ico_accept(&b), None);
        b[2] = 2; // type != 1
        assert_eq!(ico_accept(&ico_buf(1, &[(32, 32, 100, 22)])), Some(122));
        let mut t = ico_buf(1, &[(32, 32, 100, 22)]);
        t[2] = 2;
        assert_eq!(ico_accept(&t), None);

        // idx
        let mut x = vec![0u8; 0x1c];
        x[0x18..0x1c].copy_from_slice(b"RT60");
        assert!(idx_accept(&x));
        x[0x18] = b'X';
        assert!(!idx_accept(&x));

        // ifo
        let mut f = vec![0u8; 32];
        f[0..12].copy_from_slice(IFO_SIG_VMG);
        put32be(&mut f, IFO_LS_OFF, 9);
        assert_eq!(ifo_calculated(&f), Some(10 * 2048));
        put32be(&mut f, IFO_LS_OFF, 0);
        assert_eq!(ifo_calculated(&f), Some(2048));
    }
}
