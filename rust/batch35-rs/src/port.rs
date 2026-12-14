//! Puerto Rust de `src/file_mcd.c`, `src/file_mdb.c`,
//! `src/file_mdf.c` y `src/file_mdp.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch34-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `mcd`: firma "VectorWorks" en 0x0e; check exige ceros en 0,1.
//! - `mdb`/`accdb`: firmas Jet/ACE de 20B en 0; sin chequeo.
//!   (`file_mdb.c` portada completa: DOS hints, 148+2 unidades.)
//! - `mdf`: firma 010f0000; patron completo de 28B (0x16=0x01).
//! - `mdp`: firma "mdipack"; calc=le32(val1@12)+le32(val2@16)+20,
//!   sin chequeo previo. Size compartido.
//! Nota: `file_mfa.c`/`file_mfg.c` (footer propio) y
//! `file_mft.c` (rename NTFS + calc con blocksize) van en el
//! lote 36; este lote toma los cuatro siguientes a `mb` en
//! orden alfabetico (mcd, mdb, mdf, mdp).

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

fn le32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

/// `file_hint_mcd` (`src/file_mcd.c:36`).
pub const HINT_MCD: FormatHint = FormatHint {
    extension: "mcd",
    description: "VectorWorks",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0x0e,
    signature: b"VectorWorks",
};

/// Aceptacion de `header_check_mcd`: ceros en bytes 0 y 1.
pub fn mcd_accept(buffer: &[u8]) -> bool {
    buffer.get(0) == Some(&0) && buffer.get(1) == Some(&0)
}

/// `file_hint_mdb` (`src/file_mdb.c:39`).
pub const MDB_HEADER: [u8; 20] = [
    0x00, 0x01, 0x00, 0x00, b'S', b't', b'a', b'n', b'd', b'a', b'r', b'd',
    b' ', b'J', b'e', b't', b' ', b'D', b'B', 0x00,
];
pub const HINT_MDB: FormatHint = FormatHint {
    extension: "mdb",
    description: "Access Data Base",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &MDB_HEADER,
};
/// `file_hint_accdb` (`src/file_mdb.c:48`).
pub const ACCDB_HEADER: [u8; 20] = [
    0x00, 0x01, 0x00, 0x00, b'S', b't', b'a', b'n', b'd', b'a', b'r', b'd',
    b' ', b'A', b'C', b'E', b' ', b'D', b'B', 0x00,
];
pub const HINT_ACCDB: FormatHint = FormatHint {
    extension: "accdb",
    description: "Access Data Base",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &ACCDB_HEADER,
};

/// `file_hint_mdf` (`src/file_mdf.c:38`).
pub const MDF_HEADER: [u8; 4] = [0x01, 0x0f, 0x00, 0x00];
pub const HINT_MDF: FormatHint = FormatHint {
    extension: "mdf",
    description: "Microsoft SQL Server Master Database File",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &MDF_HEADER,
};

/// Aceptacion de `header_check_mdf`: patron de 28 bytes; a
/// diferencia de ldf (batch31), 0x16 vale 0x01 aqui.
pub fn mdf_accept(buffer: &[u8]) -> bool {
    let pat_ok = |off: usize, want: u8| buffer.get(off) == Some(&want);
    pat_ok(0x00, 0x01) && pat_ok(0x01, 0x0f) && pat_ok(0x02, 0x00) && pat_ok(0x03, 0x00)
        && pat_ok(0x08, 0x00) && pat_ok(0x09, 0x00) && pat_ok(0x0a, 0x00) && pat_ok(0x0b, 0x00)
        && pat_ok(0x0c, 0x00) && pat_ok(0x0d, 0x00) && pat_ok(0x0e, 0x00) && pat_ok(0x0f, 0x00)
        && pat_ok(0x10, 0x00) && pat_ok(0x11, 0x00) && pat_ok(0x12, 0x00) && pat_ok(0x13, 0x00)
        && pat_ok(0x14, 0x00) && pat_ok(0x15, 0x00) && pat_ok(0x16, 0x01) && pat_ok(0x17, 0x00)
        && pat_ok(0x18, 0x63) && pat_ok(0x19, 0x00) && pat_ok(0x1A, 0x00) && pat_ok(0x1B, 0x00)
}

