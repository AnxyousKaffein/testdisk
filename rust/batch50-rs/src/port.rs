//! Puerto Rust de `src/file_qbb.c`, `src/file_qxd.c`,
//! `src/file_ra.c` y `src/file_r3d.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch49-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `qbb`: TRES checks (qbb/qbw/qbw2) con extensiones qbb/qbmb/
//!   qbw; qbb escanea registros 0x8645 hasta el tipo 2 y suma
//!   data_size+i; qbw usa tamano le32@0x34 en KiB. rename propio.
//! - `qxd`: DOS checks (qxd/qxp); min 4/8. Firmas XPR3 e
//!   IIXPR3/MMXPR3 en offset 2.
//! - `ra`: bifurca V3 (calc=8+be16hdr+be32data) / V4 (" .ra4",
//!   calc=40+...). Offsets medidos: data3@18, hdr3@6; data4@12,
//!   hdr4@18.
//! - `r3d`: DOS checks (v1 con data_check+rename, v2 simple);
//!   data_check propio (cadena de atomos 'R', 'REO' = fin con
//!   data_check=NULL); rename propio desde 0x43.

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

fn le16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2).map(|s| u16::from_le_bytes([s[0], s[1]]))
}
fn le32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}
fn be16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2).map(|s| u16::from_be_bytes([s[0], s[1]]))
}
fn be32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4).map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}

/// `file_hint_qbb` (`src/file_qbb.c:41`).
pub const HINT_QBB: FormatHint = FormatHint {
    extension: "qbb",
    description: "Quickbooks (qbb/qbw)",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"\x45\x86\x00\x00\x06\x00\x02\x00",
};
/// `sizeof(struct qbb_header)`=8, `qbb_header02`=30 (medidos);
/// size@14 y title_len@28 en header02; unk1@6 en header.
pub const QBB_HDR_SIZE: usize = 8;
pub const QBB_HDR02_SIZE: usize = 30;
pub const QBB2_SIZE_OFF: usize = 14;
pub const QBB2_TITLE_OFF: usize = 28;
pub const QBB_UNK1_OFF: usize = 6;
/// Magic de registro (le16 0x8645) y tipo 2 con tamano.
pub const QBB_MAGIC: u16 = 0x8645;
pub const QBB_TYPE2: u16 = 2;

/// Aceptacion de `header_check_qbb`: escaneo de registros como
/// el C; devuelve (calc, extension) o None si data_size==0.
pub fn qbb_accept(buffer: &[u8]) -> Option<(u64, &'static str)> {
    if buffer.get(0x0e) != Some(&0x45) || buffer.get(0x0f) != Some(&0x86) {
        return None;
    }
    let mut data_size: u64 = 0;
    let mut i: usize = 0;
    while i + QBB_HDR02_SIZE < buffer.len() {
        let Some(hdr) = buffer.get(i..i + QBB_HDR02_SIZE) else {
            break;
        };
        if le16_at(hdr, 0) != Some(QBB_MAGIC) {
            break;
        }
        let data_len = u64::from(le16_at(hdr, 4).unwrap_or(0));
        if le16_at(hdr, 2) == Some(QBB_TYPE2) {
            data_size = u64::from(le32_at(hdr, QBB2_SIZE_OFF).unwrap_or(0));
        }
        i += QBB_HDR_SIZE + data_len as usize;
    }
    if data_size == 0 {
        return None;
    }
    let ext = if le16_at(buffer, QBB_UNK1_OFF) == Some(1) {
        "qbmb"
    } else {
        "qbb"
    };
    Some((data_size + i as u64, ext))
}

/// Aceptacion de `header_check_qbw`: "MAUI" en 0x60..0x64;
/// calc = (le32@0x34 + 1) * 1024.
pub fn qbw_accept(buffer: &[u8]) -> Option<u64> {
    if buffer.get(0x60..0x64) != Some(b"MAUI") {
        return None;
    }
    let n = u64::from(le32_at(buffer, 0x34)?);
    Some((n + 1) * 1024)
}

/// Aceptacion de `header_check_qbw2`: "Sybase" en 0x87A.
pub fn qbw2_accept(buffer: &[u8]) -> bool {
    buffer.get(0x87a..0x87a + 6) == Some(b"Sybase")
}

/// `file_hint_qxd` (`src/file_qxd.c:37`).
pub const HINT_QXD: FormatHint = FormatHint {
    extension: "qxd",
    description: "QuarkXpress Document",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"XPR3",
};
pub const QXP_HEADER_BE: [u8; 6] = [b'I', b'I', b'X', b'P', b'R', b'3'];
pub const QXP_HEADER_LE: [u8; 6] = [b'M', b'M', b'X', b'P', b'R', b'3'];
/// `min_filesize` de qxd (4) y qxp (8).
pub const QXD_MIN: u64 = 4;
pub const QXP_MIN: u64 = 8;

