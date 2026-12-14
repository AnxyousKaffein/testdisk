//! Puerto Rust de `src/file_ogg.c`, `src/file_pa.c`,
//! `src/file_paf.c` y `src/file_pap.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch41-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `ogg`: firma OggS+0; extension ogv si hay firma Theora en
//!   28 o 0x78; calc=0 al inicio; data_check propio (cadena de
//!   paginas Ogg con tamanos de segmento); guarda BOS
//!   (header_ignored si ya es ogg y no es principio de stream).
//!   Bifurca por blocksize>27+255 para fijar data_check.
//! - `pa`: firma PaFile; rechaza size le64@12 > MAX; calc=70+size
//!   (sin chequeo de contenido). Size compartidos.
//! - `paf`/`pap`: firmas simples sin chequeo. pap con max
//!   propio 1 MiB en la hint.

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;
/// `max_filesize=1024*1024` de `file_hint_pap`.
pub const PAP_MAX_FILESIZE: u64 = 1024 * 1024;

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

fn le64_at(b: &[u8], off: usize) -> Option<u64> {
    b.get(off..off + 8).map(|s| {
        u64::from_le_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]])
    })
}

/// `file_hint_ogg` (`src/file_ogg.c:38`).
pub const OGG_HEADER: [u8; 5] = [b'O', b'g', b'g', b'S', 0x00];
pub const HINT_OGG: FormatHint = FormatHint {
    extension: "ogg",
    description: "OGG audio",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &OGG_HEADER,
};
/// Firma Theora que decide la extension `ogv`.
pub const OGG_THEORA: [u8; 7] = [0x80, b't', b'h', b'e', b'o', b'r', b'a'];
/// Flag BOS (inicio de stream) en el byte de cabecera 5.
pub const OGG_BOS_FLAG: u8 = 0x02;

/// Extension segun `header_check_ogg_aux`: ogv si Theora en
/// 28 (pagina corta) o 0x78 (pagina con captura), si no ogg.
pub fn ogg_extension(buffer: &[u8]) -> &'static str {
    if buffer.get(28..35) == Some(&OGG_THEORA[..]) || buffer.get(0x78..0x78 + 7) == Some(&OGG_THEORA[..]) {
        "ogv"
    } else {
        "ogg"
    }
}

/// Tamano de una pagina Ogg en `buffer[i..]`: cabecera 27 +
/// tabla de segmentos + suma de longitudes. None si falta la
/// firma o el buffer no alcanza (equivale a DC_STOP en el corte).
pub fn ogg_page_size(buffer: &[u8], i: usize) -> Option<usize> {
    if buffer.get(i..i + 5) != Some(&OGG_HEADER[..]) {
        return None;
    }
    let nseg = usize::from(*buffer.get(i + 26)?);
    let header_size = nseg + 27;
    let table = buffer.get(i + 27..i + 27 + nseg)?;
    let page_size = header_size + table.iter().map(|&b| usize::from(b)).sum::<usize>();
    if page_size < 27 {
        return None;
    }
    Some(page_size)
}

/// `file_hint_pa` (`src/file_pa.c:39`).
pub const PA_HEADER: [u8; 8] = [b'P', b'a', b'F', b'i', b'L', b'e', 0x00, 0x04];
pub const HINT_PA: FormatHint = FormatHint {
    extension: "pa",
    description: "PowerArchiver",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &PA_HEADER,
};
/// Offset del tamano le64 en `struct pa_header` (8+4=12).
pub const PA_SIZE_OFF: usize = 12;

/// Aceptacion de `header_check_pa`: size<=MAX; calc=70+size.
pub fn pa_accept(buffer: &[u8]) -> Option<u64> {
    let size = le64_at(buffer, PA_SIZE_OFF)?;
    if size > PHOTOREC_MAX_FILE_SIZE {
        return None;
    }
    Some(70 + size)
}

