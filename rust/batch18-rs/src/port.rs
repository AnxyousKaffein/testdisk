//! Puerto Rust de `src/file_ext.c`, `src/file_ext2.c`,
//! `src/file_fat.c` y `src/file_fbf.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch17-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `ext` (ext2_sb): firma 53EF@0x38 + dir1 en 4; checks con
//!   `test_EXT2` transliterado (devuelve codigos 0..9; aqui solo
//!   importa ==0 con partition NULL) y renames sb_/inode_.
//! - `ext2` (ext2_fs): firma 53EF@0x438; sb en buffer+0x400; exige
//!   `s_block_group_nr==0` y guarda con `header_ignored_adv`.
//!   `max_filesize=0`, `enable_by_default=0`.
//! - `fat`: firma 55AA@0x1fe; validacion completa FAT12/16/32
//!   transliterada de `header_check_fat` (con helpers de
//!   `fat_common.c` inlined). `enable_by_default=0`.
//! - `fbf`: firma SymBackup de 16B, sin chequeo.

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;
/// `DC_CONTINUE=1`, `DC_STOP=2` (`src/filegen.h:45`).
pub const DC_CONTINUE: i32 = 1;
pub const DC_STOP: i32 = 2;
/// `EXT2_MIN_BLOCK_SIZE=1024` (`src/ext2_common.h:36`).
pub const EXT2_MIN_BLOCK_SIZE: u64 = 1024;
/// `EXT4_FEATURE_INCOMPAT_64BIT=0x80` (`src/ext2_common.h`).
pub const EXT4_INCOMPAT_64BIT: u32 = 0x80;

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
fn le16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2)
        .map(|s| u16::from_le_bytes([s[0], s[1]]))
}

/// Offsets (medidos) en `struct ext2_super_block`:
/// inodes@0 blocks@4 freeblk@12 freeino@16 firstdata@20 logbs@24
/// bpgroup@32 magic@56 state@58 errors@60 incompat@92 bgnr@90
/// blocks_hi@332 freeblk_hi@340.
pub const SB_INODES: usize = 0;
pub const SB_BLOCKS: usize = 4;
pub const SB_FREE_BLOCKS: usize = 12;
pub const SB_FREE_INODES: usize = 16;
pub const SB_FIRST_DATA: usize = 20;
pub const SB_LOG_BS: usize = 24;
pub const SB_BLOCKS_PER_GROUP: usize = 32;
pub const SB_MAGIC: usize = 56;
pub const SB_STATE: usize = 58;
pub const SB_ERRORS: usize = 60;
pub const SB_BG_NR: usize = 90;
pub const SB_INCOMPAT: usize = 92;
pub const SB_BLOCKS_HI: usize = 332;
pub const SB_FREE_BLOCKS_HI: usize = 340;

/// `td_ext2fs_blocks_count` (`src/ext2_common.c:37`): hi solo si 64BIT.
pub fn ext2_blocks_count(sb: &[u8]) -> u64 {
    let lo = u64::from(le32_at(sb, SB_BLOCKS).unwrap_or(0));
    if le32_at(sb, SB_INCOMPAT).unwrap_or(0) & EXT4_INCOMPAT_64BIT != 0 {
        lo | (u64::from(le32_at(sb, SB_BLOCKS_HI).unwrap_or(0)) << 32)
    } else {
        lo
    }
}

fn ext2_free_blocks_count(sb: &[u8]) -> u64 {
    let lo = u64::from(le32_at(sb, SB_FREE_BLOCKS).unwrap_or(0));
    if le32_at(sb, SB_INCOMPAT).unwrap_or(0) & EXT4_INCOMPAT_64BIT != 0 {
        lo | (u64::from(le32_at(sb, SB_FREE_BLOCKS_HI).unwrap_or(0)) << 32)
    } else {
        lo
    }
}

