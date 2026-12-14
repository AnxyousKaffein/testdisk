//! Puerto Rust de `src/file_mlv.c`, `src/file_mrw.c`,
//! `src/file_msa.c` y `src/file_mus.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch37-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `mlv`: firma MLVI; dos ramas: (fileCount==0 && fileNum>0) ->
//!   calc=le32(blockSize@4) + Size + rename "M%02u"; en otro caso
//!   file_check_mlv (cadena de bloques validados) y, si
//!   blocksize>0x10, data_check_mlv. Rechaza fileNum>fileCount y
//!   fileNum>=fileCount>0.
//! - `mrw`: firma \0MRM; exige PRD@8; calc=be32(size@4)+8+
//!   ceil(be16(x@18+8)*be16(y@16+8)*datasize@32 /8). Size.
//! - `msa`: firmas fb/fc ffffff; exige byte 0x40@0x13 y
//!   le32(size@4)>0x13; calc=size. enable_by_default=0 (quirk!).
//! - `mus`: firma ENIGMA BINARY FILE (18B); footer "-^end" propio
//!   + min=18.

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

fn le16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2).map(|s| u16::from_le_bytes([s[0], s[1]]))
}
fn le32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}
fn be16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2).map(|s| u16::from_be_bytes([s[0], s[1]]))
}
fn be32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4).map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}

/// `file_hint_mlv` (`src/file_mlv.c:42`).
pub const HINT_MLV: FormatHint = FormatHint {
    extension: "mlv",
    description: "Magic Lantern Video",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"MLVI",
};
/// `sizeof(mlv_file_hdr_t)` packed = 52; `sizeof(mlv_hdr_t)` = 16.
pub const MLV_FILE_HDR_SIZE: usize = 52;
pub const MLV_HDR_SIZE: usize = 16;
/// Offsets medidos: blockSize@4, fileNum@24, fileCount@26.
pub const MLV_BLOCKSIZE_OFF: usize = 4;
pub const MLV_FILENUM_OFF: usize = 24;
pub const MLV_FILECOUNT_OFF: usize = 26;

/// Rama de `header_check_mlv`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MlvBranch {
    /// fileCount==0 && fileNum>0: calc=blockSize + Size + rename.
    SizeBranch(u64),
    /// Resto aceptado: file_check_mlv (+ data_check_mlv si bs>0x10).
    ChainBranch,
    Reject,
}

/// `is_valid_type`: los 4 bytes del tipo son alfanumericos ASCII.
pub fn mlv_valid_type(block_type: &[u8]) -> bool {
    block_type.len() == 4 && block_type.iter().all(|c| c.is_ascii_alphanumeric())
}

/// Transliteracion de la decision de `header_check_mlv`.
pub fn mlv_branch(buffer: &[u8]) -> MlvBranch {
    let Some(block_size) = le32_at(buffer, MLV_BLOCKSIZE_OFF) else {
        return MlvBranch::Reject;
    };
    if block_size < 0x34 {
        return MlvBranch::Reject;
    }
    let Some(file_num) = le16_at(buffer, MLV_FILENUM_OFF) else {
        return MlvBranch::Reject;
    };
    let Some(file_count) = le16_at(buffer, MLV_FILECOUNT_OFF) else {
        return MlvBranch::Reject;
    };
    if file_count == 0 && file_num > 0 {
        return MlvBranch::SizeBranch(u64::from(block_size));
    }
    if file_num > file_count {
        return MlvBranch::Reject;
    }
    if file_num >= file_count && file_count > 0 {
        return MlvBranch::Reject;
    }
    MlvBranch::ChainBranch
}

/// `fileNum` para `file_rename_mlv` ("M%02u").
pub fn mlv_file_num(buffer: &[u8]) -> u16 {
    le16_at(buffer, MLV_FILENUM_OFF).unwrap_or(0)
}