/// `file_hint_mdp` (`src/file_mdp.c:38`).
pub const HINT_MDP: FormatHint = FormatHint {
    extension: "mdp",
    description: "MediBang Paint Pro",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"mdipack",
};
/// `sizeof(struct mdp_header)` packed = 8+4+4+4 = 20.
pub const MDP_HEADER_SIZE: usize = 20;

/// Calc de `header_check_mdp`: le32(val1@12)+le32(val2@16)+20.
pub fn mdp_calc(buffer: &[u8]) -> Option<u64> {
    let v1 = u64::from(le32_at(buffer, 12)?);
    let v2 = u64::from(le32_at(buffer, 16)?);
    Some(v1 + v2 + 20)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put32le(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }

    #[test]
    fn hints_lote35() {
        assert_eq!(HINT_MCD.extension, "mcd");
        assert_eq!(HINT_MCD.description, "VectorWorks");
        assert_eq!(HINT_MCD.sig_offset, 0x0e);
        assert_eq!(HINT_MCD.signature, b"VectorWorks");
        assert_eq!(HINT_MCD.signature.len(), 11);
        assert_eq!(HINT_MDB.extension, "mdb");
        assert_eq!(HINT_MDB.description, "Access Data Base");
        assert_eq!(HINT_MDB.signature, &MDB_HEADER);
        assert_eq!(MDB_HEADER.len(), 20);
        assert_eq!(HINT_ACCDB.extension, "accdb");
        assert_eq!(HINT_ACCDB.description, "Access Data Base");
        assert_eq!(HINT_ACCDB.signature, &ACCDB_HEADER);
        assert_eq!(MDF_HEADER, [0x01, 0x0f, 0x00, 0x00]);
        assert_eq!(HINT_MDF.extension, "mdf");
        assert_eq!(HINT_MDF.description, "Microsoft SQL Server Master Database File");
        assert_eq!(HINT_MDP.extension, "mdp");
        assert_eq!(HINT_MDP.description, "MediBang Paint Pro");
        assert_eq!(HINT_MDP.signature, b"mdipack");
        assert_eq!(MDP_HEADER_SIZE, 20);
        for h in [HINT_MCD, HINT_MDB, HINT_ACCDB, HINT_MDF, HINT_MDP] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    #[test]
    fn aceptaciones_lote35() {
        // mcd
        let mut c = vec![0u8; 0x19];
        c[0x0e..0x0e + 11].copy_from_slice(b"VectorWorks");
        assert!(mcd_accept(&c));
        c[1] = 1;
        assert!(!mcd_accept(&c));

        // mdf: buffer valido con 0x16=0x01 (no 0x02 como ldf)
        let mut d = vec![0xAAu8; 0x1c];
        d[0x00] = 0x01;
        d[0x01] = 0x0f;
        d[0x02] = 0x00;
        d[0x03] = 0x00;
        // 04..07 libres (quedan 0xAA)
        for i in 0x08..0x1c {
            d[i] = 0x00;
        }
        d[0x16] = 0x01;
        d[0x18] = 0x63;
        assert!(mdf_accept(&d));
        d[0x16] = 0x02; // variante ldf: debe rechazar aqui
        assert!(!mdf_accept(&d));

        // mdp: calc = val1+val2+20
        let mut p = vec![0u8; 20];
        p[0..8].copy_from_slice(b"mdipack\x00");
        put32le(&mut p, 12, 100);
        put32le(&mut p, 16, 50);
        assert_eq!(mdp_calc(&p), Some(170));
        assert_eq!(mdp_calc(&[0u8; 8]), None);
    }
}
