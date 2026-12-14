//! Puerto Rust de `src/file_vdi.c`, `src/file_vfb.c`,
//! `src/file_vib.c` y `src/file_vmg.c`: safe Rust; `lib.rs`
//! exporta bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch62-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `vdi`: firma en 0x40 (7f 10 da be); version 1.1 obligatoria;
//!   offset_data < 512 rechaza. No estatico: solo min=offset_data.
//!   Estatico: calc = blocks_in_image*block_size + offset_data,
//!   con doble tope PHOTOREC_MAX_FILE_SIZE.
//! - `vfb`: sin chequeo; footer propio de 9B.
//! - `vib`: firma en offset 4; sin chequeo.
//! - `vmg`: sin chequeo; footer UTF-16 propio de 0x15B.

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

/// `file_hint_vdi` (`src/file_vdi.c:38`).
pub const VDI_SIGNATURE: [u8; 4] = [0x7f, 0x10, 0xda, 0xbe];
pub const HINT_VDI: FormatHint = FormatHint {
    extension: "vdi",
    description: "Virtual desktop infrastructure 1.1",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0x40,
    signature: &VDI_SIGNATURE,
};
/// `sizeof(VdiHeader)`=512; version@68, image_type@76,
/// offset_data@344, block_size@376, blocks_in_image@384
/// (medidos con offsetof sobre la struct del C).
pub const VDI_HEADER_SIZE: usize = 512;
pub const VDI_VERSION_OFF: usize = 68;
pub const VDI_VERSION_1_1: u32 = 0x0001_0001;
pub const VDI_TYPE_OFF: usize = 76;
pub const VDI_TYPE_STATIC: u32 = 2;
pub const VDI_OFFSET_DATA_OFF: usize = 344;
pub const VDI_BLOCK_SIZE_OFF: usize = 376;
pub const VDI_BLOCKS_IN_IMAGE_OFF: usize = 384;

/// Resultado de aceptar un VDI: dinamico (solo min_filesize)
/// o estatico (calculated_file_size + checks Size).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VdiAccept {
    Dynamic(u64),
    Static(u64),
}

/// Aceptacion de `header_check_vdi` (sin el reset, que vive en lib.rs).
/// Con buffer < 512 devuelve None (en C el contrato exige
/// buffer_size >= sizeof(VdiHeader); aqui se rechaza siempre).
pub fn vdi_accept(buffer: &[u8]) -> Option<VdiAccept> {
    let version = le32_at(buffer, VDI_VERSION_OFF)?;
    if version != VDI_VERSION_1_1 {
        return None;
    }
    let offset_data = le32_at(buffer, VDI_OFFSET_DATA_OFF)?;
    if (offset_data as usize) < VDI_HEADER_SIZE {
        return None;
    }
    let image_type = le32_at(buffer, VDI_TYPE_OFF)?;
    if image_type != VDI_TYPE_STATIC {
        return Some(VdiAccept::Dynamic(u64::from(offset_data)));
    }
    let blocks = u64::from(le32_at(buffer, VDI_BLOCKS_IN_IMAGE_OFF)?);
    let block_size = u64::from(le32_at(buffer, VDI_BLOCK_SIZE_OFF)?);
    // (2^32-1)^2 < 2^64: sin desbordamiento posible.
    let mut fs = blocks * block_size;
    if fs > PHOTOREC_MAX_FILE_SIZE {
        return None;
    }
    fs += u64::from(offset_data);
    if fs > PHOTOREC_MAX_FILE_SIZE {
        return None;
    }
    Some(VdiAccept::Static(fs))
}

/// `file_hint_vfb` (`src/file_vfb.c:37`).
pub const VFB_HEADER: [u8; 8] = [0x1a, b'W', b'L', b'F', b'1', b'0', 0x03, 0x00];
pub const HINT_VFB: FormatHint = FormatHint {
    extension: "vfb",
    description: "FontLab",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &VFB_HEADER,
};
/// Footer de `file_check_vfb` (9B, sin extra).
pub const VFB_FOOTER: [u8; 9] = [0x00, 0x05, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00];

/// `file_hint_vib` (`src/file_vib.c:37`).
pub const VIB_HEADER: [u8; 12] = [
    0x01, 0x00, 0x00, 0x00, 0x03, 0x00, 0x00, 0x00, b'm', b'd', b'5', 0x00,
];
pub const HINT_VIB: FormatHint = FormatHint {
    extension: "vib",
    description: "Veeam Incremental Backup",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 4,
    signature: &VIB_HEADER,
};

