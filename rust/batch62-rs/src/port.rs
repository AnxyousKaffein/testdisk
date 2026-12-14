//! Puerto Rust de `src/file_v2i.c`, `src/file_vault.c`,
//! `src/file_vdj.c` y `src/file_veg.c`: safe Rust; `lib.rs`
//! exporta bajo los nombres C las hints y los `header_check_*`
//! / `register_header_check_*` equivalentes para verificacion
//! contra el C enlazado (mismo patron que `batch61-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `v2i`: firma "$CAN"; exige firma secundaria en 0x14.
//! - `vault`: firma SafeBootEncVol1; data_check propio que
//!   busca el UUID final con guiones cada 5 y NUL en +28;
//!   bifurca por blocksize>=29 tras el reset.
//! - `vdj`: firma VDJ de 12B; sin chequeo.
//! - `veg`: firma "riff."; size le32@0x10 >= 0x14; calc=size.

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
    b.get(off..off + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

/// `file_hint_v2i` (`src/file_v2i.c:37`).
pub const HINT_V2I: FormatHint = FormatHint {
    extension: "v2i",
    description: "v2i backup",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"$CAN",
};
/// Segunda marca exigida en 0x14.
pub const V2I_SIGN: [u8; 4] = [0x13, 0x04, 0x08, 0x00];

/// Aceptacion de `header_check_v2i`: firma secundaria en 0x14.
pub fn v2i_accept(buffer: &[u8]) -> bool {
    buffer.get(0x14..0x18) == Some(&V2I_SIGN[..])
}

/// `file_hint_vault` (`src/file_vault.c:37`).
pub const VAULT_HEADER: [u8; 0x12] = [
    b'S', b'a', b'f', b'e', b'B', b'o', b'o', b't', b'E', b'n', b'c', b'V',
    b'o', b'l', b'1', 0x00, 0x01, 0x01,
];
pub const HINT_VAULT: FormatHint = FormatHint {
    extension: "vault",
    description: "McAfee Anti-Theft/FileVault",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &VAULT_HEADER,
};

/// Paso de `data_check_vault` en `buffer[i..]`: guiones del
/// UUID cada 5 y NUL en i+28 (como el bucle del C).
pub fn vault_uuid_at(buffer: &[u8], i: usize) -> bool {
    buffer.get(i) == Some(&b'-')
        && buffer.get(i + 5) == Some(&b'-')
        && buffer.get(i + 10) == Some(&b'-')
        && buffer.get(i + 15) == Some(&b'-')
        && buffer.get(i + 28) == Some(&0)
}

/// `file_hint_vdj` (`src/file_vdj.c:37`).
pub const VDJ_HEADER: [u8; 12] = [
    b'V', b'D', b'J', 0x00, 0x00, 0x00, 0x00, 0x00, 0x24, 0x00, 0x00, 0x00,
];
pub const HINT_VDJ: FormatHint = FormatHint {
    extension: "vdj",
    description: "VirtualDJ",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &VDJ_HEADER,
};

/// `file_hint_veg` (`src/file_veg.c:37`).
pub const VEG_HEADER: [u8; 5] = [b'r', b'i', b'f', b'f', b'.'];
pub const HINT_VEG: FormatHint = FormatHint {
    extension: "veg",
    description: "Sony Vegas",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &VEG_HEADER,
};
/// Offset del tamano le32 (0x10) y minimo exigido (0x14).
pub const VEG_SIZE_OFF: usize = 0x10;
pub const VEG_MIN: u64 = 0x14;

/// Aceptacion de `header_check_veg`: size le32@0x10 >= 0x14.
pub fn veg_accept(buffer: &[u8]) -> Option<u64> {
    let size = u64::from(le32_at(buffer, VEG_SIZE_OFF)?);
    if size < VEG_MIN {
        return None;
    }
    Some(size)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put32le(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }

    #[test]
    fn hints_lote62() {
        assert_eq!(HINT_V2I.extension, "v2i");
        assert_eq!(HINT_V2I.description, "v2i backup");
        assert_eq!(HINT_V2I.signature, b"$CAN");
        assert_eq!(V2I_SIGN, [0x13, 0x04, 0x08, 0x00]);
        assert_eq!(HINT_VAULT.extension, "vault");
        assert_eq!(HINT_VAULT.description, "McAfee Anti-Theft/FileVault");
        assert_eq!(HINT_VAULT.signature, &VAULT_HEADER);
        assert_eq!(VAULT_HEADER.len(), 0x12);
        assert_eq!(HINT_VDJ.extension, "vdj");
        assert_eq!(HINT_VDJ.description, "VirtualDJ");
        assert_eq!(HINT_VDJ.signature, &VDJ_HEADER);
        assert_eq!(VDJ_HEADER.len(), 12);
        assert_eq!(HINT_VEG.extension, "veg");
        assert_eq!(HINT_VEG.description, "Sony Vegas");
        assert_eq!(HINT_VEG.signature, &VEG_HEADER);
        assert_eq!(VEG_SIZE_OFF, 0x10);
        assert_eq!(VEG_MIN, 0x14);
        for h in [HINT_V2I, HINT_VAULT, HINT_VDJ, HINT_VEG] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    #[test]
    fn aceptaciones_lote62() {
        // v2i
        let mut v = vec![0u8; 0x18];
        v[0x14..0x18].copy_from_slice(&V2I_SIGN);
        assert!(v2i_accept(&v));
        v[0x14] = 0;
        assert!(!v2i_accept(&v));

        // vault: UUID "xxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx\0" (29B)
        let mut u = vec![b'x'; 40];
        u[0] = b'-';
        u[5] = b'-';
        u[10] = b'-';
        u[15] = b'-';
        u[28] = 0;
        assert!(vault_uuid_at(&u, 0));
        u[10] = b'x';
        assert!(!vault_uuid_at(&u, 0));

        // veg
        let mut g = vec![0u8; 0x14];
        g[0..5].copy_from_slice(&VEG_HEADER);
        put32le(&mut g, VEG_SIZE_OFF, 0x14);
        assert_eq!(veg_accept(&g), Some(0x14));
        put32le(&mut g, VEG_SIZE_OFF, 0x13);
        assert_eq!(veg_accept(&g), None);
    }
}
