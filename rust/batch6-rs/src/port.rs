//! Puerto Rust de `src/file_che.c`, `src/file_chm.c`,
//! `src/file_class.c` y `src/file_clip.c`: safe Rust; `lib.rs`
//! exporta bajo los nombres C las hints con checks y los
//! `header_check_*` / `register_header_check_*` equivalentes para
//! verificacion contra el C enlazado (mismo patron que `batch5-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `che`: firma `"Compucon EOS Design File"` (24B); check fija
//!   `min_filesize=0x19` y `file_check=&file_check_che` (relee el
//!   fichero bloque a bloque hasta `"ConnectionInfo"`).
//! - `chm`: firma ITSF de 16B; check lee `size` le32 en offset 104
//!   (exige >=108), fija calc + `data_check_size`/`file_check_size`.
//! - `class`: firma `CAFEBABE`; check exige magic BE, version mayor
//!   45..=100 y `constant_pool_count>0` (BE en offsets 6 y 8).
//! - `clip`: firma `"CSFCHUNK"`; check exige `0x18 < size <= 2^32`
//!   (be64 en offset 8), fija calc=0x18, min=size y su propio
//!   `data_check_clip` (bucle CHNK) + `file_check_size`.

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

/// `file_hint_che` (`src/file_che.c:37`): max literal 100 MiB.
pub const HINT_CHE: FormatHint = FormatHint {
    extension: "che",
    description: "Compucon EOS Design File",
    max_filesize: 100 * 1024 * 1024,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"Compucon EOS Design File",
};

/// `min_filesize=0x19` y primer offset de bloque de `file_check_che`.
pub const CHE_OFFSET_INIT: u64 = 0x19;
/// `sizeof(struct che_block)` packed (`src/file_che.c:47`): 16+4+4+4.
pub const CHE_BLOCK_SIZE: u64 = 28;
/// Nombre de bloque que termina el escaneo de `file_check_che` (14B).
pub const CHE_END_NAME: &[u8] = b"ConnectionInfo";

fn le32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}
fn be16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2)
        .map(|s| u16::from_be_bytes([s[0], s[1]]))
}
fn be32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4)
        .map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}
fn be64_at(b: &[u8], off: usize) -> Option<u64> {
    b.get(off..off + 8).map(|s| {
        u64::from_be_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]])
    })
}

/// `file_check_che` puro sobre los bytes ya leidos del fichero
/// (`data[0..file_size_org]`): reproduce el do-while del C con sus
/// tres salidas (fallo de lectura -> offset actual; nombre final ->
/// new_offset; fin con size!=0 - > offset). `size` es le32 en +16.
pub fn che_file_size(data: &[u8], file_size_org: u64) -> u64 {
    // El C lee de `handle` con fseek/fread; aqui `data` es el fichero
    // completo (en el uso real, file_size_org <= data.len()).
    let mut new_offset: u64 = CHE_OFFSET_INIT;
    let mut offset: u64 = 0;
    loop {
        offset = new_offset;
        let start = offset as usize;
        let Some(block) = data.get(start..start + CHE_BLOCK_SIZE as usize) else {
            return offset;
        };
        let size = le32_at(block, 16).unwrap_or(0) as u64;
        new_offset = offset + CHE_BLOCK_SIZE + size;
        if &block[..14] == CHE_END_NAME {
            return new_offset;
        }
        if !(new_offset <= file_size_org && size != 0) {
            return offset;
        }
    }
}

/// `file_hint_chm` (`src/file_chm.c:37`).
pub const CHM_HEADER: [u8; 16] = [
    b'I', b'T', b'S', b'F', 0x03, 0x00, 0x00, 0x00,
    0x60, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00,
];
pub const HINT_CHM: FormatHint = FormatHint {
    extension: "chm",
    description: "MS Windows HtmlHelp Data",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &CHM_HEADER,
};

/// `size` le32 en offset 104 (`src/file_chm.c:52`); exige >= 108.
pub fn chm_size(buffer: &[u8]) -> Option<u64> {
    le32_at(buffer, 104).map(u64::from)
}
pub fn chm_accept(buffer: &[u8]) -> Option<u64> {
    let size = chm_size(buffer)?;
    if size < 108 {
        None
    } else {
        Some(size)
    }
}

/// `file_hint_class` (`src/file_class.c:37`).
pub const HINT_CLASS: FormatHint = FormatHint {
    extension: "class",
    description: "Java Class",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &[0xCA, 0xFE, 0xBA, 0xBE],
};

/// Aceptacion de `header_check_class`: magic CAFEBABE, major BE en
/// offset 6 entre 45 y 100, constant_pool_count BE en offset 8 > 0.
pub fn class_accept(buffer: &[u8]) -> bool {
    be32_at(buffer, 0) == Some(0xCafeBabe)
        && be16_at(buffer, 6).is_some_and(|v| (45..=100).contains(&v))
        && be16_at(buffer, 8).is_some_and(|v| v > 0)
}

/// `file_hint_clip` (`src/file_clip.c:37`).
pub const HINT_CLIP: FormatHint = FormatHint {
    extension: "clip",
    description: "Clip Studio Paint",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"CSFCHUNK",
};

/// Aceptacion de `header_check_clip`: `be64(size@8)` con
/// `0x18 < size <= 0x100000000`; devuelve el size (min_filesize).
pub fn clip_accept(buffer: &[u8]) -> Option<u64> {
    let size = be64_at(buffer, 8)?;
    if size <= 0x18 || size > 0x100000000 {
        None
    } else {
        Some(size)
    }
}

