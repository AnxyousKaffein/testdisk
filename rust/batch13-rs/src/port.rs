//! Puerto Rust de `src/file_dss.c`, `src/file_ds_store.c`,
//! `src/file_dst.c` y `src/file_dta.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch12-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `dss`: gemelo de ds2 (firma `\x02dss`, mismos 24 digitos en
//!   0x26); `min_filesize=1024` (no 0x200) y misma fecha externa.
//! - `ds_store`: firma Bud1 de 8B; check exige `offset==offset2`
//!   (le32 en 8 y 16, compares CRUDOS sin be32); min=be32(off)+be32(size@12).
//! - `dst`: firma `\rST:` en 0x13; check exige `LA:`@0 y `\rCO:`@30
//!   mas `%u` leido de buffer[23..30] con sscanf (si `<0` rechaza;
//!   sscanf devuelve EOF=-1 solo sin conversion: en la practica el
//!   texto siempre convierte o deja 0); calc = 512 + 3*stitch_count.
//! - `dta`: doble firma `71 02 01` / `72 02 01`; sin chequeo;
//!   `enable_by_default=0`.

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

/// `file_hint_dss` (`src/file_dss.c:40`).
pub const DSS_HEADER: [u8; 4] = [0x02, b'd', b's', b's'];
pub const HINT_DSS: FormatHint = FormatHint {
    extension: "dss",
    description: "Digital Speech Standard",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &DSS_HEADER,
};
/// Fecha en 0x26 (24 digitos) y `min_filesize=1024` (`src/file_dss.c:84`).
pub const DSS_DATE_OFF: usize = 0x26;
pub const DSS_MIN: u64 = 1024;

/// Aceptacion de `header_check_dss`: 24 digitos ASCII en 0x26...
pub fn dss_accept(buffer: &[u8]) -> bool {
    buffer
        .get(DSS_DATE_OFF..DSS_DATE_OFF + 24)
        .is_some_and(|s| s.iter().all(|b| b.is_ascii_digit()))
}

/// `file_hint_ds_store` (`src/file_ds_store.c:38`).
pub const DS_STORE_HEADER: [u8; 8] = [0x00, 0x00, 0x00, 0x01, b'B', b'u', b'd', b'1'];
pub const HINT_DS_STORE: FormatHint = FormatHint {
    extension: "DS_Store",
    description: "Apple Desktop Services Store",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &DS_STORE_HEADER,
};
/// `sizeof(struct ds_store_header)` (36B, SIN packed: offsets medidos 8/12/16).
pub const DS_STORE_HEADER_SIZE: usize = 36;

fn be32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4)
        .map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}
fn le32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

/// Aceptacion de `header_check_ds_store`: `offset==offset2` como
/// u32 CRUDOS (comparacion de bytes, sin be32) en 8 y 16; devuelve
/// `min = be32(offset@8) + be32(size@12)` como u64.
pub fn ds_store_accept(buffer: &[u8]) -> Option<u64> {
    if le32_at(buffer, 8) != le32_at(buffer, 16) || le32_at(buffer, 8).is_none() {
        return None;
    }
    let off = be32_at(buffer, 8)?;
    let size = be32_at(buffer, 12)?;
    Some(u64::from(off) + u64::from(size))
}

/// `file_hint_dst` (`src/file_dst.c:37`).
pub const HINT_DST: FormatHint = FormatHint {
    extension: "dst",
    description: "Tajima",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0x13,
    signature: b"\rST:",
};

/// `%u` sobre `buffer[23..30]` como `sscanf(buf, "%u", &n)`:
/// salta espacios, signo opcional, digitos decimales con wrap u32;
/// sin digitos -> sin conversion (el C deja stitch_count=0 y
/// `sscanf` devolveria 0, que NO es <0, asi que aceptaria con 0).
pub fn dst_stitch_count(buffer: &[u8]) -> u32 {
    let field = buffer.get(23..30).unwrap_or(&[]);
    let mut i = 0usize;
    while i < field.len() && field[i].is_ascii_whitespace() {
        i += 1;
    }
    let mut neg = false;
    if i < field.len() && (field[i] == b'+' || field[i] == b'-') {
        neg = field[i] == b'-';
        i += 1;
    }
    let mut val: u32 = 0;
    let mut any = false;
    while i < field.len() && field[i].is_ascii_digit() {
        val = val.wrapping_mul(10).wrapping_add(u32::from(field[i] - b'0'));
        any = true;
        i += 1;
    }
    if any && neg {
        val = val.wrapping_neg();
    }
    val
}

