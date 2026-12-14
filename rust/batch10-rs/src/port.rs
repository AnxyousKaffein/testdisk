//! Puerto Rust de `src/file_dcm.c`, `src/file_ddf.c`,
//! `src/file_dex.c` y `src/file_djv.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch9-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `dcm`: firma `DICM\2\0\0\0UL` (10B) en offset 0x80, sin chequeo.
//! - `ddf`: TRES firmas DDF3/4/5; checks por version (beams en 16,
//!   samples en 24, header packed de 512B) + fecha en buffer[0x3f..]
//!   con separadores `-`,`-`,`_` -> `get_time_from_YYYY_MM_DD_HHMMSS`.
//! - `dex`: firma `dex\n`; check exige digitos en 4..7, NUL en 7,
//!   `0x28 <= header_size < file_size` (le32@36 y @32, packed 112B).
//! - `djv`: firma `AT&TFORM` (8B); check exige `0 < size` y
//!   `size+12 <= max_filesize(200MiB)` (be32@8, packed 12B).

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

/// `file_hint_dcm` (`src/file_dcm.c:37`).
pub const DCM_HEADER: [u8; 10] = [
    b'D', b'I', b'C', b'M', 0x02, 0x00, 0x00, 0x00, b'U', b'L',
];
pub const HINT_DCM: FormatHint = FormatHint {
    extension: "dcm",
    description: "Digital Imaging and Communications in Medicine (DICOM)",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0x80,
    signature: &DCM_HEADER,
};

/// `file_hint_ddf` (`src/file_ddf.c:37`).
pub const HINT_DDF: FormatHint = FormatHint {
    extension: "ddf",
    description: "Didson Data File",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"DDF\x03", // + \x04, \x05 (ver lib.rs)
};
/// Firmas DDF por version (`src/file_ddf.c:150`).
pub const DDF3_SIG: [u8; 4] = [b'D', b'D', b'F', 0x03];
pub const DDF4_SIG: [u8; 4] = [b'D', b'D', b'F', 0x04];
pub const DDF5_SIG: [u8; 4] = [b'D', b'D', b'F', 0x05];
/// `sizeof(struct MasterHeader)` packed.
pub const DDF_HEADER_SIZE: usize = 512;
/// Offsets packed: beams@16, samples@24, fecha@48 (`buffer[0x3f]` en
/// el C es date_asc = buffer+0x3f; m_cDate empieza en 48=0x30, asi
/// que el acceso real es buffer[63]... ver nota en lib.rs).
pub const DDF_BEAMS_OFF: usize = 16;
pub const DDF_SAMPLES_OFF: usize = 24;
pub const DDF_DATE_OFF: usize = 0x3f;

fn le32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

/// Aceptacion ddf3/ddf4: beams en {96,48} y samples == 512.
pub fn ddf34_accept(buffer: &[u8]) -> bool {
    matches!(le32_at(buffer, DDF_BEAMS_OFF), Some(96) | Some(48))
        && le32_at(buffer, DDF_SAMPLES_OFF) == Some(512)
}

/// Aceptacion ddf5: beams en {48,96,64,128} y 512<=samples<=4096.
pub fn ddf5_accept(buffer: &[u8]) -> bool {
    matches!(
        le32_at(buffer, DDF_BEAMS_OFF),
        Some(48) | Some(96) | Some(64) | Some(128)
    ) && le32_at(buffer, DDF_SAMPLES_OFF).is_some_and(|v| (512..=4096).contains(&v))
}

/// Separadores de fecha de `header_check_aux`: `-` en +4/+7 y `_` en
/// +10 relativos a `buffer[0x3f]` (la funcion de fecha los lee).
pub fn ddf_date_ok(buffer: &[u8]) -> bool {
    let d = DDF_DATE_OFF;
    buffer.get(d + 4) == Some(&b'-')
        && buffer.get(d + 7) == Some(&b'-')
        && buffer.get(d + 10) == Some(&b'_')
}

/// `file_hint_dex` (`src/file_dex.c:37`).
pub const HINT_DEX: FormatHint = FormatHint {
    extension: "dex",
    description: "Dalvik",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"dex\n",
};
/// `sizeof(struct dex_header)` packed: 8+4+20+ 10*4 = 72... el C
/// define 8 + 4 + 20 + (96-32)= la suma es 112? Ver nota: offsets
/// file_size@32, header_size@36 (8+4+20=32).
pub const DEX_FILE_SIZE_OFF: usize = 32;
pub const DEX_HEADER_SIZE_OFF: usize = 36;

/// Aceptacion de `header_check_dex`: digitos ASCII en 4,5,6 y NUL
/// en 7; `0x28 <= header_size < file_size` (le32). Devuelve el
/// `calculated_file_size` (=file_size) a fijar.
pub fn dex_accept(buffer: &[u8]) -> Option<u64> {
    let digits_ok = (4..7).all(|i| buffer.get(i).is_some_and(|b| b.is_ascii_digit()))
        && buffer.get(7) == Some(&0);
    if !digits_ok {
        return None;
    }
    let header_size = le32_at(buffer, DEX_HEADER_SIZE_OFF)?;
    let file_size = le32_at(buffer, DEX_FILE_SIZE_OFF)?;
    if header_size < 0x28 || header_size >= file_size {
        return None;
    }
    Some(u64::from(file_size))
}

