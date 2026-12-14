//! Puerto Rust de `src/file_d2s.c`, `src/file_dad.c`,
//! `src/file_dbf.c` y `src/file_dbn.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch8-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `d2s`: firma de 8B en 0; check exige `le32(size@8) >= 20`
//!   (sizeof packed), fija calc + Size + `file_rename_d2s` propio.
//! - `dad`: firma `"DHAV"`; check exige `size>=16` y NO estar en
//!   continuacion del mismo formato (si lo esta, `header_ignored`);
//!   fija min=size y si blocksize>=16 su `data_check_dad` (bucle
//!   DHAV) + `file_check_size_max` compartido.
//! - `dbf`: firma de 1B `0x03`; check valida fecha YY/MM/DD y ceros
//!   en 12..28,30,31; `enable_by_default=0` (unico del lote).
//! - `dbn`: firma `"File created on "` (16B); check busca
//!   `"[HEADER]"` (8B) en los primeros 512B (td_memmem).

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;
/// `DC_CONTINUE=1`, `DC_STOP=2` (`src/filegen.h:45`).
pub const DC_CONTINUE: i32 = 1;
pub const DC_STOP: i32 = 2;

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

/// `file_hint_d2s` (`src/file_d2s.c:37`).
pub const D2S_HEADER: [u8; 8] = [0x55, 0xaa, 0x55, 0xaa, 0x60, 0x00, 0x00, 0x00];
pub const HINT_D2S: FormatHint = FormatHint {
    extension: "d2s",
    description: "Diablo II",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &D2S_HEADER,
};
/// `sizeof(struct d2s_header)` packed: 8+4+4+4.
pub const D2S_HEADER_SIZE: u64 = 20;

fn le32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

/// Aceptacion de `header_check_d2s`: `le32(size@8) >= 20`;
/// devuelve el `calculated_file_size` a fijar.
pub fn d2s_accept(buffer: &[u8]) -> Option<u64> {
    let size = le32_at(buffer, 8)?;
    if u64::from(size) < D2S_HEADER_SIZE {
        None
    } else {
        Some(u64::from(size))
    }
}

/// `file_hint_dad` (`src/file_dad.c:37`).
pub const HINT_DAD: FormatHint = FormatHint {
    extension: "dad",
    description: "Micae DVR",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"DHAV",
};
/// Magic de bloque `le32(0x56414844)` = "DHAV" LE (`src/file_dad.c:72`).
pub const DAD_BLOCK_MAGIC: u32 = 0x5641_4844;
/// `sizeof(struct dad_header)` packed: 4+4+4+4.
pub const DAD_HEADER_SIZE: u64 = 16;

/// Aceptacion de `header_check_dad` (parte pura): `le32(size@12)>=16`;
/// devuelve el `min_filesize` (=size) a fijar. La guarda de
/// continuacion (file_stat/file_check/calc==file_size) va en lib.rs
/// porque lee campos de `file_recovery_t`.
pub fn dad_accept(buffer: &[u8]) -> Option<u64> {
    let size = le32_at(buffer, 12)?;
    if size < 16 {
        None
    } else {
        Some(u64::from(size))
    }
}

/// `file_hint_dbf` (`src/file_dbf.c:37`): enable_by_default=0.
pub const HINT_DBF: FormatHint = FormatHint {
    extension: "dbf",
    description: "DBase 3, prone to false positive",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 0,
    sig_offset: 0,
    signature: &[0x03],
};

/// Aceptacion de `header_check_dbf` (`src/file_dbf.c:52`):
/// byte0==3, ano en rango, mes 1..12, dia 1..31, ceros en
/// 12..=27,30,31 (requiere >=32B por contrato).
pub fn dbf_accept(buffer: &[u8]) -> bool {
    if buffer.len() < 32 || buffer[0] != 0x03 {
        return false;
    }
    let yy = buffer[1];
    let year_ok = (yy > 80 && yy < 120) || yy < 20;
    let month_ok = (1..=12).contains(&buffer[2]);
    let day_ok = (1..=31).contains(&buffer[3]);
    let zeros_ok = buffer[12..=27].iter().all(|&b| b == 0)
        && buffer[30] == 0
        && buffer[31] == 0;
    year_ok && month_ok && day_ok && zeros_ok
}

