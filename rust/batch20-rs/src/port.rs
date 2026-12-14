//! Puerto Rust de `src/file_fdb.c`, `src/file_fds.c`,
//! `src/file_fh10.c` y `src/file_fh5.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch19-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `fdb`: firma en offset 5; guarda seca si el viejo ya es fdb
//!   (return 0 sin header_ignored, como el C).
//! - `fds`: firma FDS\x1a; calc = 16 + numsides*65500, min=16, Size.
//!   `enable_by_default=0`.
//! - `fh10`: firma Freehand10 de 36B; min=4096 ANTES de extension
//!   en el C (orden observable solo via el reset stub).
//! - `fh5`: firma AGD1...; check exige be32(datalen@8)>=12;
//!   calc=datalen, min=4096, file_check propio con clamp +4096.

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

/// `file_hint_fdb` (`src/file_fdb.c:37`).
pub const FDB_HEADER: [u8; 7] = [0x00, 0x00, 0x00, 0x5c, 0xa0, 0x83, 0x02];
pub const HINT_FDB: FormatHint = FormatHint {
    extension: "fdb",
    description: "Microsoft Dynamics NAV (MS Navision)",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 5,
    signature: &FDB_HEADER,
};

/// `file_hint_fds` (`src/file_fds.c:38`): enable_by_default=0.
pub const FDS_HEADER: [u8; 4] = [b'F', b'D', b'S', 0x1A];
pub const HINT_FDS: FormatHint = FormatHint {
    extension: "fds",
    description: "fwNES Disk Image (with header)",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 0,
    sig_offset: 0,
    signature: &FDS_HEADER,
};

/// `calculated_file_size = 16 + numsides*65500` (`src/file_fds.c:62`):
/// `numsides` es el byte en offset 4 (packed tras ident[4]).
pub fn fds_calculated(buffer: &[u8]) -> Option<u64> {
    buffer
        .get(4)
        .map(|&n| 16 + u64::from(n) * 65500)
}

/// `file_hint_fh10` (`src/file_fh10.c:39`).
pub const FH10_HEADER: [u8; 36] = [
    0x1c, 0x01, 0x00, 0x00, 0x02, 0x00, 0x04, 0x1c,
    0x01, 0x14, 0x00, 0x02, 0x00, 0x14, 0x1c, 0x01,
    0x16, 0x00, 0x02, 0x00, 0x08, 0x1c, 0x01, 0x1e,
    0x00, 0x0a, b'F', b'r', b'e', b'e', b'H', b'a',
    b'n', b'd', b'1', b'0',
];
pub const HINT_FH10: FormatHint = FormatHint {
    extension: "fh10",
    description: "Macromedia Freehand 10",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &FH10_HEADER,
};
/// `min_filesize=4096` de `header_check_fh10`.
pub const FH10_MIN: u64 = 4096;

/// `file_hint_fh5` (`src/file_fh5.c:46`).
pub const FH5_HEADER: [u8; 8] = [0x41, 0x47, 0x44, 0x31, 0xbe, 0xb8, 0xbb, 0xce];
pub const HINT_FH5: FormatHint = FormatHint {
    extension: "fh5",
    description: "Macromedia Freehand 5",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &FH5_HEADER,
};
/// `sizeof(struct fh5_header_s)` packed = 12 y `min_filesize=4096`.
pub const FH5_HEADER_SIZE: u64 = 12;
pub const FH5_MIN: u64 = 4096;

fn be32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4)
        .map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}

/// Aceptacion de `header_check_fh5`: `be32(datalen@8) >= 12`;
/// devuelve el calc a fijar (=datalen).
pub fn fh5_accept(buffer: &[u8]) -> Option<u64> {
    let datalen = be32_at(buffer, 8)?;
    if u64::from(datalen) < FH5_HEADER_SIZE {
        None
    } else {
        Some(u64::from(datalen))
    }
}

/// `file_check_fh5` puro (`src/file_fh5.c:61`): clamp con margen 4096.
pub fn fh5_file_size(file_size: u64, calc: u64) -> u64 {
    if file_size < calc {
        0
    } else if file_size > calc + 4096 {
        calc + 4096
    } else {
        file_size
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put32be(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_be_bytes());
    }

    #[test]
    fn hints_lote20() {
        assert_eq!(HINT_FDB.extension, "fdb");
        assert_eq!(HINT_FDB.description, "Microsoft Dynamics NAV (MS Navision)");
        assert_eq!(HINT_FDB.sig_offset, 5);
        assert_eq!(HINT_FDB.signature, &FDB_HEADER);
        assert_eq!(HINT_FDS.extension, "fds");
        assert_eq!(HINT_FDS.description, "fwNES Disk Image (with header)");
        assert_eq!(HINT_FDS.enable_by_default, 0);
        assert_eq!(HINT_FDS.signature, &FDS_HEADER);
        assert_eq!(HINT_FH10.extension, "fh10");
        assert_eq!(HINT_FH10.description, "Macromedia Freehand 10");
        assert_eq!(HINT_FH10.signature, &FH10_HEADER);
        assert_eq!(HINT_FH10.signature.len(), 36);
        assert_eq!(&HINT_FH10.signature[26..], b"FreeHand10");
        assert_eq!(FH10_MIN, 4096);
        assert_eq!(HINT_FH5.extension, "fh5");
        assert_eq!(HINT_FH5.description, "Macromedia Freehand 5");
        assert_eq!(HINT_FH5.signature, &FH5_HEADER);
        assert_eq!(FH5_MIN, 4096);
        assert_eq!(FH5_HEADER_SIZE, 12);
        for h in [HINT_FDB, HINT_FH10, HINT_FH5] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
        assert_eq!(HINT_FDS.recover, 1);
        assert_eq!(HINT_FDS.max_filesize, PHOTOREC_MAX_FILE_SIZE);
    }

    #[test]
    fn aceptaciones_lote20() {
        let mut f = [0u8; 5];
        f[0..4].copy_from_slice(b"FDS\x1a");
        f[4] = 2;
        assert_eq!(fds_calculated(&f), Some(16 + 2 * 65500));
        f[4] = 0;
        assert_eq!(fds_calculated(&f), Some(16));
        assert_eq!(fds_calculated(&[0u8; 4]), None);

        let mut h = [0u8; 12];
        put32be(&mut h, 8, 12);
        assert_eq!(fh5_accept(&h), Some(12));
        put32be(&mut h, 8, 11);
        assert_eq!(fh5_accept(&h), None);
        put32be(&mut h, 8, 100000);
        assert_eq!(fh5_accept(&h), Some(100000));
        assert_eq!(fh5_accept(&[0u8; 8]), None);
        assert_eq!(fh5_file_size(50, 100), 0);
        assert_eq!(fh5_file_size(100, 100), 100);
        assert_eq!(fh5_file_size(100 + 4096, 100), 100 + 4096);
        assert_eq!(fh5_file_size(100 + 4097, 100), 100 + 4096);
    }
}
