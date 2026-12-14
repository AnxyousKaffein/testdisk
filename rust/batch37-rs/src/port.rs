//! Puerto Rust de `src/file_mig.c`, `src/file_mk5.c`,
//! `src/file_mkv.c` y `src/file_mobi.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch36-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `mig`: firma "1giM"+2; exige "MRTS"@0x34. file_check propio:
//!   cadena de bloques MRTS desde 0x34 (cada uno header 24B:
//!   magic le32=0x5354524d + s_size@8); para en offset+8 si
//!   falta magic/datos o si offset>=PHOTOREC_MAX; si fread<8
//!   deja file_size=0.
//! - `mk5`: firma 36ffffff; exige bytes 00 40 1c 46 en 0x1c.
//! - `mkv`: firma EBML 1a45dfa3; check completo EBML (elemento
//!   DocType 4282 buscado con EBML_find entre los elementos de
//!   cabecera; extension segun DocType string: "matroska"->mkv,
//!   "webm"->webm, otro->ebml; 9/5 bytes tambien aceptan, quirk
//!   de memcmp con len literal en el C). Segmento con tamaño
//!   conocido -> calc + Size compartidos; desconocido
//!   (todo-unos) -> exactamente sin calc ni checks.
//!   EBML_read_unsigned transliterado (vint: bit lider marca la
//!   longitud; 0x00 invalido).
//! - `mobi`: firma "BOOKMOBI" en 0x3c; footer FLIS/FCIS propio
//!   (58B) + 26 extra.
//! Nota: `file_mlv.c` (241 lineas, Magic Lantern) va en bloque
//! propio; `file_mov.c` (676) y `file_mp3.c` (825) tambien,
//! por tamaño. Este lote toma mig+mk5+mkv+mobi.

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;
/// `sizeof(struct MIG_HDR)` packed = 6*4 = 24.
pub const MIG_HDR_SIZE: usize = 24;
/// Magic de bloque MRTS como le32.
pub const MIG_BLOCK_MAGIC: u32 = 0x5354_524D;
/// Offset del primer bloque MRTS (`0x34` en `file_check_mig`).
pub const MIG_FIRST_BLOCK: u64 = 0x34;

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

/// `file_hint_mig` (`src/file_mig.c:41`).
pub const MIG_HEADER: [u8; 8] = [b'1', b'g', b'i', b'M', 0x02, 0x00, 0x00, 0x00];
pub const HINT_MIG: FormatHint = FormatHint {
    extension: "mig",
    description: "Windows Migration Backup",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &MIG_HEADER,
};

/// Aceptacion de `header_check_mig`: "MRTS" en 0x34.
pub fn mig_accept(buffer: &[u8]) -> bool {
    buffer.get(0x34..0x38) == Some(b"MRTS")
}

/// Transliteracion pura de `file_check_mig` sobre bytes de
/// fichero: devuelve el `file_size` final (0 si fread<8 al
/// principio de un bloque, como el C).
pub fn mig_file_size(data: &[u8]) -> u64 {
    let mut offset: u64 = MIG_FIRST_BLOCK;
    loop {
        let start = match usize::try_from(offset) {
            Ok(v) => v,
            Err(_) => return 0,
        };
        let Some(block) = data.get(start..start + MIG_HDR_SIZE) else {
            // fread de 1..7 bytes: el C devuelve con file_size=0
            // solo si res<8; con 0 bytes tambien res=0<8.
            return 0;
        };
        if le32_at(block, 0) != Some(MIG_BLOCK_MAGIC) || offset >= PHOTOREC_MAX_FILE_SIZE {
            return offset + 8;
        }
        offset += MIG_HDR_SIZE as u64 + u64::from(le32_at(block, 8).unwrap_or(0));
    }
}

/// `file_hint_mk5` (`src/file_mk5.c:36`).
pub const MK5_HEADER: [u8; 4] = [0x36, 0xff, 0xff, 0xff];
pub const HINT_MK5: FormatHint = FormatHint {
    extension: "mk5",
    description: "Custom CAD-CAM",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &MK5_HEADER,
};
/// Segunda marca de `header_check_mk5` en 0x1c.
pub const MK5_HEADER2: [u8; 4] = [0x00, 0x40, 0x1c, 0x46];

