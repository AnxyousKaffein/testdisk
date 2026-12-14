//! Puerto Rust de `src/file_nk2.c`, `src/file_oci.c`,
//! `src/file_one.c` y `src/file_orf.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch40-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `nk2`: firma 0df0adba; sin chequeo en cabecera. file_check
//!   propio completo (items/entradas tipeadas, errores dejan
//!   file_size=0 con offset_error; +12 finales). max propio 100MiB.
//! - `oci`: firma OPIM; check rechaza size>=0x0fffffff0 y exige
//!   segundo atomo "Oxxx" si cabe; bifurca por blocksize<8.
//!   data_check propio (cadena de atomos OA-Z).
//! - `one`: firma GUID 16B; size le32@196 >= 200; calc=size. Size.
//! - `orf`: DOS checks (IIRS simple / IIRO con fecha TIFF +
//!   file_check_tiff_le externo).

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;
/// `NK2_MAX_FILESIZE` (100 MiB).
pub const NK2_MAX_FILESIZE: u64 = 100 * 1024 * 1024;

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

/// `file_hint_nk2` (`src/file_nk2.c:44`).
pub const NK2_HEADER: [u8; 8] = [0x0d, 0xf0, 0xad, 0xba, 0x0a, 0x00, 0x00, 0x00];
pub const HINT_NK2: FormatHint = FormatHint {
    extension: "nk2",
    description: "Outlook Nickfile",
    max_filesize: NK2_MAX_FILESIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &NK2_HEADER,
};
/// `sizeof(nk2Header)`=16, `itemHeader`=4, `entryHeader`=16
/// (medidos con offsetof/sizeof); items_count@12, value_type@0.
pub const NK2_HEADER_SIZE: usize = 16;
pub const NK2_ITEM_SIZE: usize = 4;
pub const NK2_ENTRY_SIZE: usize = 16;
pub const NK2_ITEMS_COUNT_OFF: usize = 12;

/// Tipos PT_* con tamano 0 (sin cuerpo extra) en `file_check_nk2`.
pub const PT_LONG: u16 = 0x0003;
pub const PT_NULL: u16 = 0x0001;
pub const PT_ERROR: u16 = 0x000a;
pub const PT_BOOLEAN: u16 = 0x000b;
/// Tipos con cuerpo: u32 entry_size + payload.
pub const PT_UNICODE: u16 = 0x001f;
pub const PT_BINARY: u16 = 0x0102;

/// Resultado de `file_check_nk2` puro sobre bytes de fichero:
/// (file_size final, offset_error). file_size=0 en error.
pub fn nk2_file_size(data: &[u8]) -> (u64, u64) {
    let items = match le32_at(data, NK2_ITEMS_COUNT_OFF) {
        Some(v) => u64::from(v),
        None => return (0, 0),
    };
    let mut fs: u64 = NK2_HEADER_SIZE as u64;
    for _item in 0..items {
        if fs >= NK2_MAX_FILESIZE {
            return (0, 0);
        }
        let Some(entries) = data.get(fs as usize..fs as usize + 4).and_then(|s| le32_at(s, 0)) else {
            return (0, fs);
        };
        fs += NK2_ITEM_SIZE as u64;
        for _entry in 0..u64::from(entries) {
            let Some(hdr) = data.get(fs as usize..fs as usize + NK2_ENTRY_SIZE) else {
                return (0, fs);
            };
            let vt = le16_at(hdr, 0).unwrap_or(0);
            let size: u64 = match vt {
                PT_LONG | PT_BOOLEAN | PT_ERROR | PT_NULL => 0,
                PT_UNICODE | PT_BINARY => {
                    let p = (fs + NK2_ENTRY_SIZE as u64) as usize;
                    match data.get(p..p + 4).and_then(|s| le32_at(s, 0)) {
                        Some(v) => 4 + u64::from(v),
                        None => return (0, fs),
                    }
                }
                _ => return (0, fs),
            };
            fs += NK2_ENTRY_SIZE as u64;
            if fs >= NK2_MAX_FILESIZE {
                return (0, 0);
            }
            // my_fseek a fs+size: si excede el fichero, error aqui.
            if fs + size > data.len() as u64 {
                return (0, fs);
            }
            fs += size;
        }
    }
    (fs + 12, 0)
}

