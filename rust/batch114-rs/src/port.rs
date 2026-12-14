//! Puerto Rust de `partgptw.c`: predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// `find_gpt_entry`: indice de la entrada con mismo
/// lba_start y uuid no nulo y unico, o -1.
pub fn find_gpt_entry(
    lba_start: u64,
    entries: &[[u8; 128]],
) -> i32 {
    if entries.is_empty() {
        return -1;
    }
    for (i, e) in entries.iter().enumerate() {
        let start = u64::from_le_bytes(e[32..40].try_into().unwrap());
        let uuid = &e[16..32];
        if start == lba_start && uuid.iter().any(|&b| b != 0) {
            for j in 0..i {
                if &entries[j][16..32] == uuid {
                    return -1;
                }
            }
            return i as i32;
        }
    }
    -1
}

/// LBA de inicio usable: 1 + entries_size/sector + 1.
pub fn hdr_lba_start(entries_size: u64, sector_size: u64) -> u64 {
    1 + entries_size / sector_size + 1
}

/// LBA de fin usable: (disk_size-1-entries_size)/sector - 1.
pub fn hdr_lba_end(disk_size: u64, entries_size: u64, sector_size: u64) -> u64 {
    (disk_size - 1 - entries_size) / sector_size - 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote114() {
        let mut e = [[0u8; 128]; 2];
        e[0][32..40].copy_from_slice(&7u64.to_le_bytes());
        e[0][16] = 0xAA;
        assert_eq!(find_gpt_entry(7, &e), 0);
        assert_eq!(find_gpt_entry(8, &e), -1);
        assert_eq!(hdr_lba_start(16384, 512), 34);
    }
}