/// `file_hint_ra` (`src/file_ra.c:38`).
pub const RA_HEADER: [u8; 4] = [b'.', b'r', b'a', 0xfd];
pub const HINT_RA: FormatHint = FormatHint {
    extension: "ra",
    description: "Real Audio",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &RA_HEADER,
};
/// Offsets medidos: ra3 header_size@6, data_size@18 (23B);
/// ra4 data_size@12, header_size@18 (68B).
pub const RA3_HDR_OFF: usize = 6;
pub const RA3_DATA_OFF: usize = 18;
pub const RA4_DATA_OFF: usize = 12;
pub const RA4_HDR_OFF: usize = 18;

/// Aceptacion de `header_check_ra`: V3 (00 03) o V4 (00 04 +
/// ".ra4"); devuelve el calc segun la rama.
pub fn ra_accept(buffer: &[u8]) -> Option<u64> {
    if buffer.get(4) == Some(&0x00) && buffer.get(5) == Some(&0x03) {
        let h = u64::from(be16_at(buffer, RA3_HDR_OFF)?);
        let d = u64::from(be32_at(buffer, RA3_DATA_OFF)?);
        return Some(8 + h + d);
    }
    if buffer.get(4) == Some(&0x00)
        && buffer.get(5) == Some(&0x04)
        && buffer.get(8..12) == Some(b".ra4")
    {
        let h = u64::from(be16_at(buffer, RA4_HDR_OFF)?);
        let d = u64::from(be32_at(buffer, RA4_DATA_OFF)?);
        return Some(40 + h + d);
    }
    None
}

/// `file_hint_r3d` (`src/file_r3d.c:40`).
pub const R3D_HEADER1: [u8; 4] = [b'R', b'E', b'D', b'1'];
pub const R3D_HEADER2: [u8; 4] = [b'R', b'E', b'D', b'2'];
pub const HINT_R3D: FormatHint = FormatHint {
    extension: "r3d",
    description: "RED r3d camera",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 4,
    signature: &R3D_HEADER1,
};
/// `sizeof(struct atom_struct)` = 8 (size be32 + type).
pub const R3D_ATOM_SIZE: usize = 8;
/// Offset del nombre en `file_rename_r3d` (0x43).
pub const R3D_NAME_OFF: usize = 0x43;

/// Aceptacion de `header_check_r3d` (v1): "R1" en 0xa y
/// tamano de atomo be32@0 >= 8.
pub fn r3d_v1_accept(buffer: &[u8]) -> bool {
    be32_at(buffer, 0).is_some_and(|s| s >= 8)
        && buffer.get(0xa) == Some(&b'R')
        && buffer.get(0xb) == Some(&b'1')
}

/// Aceptacion de `header_check_r3d_v2`: "R2" en 0xa.
pub fn r3d_v2_accept(buffer: &[u8]) -> bool {
    buffer.get(0xa) == Some(&b'R') && buffer.get(0xb) == Some(&b'2')
}

