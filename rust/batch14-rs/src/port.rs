//! Puerto Rust de `src/file_dump.c`, `src/file_dv.c`,
//! `src/file_dvi.c` y `src/file_dvr.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch13-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `dump`: firmas del magic en 0x18 (old/new fs); check exige
//!   `c_type==TS_TAPE(1)` (le32@0) y fija `time=le32(c_old_date@4)`.
//!   `max_filesize=(1<<33)-1` literal. extension "dump" (salvo
//!   DJGPP="dmp", no aplica aqui).
//! - `dv`: firma de 3B; check exige el patron DV completo en 8
//!   bytes + guarda de continuacion (hint+file_check -> ignored);
//!   fija file_check NTSC/PAL segun bit7 de buffer[3], y data_check
//!   solo si blocksize>=8. Frames de 120000 (NTSC) / 144000 (PAL).
//! - `dvi`: firma TeX de 12B; min = 0x15 + buffer[0x14] (sin chequeo;
//!   requiere >=0x15 por contrato).
//! - `dvr`: firma RT60; check exige XVID@8 + guarda por hint (sin
//!   header_ignored: return 0 seco); min=0x10.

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

/// `file_hint_dump` (`src/file_dump.c:39`): max literal (1<<33)-1.
pub const DUMP_MAX: u64 = (1u64 << 33) - 1;
pub const HINT_DUMP: FormatHint = FormatHint {
    extension: "dump",
    description: "Dump/Restore archive",
    max_filesize: DUMP_MAX,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0x18,
    signature: &[0x6b, 0xea, 0x00, 0x00], // + new_fs 0x6c (ver lib.rs)
};
/// Firmas completas de `register_header_check_dump` (`src/file_dump.c:153`).
pub const DUMP_SIG_OLD: [u8; 4] = [0x6b, 0xea, 0x00, 0x00];
pub const DUMP_SIG_NEW: [u8; 4] = [0x6c, 0xea, 0x00, 0x00];
/// `TS_TAPE = 1` (`src/file_dump.c:121`).
pub const TS_TAPE: i32 = 1;

fn le32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}
fn le32i_at(b: &[u8], off: usize) -> Option<i32> {
    le32_at(b, off).map(|v| v as i32)
}

/// Aceptacion de `header_check_dump`: (type==1, time=le32@4 crudo).
pub fn dump_accept(buffer: &[u8]) -> Option<i32> {
    if le32i_at(buffer, 0) != Some(TS_TAPE) {
        return None;
    }
    Some(le32i_at(buffer, 4)?)
}

/// `file_hint_dv` (`src/file_dv.c:40`).
pub const DV_HEADER: [u8; 3] = [0x1f, 0x07, 0x00];
pub const HINT_DV: FormatHint = FormatHint {
    extension: "dv",
    description: "DIF Digital Video",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &DV_HEADER,
};
/// Tamano de frame NTSC / PAL (`src/file_dv.c:71,152`).
pub const DV_FRAME_NTSC: u64 = 120000;
pub const DV_FRAME_PAL: u64 = 144000;

/// Prefijo DV completo que exige el check en los 8 primeros bytes.
pub fn dv_prefix_ok(buffer: &[u8]) -> bool {
    buffer.len() >= 8
        && buffer[0] == 0x1f
        && buffer[1] == 0x07
        && buffer[2] == 0x00
        && buffer[5] == 0x78
        && buffer[6] == 0x78
        && buffer[7] == 0x78
}

/// `true` = PAL (bit 7 (0x80) de buffer[3] puesto), como en el C.
pub fn dv_is_pal(buffer: &[u8]) -> bool {
    buffer.get(3).is_some_and(|b| (b & 0x80) != 0)
}

/// `file_hint_dvi` (`src/file_dvi.c:37`).
pub const DVI_HEADER: [u8; 12] = [
    0xf7, 0x02, 0x01, 0x83, 0x92, 0xc0, 0x1c, 0x3b, 0x00, 0x00, 0x00, 0x00,
];
pub const HINT_DVI: FormatHint = FormatHint {
    extension: "dvi",
    description: "TeX DVI",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &DVI_HEADER,
};

