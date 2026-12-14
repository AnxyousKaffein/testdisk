//! Puerto Rust de `src/file_tph.c`, `src/file_tpl.c`,
//! `src/file_ttf.c` y `src/file_tz.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch60-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `tph`: firma "#UGC:2 MFG_TOOL_PATH"; exige isprint en
//!   20,21,22,23; footer propio "#END_OF_UGC"+1.
//! - `tpl`: firma 8BTP de 7B; sin chequeo.
//! - `ttf`: firma 00010000; validacion completa de la tabla
//!   de offsets (numTables/searchRange/entrySelector/
//!   rangeShift) y calc = maximo fin de tabla si el directorio
//!   cabe en el buffer.
//! - `tz`: DOS firmas TZif v1/v2; sin chequeo.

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

/// `file_hint_tph` (`src/file_tph.c:38`).
pub const TPH_HEADER: [u8; 20] = *b"#UGC:2 MFG_TOOL_PATH";
pub const HINT_TPH: FormatHint = FormatHint {
    extension: "tph",
    description: "Pro/ENGINEER ToolPath",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &TPH_HEADER,
};
/// Footer de `file_check_tph` con 1 extra.
pub const TPH_FOOTER: [u8; 11] = [
    b'#', b'E', b'N', b'D', b'_', b'O', b'F', b'_', b'U', b'G', b'C',
];
pub const TPH_FOOTER_EXTRA: u32 = 1;

/// Aceptacion de `header_check_tph`: isprint (0x20..=0x7e) en
/// bytes 20,21,22,23 (tras la firma de 20B).
pub fn tph_accept(buffer: &[u8]) -> bool {
    (20..24).all(|o| buffer.get(o).is_some_and(|b| (0x20..=0x7e).contains(b)))
}

/// `file_hint_tpl` (`src/file_tpl.c:37`).
pub const TPL_HEADER: [u8; 7] = [b'8', b'B', b'T', b'P', 0x00, 0x00, 0x00];
pub const HINT_TPL: FormatHint = FormatHint {
    extension: "tpl",
    description: "Adobe Tool Preset",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &TPL_HEADER,
};

/// `file_hint_ttf` (`src/file_ttf.c:38`).
pub const TTF_HEADER: [u8; 5] = [0x00, 0x01, 0x00, 0x00, 0x00];
pub const HINT_TTF: FormatHint = FormatHint {
    extension: "ttf",
    description: "TrueType Font",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &TTF_HEADER,
};
/// `sizeof(struct ttf_offset_table)`=12 (numTables@4,
/// searchRange@6, entrySelector@8, rangeShift@10);
/// `sizeof(struct ttf_table_directory)`=16 (offset@8, length@12).
pub const TTF_OFFSET_TABLE_SIZE: usize = 12;
pub const TTF_DIR_SIZE: usize = 16;
pub const TTF_DIR_OFF_OFF: usize = 8;
pub const TTF_DIR_LEN_OFF: usize = 12;

/// `td_ilog2` del C: posicion del bit mas alto (0 si v==0).
pub fn td_ilog2(mut v: u32) -> u32 {
    let mut l = 0u32;
    loop {
        v >>= 1;
        if v == 0 {
            break;
        }
        l += 1;
    }
    l
}

/// Aceptacion de `header_check_ttf`: validacion de la tabla de
/// offsets; devuelve el calc opcional (directorio completo).
pub fn ttf_accept(buffer: &[u8]) -> Option<Option<u64>> {
    let num = u32::from(be16_at(buffer, 4)?);
    let sr = u32::from(be16_at(buffer, 6)?);
    let es = u32::from(be16_at(buffer, 8)?);
    let rs = u32::from(be16_at(buffer, 10)?);
    if num == 0 {
        return None;
    }
    if td_ilog2(num) != es {
        return None;
    }
    if (16 << es) != sr {
        return None;
    }
    if num * 16 != rs + sr {
        return None;
    }
    let need = TTF_OFFSET_TABLE_SIZE + num as usize * TTF_DIR_SIZE;
    if need > buffer.len() {
        return Some(None);
    }
    let mut max_offset: u64 = 0;
    for i in 0..num as usize {
        let base = TTF_OFFSET_TABLE_SIZE + i * TTF_DIR_SIZE;
        let Some(off) = be32_at(buffer, base + TTF_DIR_OFF_OFF) else {
            return Some(None);
        };
        let Some(len) = be32_at(buffer, base + TTF_DIR_LEN_OFF) else {
            return Some(None);
        };
        let end = u64::from(off) + u64::from(len);
        if end > max_offset {
            max_offset = end;
        }
    }
    Some(Some(max_offset))
}

