//! Puerto Rust de `src/file_ecryptfs.c`, `src/file_edb.c`,
//! `src/file_elf.c` y `src/file_emf.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch15-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `ecryptfs`: firma de 2 ceros (casi nula); check exige
//!   `marker1^marker2==0x3c81b7f5` (be32@8,@12) y size>=21 (packed);
//!   fija min=calc=size BE y file_check propio con clamp +1MiB.
//! - `edb`: firma en offset 4; guarda por hint+file_size==4096
//!   (return 0 seco, sin header_ignored porque no hay file_check).
//! - `elf`: CUATRO firmas 32/64 LSB/MSB; checks exigen
//!   `e_version==1` y fijan min=max(phoff,shoff) en su endianness.
//! - `emf`: firma ` EMF` en 0x28; check exige EMR_HEADER@0,
//!   nBytes>=88, sReserved==0, atom_size>=0x34 mult.4; fija calc y
//!   su data_check (bucle de registros con EOF/error).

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

fn be32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4)
        .map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}
fn be64_at(b: &[u8], off: usize) -> Option<u64> {
    b.get(off..off + 8).map(|s| {
        u64::from_be_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]])
    })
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
fn le16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2)
        .map(|s| u16::from_le_bytes([s[0], s[1]]))
}
fn be16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2)
        .map(|s| u16::from_be_bytes([s[0], s[1]]))
}

/// `file_hint_ecryptfs` (`src/file_ecryptfs.c:38`).
pub const HINT_ECRYPTFS: FormatHint = FormatHint {
    extension: "eCryptfs",
    description: "Encrypted file by eCryptfs",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &[0, 0],
};
/// `sizeof(struct ecrypfs_header)` packed: 8+4+4+1+1+1+4 = 23? El C
/// lo usa como umbral de size; verificado: packed = 8+4+4+1+1+1+4.
pub const ECRYPTFS_HEADER_SIZE: u64 = 23;
/// XOR de markers exigido (`src/file_ecryptfs.c:84`).
pub const ECRYPTFS_MARKER_XOR: u32 = 0x3c81_b7f5;

/// Aceptacion de `header_check_ecryptfs`: devuelve el
/// unencrypted_file_size (be64@0) si el XOR casa y size>=23.
pub fn ecryptfs_accept(buffer: &[u8]) -> Option<u64> {
    let m1 = be32_at(buffer, 8)?;
    let m2 = be32_at(buffer, 12)?;
    if (m1 ^ m2) != ECRYPTFS_MARKER_XOR {
        return None;
    }
    let size = be64_at(buffer, 0)?;
    if size < ECRYPTFS_HEADER_SIZE {
        None
    } else {
        Some(size)
    }
}

/// `file_check_ecryptfs` puro (`src/file_ecryptfs.c:67`):
/// file_size < calc -> 0; > calc+1MiB -> calc+1MiB; si no, intacto.
pub fn ecryptfs_file_size(file_size: u64, calc: u64) -> u64 {
    if file_size < calc {
        0
    } else if file_size > calc + 1024 * 1024 {
        calc + 1024 * 1024
    } else {
        file_size
    }
}

/// `file_hint_edb` (`src/file_edb.c:38`).
pub const EDB_MAGIC: [u8; 8] = [0xef, 0xcd, 0xab, 0x89, 0x20, 0x06, 0x00, 0x00];
pub const HINT_EDB: FormatHint = FormatHint {
    extension: "edb",
    description: "Exchange Database",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 4,
    signature: &EDB_MAGIC,
};

/// `file_hint_elf` (`src/file_elf.c:38`): max literal 10 MiB.
pub const ELF_MAX: u64 = 10 * 1024 * 1024;
pub const HINT_ELF: FormatHint = FormatHint {
    extension: "elf",
    description: "Executable and Linking Format",
    max_filesize: ELF_MAX,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"\x7fELF\x01\x01", // primera de 4 (ver lib.rs)
};
/// Las 4 firmas ELF (`src/file_elf.c:228`): clase 1/2 x LSB/MSB.
pub const ELF_SIGS: [[u8; 6]; 4] = [
    [0x7f, b'E', b'L', b'F', 0x01, 0x01],
    [0x7f, b'E', b'L', b'F', 0x01, 0x02],
    [0x7f, b'E', b'L', b'F', 0x02, 0x01],
    [0x7f, b'E', b'L', b'F', 0x02, 0x02],
];
/// Offsets medidos: e_version@20 en ambos; 32b phoff@28 shoff@32;
/// 64b phoff@32 shoff@40.
pub const ELF32_VERSION_OFF: usize = 20;
pub const ELF32_PHOFF_OFF: usize = 28;
pub const ELF32_SHOFF_OFF: usize = 32;
pub const ELF64_PHOFF_OFF: usize = 32;
pub const ELF64_SHOFF_OFF: usize = 40;