/// `calculated_file_size=0x18` inicial de `header_check_clip`.
pub const CLIP_CALC_INIT: u64 = 0x18;
/// `sizeof(struct clip_chunk)` packed: 4+4+8.
pub const CLIP_CHUNK_SIZE: u64 = 16;

#[cfg(test)]
mod tests {
    use super::*;

    fn che_data(blocks: &[([u8; 16], u32)]) -> Vec<u8> {
        // cabecera 0x19 + bloques (name16 + le32 size + 8 ceros) + payload
        let mut d = vec![0u8; 0x19];
        for (name, size) in blocks {
            let mut b = [0u8; 28];
            b[..16].copy_from_slice(name);
            b[16..20].copy_from_slice(&size.to_le_bytes());
            d.extend_from_slice(&b);
            d.resize(d.len() + *size as usize, 0xAA);
        }
        d
    }
    fn name16(s: &str) -> [u8; 16] {
        let mut n = [0u8; 16];
        n[..s.len()].copy_from_slice(s.as_bytes());
        n
    }

    #[test]
    fn hints_lote6() {
        assert_eq!(HINT_CHE.extension, "che");
        assert_eq!(HINT_CHE.description, "Compucon EOS Design File");
        assert_eq!(HINT_CHE.max_filesize, 100 * 1024 * 1024);
        assert_eq!(HINT_CHE.signature.len(), 24);
        assert_eq!(HINT_CHE.signature, b"Compucon EOS Design File");
        assert_eq!(CHE_OFFSET_INIT, 0x19);
        assert_eq!(CHE_BLOCK_SIZE, 28);
        assert_eq!(HINT_CHM.extension, "chm");
        assert_eq!(HINT_CHM.description, "MS Windows HtmlHelp Data");
        assert_eq!(HINT_CHM.signature, &CHM_HEADER);
        assert_eq!(HINT_CLASS.extension, "class");
        assert_eq!(HINT_CLASS.description, "Java Class");
        assert_eq!(HINT_CLASS.signature, &[0xCA, 0xFE, 0xBA, 0xBE]);
        assert_eq!(HINT_CLIP.extension, "clip");
        assert_eq!(HINT_CLIP.description, "Clip Studio Paint");
        assert_eq!(HINT_CLIP.signature, b"CSFCHUNK");
        assert_eq!(CLIP_CALC_INIT, 0x18);
        assert_eq!(CLIP_CHUNK_SIZE, 16);
    }

    #[test]
    fn che_escaner() {
        // un bloque ConnectionInfo -> devuelve new_offset
        let d = che_data(&[(name16("ConnectionInfo"), 10)]);
        assert_eq!(che_file_size(&d, d.len() as u64), 0x19 + 28 + 10);
        // bloque normal con size=0 -> sale con offset actual (0x19)
        let d = che_data(&[(name16("Other"), 0)]);
        assert_eq!(che_file_size(&d, d.len() as u64), 0x19);
        // dos bloques: primero normal (size 5), segundo final
        let d = che_data(&[(name16("A"), 5), (name16("ConnectionInfo"), 7)]);
        assert_eq!(che_file_size(&d, d.len() as u64), 0x19 + 28 + 5 + 28 + 7);
        // datos cortos: la primera lectura falla -> offset inicial
        assert_eq!(che_file_size(&[0u8; 10], 10), 0x19);
        // bloque normal con size grande pero dentro del fichero: el
        // bucle CONTINUA (size!=0 y new_offset<=org) y la siguiente
        // lectura en offset 0x19+28+1000 cae dentro -> offset actual
        let d = che_data(&[(name16("A"), 1000)]);
        assert_eq!(
            che_file_size(&d, d.len() as u64),
            0x19 + 28 + 1000
        );
        // mismo pero con file_size_org truncado: new_offset>org -> 0x19
        assert_eq!(che_file_size(&d, 100), 0x19);
    }

    #[test]
    fn chm_class_clip_aceptan() {
        let mut b = [0u8; 108];
        b[104..108].copy_from_slice(&108u32.to_le_bytes());
        assert_eq!(chm_accept(&b), Some(108));
        b[104..108].copy_from_slice(&107u32.to_le_bytes());
        assert_eq!(chm_accept(&b), None);
        assert_eq!(chm_accept(&[0u8; 50]), None);

        let mut c = [0u8; 10];
        c[0..4].copy_from_slice(&[0xCA, 0xFE, 0xBA, 0xBE]);
        c[6..8].copy_from_slice(&52u16.to_be_bytes());
        c[8..10].copy_from_slice(&1u16.to_be_bytes());
        assert!(class_accept(&c));
        c[6..8].copy_from_slice(&44u16.to_be_bytes());
        assert!(!class_accept(&c));
        c[6..8].copy_from_slice(&101u16.to_be_bytes());
        assert!(!class_accept(&c));
        c[6..8].copy_from_slice(&45u16.to_be_bytes());
        c[8..10].copy_from_slice(&0u16.to_be_bytes());
        assert!(!class_accept(&c));
        c[8..10].copy_from_slice(&9u16.to_be_bytes());
        c[0] = 0xCB;
        assert!(!class_accept(&c));

        let mut k = [0u8; 16];
        k[8..16].copy_from_slice(&0x19u64.to_be_bytes());
        assert_eq!(clip_accept(&k), Some(0x19));
        k[8..16].copy_from_slice(&0x18u64.to_be_bytes());
        assert_eq!(clip_accept(&k), None);
        k[8..16].copy_from_slice(&0x100000001u64.to_be_bytes());
        assert_eq!(clip_accept(&k), None);
        k[8..16].copy_from_slice(&0x100000000u64.to_be_bytes());
        assert_eq!(clip_accept(&k), Some(0x100000000));
    }
}