/// Transliteracion de `test_EXT2(sb, NULL)` (`src/ext2_common.c:61`):
/// devuelve el codigo del C (0 = ok). Con partition NULL salta los
/// chequeos 9 y el de part_size.
pub fn test_ext2(sb: &[u8]) -> i32 {
    if le16_at(sb, SB_MAGIC) != Some(0xEF53) {
        return 1;
    }
    let blocks = ext2_blocks_count(sb);
    if ext2_free_blocks_count(sb) > blocks {
        return 2;
    }
    if le32_at(sb, SB_FREE_INODES).unwrap_or(0) > le32_at(sb, SB_INODES).unwrap_or(0) {
        return 3;
    }
    let errors = le16_at(sb, SB_ERRORS).unwrap_or(0);
    if errors != 0 && errors != 1 && errors != 2 && errors != 3 {
        return 4;
    }
    if le16_at(sb, SB_STATE).unwrap_or(0) & !(0x0001u16 | 0x0002u16) != 0 {
        return 5;
    }
    if blocks == 0 {
        return 6;
    }
    let log_bs = le32_at(sb, SB_LOG_BS).unwrap_or(0);
    if log_bs > 6 {
        return 7;
    }
    if le32_at(sb, SB_BLOCKS_PER_GROUP).unwrap_or(0) == 0 {
        return 8;
    }
    0
}

/// `file_hint_ext2_sb` (`src/file_ext.c:40`): recover=0.
pub const HINT_EXT: FormatHint = FormatHint {
    extension: "ext",
    description: "ext2/ext3/ext4 Superblock",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 0,
    enable_by_default: 1,
    sig_offset: 0x38,
    signature: &[0x53, 0xEF],
};
/// Firma de directorio ext2 en offset 4 (`src/file_ext.c:211`).
pub const EXT_DIR1: [u8; 8] = [0x0c, 0x00, 0x01, 0x02, b'.', 0x00, 0x00, 0x00];
/// Segunda parte que exige `header_check_ext2_dir` en offset 0x12.
pub const EXT_DIR2: [u8; 6] = [0x02, 0x02, b'.', b'.', 0x00, 0x00];

/// Aceptacion de `header_check_ext2_dir`: `ext2_ll_dir2` en 0x12.
pub fn ext_dir_ok(buffer: &[u8]) -> bool {
    buffer.get(0x12..0x12 + 6) == Some(&EXT_DIR2[..])
}

/// Nombre de `file_rename_ext`: `sb_{first + bgnr*bpgroup}` (u64).
pub fn ext_sb_name(buffer: &[u8]) -> String {
    let first = u64::from(le32_at(buffer, SB_FIRST_DATA).unwrap_or(0));
    let bgnr = u64::from(le16_at(buffer, SB_BG_NR).unwrap_or(0));
    let bpg = u64::from(le32_at(buffer, SB_BLOCKS_PER_GROUP).unwrap_or(0));
    format!("sb_{}", first + bgnr * bpg)
}

/// `file_hint_ext2_fs` (`src/file_ext2.c:39`): max=0, en=0.
pub const HINT_EXT2: FormatHint = FormatHint {
    extension: "ext2",
    description: "ext2/ext3/ext4 Filesystem",
    max_filesize: 0,
    recover: 1,
    enable_by_default: 0,
    sig_offset: 0x438,
    signature: &[0x53, 0xEF],
};

/// `file_hint_fat` (`src/file_fat.c:43`): enable_by_default=0.
pub const HINT_FAT: FormatHint = FormatHint {
    extension: "fat",
    description: "FAT",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 0,
    sig_offset: 0x1fe,
    signature: &[0x55, 0xAA],
};

fn u16be_pair(b: &[u8], off: usize) -> u16 {
    // sector_size/dir_entries/sectors son [lo,hi] en el struct.
    let lo = u16::from(*b.get(off).unwrap_or(&0));
    let hi = u16::from(*b.get(off + 1).unwrap_or(&0));
    (hi << 8) | lo
}
fn fat_sector_size(b: &[u8]) -> u32 {
    u32::from(u16be_pair(b, 0x0B))
}
fn fat_dir_entries(b: &[u8]) -> u32 {
    u32::from(u16be_pair(b, 0x11))
}
fn fat_sectors16(b: &[u8]) -> u64 {
    u64::from(u16be_pair(b, 0x13))
}
fn fat_length16(b: &[u8]) -> u64 {
    u64::from(le16_at(b, 0x16).unwrap_or(0))
}

