//! Puerto Rust de `src/file_mxf.c`, `src/file_myo.c`,
//! `src/file_mysql.c` y `src/file_nd2.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch38-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `mxf`: firma SMPTE de 11B; check exige 02 04 en 0x0d/0x0e y
//!   fija calc=be64(footer_partition) segun la longitud BER en
//!   0x10 (0x81->hdr@0x12, 0x82->@0x13, 0x83->@0x14, 0x84->@0x15,
//!   otro->@0x11; footer a +24 medido). data_check propio
//!   (cadena de cabeceras 060e2b34 con get_mxf_size BER).
//! - `myo`: firma "FC!DEF" en 0x9ce; size=le32@0+1, exige
//!   >=0x9ce+6; guarda header_ignored si el recovery viejo ya es
//!   myo con file_check. Size compartido.
//! - `mysql`: DOS checks en un fichero: myisam simple (firma
//!   fefe0701, ext "MYI", max_filesize=0 en la hint) y frm
//!   (fe 01, version 7..10, 09, byte5==0; ext "frm").
//! - `nd2`: firma larga en 0x10 (0x23B); exige digito en
//!   0x10+0x23 (byte siguiente a la firma).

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
fn be64_at(b: &[u8], off: usize) -> Option<u64> {
    b.get(off..off + 8).map(|s| {
        u64::from_be_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]])
    })
}

/// `file_hint_mxf` (`src/file_mxf.c:38`).
pub const MXF_HEADER: [u8; 11] = [
    0x06, 0x0e, 0x2b, 0x34, 0x02, 0x05, 0x01, 0x01, 0x0d, 0x01, 0x02,
];
pub const HINT_MXF: FormatHint = FormatHint {
    extension: "mxf",
    description: "Material Exchange Format",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &MXF_HEADER,
};
/// Offset de `footer_partition` dentro de `partition_pack_next`
/// (medido con offsetof: 24; el struct mide 80).
pub const MXF_FOOTER_OFF: usize = 24;
/// Cabecera de particion MXF que busca `data_check_mxf`.
pub const MXF_PART_HEADER: [u8; 4] = [0x06, 0x0e, 0x2b, 0x34];

/// Offset del `partition_pack_next` segun la longitud BER en 0x10.
pub fn mxf_hdr_off(buffer: &[u8]) -> usize {
    match buffer.get(0x10).copied().unwrap_or(0) {
        0x81 => 0x12,
        0x82 => 0x13,
        0x83 => 0x14,
        0x84 => 0x15,
        _ => 0x11,
    }
}

/// Aceptacion de `header_check_mxf`: 02/04 en 0x0d/0x0e y
/// calc=be64(footer) en la posicion BER.
pub fn mxf_accept(buffer: &[u8]) -> Option<u64> {
    if buffer.get(0x0d) != Some(&0x02) || buffer.get(0x0e) != Some(&0x04) {
        return None;
    }
    be64_at(buffer, mxf_hdr_off(buffer) + MXF_FOOTER_OFF)
}

/// Transliteracion de `get_mxf_size` (`src/file_mxf.c:80`):
/// tamano total del KLV segun la longitud BER en i+0x10.
pub fn mxf_klv_size(buffer: &[u8], i: usize) -> u64 {
    match buffer.get(i + 0x10).copied().unwrap_or(0) {
        0x81 => 0x14 + u64::from(buffer.get(i + 0x11).copied().unwrap_or(0)),
        0x82 => {
            0x14
                + (u64::from(buffer.get(i + 0x11).copied().unwrap_or(0)) << 8)
                + u64::from(buffer.get(i + 0x12).copied().unwrap_or(0))
        }
        0x83 => {
            0x14
                + (u64::from(buffer.get(i + 0x11).copied().unwrap_or(0)) << 16)
                + (u64::from(buffer.get(i + 0x12).copied().unwrap_or(0)) << 8)
                + u64::from(buffer.get(i + 0x13).copied().unwrap_or(0))
        }
        0x84 => 0x14 + u64::from(le32_at(buffer, i + 0x11).unwrap_or(0)),
        other => 0x14 + u64::from(other),
    }
}

/// `file_hint_myo` (`src/file_myo.c:37`).
pub const HINT_MYO: FormatHint = FormatHint {
    extension: "myo",
    description: "Mind Your Own Business",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0x9ce,
    signature: b"FC!DEF",
};
/// Minimo exigido: size >= 0x9ce+6 (la firma empieza en 0x9ce).
pub const MYO_MIN_SIZE: u64 = 0x9ce + 6;

/// Aceptacion de `header_check_myo`: size=le32@0+1 >= 0x9ce+6.
/// (La guarda de continuidad vive en lib.rs.)
pub fn myo_accept(buffer: &[u8]) -> Option<u64> {
    let size = u64::from(le32_at(buffer, 0)?) + 1;
    if size < MYO_MIN_SIZE {
        return None;
    }
    Some(size)
}

/// `file_hint_mysql` (`src/file_mysql.c:39`); max_filesize=0.
pub const MYSQL_HEADER: [u8; 4] = [0xfe, 0xfe, 0x07, 0x01];
pub const MYSQL_HEADER_DEF: [u8; 2] = [0xfe, 0x01];
pub const HINT_MYSQL: FormatHint = FormatHint {
    extension: "MYI",
    description: "MySQL (myi/frm)",
    max_filesize: 0,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &MYSQL_HEADER,
};