/// min_filesize de los checks ELF: max(phoff, shoff) en su endian;
/// `None` si e_version != 1 (o buffer corto).
pub fn elf32_lsb_min(buffer: &[u8]) -> Option<u64> {
    if le32_at(buffer, ELF32_VERSION_OFF) != Some(1) {
        return None;
    }
    Some(u64::from(le32_at(buffer, ELF32_PHOFF_OFF)?).max(u64::from(le32_at(buffer, ELF32_SHOFF_OFF)?)))
}
pub fn elf32_msb_min(buffer: &[u8]) -> Option<u64> {
    if be32_at(buffer, ELF32_VERSION_OFF) != Some(1) {
        return None;
    }
    Some(u64::from(be32_at(buffer, ELF32_PHOFF_OFF)?).max(u64::from(be32_at(buffer, ELF32_SHOFF_OFF)?)))
}
pub fn elf64_lsb_min(buffer: &[u8]) -> Option<u64> {
    if le32_at(buffer, ELF32_VERSION_OFF) != Some(1) {
        return None;
    }
    Some(le64_at(buffer, ELF64_PHOFF_OFF)?.max(le64_at(buffer, ELF64_SHOFF_OFF)?))
}
pub fn elf64_msb_min(buffer: &[u8]) -> Option<u64> {
    if be32_at(buffer, ELF32_VERSION_OFF) != Some(1) {
        return None;
    }
    Some(be64_at(buffer, ELF64_PHOFF_OFF)?.max(be64_at(buffer, ELF64_SHOFF_OFF)?))
}

/// `file_hint_emf` (`src/file_emf.c:41`).
pub const EMF_SIGN: &[u8] = b" EMF";
pub const HINT_EMF: FormatHint = FormatHint {
    extension: "emf",
    description: "Windows Enhanced MetaFile",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0x28,
    signature: EMF_SIGN,
};
/// `EMR_HEADER=1`, `EMR_EOF=14` (`src/file_emf.c:85,98`).
pub const EMR_HEADER: u32 = 1;
pub const EMR_EOF: u32 = 14;
/// `sizeof(struct EMF_HDR)` packed = 88, atom_size minimo 0x34.
pub const EMF_HEADER_SIZE: usize = 88;