/// `header_check_fat` puro: devuelve `calc = part_size*sector_size`
/// si el boot sector es un FAT valido (transliteracion completa
/// incluyendo FAT12/16/32 y sus chequeos de longitud).
pub fn fat_accept(buffer: &[u8]) -> Option<u64> {
    if buffer.len() < 512 {
        return None;
    }
    let marker = le16_at(buffer, 0x1FE)?;
    let jmp = buffer[0];
    let fats = buffer[0x10];
    if marker != 0xAA55 || !(jmp == 0xeb || jmp == 0xe9) || !(fats == 1 || fats == 2) {
        return None;
    }
    if !((jmp == 0xeb && buffer[2] == 0x90) || jmp == 0xe9) {
        return None;
    }
    let sector_size = fat_sector_size(buffer);
    if sector_size == 0 || sector_size % 512 != 0 {
        return None;
    }
    let spc = buffer[0x0D];
    if !matches!(spc, 1 | 2 | 4 | 8 | 16 | 32 | 64 | 128) {
        return None;
    }
    if fats != 1 && fats != 2 {
        return None;
    }
    let media = buffer[0x15];
    if media != 0xF0 && media < 0xF8 {
        return None;
    }
    let fat_len16 = fat_length16(buffer);
    let fat_length: u64 = if fat_len16 > 0 {
        fat_len16
    } else {
        u64::from(le32_at(buffer, 0x24).unwrap_or(0))
    };
    let part_size: u64 = {
        let s = fat_sectors16(buffer);
        if s > 0 {
            s
        } else {
            u64::from(le32_at(buffer, 0x20).unwrap_or(0))
        }
    };
    let start_fat1 = u64::from(le16_at(buffer, 0x0E).unwrap_or(0));
    let dir_entries = u64::from(fat_dir_entries(buffer));
    let start_data = start_fat1
        + u64::from(fats) * fat_length
        + (dir_entries * 32 + u64::from(sector_size) - 1) / u64::from(sector_size);
    if part_size < start_data {
        return None;
    }
    let no_of_cluster = (part_size - start_data) / u64::from(spc);
    let ss = u64::from(sector_size);
    let fat_length_calc: u64 = if no_of_cluster < 4085 {
        // FAT12
        if dir_entries == 0 || dir_entries % 16 != 0 {
            return None;
        }
        if fat_len16 > 256 || fat_len16 == 0 {
            return None;
        }
        ((no_of_cluster + 2 + ss * 2 / 3 - 1) * 3 / 2) / ss
    } else if no_of_cluster < 65525 {
        // FAT16
        if fat_len16 == 0 {
            return None;
        }
        if dir_entries == 0 || dir_entries % 16 != 0 {
            return None;
        }
        ((no_of_cluster + 2 + ss / 2 - 1) * 2) / ss
    } else {
        // FAT32
        if fat_sectors16(buffer) != 0 {
            return None;
        }
        if dir_entries != 0 {
            return None;
        }
        let root = u64::from(le32_at(buffer, 0x2C).unwrap_or(0));
        if root < 2 || root >= 2 + no_of_cluster {
            return None;
        }
        ((no_of_cluster + 2 + ss / 4 - 1) * 4) / ss
    };
    if fat_length < fat_length_calc {
        return None;
    }
    Some(part_size * ss)
}

/// `file_hint_fbf` (`src/file_fbf.c:37`).
pub const FBF_HEADER: [u8; 16] = [
    b'S', b'y', b'm', b'B', b'a', b'k', b'U', b'p',
    b' ', b' ', b'1', b'.', b'0', 0x0a, 0x1a, 0x01,
];
pub const HINT_FBF: FormatHint = FormatHint {
    extension: "fbf",
    description: "SymBackup",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &FBF_HEADER,
};

#[cfg(test)]
mod tests {
    use super::*;

    fn put32le(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }
    fn put16le(b: &mut [u8], off: usize, v: u16) {
        b[off..off + 2].copy_from_slice(&v.to_le_bytes());
    }

    fn sb_ok() -> Vec<u8> {
        let mut sb = vec![0u8; 1024];
        put32le(&mut sb, SB_INODES, 1000);
        put32le(&mut sb, SB_BLOCKS, 100000);
        put32le(&mut sb, SB_FREE_BLOCKS, 50000);
        put32le(&mut sb, SB_FREE_INODES, 900);
        put32le(&mut sb, SB_FIRST_DATA, 1);
        put32le(&mut sb, SB_LOG_BS, 0);
        put32le(&mut sb, SB_BLOCKS_PER_GROUP, 8192);
        put16le(&mut sb, SB_MAGIC, 0xEF53);
        put16le(&mut sb, SB_STATE, 1);
        put16le(&mut sb, SB_ERRORS, 1);
        sb
    }