/// Un paso de `data_check_r3d` en `buffer[i..]`: devuelve
/// (tamano del atomo, es_fin_REO) o None si DC_STOP.
pub fn r3d_atom_step(buffer: &[u8], i: usize) -> Option<(u64, bool)> {
    let ty = buffer.get(i + 4..i + 8)?;
    let size = u64::from(be32_at(buffer, i)?);
    if size < 8 {
        return None;
    }
    if ty.starts_with(b"REO") {
        return Some((size, true));
    }
    if ty[0] != b'R' {
        return None;
    }
    Some((size, false))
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
    fn put32be(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_be_bytes());
    }
    fn put16be(b: &mut [u8], off: usize, v: u16) {
        b[off..off + 2].copy_from_slice(&v.to_be_bytes());
    }

    #[test]
    fn hints_lote50() {
        assert_eq!(HINT_QBB.extension, "qbb");
        assert_eq!(HINT_QBB.description, "Quickbooks (qbb/qbw)");
        assert_eq!(HINT_QBB.signature.len(), 8);
        assert_eq!(QBB_HDR_SIZE, 8);
        assert_eq!(QBB_HDR02_SIZE, 30);
        assert_eq!(QBB2_SIZE_OFF, 14);
        assert_eq!(QBB2_TITLE_OFF, 28);
        assert_eq!(HINT_QXD.extension, "qxd");
        assert_eq!(HINT_QXD.description, "QuarkXpress Document");
        assert_eq!(HINT_QXD.signature, b"XPR3");
        assert_eq!(QXP_HEADER_BE, *b"IIXPR3");
        assert_eq!(QXD_MIN, 4);
        assert_eq!(QXP_MIN, 8);
        assert_eq!(HINT_RA.extension, "ra");
        assert_eq!(HINT_RA.description, "Real Audio");
        assert_eq!(HINT_RA.signature, &RA_HEADER);
        assert_eq!(RA3_DATA_OFF, 18);
        assert_eq!(RA4_HDR_OFF, 18);
        assert_eq!(HINT_R3D.extension, "r3d");
        assert_eq!(HINT_R3D.description, "RED r3d camera");
        assert_eq!(HINT_R3D.sig_offset, 4);
        assert_eq!(HINT_R3D.signature, &R3D_HEADER1);
        assert_eq!(R3D_HEADER2, *b"RED2");
        assert_eq!(R3D_ATOM_SIZE, 8);
        assert_eq!(R3D_NAME_OFF, 0x43);
        for h in [HINT_QBB, HINT_QXD, HINT_RA, HINT_R3D] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    fn qbb_record(buf: &mut [u8], at: usize, typ: u16, data_len: u16, size: u32) {
        put16le(buf, at, QBB_MAGIC);
        put16le(buf, at + 2, typ);
        put16le(buf, at + 4, data_len);
        put32le(buf, at + QBB2_SIZE_OFF, size);
        // primer registro: firma 45 86 en 0x0e/0x0f (plantilla C)
        if at == 0 {
            buf[0x0e] = 0x45;
            buf[0x0f] = 0x86;
        }
    }

    #[test]
    fn aceptaciones_lote50() {
        // qbb: dos registros (tipo 0 len 10, tipo 2 size 5000)
        let mut q = vec![0u8; 0x60];
        q[0x0e] = 0x45;
        q[0x0f] = 0x86;
        qbb_record(&mut q, 0, 0, 10, 0);
        qbb_record(&mut q, 18, 2, 4, 5000);
        // i tras el bucle: 18 -> 18+8+4=30 (siguiente magic!=0x8645 en 30: para)
        assert_eq!(qbb_accept(&q), Some((5000 + 30, "qbb")));
        q[QBB_UNK1_OFF] = 1;
        q[QBB_UNK1_OFF + 1] = 0;
        assert_eq!(qbb_accept(&q), Some((5000 + 30, "qbmb")));
        // sin tipo 2 -> data_size 0 -> None
        let mut q2 = vec![0u8; 0x60];
        q2[0x0e] = 0x45;
        q2[0x0f] = 0x86;
        qbb_record(&mut q2, 0, 0, 10, 0);
        assert_eq!(qbb_accept(&q2), None);

        // qbw: MAUI en 0x60, n@0x34
        let mut w = vec![0u8; 0x64];
        w[0x60..0x64].copy_from_slice(b"MAUI");
        put32le(&mut w, 0x34, 9);
        assert_eq!(qbw_accept(&w), Some(10 * 1024));
        w[0x60] = b'X';
        assert_eq!(qbw_accept(&w), None);
        // qbw2
        let mut s = vec![0u8; 0x880];
        s[0x87a..0x87a + 6].copy_from_slice(b"Sybase");
        assert!(qbw2_accept(&s));

        // ra V3: 8 + hdr(100) + data(1000)
        let mut r3 = vec![0u8; 23];
        r3[0..4].copy_from_slice(&RA_HEADER);
        r3[4] = 0;
        r3[5] = 3;
        put16be(&mut r3, RA3_HDR_OFF, 100);
        put32be(&mut r3, RA3_DATA_OFF, 1000);
        assert_eq!(ra_accept(&r3), Some(8 + 100 + 1000));
        // ra V4
        let mut r4 = vec![0u8; 68];
        r4[0..4].copy_from_slice(&RA_HEADER);
        r4[4] = 0;
        r4[5] = 4;
        r4[8..12].copy_from_slice(b".ra4");
        put32be(&mut r4, RA4_DATA_OFF, 2000);
        put16be(&mut r4, RA4_HDR_OFF, 50);
        assert_eq!(ra_accept(&r4), Some(40 + 50 + 2000));
        assert_eq!(ra_accept(&[0u8; 68]), None);

        // r3d
        let mut a = vec![0u8; 12];
        put32be(&mut a, 0, 100);
        a[0xa] = b'R';
        a[0xb] = b'1';
        assert!(r3d_v1_accept(&a));
        assert!(!r3d_v2_accept(&a));
        a[0xb] = b'2';
        assert!(r3d_v2_accept(&a));
        put32be(&mut a, 0, 4);
        assert!(!r3d_v1_accept(&a));
        // atomos
        let mut at = vec![0u8; 8];
        put32be(&mut at, 0, 16);
        at[4..8].copy_from_slice(b"REDV");
        assert_eq!(r3d_atom_step(&at, 0), Some((16, false)));
        at[4..8].copy_from_slice(b"REOB");
        assert_eq!(r3d_atom_step(&at, 0), Some((16, true)));
        at[4] = b'X';
        assert_eq!(r3d_atom_step(&at, 0), None);
    }
}
