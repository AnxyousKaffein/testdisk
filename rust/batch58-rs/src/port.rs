//! Puerto Rust de `src/file_sql.c`, `src/file_sqm.c`,
//! `src/file_steuer2014.c` y `src/file_stl.c`: safe Rust; `lib.rs`
//! exporta bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch57-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `sqlite`: firma de 16B; pagesize be16@16 potencia de dos
//!   en [512,32768] o 1->65536; calc solo si change_counter@24
//!   == version_valid_for@92 y filesize_in_page@28 != 0.
//! - `sqm`: firma MSQMx\0; sin chequeo. max propio 100MiB.
//! - `steuer2014`: firma de 8B; version1==version2 (le32@8/12);
//!   extension segun version (2014..2020, defecto 2020); fecha
//!   con strptime/mktime de libc (HAVE_STRPTIME en este arbol).
//! - `stl`: firma "solid "; nombre NUL o espacios hasta 80 con
//!   reglas exactas del C; calc=84+50*le32@80.

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;
/// `max_filesize=100*1024*1024` de `file_hint_sqm` y steuer.
pub const BATCH58_MAX_100MIB: u64 = 100 * 1024 * 1024;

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
fn le32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

/// `file_hint_sqlite` (`src/file_sql.c:38`).
pub const SQLITE_HEADER: [u8; 16] = *b"SQLite format 3\x00";
pub const HINT_SQLITE: FormatHint = FormatHint {
    extension: "sqlite",
    description: "SQLite",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &SQLITE_HEADER,
};
/// `sizeof(struct db_header)`=100; offsets medidos:
/// pagesize@16, file_change_counter@24, filesize_in_page@28,
/// version_valid_for@92.
pub const DB_HEADER_SIZE: usize = 100;
pub const DB_PAGESIZE_OFF: usize = 16;
pub const DB_CHANGE_COUNTER_OFF: usize = 24;
pub const DB_PAGES_OFF: usize = 28;
pub const DB_VVF_OFF: usize = 92;

/// Aceptacion de `header_check_sqlite`: devuelve el calc
/// opcional (None = acepta sin calc: solo min_filesize).
pub fn sqlite_accept(buffer: &[u8]) -> Option<Option<u64>> {
    let mut pagesize = u32::from(be16_at(buffer, DB_PAGESIZE_OFF)?);
    if pagesize == 1 {
        pagesize = 65536;
    }
    if pagesize < 512 || pagesize & (pagesize - 1) != 0 {
        return None;
    }
    let pages = be32_at(buffer, DB_PAGES_OFF)?;
    let calc = if pages != 0
        && be32_at(buffer, DB_CHANGE_COUNTER_OFF) == be32_at(buffer, DB_VVF_OFF)
    {
        Some(u64::from(pages) * u64::from(pagesize))
    } else {
        None
    };
    Some(calc)
}

/// `file_hint_sqm` (`src/file_sqm.c:37`).
pub const SQM_HEADER: [u8; 6] = [b'M', b'S', b'Q', b'M', b'x', 0x00];
pub const HINT_SQM: FormatHint = FormatHint {
    extension: "sqm",
    description: "Windows Live Messenger Log File",
    max_filesize: BATCH58_MAX_100MIB,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &SQM_HEADER,
};

/// `file_hint_steuer2014` (`src/file_steuer2014.c:50`).
pub const STEUER_HEADER: [u8; 8] = [b'R', 0x26, b'S', 0x1a, 0x11, 0x01, 0x01, 0x00];
pub const HINT_STEUER: FormatHint = FormatHint {
    extension: "steuer2014",
    description: "Steuer 2014/...",
    max_filesize: BATCH58_MAX_100MIB,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &STEUER_HEADER,
};
/// `sizeof(struct steuer_header)`=40; version1@8, version2@12,
/// date_string@16 (medidos). Extensiones por version.
pub const STEUER_HEADER_SIZE: usize = 40;
pub const STEUER_V1_OFF: usize = 8;
pub const STEUER_DATE_OFF: usize = 16;

/// Extension segun `header_check_steuer` (si version1==version2
/// y se acepta). None si difieren.
pub fn steuer_extension(buffer: &[u8]) -> Option<&'static str> {
    let v1 = le32_at(buffer, STEUER_V1_OFF)?;
    let v2 = le32_at(buffer, STEUER_V1_OFF + 4)?;
    if v1 != v2 {
        return None;
    }
    Some(match v1 {
        0x00..=0x12 => "steuer2014",
        0x13 => "steuer2015",
        0x14 => "steuer2016",
        0x15 => "steuer2017",
        0x16 => "steuer2018",
        0x17 => "steuer2019",
        _ => "steuer2020",
    })
}

/// `file_hint_stl` (`src/file_stl.c:38`).
pub const HINT_STL: FormatHint = FormatHint {
    extension: "stl",
    description: "Stereolithography CAD (Binary format)",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"solid ",
};
/// Tamano de cabecera+contador STL binario y por triangulo.
pub const STL_HDR: u64 = 84;
pub const STL_TRI: u64 = 50;