/// Aceptacion de `header_check_mk5`: marca en 0x1c.
pub fn mk5_accept(buffer: &[u8]) -> bool {
    buffer.get(0x1c..0x20) == Some(&MK5_HEADER2[..])
}

/// `file_hint_mkv` (`src/file_mkv.c:47`).
pub const EBML_MAGIC: [u8; 4] = [0x1a, 0x45, 0xdf, 0xa3];
pub const HINT_MKV: FormatHint = FormatHint {
    extension: "mkv",
    description: "Matroska",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &EBML_MAGIC,
};
/// ID del elemento DocType y del Segmento EBML.
pub const EBML_DOCTYPE: [u8; 2] = [0x42, 0x82];
pub const EBML_SEGMENT: [u8; 4] = [0x18, 0x53, 0x80, 0x67];

/// Transliteracion de `EBML_read_unsigned` (`src/file_mkv.c:67`):
/// devuelve (bytes consumidos, valor) o None si invalido
/// (buffer vacio, primer byte 0x00, o buffer < bytes).
pub fn ebml_read_unsigned(p: &[u8]) -> Option<(usize, u64)> {
    let c = *p.first()?;
    if c == 0 {
        return None;
    }
    let mut test_bit: u8 = 0x80;
    let mut bytes: usize = 1;
    while c & test_bit != test_bit {
        test_bit >>= 1;
        bytes += 1;
        if test_bit == 0 {
            return None; // inalcanzable: c!=0 garantiza un bit
        }
    }
    if p.len() < bytes {
        return None;
    }
    let mut val = u64::from(c & !test_bit);
    for i in 1..bytes {
        val = (val << 8) + u64::from(p[i]);
    }
    Some((bytes, val))
}

/// Transliteracion de `EBML_find`: busca el ID en la secuencia de
/// elementos (id vint + size vint + payload); devuelve el offset
/// tras el ID (como el C: `offset+bytes`) o None.
pub fn ebml_find(buffer: &[u8], header: &[u8]) -> Option<usize> {
    let mut offset: usize = 0;
    while offset < buffer.len() {
        let (bytes, _) = ebml_read_unsigned(&buffer[offset..])?;
        if bytes == header.len() && buffer.get(offset..offset + bytes)? == header {
            return Some(offset + bytes);
        }
        offset += bytes;
        if offset >= buffer.len() {
            return None;
        }
        let (sbytes, size) = ebml_read_unsigned(&buffer[offset..])?;
        if size > buffer.len() as u64 {
            return None;
        }
        offset += sbytes;
        offset += size as usize;
    }
    None
}

/// `signature_to_extension` (`src/file_mkv.c:192`): quirk fiel,
/// memcmp con len 9/5 compara un byte extra tras la cadena.
pub fn signature_to_extension(s: &[u8]) -> &'static str {
    if (s.len() == 8 && s == b"matroska") || (s.len() == 9 && s == b"matroska\x00") {
        "mkv"
    } else if (s.len() == 4 && s == b"webm") || (s.len() == 5 && s == b"webm\x00") {
        "webm"
    } else {
        "ebml"
    }
}

/// Resultado de `header_check_mkv` puro: extension y calc
/// opcional (None = segment_size desconocido, sin Size).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MkvAccept {
    pub extension: &'static str,
    pub calc: Option<u64>,
}