/// `file_hint_djv` (`src/file_djv.c:37`): max literal 200 MiB.
pub const DJV_MAX: u64 = 200 * 1024 * 1024;
pub const HINT_DJV: FormatHint = FormatHint {
    extension: "djv",
    description: "DjVu",
    max_filesize: DJV_MAX,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"AT&TFORM",
};

fn be32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4)
        .map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}

/// Aceptacion de `header_check_djv`: `0 < size` y `size+12 <= max`;
/// devuelve el `calculated_file_size` (=size+12) a fijar.
pub fn djv_accept(buffer: &[u8]) -> Option<u64> {
    let size = u64::from(be32_at(buffer, 8)?);
    if size == 0 || size + 12 > DJV_MAX {
        None
    } else {
        Some(size + 12)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put32le(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }
    fn put32be(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_be_bytes());
    }

    #[test]
    fn hints_lote10() {
        assert_eq!(HINT_DCM.extension, "dcm");
        assert_eq!(
            HINT_DCM.description,
            "Digital Imaging and Communications in Medicine (DICOM)"
        );
        assert_eq!(HINT_DCM.sig_offset, 0x80);
        assert_eq!(HINT_DCM.signature, &DCM_HEADER);
        assert_eq!(HINT_DDF.extension, "ddf");
        assert_eq!(HINT_DDF.description, "Didson Data File");
        assert_eq!(DDF3_SIG, [b'D', b'D', b'F', 0x03]);
        assert_eq!(DDF4_SIG[3], 0x04);
        assert_eq!(DDF5_SIG[3], 0x05);
        assert_eq!(DDF_HEADER_SIZE, 512);
        assert_eq!(HINT_DEX.extension, "dex");
        assert_eq!(HINT_DEX.description, "Dalvik");
        assert_eq!(HINT_DEX.signature, b"dex\n");
        assert_eq!(HINT_DJV.extension, "djv");
        assert_eq!(HINT_DJV.description, "DjVu");
        assert_eq!(HINT_DJV.max_filesize, 200 * 1024 * 1024);
        assert_eq!(HINT_DJV.signature, b"AT&TFORM");
        for h in [HINT_DCM, HINT_DDF, HINT_DEX] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
        assert_eq!(HINT_DJV.recover, 1);
        assert_eq!(HINT_DJV.enable_by_default, 1);
    }

    #[test]
    fn aceptaciones_lote10() {
        let mut d = vec![0u8; 512];
        put32le(&mut d, DDF_BEAMS_OFF, 96);
        put32le(&mut d, DDF_SAMPLES_OFF, 512);
        assert!(ddf34_accept(&d));
        assert!(ddf5_accept(&d));
        put32le(&mut d, DDF_BEAMS_OFF, 64);
        assert!(!ddf34_accept(&d));
        assert!(ddf5_accept(&d));
        put32le(&mut d, DDF_SAMPLES_OFF, 4097);
        assert!(!ddf5_accept(&d));
        put32le(&mut d, DDF_SAMPLES_OFF, 4096);
        assert!(ddf5_accept(&d));

        let mut dt = vec![0u8; 512];
        let base = DDF_DATE_OFF;
        dt[base + 4] = b'-';
        dt[base + 7] = b'-';
        dt[base + 10] = b'_';
        assert!(ddf_date_ok(&dt));
        dt[base + 10] = b'-';
        assert!(!ddf_date_ok(&dt));

        let mut x = vec![0u8; 112];
        x[0..4].copy_from_slice(b"dex\n");
        x[4] = b'0';
        x[5] = b'3';
        x[6] = b'9';
        x[7] = 0;
        put32le(&mut x, DEX_FILE_SIZE_OFF, 1000);
        put32le(&mut x, DEX_HEADER_SIZE_OFF, 0x70);
        assert_eq!(dex_accept(&x), Some(1000));
        put32le(&mut x, DEX_HEADER_SIZE_OFF, 0x27);
        assert_eq!(dex_accept(&x), None);
        put32le(&mut x, DEX_HEADER_SIZE_OFF, 1000);
        assert_eq!(dex_accept(&x), None);
        x[5] = b'x';
        assert_eq!(dex_accept(&x), None);

        let mut j = [0u8; 12];
        j[0..8].copy_from_slice(b"AT&TFORM");
        put32be(&mut j, 8, 100);
        assert_eq!(djv_accept(&j), Some(112));
        put32be(&mut j, 8, 0);
        assert_eq!(djv_accept(&j), None);
        put32be(&mut j, 8, (DJV_MAX - 12) as u32);
        assert_eq!(djv_accept(&j), Some(DJV_MAX));
        put32be(&mut j, 8, (DJV_MAX - 11) as u32);
        assert_eq!(djv_accept(&j), None);
    }
}