/// `file_hint_tz` (`src/file_tz.c:41`).
pub const TZ_HEADER: [u8; 20] = [
    b'T', b'Z', b'i', b'f', 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
];
pub const TZ2_HEADER: [u8; 20] = [
    b'T', b'Z', b'i', b'f', b'2', 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
];
pub const HINT_TZ: FormatHint = FormatHint {
    extension: "tz",
    description: "Timezone info",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &TZ_HEADER,
};

#[cfg(test)]
mod tests {
    use super::*;

    fn put16be(b: &mut [u8], off: usize, v: u16) {
        b[off..off + 2].copy_from_slice(&v.to_be_bytes());
    }
    fn put32be(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_be_bytes());
    }

    #[test]
    fn hints_lote61() {
        assert_eq!(HINT_TPH.extension, "tph");
        assert_eq!(HINT_TPH.description, "Pro/ENGINEER ToolPath");
        assert_eq!(HINT_TPH.signature, &TPH_HEADER);
        assert_eq!(TPH_HEADER.len(), 20);
        assert_eq!(TPH_FOOTER, *b"#END_OF_UGC");
        assert_eq!(HINT_TPL.extension, "tpl");
        assert_eq!(HINT_TPL.description, "Adobe Tool Preset");
        assert_eq!(HINT_TPL.signature, &TPL_HEADER);
        assert_eq!(HINT_TTF.extension, "ttf");
        assert_eq!(HINT_TTF.description, "TrueType Font");
        assert_eq!(HINT_TTF.signature, &TTF_HEADER);
        assert_eq!(TTF_OFFSET_TABLE_SIZE, 12);
        assert_eq!(TTF_DIR_SIZE, 16);
        assert_eq!(TTF_DIR_OFF_OFF, 8);
        assert_eq!(TTF_DIR_LEN_OFF, 12);
        assert_eq!(HINT_TZ.extension, "tz");
        assert_eq!(HINT_TZ.description, "Timezone info");
        assert_eq!(HINT_TZ.signature, &TZ_HEADER);
        assert_eq!(TZ2_HEADER[4], b'2');
        assert_eq!(TZ_HEADER.len(), 20);
        for h in [HINT_TPH, HINT_TPL, HINT_TTF, HINT_TZ] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    #[test]
    fn aceptaciones_lote61() {
        assert_eq!(td_ilog2(0), 0);
        assert_eq!(td_ilog2(1), 0);
        assert_eq!(td_ilog2(2), 1);
        assert_eq!(td_ilog2(5), 2);

        // tph: imprimibles en 20..24
        let mut p = vec![b' '; 24];
        p[0..20].copy_from_slice(&TPH_HEADER);
        assert!(tph_accept(&p));
        p[21] = 0x01;
        assert!(!tph_accept(&p));

        // ttf: numTables=4 -> es=2, sr=64, rs=num*16-sr=0
        let mut t = vec![0u8; 12 + 4 * 16];
        t[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
        put16be(&mut t, 4, 4);
        put16be(&mut t, 6, 64);
        put16be(&mut t, 8, 2);
        put16be(&mut t, 10, 0);
        // directorio: tabla0 off 100 len 50; tabla3 off 1000 len 5
        put32be(&mut t, 12 + TTF_DIR_OFF_OFF, 100);
        put32be(&mut t, 12 + TTF_DIR_LEN_OFF, 50);
        put32be(&mut t, 12 + 3 * 16 + TTF_DIR_OFF_OFF, 1000);
        put32be(&mut t, 12 + 3 * 16 + TTF_DIR_LEN_OFF, 5);
        assert_eq!(ttf_accept(&t), Some(Some(1005)));
        // sin directorio completo (buffer corto): acepta sin calc
        assert_eq!(ttf_accept(&t[..20]), Some(None));
        // entrySelector incorrecto
        put16be(&mut t, 8, 3);
        assert_eq!(ttf_accept(&t), None);
    }
}
