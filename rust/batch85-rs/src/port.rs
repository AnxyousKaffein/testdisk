//! Puerto Rust de `src/file_1cd.c`, `src/file_3dm.c`,
//! `src/file_3ds.c`, `src/file_7z.c`, `src/file_DB.c`,
//! `src/file_ab.c`, `src/file_abr.c` y `src/file_acb.c`:
//! safe Rust; `lib.rs` exporta bajo los nombres C las hints y
//! checks equivalentes para verificacion (patron batch84).

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;

/// Tabla pura de una hint (`filegen.h` file_hint_t).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormatHint {
    pub extension: &'static str,
    pub description: &'static str,
    pub max_filesize: u64,
    pub recover: i32,
    pub enable_by_default: u32,
}

/// `file_hint_1cd`.
pub const HINT_1CD: FormatHint = FormatHint {
    extension: "1cd",
    description: "Russian Finance 1C:Enterprise 8",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_3dm`.
pub const HINT_3DM: FormatHint = FormatHint {
    extension: "3dm",
    description: "Rhino / openNURBS",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_3ds`.
pub const HINT_3DS: FormatHint = FormatHint {
    extension: "3ds",
    description: "3d Studio",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_7z`.
pub const HINT_7Z: FormatHint = FormatHint {
    extension: "7z",
    description: "7zip archive file",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_DB` (descripcion vacia en el C).
pub const HINT_DB: FormatHint = FormatHint {
    extension: "DB",
    description: "",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_addressbook` (fichero `file_ab.c`).
pub const HINT_AB: FormatHint = FormatHint {
    extension: "ab",
    description: "MAC Address Book",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_abr`.
pub const HINT_ABR: FormatHint = FormatHint {
    extension: "abr",
    description: "Adobe Brush",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_acb` (max propio 100MiB).
pub const HINT_ACB: FormatHint = FormatHint {
    extension: "acb",
    description: "Adobe Color Book",
    max_filesize: 100 * 1024 * 1024,
    recover: 1,
    enable_by_default: 1,
};

/// Firmas registradas.
pub const SIG_1CD: [u8; 9] = [b'1', b'C', b'D', b'B', b'M', b'S', b'V', b'8', 0x08];
pub const SIG_3DS: [u8; 4] = [0x02, 0x00, 0x0a, 0x00];
pub const SIG_7Z: [u8; 6] = [b'7', b'z', 0xbc, 0xaf, 0x27, 0x1c];
pub const SIG_DB: [u8; 6] = [0x19, 0x01, 0x00, 0x08, 0x02, 0x20];
pub const SIG_ABR: [u8; 11] = [0x00, 0x02, b'8', b'B', b'I', b'M', b's', b'a', b'm', b'p', 0x00];
pub const SIG_ACB: [u8; 7] = [b'8', b'B', b'C', b'B', 0x00, 0x01, 0x0b];

fn le32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}
fn be32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4).map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}
fn le64_at(b: &[u8], off: usize) -> Option<u64> {
    b.get(off..off + 8)
        .map(|s| u64::from_le_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]]))
}

/// `header_check_1cd` puro: calc = size<<12 si size != 0.
pub fn accept_1cd(buffer: &[u8]) -> Option<u64> {
    let size = le32_at(buffer, 12)?;
    if size == 0 {
        return None;
    }
    Some((size as u64) << 12)
}

/// `header_check_3dm` puro: tras 24 espacios debe haber digito.
pub fn accept_3dm(buffer: &[u8]) -> bool {
    let mut i = 24usize;
    while i < buffer.len() && buffer[i] == b' ' {
        i += 1;
    }
    i < buffer.len() && buffer[i].is_ascii_digit()
}

/// `header_check_3ds` puro: 4d4d, 16/17 = 3d3d, next_chunk > 0x12.
pub fn accept_3ds(buffer: &[u8]) -> Option<u64> {
    if buffer.len() < 0x12 {
        return None;
    }
    if buffer[0] != 0x4d || buffer[1] != 0x4d || buffer[0x10] != 0x3d || buffer[0x11] != 0x3d {
        return None;
    }
    let fs = u64::from(le32_at(buffer, 2)?);
    if fs <= 0x12 {
        return None;
    }
    Some(fs)
}

/// `header_check_7z` puro: major==0, nextHeaderSize!=0, topes.
pub fn accept_7z(buffer: &[u8]) -> Option<u64> {
    if buffer.len() < 32 || buffer.get(6) != Some(&0) {
        return None;
    }
    let hdr_size = le64_at(buffer, 20)?;
    if hdr_size == 0 {
        return None;
    }
    let hdr_off = le64_at(buffer, 12)?;
    if hdr_off > 0x7000_0000_0000_0000 || hdr_size > 0x7000_0000_0000_0000 {
        return None;
    }
    Some(hdr_off + hdr_size + 12 + 20)
}

/// `ab_header` valido (magic LJ?0 + size be32 >= 8).
pub fn ab_valid(buffer: &[u8]) -> Option<u32> {
    if buffer.len() < 8 || buffer[0] != b'L' || buffer[1] != b'J' || buffer[3] != 0 {
        return None;
    }
    let length = be32_at(buffer, 4)?;
    if length < 8 {
        return None;
    }
    Some(length)
}

/// `data_check_addressbook` paso: valida el bloque en `off`.
pub fn ab_block_ok(buffer: &[u8], off: usize) -> Option<u32> {
    if off + 8 > buffer.len() {
        return None;
    }
    ab_valid(&buffer[off..])
}

/// Avance `data_check_abr`: siguiente bloque 8BIM o None (STOP).
pub fn abr_block_ok(buffer: &[u8], off: usize) -> Option<u64> {
    if off + 12 > buffer.len() || &buffer[off..off + 4] != b"8BIM" {
        return None;
    }
    Some(12 + u64::from(be32_at(buffer, off + 8)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote85() {
        assert_eq!(HINT_1CD.description, "Russian Finance 1C:Enterprise 8");
        assert_eq!(HINT_DB.description, "");
        assert_eq!(HINT_ACB.max_filesize, 100 * 1024 * 1024);
        assert_eq!(HINT_AB.extension, "ab");
        assert_eq!(SIG_1CD.len(), 9);
        assert_eq!(SIG_ABR.len(), 11);

        let mut b = vec![0u8; 32];
        b[12..16].copy_from_slice(&7u32.to_le_bytes());
        assert_eq!(accept_1cd(&b), Some(7 << 12));
        b[12..16].copy_from_slice(&0u32.to_le_bytes());
        assert_eq!(accept_1cd(&b), None);

        let mut m = vec![0u8; 64];
        m[24] = b' ';
        m[25] = b'5';
        assert!(accept_3dm(&m));
        m[25] = b'x';
        assert!(!accept_3dm(&m));

        let mut s = vec![0u8; 32];
        s[0] = 0x4d; s[1] = 0x4d; s[0x10] = 0x3d; s[0x11] = 0x3d;
        s[2..6].copy_from_slice(&100u32.to_le_bytes());
        assert_eq!(accept_3ds(&s), Some(100));

        let mut z = vec![0u8; 64];
        z[..6].copy_from_slice(&SIG_7Z);
        z[12..20].copy_from_slice(&100u64.to_le_bytes());
        z[20..28].copy_from_slice(&50u64.to_le_bytes());
        assert_eq!(accept_7z(&z), Some(100 + 50 + 32));

        let mut a = vec![0u8; 32];
        a[0] = b'L'; a[1] = b'J'; a[2] = 0x1a; a[3] = 0;
        a[4..8].copy_from_slice(&16u32.to_be_bytes());
        assert_eq!(ab_valid(&a), Some(16));
    }
}