/// `file_hint_oci` (`src/file_oci.c:38`).
pub const OCI_HEADER: [u8; 8] = [b'O', b'P', b'I', b'M', b'0', 0x00, 0x00, 0x00];
pub const HINT_OCI: FormatHint = FormatHint {
    extension: "oci",
    description: "OpenCanvas Image",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &OCI_HEADER,
};
/// Tope de tamano del primer atomo (literal C `0x0fffffff0` =
/// 0xFFFFFFF0 = 4294967280, casi inalcanzable para un tamano u32).
pub const OCI_SIZE_MAX: u64 = 0xffff_fff0;

/// Tipo de atomo OCI valido: 'O' + 3 mayusculas.
pub fn oci_atom_type_ok(t: &[u8]) -> bool {
    t.len() == 4
        && t[0] == b'O'
        && t[1].is_ascii_uppercase()
        && t[2].is_ascii_uppercase()
        && t[3].is_ascii_uppercase()
}

/// Aceptacion de `header_check_oci`: size<tope y (si cabe el
/// segundo atomo en el buffer) su tipo valido.
pub fn oci_accept(buffer: &[u8]) -> bool {
    let Some(size) = le32_at(buffer, 4) else {
        return false;
    };
    if u64::from(size) >= OCI_SIZE_MAX {
        return false;
    }
    if 8 + size as usize + 8 <= buffer.len() {
        let t = &buffer[8 + size as usize..8 + size as usize + 4];
        return oci_atom_type_ok(t);
    }
    true
}

/// `data_check_oci`: cada atomo siguiente debe ser "Oxxx".
pub fn oci_data_ok(atoms: &[[u8; 4]]) -> bool {
    atoms.iter().all(|t| oci_atom_type_ok(t))
}

/// `file_hint_one` (`src/file_one.c:37`).
pub const ONE_HEADER: [u8; 16] = [
    0xe4, 0x52, 0x5c, 0x7b, 0x8c, 0xd8, 0xa7, 0x4d, 0xae, 0xb1, 0x53, 0x78,
    0xd0, 0x29, 0x96, 0xd3,
];
pub const HINT_ONE: FormatHint = FormatHint {
    extension: "one",
    description: "Microsoft OneNote",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &ONE_HEADER,
};
/// Offset del tamano total (le32@196) y minimo `200`.
pub const ONE_SIZE_OFF: usize = 196;
pub const ONE_MIN: u64 = 200;

/// Aceptacion de `header_check_one`: size@196 >= 200.
pub fn one_accept(buffer: &[u8]) -> Option<u64> {
    let size = u64::from(le32_at(buffer, ONE_SIZE_OFF)?);
    if size < ONE_MIN {
        return None;
    }
    Some(size)
}