/// Transliteracion pura de `file_check_mlv` sobre bytes de
/// fichero: cadena de bloques (tipo alfanumerico, blockSize>=0x10,
/// dentro del fichero); devuelve el `file_size` final segun el C
/// (0 si fs<=blocksize al fallar).
pub fn mlv_file_size(data: &[u8], file_size_org: u64, blocksize: u64) -> u64 {
    let mut fs: u64 = 0;
    while fs < 0x8000_0000_0000_0000 {
        let start = match usize::try_from(fs) {
            Ok(v) => v,
            Err(_) => return 0,
        };
        let Some(hdr) = data.get(start..start + MLV_HDR_SIZE) else {
            return if fs <= blocksize { 0 } else { fs };
        };
        let block_size = u64::from(le32_at(hdr, 4).unwrap_or(0));
        if block_size < 0x10
            || !mlv_valid_type(&hdr[..4])
            || fs + block_size > file_size_org
        {
            return if fs <= blocksize { 0 } else { fs };
        }
        fs += block_size;
    }
    0
}

/// `file_hint_mrw` (`src/file_mrw.c:39`).
pub const MRW_HEADER: [u8; 4] = [0x00, b'M', b'R', b'M'];
pub const HINT_MRW: FormatHint = FormatHint {
    extension: "mrw",
    description: "Minolta Raw picture",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &MRW_HEADER,
};
/// Prd en buffer[16..40]: ccd.y be16@16+8=24, ccd.x be16@16+10=26,
/// datasize@16+16=32 (hdr=8 medido; prd arranca en 2*hdr=16).
pub const MRW_PRD_OFF: usize = 16;
pub const MRW_CCD_Y_OFF: usize = MRW_PRD_OFF + 8;
pub const MRW_CCD_X_OFF: usize = MRW_PRD_OFF + 10;
pub const MRW_DATASIZE_OFF: usize = MRW_PRD_OFF + 16;

/// Aceptacion de `header_check_mrw`: PRD@8 y calc segun la formula.
pub fn mrw_accept(buffer: &[u8]) -> Option<u64> {
    if buffer.get(8..12) != Some(b"\x00PRD") {
        return None;
    }
    let size = u64::from(be32_at(buffer, 4)?);
    let x = u64::from(be16_at(buffer, MRW_CCD_X_OFF)?);
    let y = u64::from(be16_at(buffer, MRW_CCD_Y_OFF)?);
    let datasize = u64::from(*buffer.get(MRW_DATASIZE_OFF)?);
    Some(size + 8 + (x * y * datasize + 7) / 8)
}

/// `file_hint_msa` (`src/file_msa.c:38`); enable_by_default=0.
pub const MSA_HEADER_FB: [u8; 4] = [0xfb, 0xff, 0xff, 0xff];
pub const MSA_HEADER_FC: [u8; 4] = [0xfc, 0xff, 0xff, 0xff];
pub const HINT_MSA: FormatHint = FormatHint {
    extension: "msa",
    description: "Mensura",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 0,
    sig_offset: 0,
    signature: &MSA_HEADER_FB,
};

/// Aceptacion de `header_check_msa`: 0x40@0x13 y le32(size@4)>0x13.
/// Devuelve calc=size.
pub fn msa_accept(buffer: &[u8]) -> Option<u64> {
    if buffer.get(0x13) != Some(&0x40) {
        return None;
    }
    let size = u64::from(le32_at(buffer, 4)?);
    if size <= 0x13 {
        return None;
    }
    Some(size)
}

/// `file_hint_mus` (`src/file_mus.c:37`).
pub const MUS_HEADER: [u8; 18] = *b"ENIGMA BINARY FILE";
pub const HINT_MUS: FormatHint = FormatHint {
    extension: "mus",
    description: "Finale Music Score",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &MUS_HEADER,
};
/// Footer de `file_check_mus` sin extra; min=18.
pub const MUS_FOOTER: [u8; 5] = [b'-', b'^', b'e', b'n', b'd'];
pub const MUS_MIN: u64 = 18;

#[cfg(test)]
mod tests {
    use super::*;

