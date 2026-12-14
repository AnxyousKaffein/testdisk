//! Puerto Rust de `src/file_par2.c`, `src/file_pcap.c`,
//! `src/file_pcb.c` y `src/file_pct.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch42-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `par2`: firma PAR2\0PKT; length le64@8 (%4==0, >=16, <=MAX);
//!   min=64+length; guarda adv si ya es par2; bifurca por
//!   blocksize<16 (sin data_check). data_check propio (cadena
//!   PAR2 con longitudes) y rename propio (busca paquete
//!   FileDesc a cualquier offset, lee desde 0x78).
//! - `pcap`: DOS firmas little-endian (d4c3b2a1, versiones 1/2);
//!   sin chequeo. (En DJGPP la extension seria "pcp"; no aplica
//!   en este build Linux.)
//! - `pcb`: firma de 8B; min=8 sin chequeo.
//! - `pct`: firma PICTv2 en 0x20a; check completo en 0x200
//!   (XMin/YMin/OYMin==0, ordenes, version 0x0011/0x02ff);
//!   guarda adv solo si el recovery viejo es INDD; min=max(
//!   filesize_be16, 0x200+40); file_check propio (redondea
//!   file_size a multiplo de 64KiB sobre el minimo).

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

fn le64_at(b: &[u8], off: usize) -> Option<u64> {
    b.get(off..off + 8).map(|s| {
        u64::from_le_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]])
    })
}
fn be16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2).map(|s| u16::from_be_bytes([s[0], s[1]]))
}

/// `file_hint_par2` (`src/file_par2.c:39`).
pub const PAR2_HEADER: [u8; 8] = [b'P', b'A', b'R', b'2', 0x00, b'P', b'K', b'T'];
pub const HINT_PAR2: FormatHint = FormatHint {
    extension: "par2",
    description: "parchive",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &PAR2_HEADER,
};
/// Marca del paquete FileDesc que busca `file_rename_par2`.
pub const PAR2_FILEDESC: [u8; 16] = *b"PAR 2.0\x00FileDesc";
/// Offset dentro del paquete donde empieza el nombre (0x78).
pub const PAR2_NAME_OFF: usize = 0x78;

/// Longitud de paquete valida: %4==0, >=16, <=MAX (en rename el
/// C usa >=MAX; en check/data_check usa >MAX: fiel a cada sitio).
pub fn par2_length_ok(length: u64, strict: bool) -> bool {
    if length % 4 != 0 || length < 16 {
        return false;
    }
    if strict {
        length < PHOTOREC_MAX_FILE_SIZE
    } else {
        length <= PHOTOREC_MAX_FILE_SIZE
    }
}

/// Aceptacion de `header_check_par2`: length le64@8 valida.
/// Devuelve el `min_filesize` a fijar (64+length).
pub fn par2_accept(buffer: &[u8]) -> Option<u64> {
    let length = le64_at(buffer, 8)?;
    if !par2_length_ok(length, false) {
        return None;
    }
    Some(64 + length)
}

/// `file_hint_pcap` (`src/file_pcap.c:37`).
pub const PCAP_HEADER1: [u8; 6] = [0xd4, 0xc3, 0xb2, 0xa1, 0x01, 0x00];
pub const PCAP_HEADER2: [u8; 6] = [0xd4, 0xc3, 0xb2, 0xa1, 0x02, 0x00];
pub const HINT_PCAP: FormatHint = FormatHint {
    extension: "pcap",
    description: "tcpdump capture file",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &PCAP_HEADER1,
};

/// `file_hint_pcb` (`src/file_pcb.c:37`).
pub const PCB_HEADER: [u8; 8] = [b'D', b's', b'g', 0x00, 0x0a, b'd', 0x0a, 0x00];
pub const HINT_PCB: FormatHint = FormatHint {
    extension: "pcb",
    description: "PCB Wizard",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &PCB_HEADER,
};
/// `min_filesize=8` de `header_check_pcb`.
pub const PCB_MIN: u64 = 8;

/// `file_hint_pct` (`src/file_pct.c:42`).
pub const PCT_HEADER: [u8; 6] = [0x00, 0x11, 0x02, 0xff, 0x0c, 0x00];
pub const HINT_PCT: FormatHint = FormatHint {
    extension: "pct",
    description: "Macintosh Picture",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0x20a,
    signature: &PCT_HEADER,
};
/// `sizeof(struct pct_file_entry)` packed = 40 (medido).
pub const PCT_ENTRY_SIZE: usize = 40;
/// La entrada PICT empieza en 0x200.
pub const PCT_ENTRY_OFF: usize = 0x200;
/// Offsets dentro de la entrada (medidos): relativos a 0x200.
pub const PCT_XMIN: usize = 2;
pub const PCT_YMIN: usize = 4;
pub const PCT_XMAX: usize = 6;
pub const PCT_YMAX: usize = 8;
pub const PCT_VOP: usize = 10;
pub const PCT_VNUM: usize = 12;
pub const PCT_OXMIN: usize = 28;
pub const PCT_OYMIN: usize = 30;
pub const PCT_OXMAX: usize = 32;
pub const PCT_OYMAX: usize = 34;