/// Aceptacion de `header_check_mysql` (frm): patron versionado.
pub fn mysql_accept(buffer: &[u8]) -> bool {
    buffer.get(0) == Some(&0xfe)
        && buffer.get(1) == Some(&0x01)
        && matches!(buffer.get(2), Some(0x07..=0x0A))
        && buffer.get(3) == Some(&0x09)
        && buffer.get(5) == Some(&0)
}

/// `file_hint_nd2` (`src/file_nd2.c:38`).
pub const ND2_SIGNATURE: [u8; 0x23] = *b"ND2 FILE SIGNATURE CHUNK NAME01!Ver";
pub const HINT_ND2: FormatHint = FormatHint {
    extension: "nd2",
    description: "NIS-Elements",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0x10,
    signature: &ND2_SIGNATURE,
};
/// Byte tras la firma (0x10+0x23) que debe ser digito ASCII.
pub const ND2_DIGIT_OFF: usize = 0x10 + 0x23;

/// Aceptacion de `header_check_nd2`: digito en 0x33.
pub fn nd2_accept(buffer: &[u8]) -> bool {
    buffer.get(ND2_DIGIT_OFF).is_some_and(|b| b.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put32le(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }
    fn put64be(b: &mut [u8], off: usize, v: u64) {
        b[off..off + 8].copy_from_slice(&v.to_be_bytes());
    }

    #[test]
    fn hints_lote39() {
        assert_eq!(HINT_MXF.extension, "mxf");
        assert_eq!(HINT_MXF.description, "Material Exchange Format");
        assert_eq!(HINT_MXF.signature, &MXF_HEADER);
        assert_eq!(MXF_FOOTER_OFF, 24);
        assert_eq!(HINT_MYO.extension, "myo");
        assert_eq!(HINT_MYO.description, "Mind Your Own Business");
        assert_eq!(HINT_MYO.sig_offset, 0x9ce);
        assert_eq!(HINT_MYO.signature, b"FC!DEF");
        assert_eq!(MYO_MIN_SIZE, 0x9ce + 6);
        assert_eq!(HINT_MYSQL.extension, "MYI");
        assert_eq!(HINT_MYSQL.description, "MySQL (myi/frm)");
        assert_eq!(HINT_MYSQL.max_filesize, 0);
        assert_eq!(HINT_MYSQL.signature, &MYSQL_HEADER);
        assert_eq!(MYSQL_HEADER_DEF, [0xfe, 0x01]);
        assert_eq!(HINT_ND2.extension, "nd2");
        assert_eq!(HINT_ND2.description, "NIS-Elements");
        assert_eq!(HINT_ND2.sig_offset, 0x10);
        assert_eq!(HINT_ND2.signature, &ND2_SIGNATURE);
        assert_eq!(ND2_SIGNATURE.len(), 0x23);
        assert_eq!(ND2_DIGIT_OFF, 0x33);
        for h in [HINT_MXF, HINT_MYO, HINT_ND2] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
        assert_eq!(HINT_MYSQL.recover, 1);
        assert_eq!(HINT_MYSQL.enable_by_default, 1);
    }

    #[test]
    fn aceptaciones_lote39() {
        // mxf: BER 0x81 -> hdr@0x12, footer be64 a +24
        let mut x = vec![0u8; 0x60];
        x[0..11].copy_from_slice(&MXF_HEADER);
        x[0x0d] = 0x02;
        x[0x0e] = 0x04;
        x[0x10] = 0x81;
        put64be(&mut x, 0x12 + MXF_FOOTER_OFF, 12345);
        assert_eq!(mxf_accept(&x), Some(12345));
        x[0x10] = 0x84;
        put64be(&mut x, 0x15 + MXF_FOOTER_OFF, 777);
        assert_eq!(mxf_accept(&x), Some(777));
        x[0x0d] = 0x00;
        assert_eq!(mxf_accept(&x), None);
        // get_mxf_size
        let mut k = vec![0u8; 0x20];
        k[0x10] = 0x81;
        k[0x11] = 0x10;
        assert_eq!(mxf_klv_size(&k, 0), 0x14 + 0x10);
        k[0x10] = 0x05;
        assert_eq!(mxf_klv_size(&k, 0), 0x14 + 5);

        // myo
        let mut m = vec![0u8; 8];
        put32le(&mut m, 0, 0x9ce + 5); // size = +1 = 0x9ce+6
        assert_eq!(myo_accept(&m), Some(0x9ce + 6));
        put32le(&mut m, 0, 0x100);
        assert_eq!(myo_accept(&m), None);

        // mysql frm
        let mut f = [0u8; 6];
        f[0] = 0xfe;
        f[1] = 0x01;
        f[2] = 0x08;
        f[3] = 0x09;
        f[5] = 0;
        assert!(mysql_accept(&f));
        f[2] = 0x0b;
        assert!(!mysql_accept(&f));
        f[2] = 0x08;
        f[5] = 1;
        assert!(!mysql_accept(&f));

        // nd2
        let mut nd = vec![0u8; 0x34];
        nd[ND2_DIGIT_OFF] = b'3';
        assert!(nd2_accept(&nd));
        nd[ND2_DIGIT_OFF] = b'X';
        assert!(!nd2_accept(&nd));
    }
}
