//! Puerto Rust de `src/fatx.c` y `src/partgptro.c`: safe Rust;
//! `lib.rs` exporta bajo los nombres C `check_FATX`, `recover_FATX`
//! y `write_part_gpt` para verificacion contra el C enlazado.
//!
//! El bridge de rust-anything dejo ambas unidades en C por ownership
//! (`disk_t*` con callback `pread`, `partition_t*`, structs packed).
//! Aqui la ownership se redisena a escalares/rebanada, como en
//! `diskmeta-rs`:
//! - `test_fatx`/`check_FATX`/`recover_FATX` operan sobre el bloque
//!   FATX como bytes (`&[u8]`, 18 bytes packed) y devuelven el
//!   resultado en un struct escalar (`FatxInfo`) que `lib.rs` escribe
//!   en los campos reales de `partition_t`.
//! - `write_part_gpt` (variante read-only) es puro: `ro==0 -> -1`,
//!   si no `0`. No toca disco ni lista.
//!
//! Quirks fieles de `set_FATX_info` (`src/fatx.c:60`):
//! `upart_type=UP_FATX` (13), `fsname=""`, `info="FATX"` via
//! `strncpy(...,128)` — copia "FATX" y rellena el resto con NUL
//! hasta 128 (no solo el terminador: `strncpy` cero-rellena).
//! `recover_FATX` ademas fija `part_type_xbox=PXBOX_FATX` (1) y
//! `part_size = le32(cluster_size_in_sector)*512` como `u64`
//! (puede desbordar `u32` en el producto; en C es `uint64_t`).

#![forbid(unsafe_code)]

/// `PXBOX_FATX` (`src/common.h:126`).
pub const PXBOX_FATX: u32 = 1;
/// `UP_FATX` (`src/common.h:260`): valor 13 del enum `upart_type`.
pub const UP_FATX: u32 = 13;
/// `DEFAULT_SECTOR_SIZE` (`src/common.h:45`).
pub const DEFAULT_SECTOR_SIZE: u64 = 512;
/// Tamano del bloque FATX packed (`struct disk_fatx`, 18 bytes).
pub const FATX_BLOCK_LEN: usize = 18;
/// Bytes que lee `check_FATX` (`8*DEFAULT_SECTOR_SIZE`).
pub const CHECK_READ_LEN: usize = 8 * 512;

/// Campos que `set_FATX_info`+`recover_FATX` escriben en `partition_t`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FatxInfo {
    pub upart_type: u32,
    /// `true` si viene de `recover_FATX` (fija tipo xbox y tamano).
    pub is_recover: bool,
    pub part_type_xbox: u32,
    pub part_size: u64,
}

/// `test_fatx` (`src/fatx.c:34`): 0 si los 4 bytes son "FATX", 1 si no.
pub fn test_fatx(block: &[u8]) -> i32 {
    if block.len() < 4 || &block[..4] != b"FATX" {
        return 1;
    }
    0
}

/// `le32(cluster_size_in_sector)` de un bloque FATX (offset 8, LE).
/// Devuelve `None` si el bloque es mas corto que el campo.
pub fn fatx_cluster_size_in_sector(block: &[u8]) -> Option<u32> {
    block
        .get(8..12)
        .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

/// Info de `set_FATX_info` (comun a check y recover), sin el tamano.
pub fn fatx_info_from_block(block: &[u8]) -> Option<FatxInfo> {
    if test_fatx(block) != 0 {
        return None;
    }
    Some(FatxInfo {
        upart_type: UP_FATX,
        is_recover: false,
        part_type_xbox: 0,
        part_size: 0,
    })
}

/// Info completa de `recover_FATX` (`src/fatx.c:48`): valida el magic
/// y calcula `part_size = cluster_size*512`.
pub fn fatx_recover_info(block: &[u8]) -> Option<FatxInfo> {
    if test_fatx(block) != 0 {
        return None;
    }
    let cluster = fatx_cluster_size_in_sector(block)?;
    Some(FatxInfo {
        upart_type: UP_FATX,
        is_recover: true,
        part_type_xbox: PXBOX_FATX,
        part_size: u64::from(cluster) * DEFAULT_SECTOR_SIZE,
    })
}

/// `write_part_gpt` read-only (`src/partgptro.c:33`): `ro==0 -> -1`, si no 0.
pub fn write_part_gpt_ro(ro: i32) -> i32 {
    if ro == 0 {
        -1
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(magic: &[u8; 4], cluster: u32) -> [u8; 18] {
        let mut b = [0u8; 18];
        b[..4].copy_from_slice(magic);
        b[8..12].copy_from_slice(&cluster.to_le_bytes());
        b
    }

    #[test]
    fn test_fatx_magic() {
        assert_eq!(test_fatx(&block(b"FATX", 8)), 0);
        assert_eq!(test_fatx(&block(b"FATY", 8)), 1);
        assert_eq!(test_fatx(&block(b"fatx", 8)), 1);
        assert_eq!(test_fatx(&[]), 1);
        assert_eq!(test_fatx(b"FAT"), 1);
        assert_eq!(test_fatx(b"FATX"), 0);
    }

    #[test]
    fn recover_info() {
        let info = fatx_recover_info(&block(b"FATX", 8)).expect("fatx valido");
        assert_eq!(info.upart_type, UP_FATX);
        assert!(info.is_recover);
        assert_eq!(info.part_type_xbox, PXBOX_FATX);
        assert_eq!(info.part_size, 8 * 512);
        // cluster grande: el producto cabe en u64 (en C tambien)
        let big = fatx_recover_info(&block(b"FATX", u32::MAX)).expect("max");
        assert_eq!(big.part_size, u64::from(u32::MAX) * 512);
        let zero = fatx_recover_info(&block(b"FATX", 0)).expect("cero");
        assert_eq!(zero.part_size, 0);
        assert_eq!(fatx_recover_info(&block(b"NOPE", 8)), None);
        // bloque corto sin el campo cluster
        assert_eq!(fatx_recover_info(b"FATX"), None);
        assert_eq!(fatx_cluster_size_in_sector(b"FATX"), None);
    }

    #[test]
    fn check_info_no_tamano() {
        let info = fatx_info_from_block(&block(b"FATX", 8)).expect("valido");
        assert_eq!(info.upart_type, UP_FATX);
        assert!(!info.is_recover);
        assert_eq!(info.part_size, 0);
        assert_eq!(fatx_info_from_block(&block(b"XXXX", 8)), None);
    }

    #[test]
    fn write_part_gpt_ro_cases() {
        assert_eq!(write_part_gpt_ro(0), -1);
        assert_eq!(write_part_gpt_ro(1), 0);
        assert_eq!(write_part_gpt_ro(-1), 0);
        assert_eq!(write_part_gpt_ro(2), 0);
    }
}
