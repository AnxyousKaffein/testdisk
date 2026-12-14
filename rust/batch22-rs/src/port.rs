//! Puerto Rust de `src/file_flp.c`, `src/file_flv.c`,
//! `src/file_fm.c` y `src/file_fob.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch21-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `flp`: firma FLhd; check exige FLdt@14 y len2!=0; calc=len2+0x16.
//! - `flv`: firma FLV\x01; check exige type_flags&0xfa==0 y
//!   data_offset>=9; data_check con cadena de tags (prev_tag_size
//!   encadenado via data_check_tmp, info/streamID validos).
//! - `fm`: firma binaria; check rechaza size>MAX; calc=size+12833.
//! - `fob`: SIETE firmas de objeto; check busca NAVNL/NAVW en todo
//!   el buffer y fija min=max-offset (0 si solo NAVW@0... ver nota).

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;
/// `DC_CONTINUE=1`, `DC_STOP=2`, `DC_ERROR=3` (`src/filegen.h:45`).
pub const DC_CONTINUE: i32 = 1;
pub const DC_STOP: i32 = 2;
pub const DC_ERROR: i32 = 3;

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
fn le64_at(b: &[u8], off: usize) -> Option<u64> {
    b.get(off..off + 8).map(|s| {
        u64::from_le_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]])
    })
}
fn be32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4)
        .map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}

/// `file_hint_flp` (`src/file_flp.c:38`).
pub const FLP_HEADER: [u8; 8] = [b'F', b'L', b'h', b'd', 0x06, 0x00, 0x00, 0x00];
pub const HINT_FLP: FormatHint = FormatHint {
    extension: "flp",
    description: "Fruity Loop",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &FLP_HEADER,
};
/// `sizeof(struct flp_header)` packed = 22; magic2@14, len2@18.
pub const FLP_MAGIC2_OFF: usize = 14;
pub const FLP_LEN2_OFF: usize = 18;

/// Aceptacion de `header_check_flp`: devuelve calc = len2 + 0x16.
pub fn flp_accept(buffer: &[u8]) -> Option<u64> {
    if buffer.get(FLP_MAGIC2_OFF..FLP_MAGIC2_OFF + 4) != Some(b"FLdt") {
        return None;
    }
    let len2 = le32_at(buffer, FLP_LEN2_OFF)?;
    if len2 == 0 {
        return None;
    }
    Some(u64::from(len2) + 0x16)
}

/// `file_hint_flv` (`src/file_flv.c:39`).
pub const FLV_HEADER: [u8; 4] = [b'F', b'L', b'V', 0x01];
pub const HINT_FLV: FormatHint = FormatHint {
    extension: "flv",
    description: "Macromedia",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &FLV_HEADER,
};
/// `sizeof(struct flv_header)` packed = 9; data_offset@5 (be32).
pub const FLV_DATA_OFFSET_OFF: usize = 5;
/// `sizeof(struct flv_tag)` packed = 15.
pub const FLV_TAG_SIZE: u64 = 15;

/// Aceptacion de `header_check_flv`: `(type_flags&0xfa)==0` y
/// `data_offset>=9`; devuelve el data_offset (calc inicial).
pub fn flv_accept(buffer: &[u8]) -> Option<u64> {
    let flags = *buffer.get(4)?;
    let off = be32_at(buffer, FLV_DATA_OFFSET_OFF)?;
    if (flags & 0xfa) == 0 && off >= 9 {
        Some(u64::from(off))
    } else {
        None
    }
}

/// `file_hint_fm` (`src/file_fm.c:38`).
pub const FM_HEADER: [u8; 9] = [0x02, 0x01, b'f', b'm', b'f', b'.', 0x07, 0x00, 0x00];
pub const HINT_FM: FormatHint = FormatHint {
    extension: "fm",
    description: "Football Manager",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &FM_HEADER,
};

/// Aceptacion de `header_check_fm`: `le64(size@9) <= MAX`;
/// devuelve calc = size + 12833.
pub fn fm_accept(buffer: &[u8]) -> Option<u64> {
    let size = le64_at(buffer, 9)?;
    if size > PHOTOREC_MAX_FILE_SIZE {
        None
    } else {
        Some(size + 12833)
    }
}

/// `file_hint_fob` (`src/file_fob.c:40`).
pub const HINT_FOB: FormatHint = FormatHint {
    extension: "fob",
    description: "Microsoft Dynamics NAV (MS Navision)",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"Codeunit ",
};
/// Las siete firmas de objeto (`src/file_fob.c:77`).
pub const FOB_SIGS: [&[u8]; 7] = [
    b"Codeunit ",
    b"Dataport ",
    b"Form ",
    b"MenuSuite ",
    b"Report ",
    b"Table ",
    b"XMLport ",
];