/// `min_filesize = 0x15 + buffer[0x14]` de `header_check_dvi`.
pub fn dvi_min(buffer: &[u8]) -> Option<u64> {
    buffer.get(0x14).map(|b| 0x15 + u64::from(*b))
}

/// `file_hint_dvr` (`src/file_dvr.c:37`).
pub const HINT_DVR: FormatHint = FormatHint {
    extension: "dvr",
    description: "RT60",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"RT60",
};
/// `min_filesize=0x10` de `header_check_dvr`.
pub const DVR_MIN: u64 = 0x10;

/// Aceptacion (parte pura) de `header_check_dvr`: `XVID` en offset 8.
pub fn dvr_xvid_ok(buffer: &[u8]) -> bool {
    buffer.get(8..12) == Some(b"XVID")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put32le(b: &mut [u8], off: usize, v: i32) {
        b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }

    #[test]
    fn hints_lote14() {
        assert_eq!(HINT_DUMP.extension, "dump");
        assert_eq!(HINT_DUMP.description, "Dump/Restore archive");
        assert_eq!(HINT_DUMP.max_filesize, (1u64 << 33) - 1);
        assert_eq!(HINT_DUMP.sig_offset, 0x18);
        assert_eq!(DUMP_SIG_OLD, [0x6b, 0xea, 0x00, 0x00]);
        assert_eq!(DUMP_SIG_NEW, [0x6c, 0xea, 0x00, 0x00]);
        assert_eq!(TS_TAPE, 1);
        assert_eq!(HINT_DV.extension, "dv");
        assert_eq!(HINT_DV.description, "DIF Digital Video");
        assert_eq!(HINT_DV.signature, &DV_HEADER);
        assert_eq!(DV_FRAME_NTSC, 120000);
        assert_eq!(DV_FRAME_PAL, 144000);
        assert_eq!(HINT_DVI.extension, "dvi");
        assert_eq!(HINT_DVI.description, "TeX DVI");
        assert_eq!(HINT_DVI.signature, &DVI_HEADER);
        assert_eq!(HINT_DVI.signature.len(), 12);
        assert_eq!(HINT_DVR.extension, "dvr");
        assert_eq!(HINT_DVR.description, "RT60");
        assert_eq!(HINT_DVR.signature, b"RT60");
        assert_eq!(DVR_MIN, 0x10);
        for h in [HINT_DUMP, HINT_DV, HINT_DVI, HINT_DVR] {
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
        assert_eq!(HINT_DV.max_filesize, PHOTOREC_MAX_FILE_SIZE);
        assert_eq!(HINT_DVI.max_filesize, PHOTOREC_MAX_FILE_SIZE);
        assert_eq!(HINT_DVR.max_filesize, PHOTOREC_MAX_FILE_SIZE);
    }

    #[test]
    fn aceptaciones_lote14() {
        let mut d = [0u8; 8];
        put32le(&mut d, 0, 1);
        put32le(&mut d, 4, 1_700_000_000);
        assert_eq!(dump_accept(&d), Some(1_700_000_000));
        put32le(&mut d, 0, 2);
        assert_eq!(dump_accept(&d), None);
        put32le(&mut d, 0, -1);
        assert_eq!(dump_accept(&d), None);

        let mut v = [0u8; 8];
        v[0] = 0x1f;
        v[1] = 0x07;
        v[2] = 0x00;
        v[5] = 0x78;
        v[6] = 0x78;
        v[7] = 0x78;
        assert!(dv_prefix_ok(&v));
        assert!(!dv_is_pal(&v));
        v[3] = 0x80;
        assert!(dv_is_pal(&v));
        v[3] = 0x7f;
        assert!(!dv_is_pal(&v));
        v[7] = 0x00;
        assert!(!dv_prefix_ok(&v));

        let mut t = [0u8; 0x15];
        t[0x14] = 200;
        assert_eq!(dvi_min(&t), Some(0x15 + 200));
        assert_eq!(dvi_min(&[0u8; 0x14]), None);

        let mut r = [0u8; 12];
        r[8..12].copy_from_slice(b"XVID");
        assert!(dvr_xvid_ok(&r));
        r[8] = b'Y';
        assert!(!dvr_xvid_ok(&r));
    }
}
