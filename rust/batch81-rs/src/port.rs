//! Puerto Rust de `src/file_exe.c`: safe Rust; `lib.rs`
//! exporta bajo los nombres C la hint `file_hint_exe` y los
//! `header_check_exe` / `header_check_msdos_exe` /
//! `file_rename_pe_exe` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch80-rs`).
//!
//! Quirks (fieles al C):
//! - PE: DLL si Characteristics&0x2000, EXE si &0x02, otro
//!   rechazo; WIN16 (NE) con min_filesize.
//! - Tamano calculado: max(e_lfanew+24, secciones raw con
//!   SizeOfRawData%32==0, relocaciones, simbolos si <0x10000).
//! - MSDOS: COFF 0x014c en coff_offset (bloques*512 - resto).
//! - Rename PE: recurso RT_VERSION(16) -> VS_VERSIONINFO ->
//!   StringFileInfo -> buscando OriginalFilename (force=0) y
//!   luego InternalName (force=1) via file_rename_unicode.

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;

/// Tabla pura de `file_hint_exe` (`src/file_exe.c:46`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormatHint {
    pub extension: &'static str,
    pub description: &'static str,
    pub max_filesize: u64,
    pub recover: i32,
    pub enable_by_default: u32,
}

/// `file_hint_exe`.
pub const HINT_EXE: FormatHint = FormatHint {
    extension: "exe",
    description: "MS Windows executable",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};

/// Offsets medidos (`src/pe.h`, packed): DOS 64B, PE 24B, sec 40B.
pub const DOS_SIZE: usize = 64;
pub const DOS_LASTBLOCK: usize = 2;
pub const DOS_BLOCKS: usize = 4;
pub const DOS_MINEXTRA: usize = 10;
pub const DOS_MAXEXTRA: usize = 12;
pub const DOS_RELOCOFF: usize = 24;
pub const DOS_LFANEW: usize = 60;
pub const PE_SIZE: usize = 24;
pub const PE_MAGIC: usize = 0;
pub const PE_NSEC: usize = 6;
pub const PE_TIME: usize = 8;
pub const PE_SYMPTR: usize = 12;
pub const PE_NSYM: usize = 16;
pub const PE_OPTHDR: usize = 20;
pub const PE_CHAR: usize = 22;
pub const SEC_SIZE: usize = 40;
pub const SEC_NAME: usize = 0;
pub const SEC_VSIZE: usize = 8;
pub const SEC_VADDR: usize = 12;
pub const SEC_RAWSIZE: usize = 16;
pub const SEC_RAWPTR: usize = 20;
pub const SEC_RELOCPTR: usize = 24;
pub const SEC_NRELOC: usize = 32;
pub const IMAGE_NT_SIGNATURE: u32 = 0x0000_4550;
pub const IMAGE_WIN16_SIGNATURE: u32 = 0x0000_454e;
pub const IMAGE_SIZEOF_SYMBOL: u64 = 18;

/// `sizeof(struct rsrc_entries_s)`=8, `PE_index`=6 (packed).
pub const RSRC_ENTRY_SIZE: usize = 8;
pub const PE_INDEX_SIZE: usize = 6;

/// Claves UTF-16LE del C (`file_exe.c:77`).
pub const VS_VERSION_INFO: [u8; 32] = [
    b'V', 0, b'S', 0, b'_', 0, b'V', 0, b'E', 0, b'R', 0, b'S', 0, b'I', 0,
    b'O', 0, b'N', 0, b'_', 0, b'I', 0, b'N', 0, b'F', 0, b'O', 0, 0, 0,
];
pub const STRING_FILE_INFO: [u8; 30] = [
    b'S', 0, b't', 0, b'r', 0, b'i', 0, b'n', 0, b'g', 0, b'F', 0, b'i', 0,
    b'l', 0, b'e', 0, b'I', 0, b'n', 0, b'f', 0, b'o', 0, 0, 0,
];
pub const ORIGINAL_FILENAME: [u8; 34] = [
    b'O', 0, b'r', 0, b'i', 0, b'g', 0, b'i', 0, b'n', 0, b'a', 0, b'l', 0,
    b'F', 0, b'i', 0, b'l', 0, b'e', 0, b'n', 0, b'a', 0, b'm', 0, b'e', 0, 0, 0,
];
pub const INTERNAL_NAME: [u8; 24] = [
    b'I', 0, b'n', 0, b't', 0, b'e', 0, b'r', 0, b'n', 0, b'a', 0, b'l', 0,
    b'N', 0, b'a', 0, b'm', 0, b'e', 0,
];

fn le16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2).map(|s| u16::from_le_bytes([s[0], s[1]]))
}
fn le32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