/// Aceptacion de `header_check_emf`: devuelve el atom_size inicial
/// (le32@4) si todo casa: firma EMR_HEADER en 0, nBytes>=88@48,
/// sReserved==0@58 (le16), atom>=0x34 y mult.4.
pub fn emf_accept(buffer: &[u8]) -> Option<u64> {
    if buffer.len() < EMF_HEADER_SIZE {
        return None;
    }
    if le32_at(buffer, 0) != Some(EMR_HEADER) {
        return None;
    }
    if le32_at(buffer, 48).unwrap_or(0) < 88 {
        return None;
    }
    if le16_at(buffer, 58) != Some(0) {
        return None;
    }
    let atom = le32_at(buffer, 4)?;
    if atom < 0x34 || atom % 4 != 0 {
        return None;
    }
    Some(u64::from(atom))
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
    fn put64le(b: &mut [u8], off: usize, v: u64) {
        b[off..off + 8].copy_from_slice(&v.to_le_bytes());
    }
    fn put64be(b: &mut [u8], off: usize, v: u64) {
        b[off..off + 8].copy_from_slice(&v.to_be_bytes());
    }

    #[test]
    fn hints_lote16() {
        assert_eq!(HINT_ECRYPTFS.extension, "eCryptfs");
        assert_eq!(HINT_ECRYPTFS.description, "Encrypted file by eCryptfs");
        assert_eq!(HINT_ECRYPTFS.signature, &[0, 0]);
        assert_eq!(ECRYPTFS_HEADER_SIZE, 23);
        assert_eq!(HINT_EDB.extension, "edb");
        assert_eq!(HINT_EDB.description, "Exchange Database");
        assert_eq!(HINT_EDB.sig_offset, 4);
        assert_eq!(HINT_EDB.signature, &EDB_MAGIC);
        assert_eq!(HINT_ELF.extension, "elf");
        assert_eq!(HINT_ELF.description, "Executable and Linking Format");
        assert_eq!(HINT_ELF.max_filesize, 10 * 1024 * 1024);
        assert_eq!(ELF_SIGS.len(), 4);
        assert_eq!(ELF_SIGS[0], [0x7f, b'E', b'L', b'F', 0x01, 0x01]);
        assert_eq!(ELF_SIGS[3], [0x7f, b'E', b'L', b'F', 0x02, 0x02]);
        assert_eq!(HINT_EMF.extension, "emf");
        assert_eq!(HINT_EMF.description, "Windows Enhanced MetaFile");
        assert_eq!(HINT_EMF.sig_offset, 0x28);
        assert_eq!(HINT_EMF.signature, b" EMF");
        assert_eq!(EMF_HEADER_SIZE, 88);
        for h in [HINT_ECRYPTFS, HINT_EDB, HINT_EMF] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
        assert_eq!(HINT_ELF.recover, 1);
        assert_eq!(HINT_ELF.enable_by_default, 1);
    }

    #[test]
    fn aceptaciones_lote16() {
        let mut e = [0u8; 23];
        put64be(&mut e, 0, 1000);
        put32be(&mut e, 8, 0x11111111);
        put32be(&mut e, 12, 0x11111111 ^ ECRYPTFS_MARKER_XOR);
        assert_eq!(ecryptfs_accept(&e), Some(1000));
        put32be(&mut e, 12, 0);
        assert_eq!(ecryptfs_accept(&e), None);
        put32be(&mut e, 12, 0x11111111 ^ ECRYPTFS_MARKER_XOR);
        put64be(&mut e, 0, 22);
        assert_eq!(ecryptfs_accept(&e), None);
        assert_eq!(ecryptfs_file_size(500, 1000), 0);
        assert_eq!(ecryptfs_file_size(1000, 1000), 1000);
        assert_eq!(ecryptfs_file_size(1000 + 1024 * 1024, 1000), 1000 + 1024 * 1024);
        assert_eq!(ecryptfs_file_size(1000 + 1024 * 1024 + 1, 1000), 1000 + 1024 * 1024);

        let mut f32 = [0u8; 52];
        put32le(&mut f32, ELF32_VERSION_OFF, 1);
        put32le(&mut f32, ELF32_PHOFF_OFF, 52);
        put32le(&mut f32, ELF32_SHOFF_OFF, 100);
        assert_eq!(elf32_lsb_min(&f32), Some(100));
        put32le(&mut f32, ELF32_VERSION_OFF, 2);
        assert_eq!(elf32_lsb_min(&f32), None);
        let mut f32b = [0u8; 52];
        put32be(&mut f32b, ELF32_VERSION_OFF, 1);
        put32be(&mut f32b, ELF32_PHOFF_OFF, 200);
        put32be(&mut f32b, ELF32_SHOFF_OFF, 60);
        assert_eq!(elf32_msb_min(&f32b), Some(200));

        let mut f64 = [0u8; 64];
        put32le(&mut f64, ELF32_VERSION_OFF, 1);
        put64le(&mut f64, ELF64_PHOFF_OFF, 64);
        put64le(&mut f64, ELF64_SHOFF_OFF, 5000);
        assert_eq!(elf64_lsb_min(&f64), Some(5000));
        let mut f64b = [0u8; 64];
        put32be(&mut f64b, ELF32_VERSION_OFF, 1);
        put64be(&mut f64b, ELF64_PHOFF_OFF, 9000);
        put64be(&mut f64b, ELF64_SHOFF_OFF, 64);
        assert_eq!(elf64_msb_min(&f64b), Some(9000));
        assert_eq!(elf64_msb_min(&[0u8; 30]), None);

        let mut m = vec![0u8; 88];
        put32le(&mut m, 0, EMR_HEADER);
        put32le(&mut m, 4, 0x34);
        put32le(&mut m, 48, 88);
        // sReserved@58 ya es 0
        assert_eq!(emf_accept(&m), Some(0x34));
        put32le(&mut m, 48, 87);
        assert_eq!(emf_accept(&m), None);
        put32le(&mut m, 48, 88);
        m[58] = 1;
        assert_eq!(emf_accept(&m), None);
        m[58] = 0;
        put32le(&mut m, 4, 0x35);
        assert_eq!(emf_accept(&m), None);
        put32le(&mut m, 4, 0x30);
        assert_eq!(emf_accept(&m), None);
    }
}