/// Aceptacion de `header_check_dst`: `LA:`@0, `\rCO:`@30 y el sscanf
/// no devuelve <0 (en la practica siempre); devuelve
/// `calc = 512 + 3*stitch_count`.
pub fn dst_accept(buffer: &[u8]) -> Option<u64> {
    if buffer.get(..3) != Some(b"LA:") || buffer.get(30..34) != Some(b"\rCO:") {
        return None;
    }
    Some(512 + 3 * u64::from(dst_stitch_count(buffer)))
}

/// `file_hint_dta` (`src/file_dta.c:37`): enable_by_default=0.
pub const DTA_SIG_71: [u8; 3] = [0x71, 0x02, 0x01];
pub const DTA_SIG_72: [u8; 3] = [0x72, 0x02, 0x01];
pub const HINT_DTA: FormatHint = FormatHint {
    extension: "dta",
    description: "SPSS",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 0,
    sig_offset: 0,
    signature: &DTA_SIG_71, // + 72 salvo FRAMAC (ver lib.rs)
};

#[cfg(test)]
mod tests {
    use super::*;

    fn put32be(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_be_bytes());
    }

    #[test]
    fn hints_lote13() {
        assert_eq!(HINT_DSS.extension, "dss");
        assert_eq!(HINT_DSS.description, "Digital Speech Standard");
        assert_eq!(HINT_DSS.signature, &DSS_HEADER);
        assert_eq!(DSS_MIN, 1024);
        assert_eq!(HINT_DS_STORE.extension, "DS_Store");
        assert_eq!(HINT_DS_STORE.description, "Apple Desktop Services Store");
        assert_eq!(HINT_DS_STORE.signature, &DS_STORE_HEADER);
        assert_eq!(DS_STORE_HEADER_SIZE, 36);
        assert_eq!(HINT_DST.extension, "dst");
        assert_eq!(HINT_DST.description, "Tajima");
        assert_eq!(HINT_DST.sig_offset, 0x13);
        assert_eq!(HINT_DST.signature, b"\rST:");
        assert_eq!(HINT_DTA.extension, "dta");
        assert_eq!(HINT_DTA.description, "SPSS");
        assert_eq!(HINT_DTA.enable_by_default, 0);
        assert_eq!(HINT_DTA.signature, &DTA_SIG_71);
        assert_eq!(DTA_SIG_72, [0x72, 0x02, 0x01]);
        for h in [HINT_DSS, HINT_DS_STORE, HINT_DST] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
        assert_eq!(HINT_DTA.recover, 1);
    }

    #[test]
    fn aceptaciones_lote13() {
        let mut s = vec![0u8; 0x26 + 24];
        s[0..4].copy_from_slice(&DSS_HEADER);
        s[DSS_DATE_OFF..DSS_DATE_OFF + 24].copy_from_slice(b"240615120000000000000000");
        assert!(dss_accept(&s));
        s[DSS_DATE_OFF + 3] = b'x';
        assert!(!dss_accept(&s));

        let mut h = vec![0u8; 36];
        h[0..8].copy_from_slice(&DS_STORE_HEADER);
        put32be(&mut h, 8, 100);
        put32be(&mut h, 12, 50);
        put32be(&mut h, 16, 100);
        assert_eq!(ds_store_accept(&h), Some(150));
        put32be(&mut h, 16, 101);
        assert_eq!(ds_store_accept(&h), None);
        // con ceros offset==offset2==0: acepta con min=0 (como el C)
        assert_eq!(ds_store_accept(&[0u8; 36]), Some(0));
        assert_eq!(ds_store_accept(&[0u8; 16]), None); // sin campo offset2

        let mut t = vec![0u8; 512];
        t[0..3].copy_from_slice(b"LA:");
        t[19..23].copy_from_slice(b"\rST:");
        t[23..30].copy_from_slice(b"  12345");
        t[30..34].copy_from_slice(b"\rCO:");
        assert_eq!(dst_stitch_count(&t), 12345);
        assert_eq!(dst_accept(&t), Some(512 + 3 * 12345));
        t[23..30].copy_from_slice(b"abcdefg");
        assert_eq!(dst_accept(&t), Some(512)); // sin conversion: 0
        t[23..30].copy_from_slice(b"-000001");
        assert_eq!(dst_stitch_count(&t), u32::MAX);
        t[0] = b'X';
        assert_eq!(dst_accept(&t), None);
    }
}