/// Transliteracion de `header_check_mkv` (`src/file_mkv.c:209`).
pub fn mkv_accept(buffer: &[u8]) -> Option<MkvAccept> {
    if buffer.get(..4)? != EBML_MAGIC.as_slice() {
        return None;
    }
    let (len, header_data_size) = ebml_read_unsigned(&buffer[4..])?;
    let header_data_offset = 4 + len;
    if header_data_offset >= buffer.len() || header_data_size >= buffer.len() as u64 {
        return None;
    }
    let segment_offset = header_data_offset + header_data_size as usize;
    if segment_offset + 4 >= buffer.len()
        || buffer.get(segment_offset..segment_offset + 4)? != EBML_SEGMENT.as_slice()
    {
        return None;
    }
    let seg = segment_offset + 4;
    let (slen, raw_segment_size) = ebml_read_unsigned(&buffer[seg..])?;
    let segment_data_offset = (seg + slen) as u64;
    let segment_size = if raw_segment_size == (1u64 << (7 * slen)) - 1 {
        0
    } else {
        raw_segment_size
    };
    let header_area = &buffer[header_data_offset..header_data_offset + header_data_size as usize];
    let offset_doctype = ebml_find(header_area, &EBML_DOCTYPE)?;
    if header_data_size <= offset_doctype as u64 {
        return None;
    }
    let rest = &header_area[offset_doctype..];
    let (bytes, strlength) = ebml_read_unsigned(rest)?;
    if bytes as u64 + strlength > rest.len() as u64 {
        return None;
    }
    let doc = rest.get(bytes..bytes + strlength as usize)?;
    let extension = signature_to_extension(doc);
    let calc = if segment_size > 0 {
        Some(segment_data_offset + segment_size)
    } else {
        None
    };
    Some(MkvAccept { extension, calc })
}

/// `file_hint_mobi` (`src/file_mobi.c:37`).
pub const HINT_MOBI: FormatHint = FormatHint {
    extension: "mobi",
    description: "Mobi e-book",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0x3c,
    signature: b"BOOKMOBI",
};
/// Footer FLIS/FCIS de `file_check_mobi` con 26 extra.
pub const MOBI_FOOTER: [u8; 58] = [
    b'F', b'L', b'I', b'S', 0x00, 0x00, 0x00, 0x08, 0x00, b'A', 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x01, 0x00, 0x03,
    0x00, 0x00, 0x00, 0x03, 0x00, 0x00, 0x00, 0x01, 0xff, 0xff, 0xff, 0xff,
    b'F', b'C', b'I', b'S', 0x00, 0x00, 0x00, 0x14, 0x00, 0x00, 0x00, 0x10,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
];
pub const MOBI_FOOTER_EXTRA: u32 = 26;

#[cfg(test)]
mod tests {
    use super::*;

    fn vint(v: u64, len: usize) -> Vec<u8> {
        // codifica v como vint de `len` bytes (bit lider puesto)
        let lead = 0x80u64 >> (len - 1);
        let total = lead.wrapping_mul(1u64 << (8 * (len - 1))) | v;
        total.to_be_bytes()[(8 - len)..].to_vec()
    }
    fn elem(id: &[u8], payload: &[u8], size_len: usize) -> Vec<u8> {
        let mut v = id.to_vec();
        v.extend(vint(payload.len() as u64, size_len));
        v.extend(payload);
        v
    }