/// Tamano calculado PE del C (`header_check_exe` suma de secciones).
/// Devuelve (time, calculated) o None si no es PE/NWin16 valido aquí.
pub fn exe_pe_size(buffer: &[u8]) -> Option<(u32, u64)> {
    let e_lfanew = le32_at(buffer, DOS_LFANEW)? as usize;
    if e_lfanew == 0 || e_lfanew + PE_SIZE > buffer.len() {
        return None;
    }
    let pe = &buffer[e_lfanew..];
    let magic = le32_at(pe, PE_MAGIC)?;
    if (magic & 0xffff) != IMAGE_NT_SIGNATURE {
        return None;
    }
    let time = le32_at(pe, PE_TIME).unwrap_or(0);
    let opt = le16_at(pe, PE_OPTHDR).unwrap_or(0) as usize;
    let nsec = le16_at(pe, PE_NSEC).unwrap_or(0) as usize;
    let mut sum: u64 = (e_lfanew + PE_SIZE) as u64;
    let sec_base = e_lfanew + PE_SIZE + opt;
    for i in 0..nsec {
        let so = sec_base + i * SEC_SIZE;
        if so + SEC_SIZE > buffer.len() {
            break;
        }
        let sec = &buffer[so..];
        let rawsize = le32_at(sec, SEC_RAWSIZE).unwrap_or(0);
        if rawsize > 0 {
            let tmp = u64::from(le32_at(sec, SEC_RAWPTR).unwrap_or(0)) + u64::from(rawsize);
            if rawsize % 32 == 0 && sum < tmp {
                sum = tmp;
            }
        }
        let nrel = le16_at(sec, SEC_NRELOC).unwrap_or(0);
        if nrel > 0 {
            let tmp = u64::from(le32_at(sec, SEC_RELOCPTR).unwrap_or(0)) + u64::from(nrel);
            if sum < tmp {
                sum = tmp;
            }
        }
    }
    let nsym = le32_at(pe, PE_NSYM).unwrap_or(0);
    if nsym > 0 && nsym < 0x10000 {
        let tmp = u64::from(le32_at(pe, PE_SYMPTR).unwrap_or(0))
            + IMAGE_SIZEOF_SYMBOL * u64::from(nsym);
        if sum < tmp {
            sum = tmp;
        }
    }
    Some((time, sum))
}

/// `header_check_msdos_exe` puro: coff_offset si hay COFF 0x014c.
pub fn exe_coff_offset(buffer: &[u8]) -> Option<u64> {
    let last = le16_at(buffer, DOS_LASTBLOCK)?;
    let blocks = le16_at(buffer, DOS_BLOCKS)?;
    let minex = le16_at(buffer, DOS_MINEXTRA)?;
    let maxex = le16_at(buffer, DOS_MAXEXTRA)?;
    if last > 512 || blocks == 0 || minex > maxex {
        return None;
    }
    let mut coff = u64::from(blocks) * 512;
    if last != 0 {
        coff -= 512 - u64::from(last);
    }
    let c = coff as usize;
    if c + 1 < buffer.len() && buffer[c] == 0x4c && buffer[c + 1] == 0x01 {
        Some(coff)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put16le(b: &mut [u8], off: usize, v: u16) {
        b[off..off + 2].copy_from_slice(&v.to_le_bytes());
    }
    fn put32le(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }

    #[test]
    fn lote81() {
        assert_eq!(HINT_EXE.extension, "exe");
        assert_eq!(HINT_EXE.description, "MS Windows executable");
        assert_eq!(DOS_SIZE, 64);
        assert_eq!(PE_SIZE, 24);
        assert_eq!(SEC_SIZE, 40);
        assert_eq!(VS_VERSION_INFO.len(), 32);
        assert_eq!(STRING_FILE_INFO.len(), 30);
        assert_eq!(ORIGINAL_FILENAME.len(), 34);
        assert_eq!(INTERNAL_NAME.len(), 24);

        let mut b = vec![0u8; 512];
        b[0] = b'M'; b[1] = b'Z';
        put32le(&mut b, DOS_LFANEW, 128);
        put32le(&mut b, 128, IMAGE_NT_SIGNATURE);
        put16le(&mut b, 128 + PE_NSEC, 1);
        put32le(&mut b, 128 + PE_TIME, 1234567);
        put16le(&mut b, 128 + PE_OPTHDR, 0);
        let sec = 128 + PE_SIZE;
        b[sec..sec + 5].copy_from_slice(b".text");
        put32le(&mut b, sec + SEC_RAWSIZE, 512);
        put32le(&mut b, sec + SEC_RAWPTR, 256);
        let (time, calc) = exe_pe_size(&b).unwrap();
        assert_eq!(time, 1234567);
        assert_eq!(calc, 256 + 512);
        assert_eq!(exe_coff_offset(&b), None);

        // MSDOS COFF: blocks=2 last=0 -> coff=1024
        let mut m = vec![0u8; 2048];
        m[0] = b'M'; m[1] = b'Z';
        put16le(&mut m, DOS_BLOCKS, 2);
        m[1024] = 0x4c; m[1025] = 0x01;
        assert_eq!(exe_coff_offset(&m), Some(1024));
    }
}