fn find_subslice(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

/// Aceptacion de `header_check_fob`: busca NAVNL y NAVW en todo el
/// buffer; min = max(offset_NAVNL, offset_NavW) segun la logica del
/// C (si solo hay NAVW en 0, tmp queda 0 pero acepta).
pub fn fob_accept(buffer: &[u8]) -> Option<u64> {
    let p1 = find_subslice(buffer, b"NAVNL");
    let p2 = find_subslice(buffer, b"NAVW");
    if p1.is_none() && p2.is_none() {
        return None;
    }
    let mut tmp: usize = 0;
    if let Some(v) = p1 {
        tmp = v;
    }
    if let Some(v) = p2 {
        if v > tmp {
            tmp = v;
        }
    }
    Some(tmp as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put32le(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }
    fn put64le(b: &mut [u8], off: usize, v: u64) {
        b[off..off + 8].copy_from_slice(&v.to_le_bytes());
    }
    fn put32be(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_be_bytes());
    }

    #[test]
    fn hints_lote22() {
        assert_eq!(HINT_FLP.extension, "flp");
        assert_eq!(HINT_FLP.description, "Fruity Loop");
        assert_eq!(HINT_FLP.signature, &FLP_HEADER);
        assert_eq!(HINT_FLV.extension, "flv");
        assert_eq!(HINT_FLV.description, "Macromedia");
        assert_eq!(HINT_FLV.signature, &FLV_HEADER);
        assert_eq!(FLV_TAG_SIZE, 15);
        assert_eq!(HINT_FM.extension, "fm");
        assert_eq!(HINT_FM.description, "Football Manager");
        assert_eq!(HINT_FM.signature, &FM_HEADER);
        assert_eq!(HINT_FOB.extension, "fob");
        assert_eq!(HINT_FOB.description, "Microsoft Dynamics NAV (MS Navision)");
        assert_eq!(HINT_FOB.signature, b"Codeunit ");
        assert_eq!(FOB_SIGS.len(), 7);
        assert_eq!(FOB_SIGS[6], b"XMLport ");
        for h in [HINT_FLP, HINT_FLV, HINT_FM, HINT_FOB] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    #[test]
    fn aceptaciones_lote22() {
        let mut f = [0u8; 22];
        f[0..4].copy_from_slice(b"FLhd");
        f[FLP_MAGIC2_OFF..FLP_MAGIC2_OFF + 4].copy_from_slice(b"FLdt");
        put32le(&mut f, FLP_LEN2_OFF, 100);
        assert_eq!(flp_accept(&f), Some(100 + 0x16));
        put32le(&mut f, FLP_LEN2_OFF, 0);
        assert_eq!(flp_accept(&f), None);
        f[FLP_MAGIC2_OFF] = b'X';
        put32le(&mut f, FLP_LEN2_OFF, 5);
        assert_eq!(flp_accept(&f), None);

        let mut v = [0u8; 9];
        v[0..3].copy_from_slice(b"FLV");
        v[3] = 1;
        v[4] = 0x05; // type_flags: solo bits audio/video
        put32be(&mut v, FLV_DATA_OFFSET_OFF, 9);
        assert_eq!(flv_accept(&v), Some(9));
        v[4] = 0xFF; // bits fuera de 0xfa
        assert_eq!(flv_accept(&v), None);
        v[4] = 0x01;
        put32be(&mut v, FLV_DATA_OFFSET_OFF, 8);
        assert_eq!(flv_accept(&v), None);

        let mut m = [0u8; 17];
        put64le(&mut m, 9, 1000);
        assert_eq!(fm_accept(&m), Some(1000 + 12833));
        put64le(&mut m, 9, PHOTOREC_MAX_FILE_SIZE + 1);
        assert_eq!(fm_accept(&m), None);
        put64le(&mut m, 9, PHOTOREC_MAX_FILE_SIZE);
        assert!(fm_accept(&m).is_some());

        let mut o = vec![0u8; 200];
        o[50..55].copy_from_slice(b"NAVNL");
        o[120..124].copy_from_slice(b"NAVW");
        assert_eq!(fob_accept(&o), Some(120));
        let mut o2 = vec![0u8; 10];
        o2[3..7].copy_from_slice(b"NAVW");
        assert_eq!(fob_accept(&o2), Some(3));
        assert_eq!(fob_accept(&[0u8; 20]), None);
        let mut o3 = vec![0u8; 4];
        o3[0..4].copy_from_slice(b"NAVW");
        assert_eq!(fob_accept(&o3), Some(0)); // acepta con min=0, como el C
    }
}