/// Aceptacion pura de `header_check_pct`: devuelve el
/// `min_filesize` a fijar o None (sin la guarda INDD, que va
/// en lib.rs porque compara identidad de hint).
pub fn pct_accept(buffer: &[u8]) -> Option<u64> {
    let at = |off: usize| be16_at(buffer, PCT_ENTRY_OFF + off);
    let (Some(xmin), Some(ymin), Some(xmax), Some(ymax)) =
        (at(PCT_XMIN), at(PCT_YMIN), at(PCT_XMAX), at(PCT_YMAX))
    else {
        return None;
    };
    let (Some(oxmin), Some(oymin), Some(oxmax), Some(oymax), Some(vo), Some(vn)) = (
        at(PCT_OXMIN),
        at(PCT_OYMIN),
        at(PCT_OXMAX),
        at(PCT_OYMAX),
        at(PCT_VOP),
        at(PCT_VNUM),
    ) else {
        return None;
    };
    let order_ok = xmin <= xmax
        && ymin <= ymax
        && ((oxmin <= oxmax && oymin <= oymax) || (oymax <= oxmax && oymin <= oxmin));
    if !order_ok || xmin != 0 || ymin != 0 || oymin != 0 || vo != 0x0011 || vn != 0x02ff {
        return None;
    }
    let declared = u64::from(be16_at(buffer, PCT_ENTRY_OFF)?);
    let floor = (PCT_ENTRY_OFF + PCT_ENTRY_SIZE) as u64;
    Some(if declared > floor { declared } else { floor })
}

/// Transliteracion de `file_check_pct`: valida el tamano o lo
/// recorta a `min + (file_size-min) redondeado a 64KiB`. Devuelve
/// el nuevo file_size (0 si < 0x210 o < min, como el C).
pub fn pct_file_size(file_size: u64, min_filesize: u64) -> u64 {
    if file_size < 0x210 || file_size < min_filesize {
        return 0;
    }
    let diff = file_size - min_filesize;
    min_filesize + (diff & 0xffff_ffff_ffff_0000)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put64le(b: &mut [u8], off: usize, v: u64) {
        b[off..off + 8].copy_from_slice(&v.to_le_bytes());
    }
    fn put16be(b: &mut [u8], off: usize, v: u16) {
        b[off..off + 2].copy_from_slice(&v.to_be_bytes());
    }
    #[allow(dead_code)]
    fn put32be(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_be_bytes());
        let _ = v;
    }

    #[test]
    fn hints_lote43() {
        assert_eq!(HINT_PAR2.extension, "par2");
        assert_eq!(HINT_PAR2.description, "parchive");
        assert_eq!(HINT_PAR2.signature, &PAR2_HEADER);
        assert_eq!(PAR2_FILEDESC, *b"PAR 2.0\x00FileDesc");
        assert_eq!(PAR2_NAME_OFF, 0x78);
        assert_eq!(HINT_PCAP.extension, "pcap");
        assert_eq!(HINT_PCAP.description, "tcpdump capture file");
        assert_eq!(HINT_PCAP.signature, &PCAP_HEADER1);
        assert_eq!(PCAP_HEADER2, [0xd4, 0xc3, 0xb2, 0xa1, 0x02, 0x00]);
        assert_eq!(HINT_PCB.extension, "pcb");
        assert_eq!(HINT_PCB.description, "PCB Wizard");
        assert_eq!(HINT_PCB.signature, &PCB_HEADER);
        assert_eq!(PCB_MIN, 8);
        assert_eq!(HINT_PCT.extension, "pct");
        assert_eq!(HINT_PCT.description, "Macintosh Picture");
        assert_eq!(HINT_PCT.sig_offset, 0x20a);
        assert_eq!(HINT_PCT.signature, &PCT_HEADER);
        assert_eq!(PCT_ENTRY_SIZE, 40);
        assert_eq!(PCT_OXMIN, 28);
        for h in [HINT_PAR2, HINT_PCAP, HINT_PCB, HINT_PCT] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
    }

    #[test]
    fn aceptaciones_lote43() {
        // par2
        let mut p = vec![0u8; 16];
        p[0..8].copy_from_slice(&PAR2_HEADER);
        put64le(&mut p, 8, 64);
        assert_eq!(par2_accept(&p), Some(128));
        put64le(&mut p, 8, 63);
        assert_eq!(par2_accept(&p), None);
        put64le(&mut p, 8, 12);
        assert_eq!(par2_accept(&p), None);
        assert!(par2_length_ok(16, false));
        // MAX es (1<<41)-1, impar: %4!=0 lo rechaza en ambos modos.
        assert!(!par2_length_ok(PHOTOREC_MAX_FILE_SIZE, true));
        assert!(!par2_length_ok(PHOTOREC_MAX_FILE_SIZE, false));
        assert!(par2_length_ok(PHOTOREC_MAX_FILE_SIZE - 3, false));
        assert!(par2_length_ok(PHOTOREC_MAX_FILE_SIZE - 3, true));
        assert!(par2_length_ok(64, true));

        // pct valido: entrada en 0x200
        let mut t = vec![0u8; 0x228];
        let put = |b: &mut [u8], off: usize, v: u16| put16be(b, PCT_ENTRY_OFF + off, v);
        put(&mut t, PCT_XMAX, 100);
        put(&mut t, PCT_YMAX, 80);
        put(&mut t, PCT_VOP, 0x0011);
        put(&mut t, PCT_VNUM, 0x02ff);
        assert_eq!(pct_accept(&t), Some(0x228));
        put16be(&mut t, PCT_ENTRY_OFF, 900); // filesize be16 en 0x200
        assert_eq!(pct_accept(&t), Some(900));
        put(&mut t, PCT_XMIN, 5);
        assert_eq!(pct_accept(&t), None);
        // file_check_pct
        assert_eq!(pct_file_size(0x100, 0x228), 0);
        assert_eq!(pct_file_size(0x228 + 0x1_0000, 0x228), 0x228 + 0x1_0000);
        assert_eq!(pct_file_size(0x228 + 0x8000, 0x228), 0x228);
    }
}
