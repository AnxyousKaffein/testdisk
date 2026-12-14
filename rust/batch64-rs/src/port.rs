//! Puerto Rust de `src/file_vmdk.c`, `src/file_wad.c`,
//! `src/file_wallet.c` y `src/file_wdp.c`: safe Rust; `lib.rs`
//! exporta bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch63-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `vmdk`: CUATRO registros (3xKDMV v1/v2/v3 + COWD).
//!   v3: granularity le32@16 en (0, 0x200000]; min=512.
//!   v4: granularity le64@20, num_gtes le32@44 en (0,512],
//!   grain_offset le64@64 <= 2TiB; min=max(512, 512*grain).
//!   max propio 2 TiB en la hint.
//! - `wad`: numlumps != 0 e infotableofs >= 12; min=infotableofs.
//!   max PHOTOREC_MAX_SIZE_32 = 2^31-1.
//! - `wallet`: sin chequeo; TRES firmas; max propio 10 MiB.
//! - `wdp`: diroff le32@4 >= 8; time via TIFF externa;
//!   file_check = file_check_tiff_le externa.

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;
/// `PHOTOREC_MAX_SIZE_32` (`src/filegen.h:39`).
pub const PHOTOREC_MAX_SIZE_32: u64 = (1u64 << 31) - 1;
/// `MAX_FILE_SIZE_VMDK` (`src/file_vmdk.c:37`).
pub const MAX_FILE_SIZE_VMDK: u64 = 2048 * 1024 * 1024 * 1024;
/// `max_filesize=10*1024*1024` de `file_wallet.c:40`.
pub const WALLET_MAX_FILESIZE: u64 = 10 * 1024 * 1024;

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
    b.get(off..off + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}
fn le64_at(b: &[u8], off: usize) -> Option<u64> {
    b.get(off..off + 8)
        .map(|s| u64::from_le_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]]))
}

/// `file_hint_vmdk` (`src/file_vmdk.c:39`).
pub const VMDK3_HEADER: [u8; 8] = [b'C', b'O', b'W', b'D', 0x01, 0x00, 0x00, 0x00];
pub const VMDK4_HEADER: [u8; 8] = [b'K', b'D', b'M', b'V', 0x01, 0x00, 0x00, 0x00];
pub const HINT_VMDK: FormatHint = FormatHint {
    extension: "vmdk",
    description: "VMWare",
    max_filesize: MAX_FILE_SIZE_VMDK,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &VMDK4_HEADER,
};
/// `sizeof(VMDK3Header)`=44 (granularity@16), `sizeof(VMDK4Header)`=77
/// (granularity@20 le64, num_gtes@44 le32, grain_offset@64 le64),
/// medidos con offsetof sobre las structs del C.
pub const VMDK3_SIZE: usize = 44;
pub const VMDK3_GRAN_OFF: usize = 16;
pub const VMDK4_SIZE: usize = 77;
pub const VMDK4_GRAN_OFF: usize = 20;
pub const VMDK4_NUMGTES_OFF: usize = 44;
pub const VMDK4_GRAIN_OFF: usize = 64;

/// Aceptacion de `header_check_vmdk3`: min=512 si pasa.
pub fn vmdk3_accept(buffer: &[u8]) -> Option<u64> {
    if buffer.len() < VMDK3_SIZE {
        return None;
    }
    let gran = le32_at(buffer, VMDK3_GRAN_OFF)?;
    if gran == 0 || gran > 0x20_0000 {
        return None;
    }
    Some(512)
}

/// Aceptacion de `header_check_vmdk4`: min=max(512, 512*grain_offset).
pub fn vmdk4_accept(buffer: &[u8]) -> Option<u64> {
    if buffer.len() < VMDK4_SIZE {
        return None;
    }
    let gran = le64_at(buffer, VMDK4_GRAN_OFF)?;
    if gran == 0 || gran > 0x20_0000 {
        return None;
    }
    let num = le32_at(buffer, VMDK4_NUMGTES_OFF)?;
    if num == 0 || num > 512 {
        return None;
    }
    let grain = le64_at(buffer, VMDK4_GRAIN_OFF)?;
    if grain > MAX_FILE_SIZE_VMDK {
        return None;
    }
    // 512 * grain <= 512 * (2T) = 2^51: sin desbordamiento.
    Some((512 * grain).max(512))
}

/// `file_hint_wad` (`src/file_wad.c:38`).
pub const HINT_WAD: FormatHint = FormatHint {
    extension: "wad",
    description: "Doom",
    max_filesize: PHOTOREC_MAX_SIZE_32,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"PWAD",
};
/// `sizeof(struct wad_header)`=12 (packed).
pub const WAD_HEADER_SIZE: usize = 12;

/// Aceptacion de `header_check_wad`: numlumps!=0 e
/// infotableofs>=12; devuelve min=infotableofs.
pub fn wad_accept(buffer: &[u8]) -> Option<u64> {
    if buffer.len() < WAD_HEADER_SIZE {
        return None;
    }
    if le32_at(buffer, 4) == Some(0) {
        return None;
    }
    let info = le32_at(buffer, 8)?;
    if (info as usize) < WAD_HEADER_SIZE {
        return None;
    }
    Some(u64::from(info))
}

/// `file_hint_wallet` (`src/file_wallet.c:37`).
pub const WALLET_HEADER: [u8; 8] = [0xba, b'W', b'A', b'L', b'L', b'E', b'T', 0x00];
pub const HINT_WALLET: FormatHint = FormatHint {
    extension: "wallet",
    description: "Armory and multibit wallets",
    max_filesize: WALLET_MAX_FILESIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &WALLET_HEADER,
};