/// Aceptacion de `header_check_stl`: reglas exactas de
/// nombre/espacios del bucle C; devuelve el calc.
pub fn stl_accept(buffer: &[u8]) -> Option<u64> {
    let mut i = 0usize;
    while i < 80 && buffer.get(i) != Some(&0) {
        i += 1;
    }
    if i > 64 {
        return None;
    }
    i += 1;
    while i < 80 && buffer.get(i) == Some(&b' ') {
        i += 1;
    }
    if i != 80 {
        return None;
    }
    let n = u64::from(le32_at(buffer, 80)?);
    Some(STL_HDR + n * STL_TRI)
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
    fn put32le(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }

    #[test]
    fn hints_lote58() {
        assert_eq!(HINT_SQLITE.extension, "sqlite");
        assert_eq!(HINT_SQLITE.description, "SQLite");
        assert_eq!(HINT_SQLITE.signature, &SQLITE_HEADER);
        assert_eq!(SQLITE_HEADER.len(), 16);
        assert_eq!(DB_HEADER_SIZE, 100);
        assert_eq!(DB_PAGESIZE_OFF, 16);
        assert_eq!(DB_VVF_OFF, 92);
        assert_eq!(HINT_SQM.extension, "sqm");
        assert_eq!(HINT_SQM.description, "Windows Live Messenger Log File");
        assert_eq!(HINT_SQM.max_filesize, BATCH58_MAX_100MIB);
        assert_eq!(HINT_SQM.signature, &SQM_HEADER);
        assert_eq!(HINT_STEUER.extension, "steuer2014");
        assert_eq!(HINT_STEUER.description, "Steuer 2014/...");
        assert_eq!(HINT_STEUER.signature, &STEUER_HEADER);
        assert_eq!(STEUER_HEADER_SIZE, 40);
        assert_eq!(STEUER_DATE_OFF, 16);
        assert_eq!(HINT_STL.extension, "stl");
        assert_eq!(HINT_STL.description, "Stereolithography CAD (Binary format)");
        assert_eq!(HINT_STL.signature, b"solid ");
        assert_eq!(STL_HDR, 84);
        assert_eq!(STL_TRI, 50);
        for h in [HINT_SQLITE, HINT_STL] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
        assert_eq!(HINT_SQM.recover, 1);
        assert_eq!(HINT_STEUER.recover, 1);
    }

    #[test]
    fn aceptaciones_lote58() {
        // sqlite: pagesize 4096, 10 paginas, contadores iguales
        let mut d = vec![0u8; 100];
        d[0..16].copy_from_slice(&SQLITE_HEADER);
        put16be(&mut d, DB_PAGESIZE_OFF, 4096);
        put32be(&mut d, DB_CHANGE_COUNTER_OFF, 7);
        put32be(&mut d, DB_PAGES_OFF, 10);
        put32be(&mut d, DB_VVF_OFF, 7);
        assert_eq!(sqlite_accept(&d), Some(Some(40960)));
        // contadores distintos -> sin calc pero acepta
        put32be(&mut d, DB_VVF_OFF, 8);
        assert_eq!(sqlite_accept(&d), Some(None));
        // pagesize 1 -> 65536
        put16be(&mut d, DB_PAGESIZE_OFF, 1);
        put32be(&mut d, DB_VVF_OFF, 7);
        assert_eq!(sqlite_accept(&d), Some(Some(10 * 65536)));
        // pagesize no potencia de dos -> rechaza
        put16be(&mut d, DB_PAGESIZE_OFF, 1000);
        assert_eq!(sqlite_accept(&d), None);

        // steuer: versiones y extensiones
        let mut s = vec![0u8; 40];
        put32le(&mut s, STEUER_V1_OFF, 0x14);
        put32le(&mut s, STEUER_V1_OFF + 4, 0x14);
        assert_eq!(steuer_extension(&s), Some("steuer2016"));
        put32le(&mut s, STEUER_V1_OFF, 0x99);
        put32le(&mut s, STEUER_V1_OFF + 4, 0x99);
        assert_eq!(steuer_extension(&s), Some("steuer2020"));
        put32le(&mut s, STEUER_V1_OFF + 4, 0x98);
        assert_eq!(steuer_extension(&s), None);

        // stl: nombre "solid X" con NUL en 10 y espacios despues
        let mut t = vec![b' '; 84];
        t[0..8].copy_from_slice(b"solid X\0");
        put32le(&mut t, 80, 2);
        assert_eq!(stl_accept(&t), Some(84 + 100));
        // sin NUL antes de 64... en 70 tampoco: recorre hasta 80; si
        // los bytes 64..80 no son todos espacios tras el primer NUL
        // ausente, el segundo bucle no llega a 80 -> rechaza.
        let mut u = vec![b'A'; 84];
        u[0..6].copy_from_slice(b"solid ");
        put32le(&mut u, 80, 2);
        assert_eq!(stl_accept(&u), None);
    }
}