    #[test]
    fn hints_lote18() {
        assert_eq!(HINT_EXT.extension, "ext");
        assert_eq!(HINT_EXT.description, "ext2/ext3/ext4 Superblock");
        assert_eq!(HINT_EXT.recover, 0);
        assert_eq!(HINT_EXT.sig_offset, 0x38);
        assert_eq!(EXT_DIR1, [0x0c, 0x00, 0x01, 0x02, b'.', 0x00, 0x00, 0x00]);
        assert_eq!(HINT_EXT2.extension, "ext2");
        assert_eq!(HINT_EXT2.description, "ext2/ext3/ext4 Filesystem");
        assert_eq!(HINT_EXT2.max_filesize, 0);
        assert_eq!(HINT_EXT2.enable_by_default, 0);
        assert_eq!(HINT_EXT2.sig_offset, 0x438);
        assert_eq!(HINT_FAT.extension, "fat");
        assert_eq!(HINT_FAT.description, "FAT");
        assert_eq!(HINT_FAT.enable_by_default, 0);
        assert_eq!(HINT_FAT.sig_offset, 0x1fe);
        assert_eq!(HINT_FBF.extension, "fbf");
        assert_eq!(HINT_FBF.description, "SymBackup");
        assert_eq!(HINT_FBF.signature, &FBF_HEADER);
        assert_eq!(HINT_FBF.signature.len(), 16);
    }

    #[test]
    fn ext2_checks() {
        let sb = sb_ok();
        assert_eq!(test_ext2(&sb), 0);
        let mut bad = sb.clone();
        put16le(&mut bad, SB_MAGIC, 0x1234);
        assert_eq!(test_ext2(&bad), 1);
        let mut bad2 = sb.clone();
        put16le(&mut bad2, SB_ERRORS, 9);
        assert_eq!(test_ext2(&bad2), 4);
        let mut bad3 = sb.clone();
        put32le(&mut bad3, SB_LOG_BS, 7);
        assert_eq!(test_ext2(&bad3), 7);
        let mut bad4 = sb.clone();
        put32le(&mut bad4, SB_FREE_BLOCKS, 200000);
        assert_eq!(test_ext2(&bad4), 2);

        let mut dir = vec![0u8; 0x18];
        dir[0x12..0x12 + 6].copy_from_slice(&EXT_DIR2);
        assert!(ext_dir_ok(&dir));
        dir[0x12] = 0x03;
        assert!(!ext_dir_ok(&dir));

        let mut s = sb_ok();
        put16le(&mut s, SB_BG_NR, 3);
        assert_eq!(ext_sb_name(&s), "sb_24577"); // 1 + 3*8192
    }

    #[test]
    fn fat_checks() {
        // FAT16 minimo valido: sector 512, spc 1, fats 1, media F8,
        // fat_length 100, dir_entries 512, sectors 100000
        let mut b = vec![0u8; 512];
        b[0] = 0xeb;
        b[2] = 0x90;
        b[0x0B] = 0x00;
        b[0x0C] = 0x02; // 512
        b[0x0D] = 1;
        put16le(&mut b, 0x0E, 1);
        b[0x10] = 1;
        put16le(&mut b, 0x11, 512);
        // sectores en u16 (<=65535): 60000 clusters -> FAT16
        put16le(&mut b, 0x13, 60000);
        put32le(&mut b, 0x20, 0);
        b[0x15] = 0xF8;
        put16le(&mut b, 0x16, 400); // >= calc(391) para 99867 clusters
        b[0x1FE] = 0x55;
        b[0x1FF] = 0xAA;
        assert_eq!(fat_accept(&b), Some(60000 * 512));
        b[0x1FE] = 0x00;
        assert_eq!(fat_accept(&b), None);
        b[0x1FE] = 0x55;
        b[0] = 0x00;
        assert_eq!(fat_accept(&b), None);
        b[0] = 0xeb;
        b[0x0D] = 3; // spc invalido
        assert_eq!(fat_accept(&b), None);
    }
}