    fn put16le(b: &mut [u8], off: usize, v: u16) {
        b[off..off + 2].copy_from_slice(&v.to_le_bytes());
    }
    fn put32le(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }
    fn put16be(b: &mut [u8], off: usize, v: u16) {
        b[off..off + 2].copy_from_slice(&v.to_be_bytes());
    }
    fn put32be(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_be_bytes());
    }

    #[test]
    fn hints_lote38() {
        assert_eq!(HINT_MLV.extension, "mlv");
        assert_eq!(HINT_MLV.description, "Magic Lantern Video");
        assert_eq!(HINT_MLV.signature, b"MLVI");
        assert_eq!(MLV_FILE_HDR_SIZE, 52);
        assert_eq!(MLV_HDR_SIZE, 16);
        assert_eq!(MLV_FILENUM_OFF, 24);
        assert_eq!(MLV_FILECOUNT_OFF, 26);
        assert_eq!(HINT_MRW.extension, "mrw");
        assert_eq!(HINT_MRW.description, "Minolta Raw picture");
        assert_eq!(HINT_MRW.signature, &MRW_HEADER);
        assert_eq!(MRW_DATASIZE_OFF, 32);
        assert_eq!(HINT_MSA.extension, "msa");
        assert_eq!(HINT_MSA.description, "Mensura");
        assert_eq!(HINT_MSA.enable_by_default, 0);
        assert_eq!(HINT_MSA.signature, &MSA_HEADER_FB);
        assert_eq!(HINT_MUS.extension, "mus");
        assert_eq!(HINT_MUS.description, "Finale Music Score");
        assert_eq!(HINT_MUS.signature, &MUS_HEADER);
        assert_eq!(MUS_HEADER.len(), 18);
        assert_eq!(MUS_FOOTER, *b"-^end");
        for h in [HINT_MLV, HINT_MRW, HINT_MUS] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
        assert_eq!(HINT_MSA.recover, 1);
    }

    #[test]
    fn aceptaciones_lote38() {
        // mlv: rama Size (count=0, num=3)
        let mut v = vec![0u8; 52];
        v[0..4].copy_from_slice(b"MLVI");
        put32le(&mut v, MLV_BLOCKSIZE_OFF, 100);
        put16le(&mut v, MLV_FILENUM_OFF, 3);
        put16le(&mut v, MLV_FILECOUNT_OFF, 0);
        assert_eq!(mlv_branch(&v), MlvBranch::SizeBranch(100));
        assert_eq!(mlv_file_num(&v), 3);
        // rama cadena (num<count)
        put16le(&mut v, MLV_FILECOUNT_OFF, 5);
        assert_eq!(mlv_branch(&v), MlvBranch::ChainBranch);
        // num>count -> rechaza; num==count>0 -> rechaza
        put16le(&mut v, MLV_FILENUM_OFF, 9);
        assert_eq!(mlv_branch(&v), MlvBranch::Reject);
        put16le(&mut v, MLV_FILENUM_OFF, 5);
        assert_eq!(mlv_branch(&v), MlvBranch::Reject);
        // blockSize < 0x34 -> rechaza
        put32le(&mut v, MLV_BLOCKSIZE_OFF, 0x20);
        assert_eq!(mlv_branch(&v), MlvBranch::Reject);
        // file_size por cadena: 2 bloques de 20
        let mut f = vec![0u8; 40];
        f[0..4].copy_from_slice(b"VIDE");
        put32le(&mut f, 4, 20);
        f[20..24].copy_from_slice(b"AUID");
        put32le(&mut f, 24, 20);
        assert_eq!(mlv_file_size(&f, 40, 0), 40);
        assert!(mlv_valid_type(b"VIDE"));
        assert!(!mlv_valid_type(b"VI\x00E"));

        // mrw: calc = 100+8+ceil(10*20*12/8)=108+300=408
        let mut m = vec![0u8; 40];
        m[0..4].copy_from_slice(&MRW_HEADER);
        put32be(&mut m, 4, 100);
        m[8..12].copy_from_slice(b"\x00PRD");
        put16be(&mut m, MRW_CCD_Y_OFF, 20);
        put16be(&mut m, MRW_CCD_X_OFF, 10);
        m[MRW_DATASIZE_OFF] = 12;
        assert_eq!(mrw_accept(&m), Some(408));
        m[8] = 1;
        assert_eq!(mrw_accept(&m), None);

        // msa
        let mut s = vec![0u8; 0x14];
        s[0..4].copy_from_slice(&MSA_HEADER_FB);
        put32le(&mut s, 4, 0x100);
        s[0x13] = 0x40;
        assert_eq!(msa_accept(&s), Some(0x100));
        put32le(&mut s, 4, 0x13);
        assert_eq!(msa_accept(&s), None);
        s[0x13] = 0x41;
        put32le(&mut s, 4, 0x100);
        assert_eq!(msa_accept(&s), None);
    }
}