/// `file_hint_paf` (`src/file_paf.c:37`).
pub const PAF_HEADER: [u8; 11] = [b'5', b'0', b'0', 0x00, b'5', b'0', b'0', 0x00, b'P', b'A', b'F'];
pub const HINT_PAF: FormatHint = FormatHint {
    extension: "paf",
    description: "Personal Ancestral File",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &PAF_HEADER,
};

/// `file_hint_pap` (`src/file_pap.c:38`).
pub const PAP_HEADER: [u8; 4] = [b'P', b'A', b'P', b'1'];
pub const HINT_PAP: FormatHint = FormatHint {
    extension: "pap",
    description: "Papyrus word file",
    max_filesize: PAP_MAX_FILESIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &PAP_HEADER,
};

#[cfg(test)]
mod tests {
    use super::*;

    fn put64le(b: &mut [u8], off: usize, v: u64) {
        b[off..off + 8].copy_from_slice(&v.to_le_bytes());
    }

    #[test]
    fn hints_lote42() {
        assert_eq!(HINT_OGG.extension, "ogg");
        assert_eq!(HINT_OGG.description, "OGG audio");
        assert_eq!(HINT_OGG.signature, &OGG_HEADER);
        assert_eq!(OGG_HEADER.len(), 5);
        assert_eq!(OGG_THEORA, [0x80, b't', b'h', b'e', b'o', b'r', b'a']);
        assert_eq!(HINT_PA.extension, "pa");
        assert_eq!(HINT_PA.description, "PowerArchiver");
        assert_eq!(HINT_PA.signature, &PA_HEADER);
        assert_eq!(PA_SIZE_OFF, 12);
        assert_eq!(HINT_PAF.extension, "paf");
        assert_eq!(HINT_PAF.description, "Personal Ancestral File");
        assert_eq!(HINT_PAF.signature, &PAF_HEADER);
        assert_eq!(HINT_PAP.extension, "pap");
        assert_eq!(HINT_PAP.description, "Papyrus word file");
        assert_eq!(HINT_PAP.max_filesize, PAP_MAX_FILESIZE);
        assert_eq!(HINT_PAP.signature, &PAP_HEADER);
        for h in [HINT_OGG, HINT_PA, HINT_PAF] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
        assert_eq!(HINT_PAP.recover, 1);
        assert_eq!(HINT_PAP.enable_by_default, 1);
        assert_eq!(PAP_MAX_FILESIZE, 1024 * 1024);
    }

    #[test]
    fn aceptaciones_lote42() {
        // ogg: extension segun Theora en 28
        let mut o = vec![0u8; 0x80];
        o[0..5].copy_from_slice(&OGG_HEADER);
        assert_eq!(ogg_extension(&o), "ogg");
        o[28..35].copy_from_slice(&OGG_THEORA);
        assert_eq!(ogg_extension(&o), "ogv");
        o[28] = 0;
        o[0x78..0x78 + 7].copy_from_slice(&OGG_THEORA);
        assert_eq!(ogg_extension(&o), "ogv");
        // pagina: 2 segmentos (10+20) -> 27+2+30 = 59
        let mut pg = vec![0u8; 80];
        pg[0..5].copy_from_slice(&OGG_HEADER);
        pg[26] = 2;
        pg[27] = 10;
        pg[28] = 20;
        assert_eq!(ogg_page_size(&pg, 0), Some(59));
        pg[0] = b'X';
        assert_eq!(ogg_page_size(&pg, 0), None);

        // pa
        let mut p = vec![0u8; 20];
        p[0..8].copy_from_slice(&PA_HEADER);
        put64le(&mut p, PA_SIZE_OFF, 1000);
        assert_eq!(pa_accept(&p), Some(1070));
        put64le(&mut p, PA_SIZE_OFF, PHOTOREC_MAX_FILE_SIZE + 1);
        assert_eq!(pa_accept(&p), None);
    }
}
