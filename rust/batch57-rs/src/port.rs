//! Puerto Rust de `src/file_snag.c`, `src/file_sp3.c`,
//! `src/file_spf.c` y `src/file_spss.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch56-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `snag`: firma binaria; min=24+512; file_check propio que
//!   delega en `file_check_doc_aux(rec, 24)` (externo de DOC).
//! - `sp3`: DOS firmas v1/v2; check de fecha valida (mktime) y
//!   calc = maximo de 10240 y cada par POS/LEN (offset_end).
//!   Offsets medidos: ano@8, mes@10, dia@11, hora@12, min@13,
//!   seg@14; pares POS/LEN desde 704 con paso de 20B.
//! - `spf`: firma SPFI de 12B; file_check propio (escaneo por
//!   sectores de 512B hasta sector "vacio" con cabecera no-cero).
//! - `spss`: firma textual de 23B; extension de hint "sav"
//!   (no "spss"): fiel al C.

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

/// `file_hint_snag` (`src/file_snag.c:38`).
pub const SNAG_HEADER: [u8; 8] = [0xcb, b'T', b'S', b'C', b'S', b'N', b'A', b'G'];
pub const HINT_SNAG: FormatHint = FormatHint {
    extension: "snag",
    description: "Snagit",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &SNAG_HEADER,
};
/// `min_filesize=24+512` y argumento de `file_check_doc_aux`.
pub const SNAG_MIN: u64 = 24 + 512;
pub const SNAG_DOC_OFF: u32 = 24;