    #[test]
    fn hints_lote37() {
        assert_eq!(HINT_MIG.extension, "mig");
        assert_eq!(HINT_MIG.description, "Windows Migration Backup");
        assert_eq!(HINT_MIG.signature, &MIG_HEADER);
        assert_eq!(MIG_HDR_SIZE, 24);
        assert_eq!(MIG_BLOCK_MAGIC, 0x5354_524D);
        assert_eq!(HINT_MK5.extension, "mk5");
        assert_eq!(HINT_MK5.description, "Custom CAD-CAM");
        assert_eq!(HINT_MK5.signature, &MK5_HEADER);
        assert_eq!(MK5_HEADER2, [0x00, 0x40, 0x1c, 0x46]);
        assert_eq!(HINT_MKV.extension, "mkv");
        assert_eq!(HINT_MKV.description, "Matroska");
        assert_eq!(HINT_MKV.signature, &EBML_MAGIC);
        assert_eq!(EBML_SEGMENT, [0x18, 0x53, 0x80, 0x67]);
        assert_eq!(HINT_MOBI.extension, "mobi");
        assert_eq!(HINT_MOBI.description, "Mobi e-book");
        assert_eq!(HINT_MOBI.sig_offset, 0x3c);
        assert_eq!(HINT_MOBI.signature, b"BOOKMOBI");
        assert_eq!(MOBI_FOOTER.len(), 58);
        assert_eq!(MOBI_FOOTER_EXTRA, 26);
        for h in [HINT_MIG, HINT_MK5, HINT_MKV, HINT_MOBI] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    #[test]
    fn aceptaciones_lote37() {
        // mig: MRTS en 0x34 y cadena de bloques
        let mut g = vec![0u8; 0x34 + 24 + 30];
        g[0..8].copy_from_slice(&MIG_HEADER);
        g[0x34..0x38].copy_from_slice(b"MRTS");
        assert!(mig_accept(&g));
        let mut data = g.clone();
        data[0x34..0x38].copy_from_slice(&MIG_BLOCK_MAGIC.to_le_bytes());
        data[0x34 + 8..0x34 + 12].copy_from_slice(&6u32.to_le_bytes());
        // segundo bloque en 0x34+24+6 = sinmagic -> size = offset+8
        assert_eq!(mig_file_size(&data), 0x34 + 24 + 6 + 8);
        // fread corto: sin datos -> 0
        assert_eq!(mig_file_size(&[0u8; 4]), 0);
        assert!(!mig_accept(&[0u8; 0x38]));

        // mk5
        let mut k = vec![0u8; 0x20];
        k[0..4].copy_from_slice(&MK5_HEADER);
        k[0x1c..0x20].copy_from_slice(&MK5_HEADER2);
        assert!(mk5_accept(&k));
        k[0x1c] = 1;
        assert!(!mk5_accept(&k));

        // vint
        assert_eq!(ebml_read_unsigned(&[0x81]), Some((1, 1)));
        assert_eq!(ebml_read_unsigned(&[0x01, 0x00, 0x00, 0x00]), None); // vint de 8B truncado
        assert_eq!(ebml_read_unsigned(&[0x01, 0, 0, 0, 0, 0, 0, 0]), Some((8, 0)));
        assert_eq!(ebml_read_unsigned(&[0x00]), None);
        assert_eq!(ebml_read_unsigned(&[0x40]), None);

        // mkv completo: cabecera con DocType "matroska" + Segmento
        let mut hdr = elem(&[0x42, 0x86], &[0x01], 1); // DocTypeVersion
        hdr.extend(elem(&EBML_DOCTYPE, b"matroska", 1));
        let mut b = EBML_MAGIC.to_vec();
        b.extend(vint(hdr.len() as u64, 1));
        b.extend(&hdr);
        b.extend(EBML_SEGMENT);
        b.extend(vint(100, 1));
        b.extend(&[0u8; 100]);
        let acc = mkv_accept(&b).expect("mkv valido");
        assert_eq!(acc.extension, "mkv");
        assert_eq!(acc.calc, Some((b.len() - 100) as u64 + 100));
        // webm + segmento desconocido (0xFF = todo-unos 1B)
        let mut hdr2 = elem(&EBML_DOCTYPE, b"webm", 1);
        let _ = &mut hdr2;
        let mut b2 = EBML_MAGIC.to_vec();
        b2.extend(vint(hdr2.len() as u64, 1));
        b2.extend(&hdr2);
        b2.extend(EBML_SEGMENT);
        b2.push(0xff);
        b2.extend(&[0u8; 20]);
        let acc2 = mkv_accept(&b2).expect("webm valido");
        assert_eq!(acc2.extension, "webm");
        assert_eq!(acc2.calc, None);
        // DocType desconocido -> ebml
        let mut hdr3 = elem(&EBML_DOCTYPE, b"otro", 1);
        let _ = &mut hdr3;
        let mut b3 = EBML_MAGIC.to_vec();
        b3.extend(vint(hdr3.len() as u64, 1));
        b3.extend(&hdr3);
        b3.extend(EBML_SEGMENT);
        b3.push(0x81);
        let acc3 = mkv_accept(&b3).expect("ebml valido");
        assert_eq!(acc3.extension, "ebml");
    }
}