/// `file_hint_dbn` (`src/file_dbn.c:37`).
pub const DBN_HEADER: &[u8] = b"File created on ";
pub const HINT_DBN: FormatHint = FormatHint {
    extension: "dbn",
    description: "DriftBox",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: DBN_HEADER,
};
/// Texto que busca `header_check_dbn` en los primeros 512B.
pub const DBN_NEEDLE: &[u8] = b"[HEADER]";

/// Aceptacion de `header_check_dbn`: `[HEADER]` dentro de los
/// primeros 512 bytes (`td_memmem(buffer, 512, "[HEADER]", 8)`).
pub fn dbn_accept(buffer: &[u8]) -> bool {
    let window = &buffer[..buffer.len().min(512)];
    window
        .windows(DBN_NEEDLE.len())
        .any(|w| w == DBN_NEEDLE)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put32le(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }

    #[test]
    fn hints_lote9() {
        assert_eq!(HINT_D2S.extension, "d2s");
        assert_eq!(HINT_D2S.description, "Diablo II");
        assert_eq!(HINT_D2S.signature, &D2S_HEADER);
        assert_eq!(D2S_HEADER_SIZE, 20);
        assert_eq!(HINT_DAD.extension, "dad");
        assert_eq!(HINT_DAD.description, "Micae DVR");
        assert_eq!(HINT_DAD.signature, b"DHAV");
        assert_eq!(DAD_BLOCK_MAGIC.to_le_bytes(), *b"DHAV");
        assert_eq!(DAD_HEADER_SIZE, 16);
        assert_eq!(HINT_DBF.extension, "dbf");
        assert_eq!(HINT_DBF.description, "DBase 3, prone to false positive");
        assert_eq!(HINT_DBF.enable_by_default, 0);
        assert_eq!(HINT_DBF.signature, &[0x03]);
        assert_eq!(HINT_DBN.extension, "dbn");
        assert_eq!(HINT_DBN.description, "DriftBox");
        assert_eq!(HINT_DBN.signature, b"File created on ");
        assert_eq!(HINT_DBN.signature.len(), 16);
        for h in [HINT_D2S, HINT_DAD, HINT_DBF, HINT_DBN] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.sig_offset, 0);
        }
        assert_eq!(HINT_D2S.enable_by_default, 1);
        assert_eq!(HINT_DAD.enable_by_default, 1);
        assert_eq!(HINT_DBN.enable_by_default, 1);
    }

    #[test]
    fn aceptaciones_lote9() {
        let mut d = [0u8; 20];
        put32le(&mut d, 8, 20);
        assert_eq!(d2s_accept(&d), Some(20));
        put32le(&mut d, 8, 19);
        assert_eq!(d2s_accept(&d), None);
        assert_eq!(d2s_accept(&[0u8; 8]), None);

        let mut a = [0u8; 16];
        put32le(&mut a, 12, 16);
        assert_eq!(dad_accept(&a), Some(16));
        put32le(&mut a, 12, 15);
        assert_eq!(dad_accept(&a), None);

        let mut f = [0u8; 32];
        f[0] = 0x03;
        f[1] = 100; // 81..119
        f[2] = 6;
        f[3] = 15;
        assert!(dbf_accept(&f));
        f[1] = 5; // <20 tambien vale
        assert!(dbf_accept(&f));
        f[1] = 50;
        assert!(!dbf_accept(&f));
        f[1] = 100;
        f[2] = 13;
        assert!(!dbf_accept(&f));
        f[2] = 6;
        f[3] = 0;
        assert!(!dbf_accept(&f));
        f[3] = 15;
        f[28] = 9; // byte libre (28,29 no se chequean)
        assert!(dbf_accept(&f));
        f[12] = 1;
        assert!(!dbf_accept(&f));
        assert!(!dbf_accept(&[0u8; 20]));

        let mut n = vec![0u8; 512];
        n[100..108].copy_from_slice(b"[HEADER]");
        assert!(dbn_accept(&n));
        let mut n2 = vec![0u8; 600];
        n2[550..558].copy_from_slice(b"[HEADER]");
        assert!(!dbn_accept(&n2)); // fuera de la ventana de 512
        assert!(!dbn_accept(b"File created on "));
    }
}