/// `file_hint_vmg` (`src/file_vmg.c:37`).
pub const VMG_HEADER: [u8; 0x28] = [
    b'B', 0x00, b'E', 0x00, b'G', 0x00, b'I', 0x00, b'N', 0x00, b':', 0x00,
    b'V', 0x00, b'M', 0x00, b'S', 0x00, b'G', 0x00, b'\n', 0x00, b'V', 0x00,
    b'E', 0x00, b'R', 0x00, b'S', 0x00, b'I', 0x00, b'O', 0x00, b'N', 0x00,
    b':', 0x00, b'1', 0x00,
];
pub const HINT_VMG: FormatHint = FormatHint {
    extension: "vmg",
    description: "Nokia Text Message",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &VMG_HEADER,
};
/// Footer de `file_check_vmg` (0x15B UTF-16, sin extra).
pub const VMG_FOOTER: [u8; 0x15] = [
    0x00, b'\n', 0x00, b'E', 0x00, b'N', 0x00, b'D', 0x00, b':', 0x00, b'V',
    0x00, b'M', 0x00, b'S', 0x00, b'G', 0x00, b'\n', 0x00,
];

#[cfg(test)]
mod tests {
    use super::*;

    fn put32le(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }

    fn vdi_buf() -> Vec<u8> {
        let mut b = vec![0u8; 512];
        b[0x40..0x44].copy_from_slice(&VDI_SIGNATURE);
        put32le(&mut b, VDI_VERSION_OFF, VDI_VERSION_1_1);
        b
    }

    #[test]
    fn hints_lote63() {
        assert_eq!(HINT_VDI.extension, "vdi");
        assert_eq!(HINT_VDI.description, "Virtual desktop infrastructure 1.1");
        assert_eq!(HINT_VDI.sig_offset, 0x40);
        assert_eq!(HINT_VDI.signature, &VDI_SIGNATURE);
        assert_eq!(VDI_HEADER_SIZE, 512);
        assert_eq!(VDI_VERSION_OFF, 68);
        assert_eq!(VDI_TYPE_OFF, 76);
        assert_eq!(VDI_OFFSET_DATA_OFF, 344);
        assert_eq!(VDI_BLOCK_SIZE_OFF, 376);
        assert_eq!(VDI_BLOCKS_IN_IMAGE_OFF, 384);
        assert_eq!(HINT_VFB.extension, "vfb");
        assert_eq!(HINT_VFB.description, "FontLab");
        assert_eq!(HINT_VFB.signature, &VFB_HEADER);
        assert_eq!(VFB_FOOTER.len(), 9);
        assert_eq!(HINT_VIB.extension, "vib");
        assert_eq!(HINT_VIB.description, "Veeam Incremental Backup");
        assert_eq!(HINT_VIB.sig_offset, 4);
        assert_eq!(HINT_VIB.signature, &VIB_HEADER);
        assert_eq!(VIB_HEADER.len(), 12);
        assert_eq!(HINT_VMG.extension, "vmg");
        assert_eq!(HINT_VMG.description, "Nokia Text Message");
        assert_eq!(HINT_VMG.signature, &VMG_HEADER);
        assert_eq!(VMG_HEADER.len(), 0x28);
        assert_eq!(VMG_FOOTER.len(), 0x15);
        for h in [HINT_VDI, HINT_VFB, HINT_VIB, HINT_VMG] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    #[test]
    fn aceptaciones_lote63() {
        // estatico: calc = 100*4 + 512 = 912
        let mut b = vdi_buf();
        put32le(&mut b, VDI_OFFSET_DATA_OFF, 512);
        put32le(&mut b, VDI_TYPE_OFF, VDI_TYPE_STATIC);
        put32le(&mut b, VDI_BLOCK_SIZE_OFF, 4);
        put32le(&mut b, VDI_BLOCKS_IN_IMAGE_OFF, 100);
        assert_eq!(vdi_accept(&b), Some(VdiAccept::Static(912)));

        // dinamico (tipo 1): solo min = offset_data
        put32le(&mut b, VDI_TYPE_OFF, 1);
        assert_eq!(vdi_accept(&b), Some(VdiAccept::Dynamic(512)));

        // version mala
        put32le(&mut b, VDI_VERSION_OFF, 0x0001_0002);
        assert_eq!(vdi_accept(&b), None);
        put32le(&mut b, VDI_VERSION_OFF, VDI_VERSION_1_1);

        // offset_data < 512
        put32le(&mut b, VDI_OFFSET_DATA_OFF, 511);
        assert_eq!(vdi_accept(&b), None);
        put32le(&mut b, VDI_OFFSET_DATA_OFF, 512);

        // producto > MAX
        put32le(&mut b, VDI_TYPE_OFF, VDI_TYPE_STATIC);
        put32le(&mut b, VDI_BLOCK_SIZE_OFF, 0xffff_ffff);
        put32le(&mut b, VDI_BLOCKS_IN_IMAGE_OFF, 0xffff_ffff);
        assert_eq!(vdi_accept(&b), None);

        // producto <= MAX pero producto+offset_data > MAX:
        // 1000000*2199023 = 2199023000000; MAX=2199023255551; +300000 > MAX
        put32le(&mut b, VDI_OFFSET_DATA_OFF, 300_000);
        put32le(&mut b, VDI_BLOCK_SIZE_OFF, 2_199_023);
        put32le(&mut b, VDI_BLOCKS_IN_IMAGE_OFF, 1_000_000);
        assert_eq!(vdi_accept(&b), None);
    }
}