/// `file_hint_wdp` (`src/file_wdp.c:39`).
pub const WDP_HEADER: [u8; 4] = [b'I', b'I', 0xbc, 0x01];
pub const HINT_WDP: FormatHint = FormatHint {
    extension: "wdp",
    description: "JPEG XR",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &WDP_HEADER,
};
/// `sizeof(TIFFHeader)`=8, `tiff_diroff`@4.
pub const TIFF_HEADER_SIZE: usize = 8;
pub const TIFF_DIROFF_OFF: usize = 4;

/// Aceptacion de `header_check_wdp`: diroff >= 8.
pub fn wdp_accept(buffer: &[u8]) -> bool {
    buffer.len() >= TIFF_HEADER_SIZE
        && le32_at(buffer, TIFF_DIROFF_OFF).is_some_and(|d| (d as usize) >= TIFF_HEADER_SIZE)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put32le(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }
    fn put64le(b: &mut [u8], off: usize, v: u64) {
        b[off..off + 8].copy_from_slice(&v.to_le_bytes());
    }

    #[test]
    fn hints_lote64() {
        assert_eq!(HINT_VMDK.extension, "vmdk");
        assert_eq!(HINT_VMDK.description, "VMWare");
        assert_eq!(HINT_VMDK.max_filesize, MAX_FILE_SIZE_VMDK);
        assert_eq!(HINT_VMDK.signature, &VMDK4_HEADER);
        assert_eq!(VMDK3_SIZE, 44);
        assert_eq!(VMDK3_GRAN_OFF, 16);
        assert_eq!(VMDK4_SIZE, 77);
        assert_eq!(VMDK4_GRAN_OFF, 20);
        assert_eq!(VMDK4_NUMGTES_OFF, 44);
        assert_eq!(VMDK4_GRAIN_OFF, 64);
        assert_eq!(HINT_WAD.extension, "wad");
        assert_eq!(HINT_WAD.description, "Doom");
        assert_eq!(HINT_WAD.max_filesize, PHOTOREC_MAX_SIZE_32);
        assert_eq!(HINT_WAD.signature, b"PWAD");
        assert_eq!(WAD_HEADER_SIZE, 12);
        assert_eq!(HINT_WALLET.extension, "wallet");
        assert_eq!(HINT_WALLET.description, "Armory and multibit wallets");
        assert_eq!(HINT_WALLET.max_filesize, WALLET_MAX_FILESIZE);
        assert_eq!(HINT_WALLET.signature, &WALLET_HEADER);
        assert_eq!(HINT_WDP.extension, "wdp");
        assert_eq!(HINT_WDP.description, "JPEG XR");
        assert_eq!(HINT_WDP.signature, &WDP_HEADER);
        assert_eq!(TIFF_HEADER_SIZE, 8);
        assert_eq!(TIFF_DIROFF_OFF, 4);
        assert_eq!(HINT_WDP.max_filesize, PHOTOREC_MAX_FILE_SIZE);
        assert_eq!(HINT_WAD.recover, 1);
        assert_eq!(HINT_WALLET.enable_by_default, 1);
    }

    #[test]
    fn aceptaciones_lote64() {
        // vmdk3
        let mut b = vec![0u8; 44];
        assert_eq!(vmdk3_accept(&b), None);
        put32le(&mut b, VMDK3_GRAN_OFF, 128);
        assert_eq!(vmdk3_accept(&b), Some(512));
        put32le(&mut b, VMDK3_GRAN_OFF, 0x20_0001);
        assert_eq!(vmdk3_accept(&b), None);

        // vmdk4: min = max(512, 512*1)=512; grain=100 -> 51200
        let mut c = vec![0u8; 77];
        put64le(&mut c, VMDK4_GRAN_OFF, 1);
        put32le(&mut c, VMDK4_NUMGTES_OFF, 512);
        put64le(&mut c, VMDK4_GRAIN_OFF, 1);
        assert_eq!(vmdk4_accept(&c), Some(512));
        put64le(&mut c, VMDK4_GRAIN_OFF, 100);
        assert_eq!(vmdk4_accept(&c), Some(51200));
        put32le(&mut c, VMDK4_NUMGTES_OFF, 513);
        assert_eq!(vmdk4_accept(&c), None);
        put32le(&mut c, VMDK4_NUMGTES_OFF, 512);
        put64le(&mut c, VMDK4_GRAIN_OFF, MAX_FILE_SIZE_VMDK + 1);
        assert_eq!(vmdk4_accept(&c), None);

        // wad
        let mut w = vec![0u8; 12];
        put32le(&mut w, 4, 0);
        put32le(&mut w, 8, 100);
        assert_eq!(wad_accept(&w), None);
        put32le(&mut w, 4, 3);
        assert_eq!(wad_accept(&w), Some(100));
        put32le(&mut w, 8, 11);
        assert_eq!(wad_accept(&w), None);

        // wdp
        let mut t = vec![0u8; 8];
        t[0] = b'I';
        t[1] = b'I';
        t[2] = 0xbc;
        t[3] = 0x01;
        put32le(&mut t, TIFF_DIROFF_OFF, 8);
        assert!(wdp_accept(&t));
        put32le(&mut t, TIFF_DIROFF_OFF, 7);
        assert!(!wdp_accept(&t));
    }
}