/// `file_hint_sp3` (`src/file_sp3.c:42`).
pub const SP31_HEADER: [u8; 8] = [0x03, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
pub const SP32_HEADER: [u8; 8] = [0x03, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
pub const HINT_SP3: FormatHint = FormatHint {
    extension: "sp3",
    description: "Sisporto SP3/SPM",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &SP31_HEADER,
};
/// `min_filesize=10240` y base del calc (mismo valor).
pub const SP3_MIN: u64 = 10240;
/// Offsets medidos de la fecha en `struct SP3FileInfo`.
pub const SP3_ANO: usize = 8;
pub const SP3_MES: usize = 10;
pub const SP3_DIA: usize = 11;
pub const SP3_HORA: usize = 12;
pub const SP3_MIN_DES: usize = 13;
pub const SP3_SEG: usize = 14;
/// Primer par POS/LEN (TimeBaseDelta) y paso entre pares:
/// cada seccion son 20 bytes (POS, LEN, CRC32, reservado 8).
/// Medido con el header real (`file_sp3.h`): POS@700.
pub const SP3_PAIR0: usize = 700;
pub const SP3_PAIR_STEP: usize = 20;
/// Numero de pares POS/LEN en `get_size_from_sp3` (30).
pub const SP3_PAIRS: usize = 30;

/// `file_offset_end` del C: 0 si ambos son 0, si no off+len-1.
pub fn sp3_offset_end(offset: u32, len: u32) -> u64 {
    if offset == 0 && len == 0 {
        0
    } else {
        u64::from(offset) + u64::from(len) - 1
    }
}

/// Fecha valida de `get_time_from_sp3` (sin el mktime: la
/// conversion a epoch vive en lib.rs vía libc mktime).
/// Devuelve true si ano/mes/dia estan en rango.
pub fn sp3_date_valid(buffer: &[u8]) -> bool {
    let Some(ano) = le16_at(buffer, SP3_ANO) else {
        return false;
    };
    let mes = buffer.get(SP3_MES).copied().unwrap_or(0);
    let dia = buffer.get(SP3_DIA).copied().unwrap_or(0);
    ano > 1960 && ano < 2100 && (1..=12).contains(&mes) && (1..=31).contains(&dia)
}

/// `get_size_from_sp3` transliterado: maximo(10240, cada fin).
pub fn sp3_calc(buffer: &[u8]) -> u64 {
    let mut size: u64 = SP3_MIN;
    for k in 0..SP3_PAIRS {
        let base = SP3_PAIR0 + k * SP3_PAIR_STEP;
        let pos = le32_at(buffer, base).unwrap_or(0);
        let len = le32_at(buffer, base + 4).unwrap_or(0);
        let end = sp3_offset_end(pos, len);
        if end > size {
            size = end;
        }
    }
    size
}

/// `file_hint_spf` (`src/file_spf.c:39`).
pub const SPF_HEADER: [u8; 12] = [
    b'S', b'P', b'F', b'I', 0x00, 0x02, 0x00, 0x00, b'A', 0x00, 0x00, 0x00,
];
pub const HINT_SPF: FormatHint = FormatHint {
    extension: "spf",
    description: "ShadowProtect",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &SPF_HEADER,
};

/// `file_hint_spss` (`src/file_spss.c:37`); extension "sav".
pub const HINT_SPSS: FormatHint = FormatHint {
    extension: "sav",
    description: "SPSS (Statistical Package for the Social Sciences) saved data",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"$FL2@(#) SPSS DATA FILE",
};

#[cfg(test)]
mod tests {
    use super::*;

    fn put16le(b: &mut [u8], off: usize, v: u16) {
        b[off..off + 2].copy_from_slice(&v.to_le_bytes());
    }
    fn put32le(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }

    #[test]
    fn hints_lote57() {
        assert_eq!(HINT_SNAG.extension, "snag");
        assert_eq!(HINT_SNAG.description, "Snagit");
        assert_eq!(HINT_SNAG.signature, &SNAG_HEADER);
        assert_eq!(SNAG_MIN, 24 + 512);
        assert_eq!(SNAG_DOC_OFF, 24);
        assert_eq!(HINT_SP3.extension, "sp3");
        assert_eq!(HINT_SP3.description, "Sisporto SP3/SPM");
        assert_eq!(HINT_SP3.signature, &SP31_HEADER);
        assert_eq!(SP32_HEADER[1], 0x02);
        assert_eq!(SP3_MIN, 10240);
        assert_eq!(SP3_ANO, 8);
        assert_eq!(SP3_PAIR0, 700);
        assert_eq!(SP3_PAIR_STEP, 20);
        assert_eq!(SP3_PAIRS, 30);
        assert_eq!(HINT_SPF.extension, "spf");
        assert_eq!(HINT_SPF.description, "ShadowProtect");
        assert_eq!(HINT_SPF.signature, &SPF_HEADER);
        assert_eq!(SPF_HEADER.len(), 12);
        assert_eq!(HINT_SPSS.extension, "sav");
        assert_eq!(HINT_SPSS.description, "SPSS (Statistical Package for the Social Sciences) saved data");
        assert_eq!(HINT_SPSS.signature.len(), 23);
        for h in [HINT_SNAG, HINT_SP3, HINT_SPF, HINT_SPSS] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    #[test]
    fn aceptaciones_lote57() {
        assert_eq!(sp3_offset_end(0, 0), 0);
        assert_eq!(sp3_offset_end(100, 50), 149);

        // sp3: fecha valida y calc con un par presente
        let mut s = vec![0u8; 1400];
        s[0] = 0x03;
        s[1] = 0x01;
        put16le(&mut s, SP3_ANO, 2024);
        s[SP3_MES] = 6;
        s[SP3_DIA] = 15;
        s[SP3_HORA] = 10;
        s[SP3_MIN_DES] = 30;
        s[SP3_SEG] = 0;
        assert!(sp3_date_valid(&s));
        put32le(&mut s, SP3_PAIR0, 20000);
        put32le(&mut s, SP3_PAIR0 + 4, 100);
        assert_eq!(sp3_calc(&s), 20099);
        put16le(&mut s, SP3_ANO, 1950);
        assert!(!sp3_date_valid(&s));
        // sin pares: suelo 10240
        assert_eq!(sp3_calc(&vec![0u8; 1400]), SP3_MIN);
    }
}