/// `file_hint_orf` (`src/file_orf.c:38`).
pub const ORF_HEADER_IIRS: [u8; 8] = [0x49, 0x49, 0x52, 0x53, 0x08, 0x00, 0x00, 0x00];
pub const ORF_HEADER_IIRO: [u8; 8] = [b'I', b'I', b'R', b'O', 0x08, 0x00, 0x00, 0x00];
pub const HINT_ORF: FormatHint = FormatHint {
    extension: "orf",
    description: "Olympus Raw Format picture",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &ORF_HEADER_IIRS,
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

    #[test]
    fn hints_lote41() {
        assert_eq!(HINT_NK2.extension, "nk2");
        assert_eq!(HINT_NK2.description, "Outlook Nickfile");
        assert_eq!(HINT_NK2.max_filesize, NK2_MAX_FILESIZE);
        assert_eq!(NK2_MAX_FILESIZE, 100 * 1024 * 1024);
        assert_eq!(HINT_NK2.signature, &NK2_HEADER);
        assert_eq!(NK2_HEADER_SIZE, 16);
        assert_eq!(NK2_ENTRY_SIZE, 16);
        assert_eq!(NK2_ITEMS_COUNT_OFF, 12);
        assert_eq!(HINT_OCI.extension, "oci");
        assert_eq!(HINT_OCI.description, "OpenCanvas Image");
        assert_eq!(HINT_OCI.signature, &OCI_HEADER);
        assert_eq!(OCI_SIZE_MAX, 0xffff_fff0); // literal C 0x0fffffff0
        assert_eq!(OCI_SIZE_MAX, 4_294_967_280);
        assert_eq!(HINT_ONE.extension, "one");
        assert_eq!(HINT_ONE.description, "Microsoft OneNote");
        assert_eq!(HINT_ONE.signature, &ONE_HEADER);
        assert_eq!(ONE_SIZE_OFF, 196);
        assert_eq!(HINT_ORF.extension, "orf");
        assert_eq!(HINT_ORF.description, "Olympus Raw Format picture");
        assert_eq!(HINT_ORF.signature, &ORF_HEADER_IIRS);
        assert_eq!(ORF_HEADER_IIRO, *b"IIRO\x08\x00\x00\x00");
        for h in [HINT_NK2, HINT_OCI, HINT_ONE, HINT_ORF] {
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
        assert_eq!(HINT_OCI.max_filesize, PHOTOREC_MAX_FILE_SIZE);
        assert_eq!(HINT_ONE.max_filesize, PHOTOREC_MAX_FILE_SIZE);
        assert_eq!(HINT_ORF.max_filesize, PHOTOREC_MAX_FILE_SIZE);
    }

    #[test]
    fn aceptaciones_lote41() {
        // nk2: 1 item, 2 entradas (LONG size0 + UNICODE size 4+3)
        let mut f = vec![0u8; 200];
        f[0..8].copy_from_slice(&NK2_HEADER);
        put32le(&mut f, NK2_ITEMS_COUNT_OFF, 1);
        let mut p = NK2_HEADER_SIZE;
        put32le(&mut f, p, 2);
        p += 4;
        put16le(&mut f, p, PT_LONG);
        p += NK2_ENTRY_SIZE;
        put16le(&mut f, p, PT_UNICODE);
        p += NK2_ENTRY_SIZE;
        put32le(&mut f, p, 3);
        p += 4 + 3;
        assert_eq!(nk2_file_size(&f), (p as u64 + 12, 0));
        // tipo desconocido -> (0, fs_en_entrada)
        let mut g = f.clone();
        put16le(&mut g, NK2_HEADER_SIZE + 4, 0x9999);
        let (sz, err) = nk2_file_size(&g);
        assert_eq!(sz, 0);
        assert_eq!(err, (NK2_HEADER_SIZE + 4) as u64);

        // oci: primer atomo + segundo valido
        let mut o = vec![0u8; 40];
        o[0..4].copy_from_slice(b"OPIM");
        put32le(&mut o, 4, 16);
        o[24..28].copy_from_slice(b"OCAN");
        assert!(oci_accept(&o));
        o[24] = b'X';
        assert!(!oci_accept(&o));
        put32le(&mut o, 4, OCI_SIZE_MAX);
        o[24] = b'O';
        assert!(!oci_accept(&o));
        assert!(oci_atom_type_ok(b"OABC"));
        assert!(!oci_atom_type_ok(b"OABc"));
        assert!(oci_data_ok(&[*b"OABC", *b"OXYZ"]));
        assert!(!oci_data_ok(&[*b"OABC", *b"XABC"]));

        // one
        let mut n = vec![0u8; 200];
        n[0..16].copy_from_slice(&ONE_HEADER);
        put32le(&mut n, ONE_SIZE_OFF, 500);
        assert_eq!(one_accept(&n), Some(500));
        put32le(&mut n, ONE_SIZE_OFF, 199);
        assert_eq!(one_accept(&n), None);
    }
}
