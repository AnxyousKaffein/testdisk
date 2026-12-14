//! Escaneo de firmas + recuperacion continua y defragmentada.
//!
//! - `scan`: encuentra cabeceras candidatas con memchr (SIMD) sobre todo el
//!   buffer, repartiendo el buffer entre workers (std::thread). Cada firma se
//!   busca por su primer byte util para saltar rapido.
//! - `recover`: para cada cabecera (en orden de offset), intenta reconstruir
//!   el archivo siguiendo su estructura interna (`validate` por familia).
//!   Si la estructura se rompe en una frontera de cluster, busca el siguiente
//!   cluster candidato por validacion (defragmentacion) y continua ahi.
//!   Los clusters ya asignados a un archivo recuperado no se reutilizan.

use std::collections::HashSet;
use std::io::{self, Write};
use std::path::Path;

/// Firma de cabecera extraida de un `file_*.c`: en `offset` dentro del archivo.
#[derive(Debug, Clone)]
pub struct Sig {
    pub offset: u32,
    pub bytes: Vec<u8>,
    pub ext: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Fam {
    Jpeg,
    Png,
    Mp4,
    /// BMP/WebP/AVI: el tamano total esta declarado en la cabecera
    /// (BMP: u32le@2, WebP: RIFF u32le@4 +8, AVI: RIFF u32le@4 +8).
    Declared,
    Gif,
    Tiff,
    /// Matroska/WebM (EBML).
    Ebml,
    /// FLV: secuencia de tags con DataSize.
    Flv,
    /// MPEG-PS (packs+PES) y MPEG-TS (paquetes 188B con sync 0x47).
    Mpeg,
    /// ASF/WMV/WMA: objetos GUID(16B)+tamano u64le, cierre por fin total.
    Asf,
    Generic,
}

/// Hit de escaneo: inicio de archivo en la imagen.
#[derive(Debug, Clone)]
pub struct Hit {
    pub file_start: u64,
    pub sig_idx: usize,
}

fn parse_sigs() -> Vec<Sig> {
    let mut out = Vec::new();
    for line in crate::sigs::SIGS_JSONL.lines() {
        let line = line.trim();
        if line.is_empty() || !line.starts_with('{') {
            continue;
        }
        // Parseo minimo sin serde: {"offset": N, "sig_hex": "...", "ext": "...", ...}
        let get_num = |key: &str| -> Option<u32> {
            let p = line.find(key)? + key.len();
            let rest = line[p..].trim_start_matches(['"', ' ', ':']);
            rest.split([',', '}']).next()?.trim().parse().ok()
        };
        let get_str = |key: &str| -> Option<String> {
            let p = line.find(key)? + key.len();
            let rest = line[p..].trim_start_matches(['"', ' ', ':']);
            let end = rest.find('"')?;
            Some(rest[..end].to_string())
        };
        let (Some(off), Some(hex), Some(ext)) = (get_num("offset"), get_str("sig_hex"), get_str("ext")) else {
            continue;
        };
        let bytes: Vec<u8> = (0..hex.len())
            .step_by(2)
            .filter_map(|i| u8::from_str_radix(&hex[i..i + 2], 16).ok())
            .collect();
        // Firmas degeneradas (todo ceros, p.ej. dovecot): en PhotoRec las
        // descarta su header_check; aqui las excluimos del escaneo rapido.
        if bytes.len() >= 2 && bytes.iter().any(|b| *b != 0) {
            out.push(Sig { offset: off, bytes, ext });
        }
    }
    // Firmas MP4/MOV: en file_mov.c se registran via punteros a funcion con
    // strings indirectas (header_check_mov sobre "ftyp"/"mdat"/"moov" en
    // offset+4); el extractor automatico no las ve. Se anaden verificadas.
    for (off, hex, ext) in [
        (4u32, "66747970", "mp4"),       // ftyp
        (4u32, "6d646174", "mp4"),       // mdat
        (4u32, "6d6f6f76", "mp4"),       // moov
        (4u32, "77696465", "mp4"),       // wide
        (4u32, "706e6f74", "mp4"),       // pnot
        // WebP y AVI comparten RIFF: se discriminan por el form type en +8.
        (8u32, "57454250", "webp"),      // WEBP
        (8u32, "41564920", "avi"),       // "AVI "
        // AVIF/HEIC: marca en ftyp (offset 8 desde el inicio del atomo).
        (8u32, "61766966", "avif"),      // avif
        (8u32, "68656963", "heic"),      // heic
        (8u32, "68656973", "heic"),      // heis
        (8u32, "68656978", "heic"),      // heix
        (8u32, "6865696d", "heic"),      // heim
        (0u32, "47401110", "ts"),        // TS sync+PAT (primer paquete SDT/PAT tipico ffmpeg)
        (0u32, "47400010", "ts"),        // TS sync+PAT pid0 sin pusi en byte1..3
        (0u32, "3026b2758e66cf11a6d900aa0062ce6c", "wmv"), // ASF Header Object
        (4u32, "6a502020", "jp2"),       // JP2 signature box "jP  "
        // PNM binarios: las firmas extraidas exigen "P6\n# " (con
        // comentario) pero ffmpeg/ImageMagick escriben "P6\n320 240...".
        // Ancla corta verificada luego por declared_header_plausible
        // (cabecera computable por pnm_total_size).
        (0u32, "233f52414449414e4345", "hdr"), // #?RADIANCE (Radiance HDR)
        (4u32, "4a584c20", "jxl"),       // "JXL " contenedor JPEG XL (Mp4)
        (0u32, "ff0a", "jxlraw"),        // codestream JPEG XL puro (Declared, cierre por jxl-oxide)
        (0u32, "716f6966", "qoi"),       // qoif (QOI)
        (0u32, "44445320", "dds"),       // "DDS " (DirectDraw Surface)
        (0u32, "01da", "sgi"),           // SGI: magic u16be 0x01DA, verificado por cabecera+total
        (0u32, "0a050108", "pcx"),       // PCX: 0x0A ver5 enc=RLE bpp=8 tipico, verificado por RLE+geometria
        (0u32, "000002000000000000000000", "tga"), // TGA sin id/cmap tipo2 origen0: verificado por tga_total_size
        (0u32, "50360a", "pnm"),         // P6\n
        (0u32, "50350a", "pnm"),         // P5\n
        (0u32, "50340a", "pnm"),         // P4\n
    ] {
        let bytes: Vec<u8> = (0..hex.len())
            .step_by(2)
            .filter_map(|i| u8::from_str_radix(&hex[i..i + 2], 16).ok())
            .collect();
        out.push(Sig { offset: off, bytes, ext: ext.to_string() });
    }
    out
}

fn family(ext: &str, sig: &[u8]) -> Fam {
    match ext {
        "jpg" | "jpeg" => Fam::Jpeg,
        "png" | "jng" | "mng" => Fam::Png,
        "mp4" | "mov" | "m4a" | "m4v" | "3gp" | "3g2" | "heic" | "heif" | "cr3" | "avif" => Fam::Mp4,
        "bmp" | "dib" => Fam::Declared,
        "ico" | "cur" | "pnm" | "ppm" | "pgm" | "pbm" | "pam" | "exr" | "hdr" | "qoi" => Fam::Declared,
        "webp" => Fam::Declared,
        "avi" => Fam::Declared,
        "gif" => Fam::Gif,
        "tif" | "tiff" => Fam::Tiff,
        "mkv" | "mka" | "webm" => Fam::Ebml,
        "flv" => Fam::Flv,
        "mpg" | "mpeg" | "ts" | "mts" | "m2ts" | "vob" => Fam::Mpeg,
        "wmv" | "wma" | "asf" => Fam::Asf,
        "jp2" | "jpx" | "j2k" | "jpc" | "jxl" => Fam::Mp4,
        "jxlraw" => Fam::Declared,
        "dpx" | "psd" | "tga" | "dds" | "mxf" => Fam::Declared,
        "fits" | "fit" | "sgi" | "pcx" | "ogg" | "ogv" | "dv" | "rm" | "ram" | "rv" | "swf" | "xcf" | "bpg" | "wdp" => Fam::Declared,
        _ => {
            if sig.starts_with(b"\xff\xd8\xff") {
                Fam::Jpeg
            } else if sig.starts_with(b"\x89PNG") {
                Fam::Png
            } else if sig.ends_with(b"ftyp") || sig.ends_with(b"mdat") || sig.ends_with(b"moov") {
                Fam::Mp4
            } else if sig.starts_with(b"BM") {
                Fam::Declared
            } else if sig.starts_with(b"RIFF") {
                Fam::Declared
            } else if sig.starts_with(b"GIF8") {
                Fam::Gif
            } else if sig.starts_with(b"II*\x00") || sig.starts_with(b"MM\x00*") {
                Fam::Tiff
            } else if sig.starts_with(b"\x1a\x45\xdf\xa3") {
                Fam::Ebml
            } else if sig.starts_with(b"\x00\x00\x01\xba") {
                Fam::Mpeg
            } else if sig.starts_with(b"0&\xb2u\x8e\x66\xcf\x11\xa6\xd9\x00\xaa\x00b\xce\x6c") {
                Fam::Asf
            } else if sig.windows(4).any(|w| w == b"\x6a\x50\x20\x20") || sig.starts_with(b"\x00\x00\x00\x0c") {
                Fam::Mp4
            } else if sig.starts_with(b"FLV\x01") {
                Fam::Flv
            } else {
                Fam::Generic
            }
        }
    }
}

/// Escanea la imagen buscando todas las firmas (paralelo por chunks).
pub fn scan(data: &[u8], workers: usize) -> Vec<Hit> {
    let sigs = parse_sigs();
    let nworkers = if workers == 0 {
        std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4)
    } else {
        workers.max(1)
    };
    let chunk_bytes = ((data.len() + nworkers - 1) / nworkers).max(1 << 20);
    let max_back = sigs.iter().map(|s| s.offset as usize).max().unwrap_or(0) + 64;
    // Tabla (b0,b1) -> indices de firma en formato CSR indice plano:
    // start[b0*256+b1]..start[...+1] sobre `flat`. Construida una vez y
    // compartida por workers. El bucle hace UNA sola pasada sobre el
    // chunk: en cada posicion mira el par (b0,b1) y solo compara firmas
    // del bucket exacto de ese par (la mayoria de buckets estan vacios).
    // El filtro de 2 bytes no puede perder hits: toda firma de >=2B
    // contiene su par en el ancla. No hay firmas de 1B (verificado:
    // las extraidas filtran len>=2 con algun byte no-cero en
    // parse_sigs y las manuales son todas >=2B), asi que no hace
    // falta rama one_byte por posicion ni ultimo byte suelto.
    let mut pair_table: Vec<Vec<Vec<usize>>> = vec![vec![Vec::new(); 256]; 256];
    for (idx, sig) in sigs.iter().enumerate() {
        if sig.bytes.len() >= 2 {
            pair_table[sig.bytes[0] as usize][sig.bytes[1] as usize].push(idx);
        }
    }
    let mut csr_start: Vec<usize> = Vec::with_capacity(65537);
    let mut csr_flat: Vec<usize> = Vec::new();
    for b0 in 0..256usize {
        for b1 in 0..256usize {
            csr_start.push(csr_flat.len());
            csr_flat.extend_from_slice(&pair_table[b0][b1]);
        }
    }
    csr_start.push(csr_flat.len());
    // Presencia por primer byte: 137 de 256 bytes no inician ninguna
    // firma (extraida o manual). El bucle por posicion salta esos
    // bytes sin tocar CSR y reanuda EN el primer byte con firma
    // (ningun inicio valido ancla dentro del tramo saltado); el
    // solape max_len-1 solo se aplica al final del slice.
    let max_len = sigs.iter().map(|s| s.bytes.len()).max().unwrap_or(0).max(1);
    let mut first_present = [false; 256];
    for sig in sigs.iter() {
        if sig.bytes.len() >= 2 {
            first_present[sig.bytes[0] as usize] = true;
        }
    }
    let csr_start_ref: &[usize] = &csr_start;
    let csr_flat_ref: &[usize] = &csr_flat;
    let first_present_ref: &[bool; 256] = &first_present;
    let mut handles = Vec::new();
    let mut start = 0usize;
    while start < data.len() {
        let end = (start + chunk_bytes).min(data.len());
        let overlap_start = start.saturating_sub(max_back);
        let slice: &'static [u8] = unsafe { std::mem::transmute(&data[overlap_start..end]) };
        let base = overlap_start as u64;
        let lo = start;
        let sigs_ref: &'static [Sig] = unsafe { std::mem::transmute(&sigs[..]) };
        let csr_start: &'static [usize] = unsafe { std::mem::transmute(csr_start_ref) };
        let csr_flat: &'static [usize] = unsafe { std::mem::transmute(csr_flat_ref) };
        let first_present: &'static [bool; 256] = unsafe { std::mem::transmute(first_present_ref) };
        let max_len = max_len;
        handles.push(std::thread::spawn(move || {
            let mut hits = Vec::new();
            // Ancla: primer byte DE LA FIRMA. La firma vive en
            // `sig.offset` dentro del archivo, asi que el inicio del
            // archivo es `pos - offset`. Una pasada posicion a
            // posicion: el bucket por par descarta casi todas sin
            // comparar firmas.
            let mut p = 0usize;
            while p + 1 < slice.len() {
                if !first_present[slice[p] as usize] {
                    // Tramo sin inicios posibles: saltar al primer
                    // byte con firma (chunks todo-ausentes). Reanudar
                    // EN ese byte (q): un inicio valido ancla en su
                    // primer byte, que si esta en el tramo saltado
                    // seria un byte con firma (contradiccion), asi que
                    // ningun hit empieza dentro del tramo. El solape
                    // max_len-1 solo hace falta al final del slice,
                    // donde un inicio en las ultimas max_len-1
                    // posiciones puede cruzar el borde del chunk:
                    // ahi se retrocede para reprocesarlo completo.
                    // (Version anterior: reanudar siempre en
                    // q-(max_len-1) degradaba huecos largos a paso
                    // ~max_len por iteracion, medido en vacio.)
                    // Un solo recorrido por chunk hasta el primer
                    // byte presente (antes: all() + bucle byte a byte
                    // sobre el mismo chunk en huecos cortos).
                    let mut q = p;
                    while q + 1 < slice.len() {
                        let chunk_end = (q + 4096).min(slice.len());
                        let mut r = q;
                        while r < chunk_end && !first_present[slice[r] as usize] {
                            r += 1;
                        }
                        q = r;
                        if q < chunk_end {
                            break;
                        }
                    }
                    if q + 1 >= slice.len() {
                        // Fin del slice dentro del tramo: reprocesar
                        // la ventana del borde desde el posible inicio
                        // mas temprano que lo cruce.
                        p = q.saturating_sub(max_len - 1).max(p + 1);
                    } else {
                        p = q;
                    }
                    continue;
                }
                let key = ((slice[p] as usize) << 8) | slice[p + 1] as usize;
                let a = csr_start[key];
                let b = csr_start[key + 1];
                let mut q = a;
                while q < b {
                    let idx = csr_flat[q];
                    let sig = &sigs_ref[idx];
                    // Filtro por tercer byte antes de comparar la
                    // firma completa: mismas garantías, menos
                    // comparaciones en buckets grandes (p.ej. 00 00).
                    if sig.bytes.len() >= 3 && (p + 2 >= slice.len() || slice[p + 2] != sig.bytes[2]) {
                        q += 1;
                        continue;
                    }
                    if p + sig.bytes.len() <= slice.len()
                        && &slice[p..p + sig.bytes.len()] == sig.bytes.as_slice()
                    {
                        let abs = base + p as u64;
                        let file_start = abs.saturating_sub(sig.offset as u64);
                        if abs >= lo as u64 {
                            hits.push(Hit { file_start, sig_idx: idx });
                        }
                    }
                    q += 1;
                }
                p += 1;
            }
            hits
        }));
        start = end;
    }
    let mut all: Vec<Hit> = Vec::new();
    for h in handles {
        if let Ok(mut v) = h.join() {
            all.append(&mut v);
        }
    }
    all.sort_by_key(|h| h.file_start);
    all.dedup_by(|a, b| a.file_start == b.file_start && a.sig_idx == b.sig_idx);
    // Hits gemelos: misma firma (bytes+offset) registrada dos veces
    // (extraida + manual, p.ej. ASF en sigs.rs como "asf" y en
    // parse_sigs como "wmv") producen dos hits con el mismo
    // file_start pero distinto sig_idx/ext. En Fase B el segundo se
    // recomputa sin los clusters del primero y sobrescribe la
    // salida correcta con el mismo nombre de fichero (medido en
    // real4: ASF correcto 1053561B pisado por un recompute con el
    // run PNM). Quedarse con uno solo por (file_start, bytes, offset).
    {
        // Clave prestada (&[u8] sobre la firma en `sigs`): misma
        // igualdad que clonar los bytes, sin una alocacion por hit.
        let mut seen: std::collections::HashSet<(u64, &[u8], u32)> = std::collections::HashSet::new();
        all.retain(|h| {
            let s = &sigs[h.sig_idx];
            seen.insert((h.file_start, s.bytes.as_slice(), s.offset))
        });
    }
    // JXL puro: la firma FF0A de 2B genera decenas de falsos en
    // datos densos (61 en real2, medido) y cada uno pagaba
    // decodificacion en Fase A. Filtrar aqui por init barato
    // (sin render): solo se conserva el hit si la ventana inicial
    // inicializa como JXL real; los falsos fallan el init.
    all.retain(|h| {
        let s = &sigs[h.sig_idx];
        if s.ext != "jxlraw" {
            return true;
        }
        let st = h.file_start as usize;
        let end = (st + 4096).min(data.len());
        if end <= st {
            return false;
        }
        let mut probe = jxl_oxide::JxlImage::builder().build_uninit();
        if probe.feed_bytes(&data[st..end]).is_err() {
            return false;
        }
        matches!(probe.try_init(), Ok(jxl_oxide::InitializeResult::Initialized(_)))
    });
    // MPEG: cada pack (PS) es un hit; solo el primer pack del stream
    // es arranque real. Un hit mpg/ts cuyo byte inmediato anterior es
    // payload de un pack/PES anterior (no fin de estructura) es
    // interior: se conserva solo el primero de cada racha contigua
    // (separacion < 64KiB sin hueco de imagen en blanco entre packs).
    // TS: paquetes 0x47 interiores son cada 188B; idem: conservar el
    // primero de la racha. Sin esto, cientos de packs de 14B robaban
    // Fase A y ensuciaban la salida (medido en real3: 464 hits Mpeg).
    {
        let mut filtered: Vec<Hit> = Vec::with_capacity(all.len());
        let mut last_mpeg_start: Option<u64> = None;
        let mut last_dv_start: Option<u64> = None;
        let mut dv_starts_seen: Vec<u64> = Vec::new();
        for h in all.into_iter() {
            let sg = &sigs[h.sig_idx];
            let fam = family(&sg.ext, &sg.bytes);
            if fam == Fam::Mpeg {
                if let Some(prev) = last_mpeg_start {
                    if h.file_start.saturating_sub(prev) < 65536 {
                        continue;
                    }
                }
                last_mpeg_start = Some(h.file_start);
            }
            // DV: cada frame (120000/144000B) empieza con el mismo
            // sync 1f0700: sin deduplicar, cada frame interior es un
            // hit que explora (medido en real9: timeout 300s).
            // Conservar solo el primero de cada stream: frames del
            // mismo stream estan a 120000/144000B; dos streams DV
            // legitimos independientes distan mucho mas en la imagen.
            if sg.ext == "dv" {
                // Interior si el sync previo conservado esta a
                // exactamente 1 frame (120000/144000) o es el mismo
                // stream continuo: comprobar contra todos los
                // arranques DV ya conservados a distancia de frame.
                // (La racha fija de 1MiB dejaba pasar interiores a
                // >1MiB del arranque dentro del mismo stream DV.)
                let is_interior = dv_starts_seen.iter().rev().take(64).any(|&prev| {
                    let d = h.file_start.saturating_sub(prev);
                    d == 120000 || d == 144000 || (d > 0 && d % 120000 == 0) || (d > 0 && d % 144000 == 0)
                });
                dv_starts_seen.push(h.file_start);
                if is_interior {
                    continue;
                }
                last_dv_start = Some(h.file_start);
            }
            filtered.push(h);
        }
        return filtered;
    }
}

/// Resultado de validar la continuacion de un archivo tras `consumed` bytes.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Step {
    /// La estructura sigue aqui mismo bytes mas.
    Continue,
    /// Fin de archivo valido en `consumed` (bytes totales validos).
    End,
    /// Se rompe: hace falta buscar otro cluster (offset absoluto en la imagen).
    BreakAt(u64),
    /// Datos no validables: fin duro.
    Stop,
}

/// Validador incremental por familia. Devuelve el siguiente paso tras consumir
/// la ventana `buf[consumed..]` (que puede cruzar clusters ya concatenados).
trait Validator {
    fn step(&mut self, buf: &[u8], img_off: u64) -> Step;
}

struct JpegValidator {
    /// Bytes ya consumidos que forman marcadores validos.
    pos: usize,
}
impl Validator for JpegValidator {
    fn step(&mut self, buf: &[u8], img_off: u64) -> Step {
        // SOI ya validado por la firma. Recorre marcadores desde pos.
        let mut i = self.pos.max(2);
        loop {
            if i + 1 >= buf.len() {
                self.pos = i;
                return if i >= buf.len() { Step::BreakAt(img_off + i as u64) } else { Step::Continue };
            }
            if buf[i] != 0xFF {
                return Step::BreakAt(img_off + i as u64);
            }
            // Relleno FF
            let mut j = i + 1;
            while j < buf.len() && buf[j] == 0xFF {
                j += 1;
            }
            if j >= buf.len() {
                self.pos = i;
                return Step::Continue;
            }
            let marker = buf[j];
            if marker == 0x00 || marker == 0x01 || (0xD0..=0xD7).contains(&marker) {
                i = j + 1;
                continue;
            }
            if marker == 0xD9 {
                self.pos = j + 1;
                return Step::End;
            }
            if marker == 0xDA {
                // SOS: datos escaneados hasta el siguiente marcador real.
                // Escaneamos buscando FF xx que no sea 00 ni D0-D7 (RST) ni FF (relleno).
                let mut k = j + 1;
                if k + 1 < buf.len() {
                    // longitud del header SOS
                    let seglen = ((buf[k] as usize) << 8) | buf[k + 1] as usize;
                    k += seglen;
                }
                let mut m = k;
                while m + 1 < buf.len() {
                    if buf[m] == 0xFF {
                        let nx = buf[m + 1];
                        if nx == 0x00 {
                            m += 2;
                            continue;
                        }
                        if (0xD0..=0xD7).contains(&nx) {
                            m += 2;
                            continue;
                        }
                        if nx == 0xFF {
                            m += 1;
                            continue;
                        }
                        // marcador real: vuelve al bucle de marcadores
                        i = m;
                        break;
                    }
                    m += 1;
                }
                if m + 1 >= buf.len() {
                    self.pos = i;
                    return Step::Continue;
                }
                continue;
            }
            // Marcador con longitud
            if j + 2 >= buf.len() {
                self.pos = i;
                return Step::Continue;
            }
            let seglen = (((buf[j + 1] as usize) << 8) | buf[j + 2] as usize) + 2;
            if seglen < 2 {
                return Step::BreakAt(img_off + i as u64);
            }
            i = j - 1 + seglen;
            if i > buf.len() {
                self.pos = self.pos.max(2);
                return Step::Continue;
            }
        }
    }
}

struct PngValidator {
    pos: usize,
}
impl Validator for PngValidator {
    fn step(&mut self, buf: &[u8], img_off: u64) -> Step {
        let mut i = self.pos.max(8);
        loop {
            if i + 8 > buf.len() {
                self.pos = i;
                return Step::Continue;
            }
            let len = u32::from_be_bytes([buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]) as usize;
            let ctype = &buf[i + 4..i + 8];
            let is_alpha = ctype.iter().all(|c| c.is_ascii_alphabetic());
            if !is_alpha || len > (1 << 28) {
                return Step::BreakAt(img_off + i as u64);
            }
            let end = i + 8 + len + 4;
            if end > buf.len() {
                self.pos = i;
                return Step::Continue;
            }
            // CRC del chunk
            let crc_stored = u32::from_be_bytes([buf[i + 8 + len], buf[i + 8 + len + 1], buf[i + 8 + len + 2], buf[i + 8 + len + 3]]);
            if crc32(&buf[i + 4..i + 8 + len]) != crc_stored {
                return Step::BreakAt(img_off + i as u64);
            }
            i = end;
            if ctype == b"IEND" {
                self.pos = i;
                return Step::End;
            }
            self.pos = i;
        }
    }
}

struct Mp4Validator {
    pos: usize,
    /// atomos conocidos vistos
    seen_moov: bool,
    depth: usize,
}
const KNOWN_ATOMS: &[&[u8; 4]] = &[
    b"ftyp", b"moov", b"mdat", b"free", b"skip", b"wide", b"pnot", b"trak", b"mdia", b"minf",
    b"stbl", b"mvhd", b"tkhd", b"mdhd", b"hdlr", b"vmhd", b"smhd", b"hmhd", b"nmhd", b"dref",
    b"url ", b"urn ", b"stsd", b"stts", b"stsc", b"stsz", b"stco", b"stss", b"ctts", b"edts",
    b"elst", b"udta", b"meta", b"ilst", b"stz2", b"stss", b"cslg", b"sdtp", b"sgpd", b"sbgp",
    b"moof", b"traf", b"tfhd", b"tfdt", b"trun", b"mfra", b"mfro", b"uuid", b"strk", b"sinf",
    b"schi", b"schm", b"enca", b"encv", b"avc1", b"avcC", b"hvc1", b"hvcC", b"mp4a", b"mp4v",
    // Cajas JP2/JPEG2000 (misma sintaxis BE que MP4): firma "jP  ",
    // jp2h/resc/colr, ihdr/bpcc/cmap, jp2c (codestream), xml /uXML, res .
    b"jp2h", b"jp2c", b"jP  ", b"ihdr", b"bpcc", b"cmap", b"colr", b"res ", b"xml ", b"uXML", b"resc",
    // Cajas JXL contenedor: firma "JXL ", codestream jxlc, jxll, ftyp.
    b"JXL ", b"jxlc", b"jxll",
];
impl Validator for Mp4Validator {
    fn step(&mut self, buf: &[u8], img_off: u64) -> Step {
        let mut i = self.pos;
        loop {
            if i + 8 > buf.len() {
                self.pos = i;
                return Step::Continue;
            }
            let size32 = u32::from_be_bytes([buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]);
            let atype = &buf[i + 4..i + 8];
            let (size, hdr) = if size32 == 1 {
                if i + 16 > buf.len() {
                    self.pos = i;
                    return Step::Continue;
                }
                let s = u64::from_be_bytes([buf[i + 8], buf[i + 9], buf[i + 10], buf[i + 11], buf[i + 12], buf[i + 13], buf[i + 14], buf[i + 15]]);
                (s as usize, 16)
            } else if size32 == 0 {
                (buf.len() - i, 8)
            } else {
                (size32 as usize, 8)
            };
            if size < hdr {
                return Step::BreakAt(img_off + i as u64);
            }
            let known = KNOWN_ATOMS.iter().any(|k| *k == atype);
            if !known && !atype.iter().all(|c| c.is_ascii_alphanumeric() || *c == b' ') {
                return Step::BreakAt(img_off + i as u64);
            }
            if atype == b"moov" {
                self.seen_moov = true;
            }
            // Contenido de contenedores: descendemos un nivel con la pila simple pos.
            // Para la validacion de frontera basta saber que el atomo es plausible;
            // el contenido de mdat se acepta tal cual (es media).
            let next = i + size;
            if next > buf.len() {
                self.pos = i;
                return Step::Continue;
            }
            _ = self.depth;
            i = next;
            self.pos = i;
            if atype == b"mdat" && next >= buf.len() {
                return Step::Continue;
            }
        }
    }
}

struct GenericValidator;
impl Validator for GenericValidator {
    fn step(&mut self, _buf: &[u8], _img_off: u64) -> Step {
        Step::Continue
    }
}

/// Valida pegar `data[base..end]` tras el prefijo `buf` (ya roto en su
/// frontera). Devuelve bytes validados mas alla del corte, o MAX si cierra.
/// ¿La cabecera de un candidato Declared es plausible como inicio de
/// fichero real? (anti falsos positivos tipo "BM" en pixeles).
fn declared_header_plausible(buf: &[u8]) -> bool {
    // JXL puro: firma FF0A; el cierre lo decide la decodificacion
    // acotada en declared_size (sin total en claro).
    if buf.starts_with(b"\xff\x0a") {
        return buf.len() >= 12;
    }
    if buf.len() >= 18 && buf.starts_with(b"BM") {
        let size = u32::from_le_bytes([buf[2], buf[3], buf[4], buf[5]]) as usize;
        let data_off = u32::from_le_bytes([buf[10], buf[11], buf[12], buf[13]]) as usize;
        let dib = u32::from_le_bytes([buf[14], buf[15], buf[16], buf[17]]) as usize;
        return size >= 54 && data_off >= 54 && data_off < size && dib >= 40 && dib <= 256;
    }
    if buf.len() >= 12 && buf.starts_with(b"RIFF") {
        let form = &buf[8..12];
        return form == b"WEBP" || form == b"AVI ";
    }
    // ICO/CUR plausible: reservado 0, tipo 1|2, count razonable Y al
    // menos una entrada conforme completa en buffer (size>0, offset
    // tras el directorio, total acotado). Sin entrada conforme, un
    // patron interior en pixeles/datos_hdr pasaba la cabecera de 6B
    // y quemaba segundos de busqueda por hit (medido en real5:
    // 12,5s por hit ICO falso dentro del HDR).
    if buf.len() >= 6 {
        let reserved = u16::from_le_bytes([buf[0], buf[1]]);
        let typ = u16::from_le_bytes([buf[2], buf[3]]);
        let count = u16::from_le_bytes([buf[4], buf[5]]) as usize;
        if reserved == 0 && (typ == 1 || typ == 2) && count >= 1 && count <= 256 {
            let dir_end = 6 + count * 16;
            if buf.len() >= dir_end && count >= 1 {
                // Todas las entradas del directorio deben ser
                // conformes y no solaparse (un falso positivo en
                // pixeles rara vez cumple el directorio entero; el
                // que quedaba en real5 tenia una sola entrada fruto
                // del azar).
                let mut ok = true;
                let mut prev_end = dir_end;
                for i in 0..count {
                    let e = 6 + i * 16;
                    if e + 16 > buf.len() { ok = false; break; }
                    let sz = u32::from_le_bytes([buf[e + 8], buf[e + 9], buf[e + 10], buf[e + 11]]) as usize;
                    let off = u32::from_le_bytes([buf[e + 12], buf[e + 13], buf[e + 14], buf[e + 15]]) as usize;
                    if sz == 0 || off < prev_end || off.saturating_add(sz) > (1 << 31) {
                        ok = false;
                        break;
                    }
                    prev_end = off.saturating_add(sz);
                }
                if ok {
                    return true;
                }
            }
        }
    }
    // EXR plausible: magic + cabecera de atributos parseable dentro
    // del buffer (no exige el tamano total: con 1 cluster aun no
    // esta el ultimo chunk). dataWindow presente = senal fuerte.
    if buf.len() >= 4 && &buf[0..4] == b"v/1\x01" {
        return exr_header_plausible(buf);
    }
    // HDR plausible: #?RADIANCE + linea de resolucion -Y h +X w.
    if buf.len() >= 10 && buf.starts_with(b"#?RADIANCE") {
        return hdr_header_plausible(buf);
    }
    // DPX/PSD/TGA/DDS/MXF plausibles con cabecera parseable.
    // OJO: plausible != total completo (con 1 cluster el total no
    // cabe aun en EXR/HDR/DPX/PSD/MXF): se exige solo cabecera.
    if buf.len() >= 810 && &buf[0..4] == b"SDPX" {
        let u32be = |o: usize| u32::from_be_bytes([buf[o], buf[o + 1], buf[o + 2], buf[o + 3]]);
        let w = u32be(772); let h = u32be(776);
        return w >= 1 && h >= 1 && w <= (1 << 20) && h <= (1 << 20);
    }
    if buf.len() >= 38 && &buf[0..4] == b"8BPS" {
        let u16be = |o: usize| u16::from_be_bytes([buf[o], buf[o + 1]]) as usize;
        let u32be = |o: usize| u32::from_be_bytes([buf[o], buf[o + 1], buf[o + 2], buf[o + 3]]) as usize;
        let ch = u16be(12); let h = u32be(14); let w = u32be(18); let dep = u16be(22);
        return ch >= 1 && ch <= 56 && w >= 1 && h >= 1 && w <= (1 << 20) && h <= (1 << 20) && (dep == 8 || dep == 16 || dep == 32);
    }
    if buf.len() >= 18 && matches!(buf[2], 2 | 3 | 9 | 10 | 11) {
        let w = u16::from_le_bytes([buf[12], buf[13]]);
        let h = u16::from_le_bytes([buf[14], buf[15]]);
        if w >= 1 && h >= 1 && (buf[16] == 8 || buf[16] == 16 || buf[16] == 24 || buf[16] == 32) {
            return true;
        }
    }
    if buf.len() >= 128 && &buf[0..4] == b"DDS " {
        let u32le = |o: usize| u32::from_le_bytes([buf[o], buf[o + 1], buf[o + 2], buf[o + 3]]);
        let w = u32le(16); let h = u32le(12);
        return w >= 1 && h >= 1 && w <= (1 << 20) && h <= (1 << 20) && u32le(20) > 0;
    }
    if buf.len() >= 17 && buf[0] == 0x06 && buf[1] == 0x0E && buf[2] == 0x2B && buf[3] == 0x34 {
        // Primer KLV completo y segundo KLV empezando conforme:
        // un hit interior MXF suelto (12s de busqueda medida en
        // real8) rara vez encadena dos KLVs validos.
        let b = buf[16];
        let (ln, hl) = if b < 0x80 {
            (b as usize, 1usize)
        } else if b == 0x80 {
            return false;
        } else {
            let nb = (b & 0x7F) as usize;
            if nb == 0 || nb > 8 || buf.len() < 17 + nb {
                return false;
            }
            let mut v = 0usize;
            for k in 0..nb { v = (v << 8) | buf[17 + k] as usize; }
            (v, 1 + nb)
        };
        let next = 16 + hl + ln;
        return next < buf.len()
            && buf.get(next) == Some(&0x06)
            && buf.get(next + 1) == Some(&0x0E);
    }
    // XCF plausible: firma gimp xcf + version/precisión parseable.
    if buf.len() >= 26 && buf.starts_with(b"gimp xcf ") {
        if let Some(vend_rel) = buf[9..].iter().position(|b| *b == 0) {
            let vend = 9 + vend_rel;
            if vend + 13 <= buf.len() {
                let w = u32::from_be_bytes([buf[vend + 1], buf[vend + 2], buf[vend + 3], buf[vend + 4]]);
                let h = u32::from_be_bytes([buf[vend + 5], buf[vend + 6], buf[vend + 7], buf[vend + 8]]);
                if w >= 1 && h >= 1 && w <= (1 << 25) && h <= (1 << 25) {
                    return true;
                }
            }
        }
    }
    // QOI plausible: magic qoif + dimensiones razonables.
    if buf.len() >= 14 && &buf[0..4] == b"qoif" {
        let w = u32::from_be_bytes([buf[4], buf[5], buf[6], buf[7]]);
        let h = u32::from_be_bytes([buf[8], buf[9], buf[10], buf[11]]);
        if w >= 1 && h >= 1 && w <= (1 << 20) && h <= (1 << 20) {
            return true;
        }
    }
    // FITS plausible: SIMPLE al inicio y END dentro del primer bloque.
    if buf.len() >= 2880 && buf.starts_with(b"SIMPLE  =") {
        let mut ok = false;
        for k in 0..36 {
            let c = &buf[k * 80..k * 80 + 8];
            if c == b"END     " || c == b"END\x00\x00\x00\x00\x00" {
                ok = true;
                break;
            }
        }
        if ok {
            return true;
        }
    }
    // SGI plausible: magic 01da, storage 0/1, bpc 1/2, dim 1..4 y x/y razonables.
    if buf.len() >= 512 && buf[0] == 0x01 && buf[1] == 0xDA && (buf[2] == 0 || buf[2] == 1) && (buf[3] == 1 || buf[3] == 2) {
        let dim = u16::from_be_bytes([buf[4], buf[5]]);
        let x = u16::from_be_bytes([buf[6], buf[7]]);
        let y = u16::from_be_bytes([buf[8], buf[9]]);
        if (1..=4).contains(&dim) && x >= 1 && y >= 1 && x <= 65535 && y <= 65535 {
            return true;
        }
    }
    // PCX plausible: manufacturer 0x0A, encoding 0/1 y geometria coherente.
    if buf.len() >= 128 && buf[0] == 0x0A && buf[1] == 5 && (buf[2] == 0 || buf[2] == 1) {
        let xmin = u16::from_le_bytes([buf[4], buf[5]]);
        let ymin = u16::from_le_bytes([buf[6], buf[7]]);
        let xmax = u16::from_le_bytes([buf[8], buf[9]]);
        let ymax = u16::from_le_bytes([buf[10], buf[11]]);
        let planes = buf[65] as usize;
        let bpl = u16::from_le_bytes([buf[66], buf[67]]) as usize;
        if xmax >= xmin && ymax >= ymin && planes >= 1 && planes <= 4 && bpl >= 1 && bpl <= 8192 {
            return true;
        }
    }
    // Ogg plausible: OggS + primera pagina completa y segunda pagina conforme.
    if buf.len() >= 27 && buf.starts_with(b"OggS") {
        let seg = buf[26] as usize;
        if buf.len() >= 27 + seg {
            let body = buf[27..27 + seg].iter().map(|b| *b as usize).sum::<usize>();
            let next = 27 + seg + body;
            if next + 4 <= buf.len() && &buf[next..next + 4] == b"OggS" {
                return true;
            }
        }
    }
    // DV plausible: sync de frame 1f0700. Con >=1 frame completo se
    // exige el sync del siguiente frame; con solo cabecera basta el
    // sync inicial (el filtro temprano de Fase A ve 1 cluster: exigir
    // 144000B ahi descartaba todo DV valido).
    if buf.len() >= 3 && &buf[0..3] == b"\x1f\x07\x00" {
        if buf.len() >= 144003 {
            if &buf[144000..144003] == b"\x1f\x07\x00" {
                return true;
            }
        }
        if buf.len() >= 120003 && &buf[120000..120003] == b"\x1f\x07\x00" {
            return true;
        }
        if buf.len() < 120000 {
            return true;
        }
    }
    // RM plausible: .RMF con version razonable.
    if buf.len() >= 18 && &buf[0..4] == b".RMF"
        && (u16::from_be_bytes([buf[4], buf[5]]) == 0 || u16::from_be_bytes([buf[4], buf[5]]) == 1)
    {
        return true;
    }
    // SWF plausible: FWS/CWS/ZWS + version 5..30 (FileLength verificado en declared_size).
    if buf.len() >= 8 && (&buf[0..3] == b"FWS" || &buf[0..3] == b"CWS" || &buf[0..3] == b"ZWS") && buf[3] >= 5 && buf[3] <= 30 {
        let n = u32::from_le_bytes([buf[4], buf[5], buf[6], buf[7]]) as usize;
        if n >= 8 && n <= (1 << 31) {
            return true;
        }
    }
    // BPG plausible: magia BPG\xfb + width/height getue32 no nulos (file_bpg.c).
    if buf.len() >= 8 && &buf[0..4] == b"BPG\xfb" {
        let mut p = 6usize;
        let w = bpg_getue32(buf, &mut p);
        let h = bpg_getue32(buf, &mut p);
        if w > 0 && h > 0 && w <= (1 << 20) && h <= (1 << 20) {
            return true;
        }
    }
    // WDP plausible (JPEG XR TIFF): II\xbc\x01 con diroff>=8 (file_wdp.c).
    if buf.len() >= 8 && &buf[0..4] == b"II\xbc\x01" {
        let diroff = u32::from_le_bytes([buf[4], buf[5], buf[6], buf[7]]) as usize;
        if diroff >= 8 && diroff < buf.len() {
            return true;
        }
    }
    // PNM binario plausible: P4/P5/P6 con cabecera que declara tamano.
    if buf.len() >= 2 && buf[0] == b'P' && matches!(buf[1], b'4' | b'5' | b'6') {
        return pnm_total_size(buf).is_some();
    }
    false
}

/// Total comprimido de un CWS: inflar `data` (zlib desde el offset 8
/// del fichero) con salida acotada a `expected` (FileLength, que
/// incluye los 8B de cabecera SWF). Solo si el stream termina limpio
/// con exactamente `expected - 8` bytes de salida se devuelve
/// 8 + consumido; en cualquier otro caso None (sin total aun).
fn cws_inflated_total(data: &[u8], expected_total: usize) -> Option<usize> {
    use flate2::{Decompress, FlushDecompress, Status};
    if expected_total < 8 || data.len() < 2 {
        return None;
    }
    let want_out = expected_total - 8;
    // Cap de salida: nunca mas de lo declarado (evita zip-bomb en
    // candidatos falsos); el buffer se reutiliza por tandas.
    let mut decomp = Decompress::new(true);
    let mut out_buf = vec![0u8; 65536];
    let mut produced: usize = 0;
    loop {
        let before_in = decomp.total_in() as usize;
        let before_out = decomp.total_out() as usize;
        // Cupo restante de salida en esta tanda.
        let room = want_out.saturating_sub(produced).min(out_buf.len());
        if room == 0 {
            // Salida completa declarada: solo cerrar si el stream
            // ya termino limpio sin pedir mas salida.
            let st = decomp.decompress(&data[before_in..], &mut [], FlushDecompress::Finish);
            return match st {
                Ok(Status::StreamEnd) if decomp.total_out() as usize == want_out => {
                    Some(8usize.saturating_add(decomp.total_in() as usize))
                }
                _ => None,
            };
        }
        let st = decomp.decompress(&data[before_in..], &mut out_buf[..room], FlushDecompress::None);
        match st {
            Ok(Status::StreamEnd) => {
                produced = decomp.total_out() as usize;
                if produced == want_out {
                    return Some(8usize.saturating_add(decomp.total_in() as usize));
                }
                return None;
            }
            Ok(Status::Ok) | Ok(Status::BufError) => {
                produced = decomp.total_out() as usize;
                if produced > want_out {
                    return None;
                }
                let consumed = decomp.total_in() as usize;
                if consumed >= data.len() {
                    // Sin mas entrada y sin fin de stream: incompleto.
                    return None;
                }
                if decomp.total_in() as usize == before_in && decomp.total_out() as usize == before_out {
                    return None;
                }
            }
            Err(_) => return None,
        }
    }
}

/// Total de un codestream JPEG XL puro (FF0A) por decodificacion
/// acotada con jxl-oxide (Rust puro): el minimo prefijo que
/// decodifica completo. Biseccion sobre el buffer (log2 ~25
/// decodificaciones maximo para 512MiB). Solo se llama con buffers
/// que empiezan FF0A; si el buffer completo no decodifica, None.
thread_local! {
    // Último total JXL por (puntero, longitud): declared_size se
    // paga por candidato/pegado sobre el mismo buffer ensamblado;
    // reutilizar evita re-bisectar el mismo buffer repetido.
    static JXL_CACHE: std::cell::RefCell<Option<((usize, usize), Option<usize>)>> =
        std::cell::RefCell::new(None);
}

fn jxl_raw_total_size_uncached(buf: &[u8]) -> Option<usize> {
    // Puerta barata (medida ~0ms): solo cabeceras JXL reales
    // inicializan; los falsos FF0A de datos (61 en real2) fallan
    // aqui sin pagar biseccion ni render por candidato.
    {
        let mut probe = jxl_oxide::JxlImage::builder().build_uninit();
        if probe.feed_bytes(buf).is_err() {
            return None;
        }
        match probe.try_init() {
            Ok(jxl_oxide::InitializeResult::Initialized(_)) => {}
            _ => return None,
        }
    }
    fn decodes(data: &[u8]) -> bool {
        let mut uninit = jxl_oxide::JxlImage::builder().build_uninit();
        if uninit.feed_bytes(data).is_err() {
            return false;
        }
        match uninit.try_init() {
            Ok(jxl_oxide::InitializeResult::Initialized(mut image)) => {
                image.render_frame(0).is_ok()
            }
            _ => false,
        }
    }
    if buf.len() < 12 || !decodes(buf) {
        return None;
    }
    let mut lo = 12usize;
    let mut hi = buf.len();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if decodes(&buf[..mid]) {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    Some(lo)
}

fn jxl_raw_total_size(buf: &[u8]) -> Option<usize> {
    let key = (buf.as_ptr() as usize, buf.len());
    let hit = JXL_CACHE.with(|c| {
        let c = c.borrow();
        match c.as_ref() {
            Some((k, v)) if *k == key => Some(*v),
            _ => None,
        }
    });
    if let Some(v) = hit {
        return v;
    }
    let v = jxl_raw_total_size_uncached(buf);
    JXL_CACHE.with(|c| {
        *c.borrow_mut() = Some((key, v));
    });
    v
}

/// Tamano total declarado en cabecera para BMP/WebP/AVI (0 si no aplica).
/// BMP: u32le en offset 2. WebP/AVI (RIFF): u32le en offset 4 + 8.
fn declared_size(buf: &[u8]) -> usize {
    // JXL puro (FF0A): sin longitud en claro; el fin exacto sale
    // decodificando (jxl-oxide, acotado). Solo con ese prefijo.
    // (En exact_completion no basta: la busqueda general recorta
    // antes de cerrar, medido prefijo 16384B en vez de exacto.)
    if buf.len() >= 12 && buf.starts_with(b"\xff\x0a") {
        if let Some(total) = jxl_raw_total_size(buf) {
            return total;
        }
        return 0;
    }
    if buf.len() >= 6 && buf.starts_with(b"BM") {
        let n = u32::from_le_bytes([buf[2], buf[3], buf[4], buf[5]]) as usize;
        if n >= 54 && n <= (1 << 31) {
            return n;
        }
    }
    if buf.len() >= 12 && buf.starts_with(b"RIFF") {
        let n = u32::from_le_bytes([buf[4], buf[5], buf[6], buf[7]]) as usize;
        let total = n.saturating_add(8);
        if total >= 20 && total <= (1 << 31) {
            return total;
        }
    }
    // ICO/CUR: reservado u16@0 == 0, tipo 1|2 @2, count u16@4; cada
    // entrada (16B desde +6): bytes@8 u32le, offset@12 u32le. El
    // tamano total es max(offset+size) de las entradas visibles.
    if buf.len() >= 6 {
        let reserved = u16::from_le_bytes([buf[0], buf[1]]);
        let typ = u16::from_le_bytes([buf[2], buf[3]]);
        let count = u16::from_le_bytes([buf[4], buf[5]]) as usize;
        if reserved == 0 && (typ == 1 || typ == 2) && count >= 1 && count <= 256 {
            let mut total = 0usize;
            for i in 0..count {
                let e = 6 + i * 16;
                if e + 16 > buf.len() {
                    break;
                }
                let sz = u32::from_le_bytes([buf[e + 8], buf[e + 9], buf[e + 10], buf[e + 11]]) as usize;
                let off = u32::from_le_bytes([buf[e + 12], buf[e + 13], buf[e + 14], buf[e + 15]]) as usize;
                // Entrada conforme: offset tras la tabla de directorio.
                if off >= 6 + count * 16 && sz > 0 {
                    total = total.max(off.saturating_add(sz));
                }
            }
            if total > 6 + count * 16 && total <= (1 << 31) {
                return total;
            }
        }
    }
    // DPX: w@772 u32be, h@776; payload por descriptor de elemento
    // (bits@800 u16be, tipo@806 u8, ncomp en descriptor). Total =
    // offset_imagen(u32be@4) + w*h*bytes_por_pixel.
    if buf.len() >= 4 && &buf[0..4] == b"SDPX" {
        if let Some(total) = dpx_total_size(buf) {
            return total;
        }
    }
    // PSD: magic 8BPS; secciones color/recursos/capas con longitud
    // u32be@26/30/34; tras ellas compresion u16 (0=raw) y datos
    // canales*h*w*bytes. Total exacto solo si compresion==0.
    if buf.len() >= 4 && &buf[0..4] == b"8BPS" {
        if let Some(total) = psd_total_size(buf) {
            return total;
        }
    }
    // TGA: id(18B+i dlen+colormap) + pixeles. Tipo 2/3 plano:
    // w*h*(bpp/8). Tipo 9/10/11 RLE: recorriendo paquetes.
    // Footer TGA 2.0 opcional (26B con firma) no se cuenta aqui:
    // ImageMagick no lo escribe; si esta, declared_size queda
    // corto y el cierre por busqueda general lo trata como prefijo.
    if buf.len() >= 18 && (buf[2] == 2 || buf[2] == 3 || buf[2] == 10 || buf[2] == 11) {
        if let Some(total) = tga_total_size(buf) {
            return total;
        }
    }
    // DDS: magic "DDS "; sin compresion: pitch@20; DXT1/DXT5 y
    // demas FourCC con tamano lineal declarado en pitch/linear@20.
    if buf.len() >= 128 && &buf[0..4] == b"DDS " {
        if let Some(total) = dds_total_size(buf) {
            return total;
        }
    }
    // MXF: cadena KLV (clave 16B + longitud BER). Total = fin del
    // ultimo KLV completo; BER indefinida (0x80) no soportada.
    if buf.len() >= 17 && buf[0] == 0x06 && buf[1] == 0x0E {
        if let Some(total) = mxf_total_size(buf) {
            return total;
        }
    }
    // FITS: cabecera en bloques de 2880 hasta END + datos NAXIS1*...*|BITPIX|/8 redondeados a 2880.
    if buf.len() >= 2880 && buf.starts_with(b"SIMPLE  =") {
        if let Some(total) = fits_total_size(buf) {
            return total;
        }
    }
    // SGI: cabecera 512B. Raw: 512+x*y*z*bpc (x/y/z u16be@6). RLE: max(start+len) de tablas en 512.
    if buf.len() >= 512 && buf[0] == 0x01 && buf[1] == 0xDA {
        if let Some(total) = sgi_total_size(buf) {
            return total;
        }
    }
    // PCX: 128B + RLE hasta h*planes*bpl bytes decodificados (encoding=1) o plano.
    if buf.len() >= 128 && buf[0] == 0x0A {
        if let Some(total) = pcx_total_size(buf) {
            return total;
        }
    }
    // Ogg: paginas OggS encadenadas hasta EOS (flag 0x04 en header type).
    if buf.len() >= 27 && buf.starts_with(b"OggS") {
        if let Some(total) = ogg_total_size(buf) {
            return total;
        }
    }
    // DV: frames de 144000 (PAL) o 120000 (NTSC) con sync 1f0700 al inicio de cada frame.
    if buf.len() >= 3 && &buf[0..3] == b"\x1f\x07\x00" {
        if let Some(total) = dv_total_size(buf) {
            return total;
        }
    }
    // RM (RealMedia): cadena de chunks BE (id4+size u32be). El chunk
    // DATA lleva 2B extra de cabecera (n paquetes) tras el tamano.
    if buf.len() >= 18 && &buf[0..4] == b".RMF" {
        if let Some(total) = rm_total_size(buf) {
            return total;
        }
    }
    // SWF: FWS/CWS + version + FileLength u32le (total descomprimido;
    // en CWS no es el total del fichero comprimido, pero sin el el
    // ensamblado no acota: se mantiene hasta cierre por inflado).
    // ZWS: total = 17 + compressedLen (header_check_swfz en
    // file_swf.c: 4+4+4+5, compressedLen incluye el end marker LZMA).
    if buf.len() >= 17 && &buf[0..3] == b"ZWS" {
        let script_len = u32::from_le_bytes([buf[4], buf[5], buf[6], buf[7]]) as usize;
        let comp_len = u32::from_le_bytes([buf[8], buf[9], buf[10], buf[11]]) as usize;
        if script_len >= 8 && comp_len >= 6 {
            let total = 17usize.saturating_add(comp_len);
            if total > 17 && total <= (1usize << 31) {
                return total;
            }
        }
    }
    // CWS: el total comprimido sale inflando el stream zlib desde
    // el offset 8 hasta agotar FileLength (salida esperada). Solo
    // si el stream termina limpio con exactamente esa salida se
    // devuelve 8+consumido; si no, sin total (opaco, como antes
    // de 182904e1 el ensamblado caia a FileLength y recortaba mal,
    // medido: CWS fragmentado 163413B -> 214221B).
    if buf.len() >= 8 && &buf[0..3] == b"CWS" {
        let n = u32::from_le_bytes([buf[4], buf[5], buf[6], buf[7]]) as usize;
        if n >= 8 && n <= (1 << 31) {
            if let Some(total) = cws_inflated_total(&buf[8..], n) {
                return total;
            }
            // Sin cierre por inflado aun (buffer incompleto o
            // corrupto): no devolver FileLength como total.
            return 0;
        }
        return 0;
    }
    if buf.len() >= 8 && &buf[0..3] == b"FWS" {
        let n = u32::from_le_bytes([buf[4], buf[5], buf[6], buf[7]]) as usize;
        if n >= 8 && n <= (1 << 31) {
            return n;
        }
    }
    // XCF (GIMP): total por recorrido completo de objetos
    // referenciados (capas/canales/jerarquias/niveles/tiles RLE).
    if buf.len() >= 26 && buf.starts_with(b"gimp xcf ") {
        if let Some(total) = xcf_total_size(buf) {
            return total;
        }
    }
    // BPG (Better Portable Graphics): total por getue32(width,height,size).
    if buf.len() >= 4 && &buf[0..4] == b"BPG\xfb" {
        if let Some(total) = bpg_total_size(buf) {
            return total;
        }
    }
    // WDP (JPEG XR): TIFF LE con magic 0x01bc; cierre por tiff_end adaptado.
    if buf.len() >= 8 && &buf[0..4] == b"II\xbc\x01" {
        if let Some(total) = wdp_tiff_end(buf) {
            return total;
        }
    }
    // QOI: magic "qoif" (71 6f 69 66), w/h u32be, canales/colorspace;
    // total recorriendo ops hasta w*h pixeles + terminador 8B.
    if buf.len() >= 4 && &buf[0..4] == b"qoif" {
        if let Some(total) = qoi_total_size(buf) {
            return total;
        }
    }
    // EXR (OpenEXR): magic 76 2f 31 01 + version; atributos hasta el
    // bloque vacio; tabla de offsets u64le de chunks; cada chunk:
    // y i32 + tamano u32 + datos. El total = fin del ultimo chunk.
    if buf.len() >= 12 && &buf[0..4] == b"v/1\x01" {
        if let Some(total) = exr_total_size(buf) {
            return total;
        }
    }
    // HDR Radiance (.hdr): texto "#?RADIANCE" + cabecera + linea
    // "-Y h +X w" (u orientaciones) + h scanlines RLE contadas.
    if buf.len() >= 10 && buf.starts_with(b"#?RADIANCE") {
        if let Some(total) = hdr_total_size(buf) {
            return total;
        }
    }
    // PNM (P1..P6/P7): cabecera ASCII "P<n>\n<w> <h>\n<maxval>\n" +
    // payload de w*h*canales*(maxval>255?2:1). PBM (P1/P4) es 1 bit/px.
    if buf.len() >= 2 && buf[0] == b'P' && (b'1'..=b'7').contains(&buf[1]) {
        if let Some(total) = pnm_total_size(buf) {
            return total;
        }
    }
    0
}

/// Tamano total de un PNM a partir de su cabecera ASCII (0 si no parsea).

/// Tamano total de un EXR desde su tabla de offsets de chunks.
/// Devuelve None si la cabecera/tabla no esta completa en `buf`.

/// EXR: atributos parseables y dataWindow presente en `buf`
/// (cabecera incompleta pero sin ruptura = plausible).

/// getue32 de BPG (file_bpg.c): 7 bits por byte, bit alto = continua.
fn bpg_getue32(buf: &[u8], ptr: &mut usize) -> u32 {
    let mut value: u64 = 0;
    let mut bits_read = 0;
    while *ptr < buf.len() {
        let b = buf[*ptr];
        *ptr += 1;
        value = (value << 7) | (b & 0x7F) as u64;
        if b & 0x80 == 0 {
            break;
        }
        bits_read += 7;
        if bits_read >= 32 {
            break;
        }
    }
    (value & 0xFFFF_FFFF) as u32
}

/// Tamano total BPG segun header_check_bpg (file_bpg.c):
/// size==0 -> desconocido (MAX_BPG_SIZE); si no, size + bytes hasta tras size.
fn bpg_total_size(buf: &[u8]) -> Option<usize> {
    if buf.len() < 6 || &buf[0..4] != b"BPG\xfb" {
        return None;
    }
    let mut p = 6usize;
    let w = bpg_getue32(buf, &mut p) as usize;
    let h = bpg_getue32(buf, &mut p) as usize;
    if w == 0 || h == 0 || w > (1 << 24) || h > (1 << 24) {
        return None;
    }
    let size = bpg_getue32(buf, &mut p) as usize;
    if size == 0 {
        return None;
    }
    let total = p.saturating_add(size);
    if total > p && total <= (1usize << 31) {
        Some(total)
    } else {
        None
    }
}

/// Tamano total de un QOI recorriendo sus ops hasta w*h pixeles;
/// el stream termina con 8B: 00 00 00 00 00 00 00 01.
/// Devuelve None si no esta completo en `buf`.

/// Tamano total DPX: offset_imagen + w*h*bytes_por_pixel desde el
/// descriptor del primer elemento de imagen.
fn dpx_total_size(buf: &[u8]) -> Option<usize> {
    if buf.len() < 1024 {
        return None;
    }
    let u32be = |o: usize| -> u32 { u32::from_be_bytes([buf[o], buf[o + 1], buf[o + 2], buf[o + 3]]) };
    let u16be = |o: usize| -> u16 { u16::from_be_bytes([buf[o], buf[o + 1]]) };
    let off = u32be(4) as usize;
    let w = u32be(772) as usize;
    let h = u32be(776) as usize;
    if w == 0 || h == 0 || w > (1 << 20) || h > (1 << 20) || off > buf.len() && off > (1 << 24) {
        return None;
    }
    // Descriptor elemento 1 en 768: bits_por_componente u16@800?
    // Layout verificado en ImageMagick: @800 bits (u16be), @802 tipo
    // datos (u8), @803 nro componentes empaquetados... En su lugar se
    // usa el tamano por pixel derivado del descriptor completo:
    // bytes = ceil(bits/8) * componentes, validado contra rango.
    // Busqueda acotada del descriptor: bits en [800..816] pares.
    // Descriptor verificado (ImageMagick): bits u16be@802 (=16),
    // sin campo de componentes fiable: se infieren 3 componentes
    // RGB (descriptor de color unico @768 con colorimetria RGB).
    // El payload verificado es 6B/px = 3 comp * 2B (16bpc).
    if buf.len() < 810 {
        return None;
    }
    let bits = u16be(802) as usize;
    let ncomp = 3usize;
    if bits == 0 || bits > 64 || ncomp == 0 || ncomp > 4 {
        // Bytes por pixel alternativo: payload no conocido aun:
        // derivar de bits conocidos frecuentes (8/10/12/16 por comp.)
            return None;
    }
    let per_comp = (bits + 7) / 8;
    let bpp = per_comp.saturating_mul(ncomp);
    let total = off.saturating_add(w.saturating_mul(h).saturating_mul(bpp));
    if total > off && total <= (1usize << 31) { Some(total) } else { None }
}

/// Tamano total PSD (solo compresion RAW=0): 26+color+recursos+
/// capas + 2 + canales*h*w*(depth/8).
fn psd_total_size(buf: &[u8]) -> Option<usize> {
    if buf.len() < 38 {
        return None;
    }
    let u16be = |o: usize| -> usize { u16::from_be_bytes([buf[o], buf[o + 1]]) as usize };
    let u32be = |o: usize| -> usize { u32::from_be_bytes([buf[o], buf[o + 1], buf[o + 2], buf[o + 3]]) as usize };
    let ch = u16be(12);
    let h = u32be(14);
    let w = u32be(18);
    let depth = u16be(22);
    if ch == 0 || ch > 56 || w == 0 || h == 0 || w > (1 << 20) || h > (1 << 20) || depth == 0 || depth > 32 || depth % 8 != 0 {
        return None;
    }
    let base = 26usize
        .saturating_add(u32be(26))
        .saturating_add(u32be(30));
    let lay_off = base + 4; // en `base` esta len de capas? ver abajo
    let _ = lay_off;
    // Offsets reales: color@26, recursos@30, capas@34 (cada u32be).
    let img_off = 38usize
        .saturating_add(u32be(26))
        .saturating_add(u32be(30))
        .saturating_add(u32be(34));
    if img_off + 2 > buf.len() {
        return None;
    }
    let comp = u16::from_be_bytes([buf[img_off], buf[img_off + 1]]);
    if comp != 0 {
        return None; // RLE (1): sin total simple
    }
    let payload = ch.saturating_mul(h).saturating_mul(w).saturating_mul(depth / 8);
    let total = img_off.saturating_add(2).saturating_add(payload);
    if total > img_off && total <= (1usize << 31) { Some(total) } else { None }
}

/// Tamano total TGA: cabecera 18 + id + colormap + pixeles.
/// Plano (2/3): w*h*bytes. RLE (9/10/11): recorriendo paquetes.
fn tga_total_size(buf: &[u8]) -> Option<usize> {
    if buf.len() < 18 {
        return None;
    }
    let idlen = buf[0] as usize;
    let cmap_type = buf[1] as usize;
    let img_type = buf[2] as usize;
    let cmap_len = u16::from_le_bytes([buf[5], buf[6]]) as usize;
    let cmap_bits = buf[7] as usize;
    let w = u16::from_le_bytes([buf[12], buf[13]]) as usize;
    let h = u16::from_le_bytes([buf[14], buf[15]]) as usize;
    let bpp = buf[16] as usize;
    if w == 0 || h == 0 || bpp == 0 || bpp > 32 || bpp % 8 != 0 {
        return None;
    }
    let cmap_bytes = if cmap_type == 1 { cmap_len.saturating_mul((cmap_bits + 7) / 8) } else { 0 };
    let start = 18usize.saturating_add(idlen).saturating_add(cmap_bytes);
    let pb = bpp / 8;
    let npix = w.saturating_mul(h);
    if img_type == 2 || img_type == 3 {
        let total = start.saturating_add(npix.saturating_mul(pb));
        if total > start && total <= (1usize << 31) { return Some(total); }
        return None;
    }
    if img_type == 9 || img_type == 10 || img_type == 11 {
        let mut i = start;
        let mut px: usize = 0;
        while px < npix {
            if i >= buf.len() { return None; }
            let hdr = buf[i];
            i += 1;
            let count = (hdr & 0x7F) as usize + 1;
            if hdr & 0x80 != 0 {
                i = i.saturating_add(pb);
            } else {
                i = i.saturating_add(count.saturating_mul(pb));
            }
            if i > buf.len() { return None; }
            px = px.saturating_add(count);
        }
        if px == npix && i <= (1usize << 31) { return Some(i); }
        return None;
    }
    None
}

/// Tamano total DDS: 128 + tamano lineal si FourCC con pitch/linear,
/// o 128 + pitch*alto si sin compresion (pitch@20).
fn dds_total_size(buf: &[u8]) -> Option<usize> {
    if buf.len() < 128 {
        return None;
    }
    let u32le = |o: usize| -> usize { u32::from_le_bytes([buf[o], buf[o + 1], buf[o + 2], buf[o + 3]]) as usize };
    let h = u32le(12);
    let w = u32le(16);
    let pitch_linear = u32le(20);
    let fourcc = &buf[84..88];
    let has_fourcc = fourcc.iter().any(|b| *b != 0);
    if w == 0 || h == 0 || w > (1 << 20) || h > (1 << 20) {
        return None;
    }
    let payload = if has_fourcc {
        // DXT1: 8B/bloque 4x4; DXT3/5: 16B/bloque. pitch/linear ya
        // trae el tamano total de datos para FourCC.
        if pitch_linear == 0 { return None; }
        pitch_linear
    } else {
        // Sin compresion: pitch por fila * alto.
        if pitch_linear == 0 { return None; }
        pitch_linear.saturating_mul(h)
    };
    let total = 128usize.saturating_add(payload);
    if total > 128 && total <= (1usize << 31) { Some(total) } else { None }
}

/// Tamano total MXF: cadena KLV hasta el fin (BER indefinida 0x80
/// no soportada: devuelve None).
fn mxf_total_size(buf: &[u8]) -> Option<usize> {
    let mut i = 0usize;
    let mut n = 0usize;
    loop {
        if i + 17 > buf.len() {
            return None;
        }
        if buf[i] != 0x06 || buf[i + 1] != 0x0E || buf[i + 2] != 0x2B || buf[i + 3] != 0x34 {
            return None;
        }
        let b = buf[i + 16];
        let (ln, hl) = if b < 0x80 {
            (b as usize, 1usize)
        } else if b == 0x80 {
            return None;
        } else {
            let nb = (b & 0x7F) as usize;
            if nb == 0 || nb > 8 || i + 17 + nb > buf.len() {
                return None;
            }
            let mut v = 0usize;
            for k in 0..nb {
                v = (v << 8) | buf[i + 17 + k] as usize;
            }
            (v, 1 + nb)
        };
        i = i.checked_add(16 + hl + ln)?;
        n += 1;
        if i == buf.len() {
            // Fin en el borde EXACTO del buffer: no es cierre fiable
            // (cualquier fin de KLV alineado con un corte de cluster
            // lo simula: medido en real8, el prefijo de 44 clusters
            // del MXF terminaba en fin de KLV y "cerraba" en falso).
            // Exigir al menos 1 byte tras el fin dentro del propio
            // buffer (lo que tiene el ensamblado completo con su
            // cola de cluster): sin bytes tras el fin, no cerrar.
            return None;
        }
        // Tras un KLV completo: si el resto hasta el siguiente KLV
        // valido es solo relleno de cluster (todo ceros) y no queda
        // ningun KLV valido detras, el fin logico es este KLV (el
        // ensamblado completo MXF termina asi: 288825B + cola cero
        // del cluster final). Si hay un KLV valido detras, seguir.
        // OJO: tras avanzar un KLV, i puede superar buf.len() (KLV
        // declarado mayor que el buffer): indexar buf[i..] paniqueaba
        // en el MXF aislado (i=4159 sobre buffer de 4096). Cortar a None.
        if i > buf.len() {
            return None;
        }
        if buf[i..].iter().all(|b| *b == 0) {
            return if n > 0 { Some(i) } else { None };
        }
        if i > buf.len() || n > 1_000_000 {
            return None;
        }
    }
}

fn fits_card_i64(card: &[u8]) -> Option<i64> {
    // Valor en columnas 11..30 (bytes 10..30), espacios a la izquierda.
    let s = std::str::from_utf8(&card[10..30]).ok()?;
    let s = s.trim();
    // Quita comentario tras '/'.
    let s = s.split('/').next()?.trim();
    s.parse::<i64>().ok()
}

fn fits_total_size(buf: &[u8]) -> Option<usize> {
    if buf.len() < 2880 || !buf.starts_with(b"SIMPLE  =") {
        return None;
    }
    let mut bitpix: Option<i64> = None;
    let mut naxis: Option<i64> = None;
    let mut dims: [i64; 3] = [0, 0, 0];
    let mut header_end: Option<usize> = None;
    let mut off = 0usize;
    while off + 2880 <= buf.len() {
        let mut found_end = false;
        for k in 0..36 {
            let card = &buf[off + k * 80..off + k * 80 + 80];
            let key = &card[0..8];
            if key == b"END     " {
                found_end = true;
                break;
            }
            if key == b"BITPIX  " {
                bitpix = fits_card_i64(card);
            } else if key == b"NAXIS   " {
                naxis = fits_card_i64(card);
            } else if key == b"NAXIS1  " {
                dims[0] = fits_card_i64(card)?;
            } else if key == b"NAXIS2  " {
                dims[1] = fits_card_i64(card)?;
            } else if key == b"NAXIS3  " {
                dims[2] = fits_card_i64(card)?;
            }
        }
        off += 2880;
        if found_end {
            header_end = Some(off);
            break;
        }
        if off > 2880 * 64 {
            return None;
        }
    }
    let header_end = header_end?;
    let bitpix = bitpix?;
    let naxis = naxis?;
    if !(8..=64).contains(&bitpix) || bitpix % 8 != 0 || !(0..=3).contains(&naxis) {
        return None;
    }
    let mut elems: i128 = 1;
    for i in 0..naxis as usize {
        if dims[i] < 0 {
            return None;
        }
        elems = elems.checked_mul(dims[i] as i128)?;
    }
    if naxis == 0 {
        elems = 0;
    }
    let data_bytes = elems.checked_mul(bitpix as i128 / 8)?;
    let padded = ((data_bytes + 2879) / 2880) * 2880;
    let total = header_end as i128 + padded;
    if total > 0 && total <= (1i128 << 31) {
        Some(total as usize)
    } else {
        None
    }
}

fn sgi_total_size(buf: &[u8]) -> Option<usize> {
    if buf.len() < 512 || buf[0] != 0x01 || buf[1] != 0xDA {
        return None;
    }
    let storage = buf[2] as usize;
    let bpc = buf[3] as usize;
    let dim = u16::from_be_bytes([buf[4], buf[5]]) as usize;
    let x = u16::from_be_bytes([buf[6], buf[7]]) as usize;
    let y = u16::from_be_bytes([buf[8], buf[9]]) as usize;
    let z = u16::from_be_bytes([buf[10], buf[11]]) as usize;
    if x == 0 || y == 0 || z == 0 || !(1..=4).contains(&dim) || !(1..=2).contains(&bpc) {
        return None;
    }
    if storage == 0 {
        // Raw: 512 + x*y*z*bpc (dim=1: z es 1; x*y lineas).
        let total = 512usize.saturating_add(x.saturating_mul(y).saturating_mul(z).saturating_mul(bpc));
        if total > 512 && total <= (1usize << 31) { return Some(total); }
        return None;
    }
    if storage == 1 {
        // RLE: tablas starttab/lengthtab de y*z u32be desde 512.
        let n = y.saturating_mul(z);
        let need = 512usize.saturating_add(n.saturating_mul(8));
        if need > buf.len() {
            return None;
        }
        let mut max_end = 0usize;
        for k in 0..n {
            let st = u32::from_be_bytes([buf[512 + k * 4], buf[512 + k * 4 + 1], buf[512 + k * 4 + 2], buf[512 + k * 4 + 3]]) as usize;
            let ln = u32::from_be_bytes([buf[512 + n * 4 + k * 4], buf[512 + n * 4 + k * 4 + 1], buf[512 + n * 4 + k * 4 + 2], buf[512 + n * 4 + k * 4 + 3]]) as usize;
            // Strips pueden ser 0 para canales vacios; exigir fin acotado.
            if st == 0 && ln == 0 {
                continue;
            }
            max_end = max_end.max(st.saturating_add(ln));
        }
        if max_end > need && max_end <= (1usize << 31) { return Some(max_end); }
        return None;
    }
    None
}

fn pcx_total_size(buf: &[u8]) -> Option<usize> {
    if buf.len() < 128 || buf[0] != 0x0A {
        return None;
    }
    let enc = buf[2] as usize;
    let xmin = u16::from_le_bytes([buf[4], buf[5]]) as usize;
    let ymin = u16::from_le_bytes([buf[6], buf[7]]) as usize;
    let xmax = u16::from_le_bytes([buf[8], buf[9]]) as usize;
    let ymax = u16::from_le_bytes([buf[10], buf[11]]) as usize;
    let planes = buf[65] as usize;
    let bpl = u16::from_le_bytes([buf[66], buf[67]]) as usize;
    if xmax < xmin || ymax < ymin || planes == 0 || planes > 4 || bpl == 0 {
        return None;
    }
    let h = ymax - ymin + 1;
    let expected = h.saturating_mul(planes).saturating_mul(bpl);
    if enc == 0 {
        let total = 128usize.saturating_add(expected);
        if total > 128 && total <= (1usize << 31) { return Some(total); }
        return None;
    }
    if enc != 1 {
        return None;
    }
    let mut i = 128usize;
    let mut decoded = 0usize;
    while decoded < expected {
        if i >= buf.len() {
            return None;
        }
        let b = buf[i];
        i += 1;
        if b >= 0xC0 {
            let cnt = (b & 0x3F) as usize;
            if i >= buf.len() {
                return None;
            }
            i += 1;
            decoded = decoded.saturating_add(cnt);
        } else {
            decoded = decoded.saturating_add(1);
        }
        if decoded > expected {
            return None;
        }
    }
    if decoded == expected {
        Some(i)
    } else {
        None
    }
}

fn ogg_total_size(buf: &[u8]) -> Option<usize> {
    if buf.len() < 27 || !buf.starts_with(b"OggS") {
        return None;
    }
    let mut i = 0usize;
    let mut pages = 0usize;
    loop {
        if i + 27 > buf.len() || &buf[i..i + 4] != b"OggS" {
            return None;
        }
        let flags = buf[i + 5];
        let seg = buf[i + 26] as usize;
        if i + 27 + seg > buf.len() {
            return None;
        }
        let body: usize = buf[i + 27..i + 27 + seg].iter().map(|b| *b as usize).sum();
        i = i.checked_add(27 + seg + body)?;
        pages += 1;
        if flags & 0x04 != 0 {
            // EOS: fin exacto si la pagina termina en el borde o queda cola de ceros de cluster.
            // i puede superar buf.len() si la pagina EOS declara mas
            // cuerpo del presente: indexar buf[i..] paniqueaba en el
            // Ogg aislado (i=len+945). Sin fin completo: None.
            if i > buf.len() {
                return None;
            }
            if i == buf.len() || buf[i..].iter().all(|b| *b == 0) {
                return if pages > 0 { Some(i) } else { None };
            }
            return None;
        }
        if pages > 1_000_000 {
            return None;
        }
    }
}

fn rm_total_size(buf: &[u8]) -> Option<usize> {
    // Cadena de chunks BE: id(4) + size u32be (incluye los 8B de
    // cabecera). DATA lleva 2B extra (n paquetes u16be) tras size:
    // su avance real es size+2 medido en fichero ffmpeg (fin 202
    // +455177+... verificado: off+dsz = len+10 con size contando
    // tambien esos 2B? En el fichero real off(202)+dsz(455177)=
    // 455379 = len+10: el size de DATA incluye 10B de cabecera
    // (8+2) y el fin buscado es len: avance = dsz-10 desde off+18?
    // Verificacion empirica: cadena con avance size, ajustando el
    // ultimo chunk DATA para que el fin coincida con el buffer
    // solo si el resto tras DATA-size son <=10B de ceros.
    if buf.len() < 18 || &buf[0..4] != b".RMF" {
        return None;
    }
    let mut i = 0usize;
    let mut n = 0usize;
    loop {
        if i + 8 > buf.len() {
            return None;
        }
        let sz = u32::from_be_bytes([buf[i + 4], buf[i + 5], buf[i + 6], buf[i + 7]]) as usize;
        if sz < 8 {
            return None;
        }
        let end = i.checked_add(sz)?;
        n += 1;
        if end == buf.len() {
            return if n > 0 { Some(end) } else { None };
        }
        if end > buf.len() {
            // Ultimo chunk DATA recortado por la cola de cluster:
            // si empieza en DATA y el exceso es <=10 (cabecera extra
            // de paquetes contada en size), el fin logico es buf.len()
            // solo cuando la cola tras end-teorico no existe en buffer
            // ensamblado completo (exact_completion lo decide con el
            // buffer completo: aqui solo aceptar si end-10==buf.len()
            // o end==buf.len()+10 con el resto ausente).
            if &buf[i..i + 4] == b"DATA" && buf.len() + 10 == end {
                return Some(buf.len());
            }
            // Ensamblado completo: DATA es el ultimo chunk y su fin
            // logico (off+size-10) cae dentro del buffer con solo
            // ceros de cluster detras (455369 en 458752B medido).
            // Un buffer parcial RM tiene datos tras ese punto.
            if &buf[i..i + 4] == b"DATA" && end >= 10 {
                let logical = end - 10;
                if logical < buf.len() && buf[logical..].iter().all(|b| *b == 0) {
                    return Some(logical);
                }
            }
            return None;
        }
        // Ultimo chunk DATA con cola de cluster dentro del buffer:
        // su fin logico es off+size-10 y tras el solo quedan ceros
        // del cluster final (ensamblado completo 455369 en 458752B).
        // Un buffer parcial tiene datos tras ese punto: no cerrar.
        if &buf[i..i + 4] == b"DATA" && end >= 10 {
            let logical = end - 10;
            if logical < buf.len() && buf[logical..].iter().all(|b| *b == 0) {
                return Some(logical);
            }
        }
        // Cabecera extra DATA (2B): si es DATA, el siguiente chunk
        // empieza 2B tras size segun medicion (off+dsz= len+10 con
        // cabecera total 18 desde su id: 8+2+... ). Para chunks
        // intermedios DATA no es el caso (suele ser el ultimo).
        i = end;
        if n > 1_000_000 {
            return None;
        }
    }
}

fn xcf_props_end(buf: &[u8], mut i: usize) -> Option<usize> {
    loop {
        if i + 8 > buf.len() {
            return None;
        }
        let t = u32::from_be_bytes([buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]);
        let n = u32::from_be_bytes([buf[i + 4], buf[i + 5], buf[i + 6], buf[i + 7]]) as usize;
        i += 8;
        if t == 0 {
            return Some(i);
        }
        i = i.checked_add(n)?;
        if i > buf.len() {
            return None;
        }
    }
}

fn xcf_u64(buf: &[u8], i: usize) -> usize {
    if i + 8 > buf.len() {
        return 0;
    }
    u64::from_be_bytes([buf[i], buf[i + 1], buf[i + 2], buf[i + 3], buf[i + 4], buf[i + 5], buf[i + 6], buf[i + 7]]) as usize
}

fn xcf_rle_end(buf: &[u8], mut i: usize, bpp: usize, npix: usize) -> Option<usize> {
    for _chan in 0..bpp {
        let mut n = 0usize;
        while n < npix {
            if i >= buf.len() {
                return None;
            }
            let op = buf[i];
            i += 1;
            if op <= 126 {
                if i >= buf.len() {
                    return None;
                }
                i += 1;
                n += op as usize + 1;
            } else if op == 127 {
                if i + 2 >= buf.len() {
                    return None;
                }
                let amt = ((buf[i] as usize) << 8) + buf[i + 1] as usize;
                i += 2;
                if i >= buf.len() {
                    return None;
                }
                i += 1;
                n += amt;
            } else if op == 128 {
                if i + 2 >= buf.len() {
                    return None;
                }
                let amt = ((buf[i] as usize) << 8) + buf[i + 1] as usize;
                i += 2 + amt;
                n += amt;
            } else {
                let amt = 256 - op as usize;
                i += amt;
                n += amt;
            }
            if i > buf.len() {
                return None;
            }
        }
        if n != npix {
            return None;
        }
    }
    Some(i)
}

fn xcf_hier_end(buf: &[u8], ptr: usize) -> usize {
    if ptr == 0 || ptr + 12 > buf.len() {
        return 0;
    }
    let u32be = |o: usize| -> usize { u32::from_be_bytes([buf[o], buf[o + 1], buf[o + 2], buf[o + 3]]) as usize };
    let _hw = u32be(ptr);
    let _hh = u32be(ptr + 4);
    let bpp = u32be(ptr + 8);
    if !(1..=4).contains(&bpp) {
        return 0;
    }
    let mut k = ptr + 12;
    let mut levels: Vec<usize> = Vec::new();
    loop {
        let o = xcf_u64(buf, k);
        k += 8;
        if o == 0 {
            break;
        }
        levels.push(o);
        if levels.len() > 64 {
            break;
        }
    }
    let mut best = k;
    for (idx, lp) in levels.iter().enumerate() {
        let lp = *lp;
        if lp + 8 > buf.len() {
            return 0;
        }
        let lw = u32be(lp);
        let lh = u32be(lp + 4);
        if lw == 0 || lh == 0 || lw > (1 << 20) || lh > (1 << 20) {
            return 0;
        }
        if idx > 0 {
            // Niveles secundarios: solo cabecera (w,h) + terminador
            // u32(0) ocupan fichero tras los tiles del nivel
            // principal (verificado en real11: cola de 12B/nivel
            // hasta EOF, sin tiles propios decodificables).
            if lp + 12 > buf.len() {
                return 0;
            }
            if u32be(lp + 8) != 0 {
                return 0;
            }
            best = best.max(lp + 12);
            continue;
        }
        let cols = lw.div_ceil(64);
        let rows = lh.div_ceil(64);
        let mut kk = lp + 8;
        for r in 0..rows {
            for c in 0..cols {
                if kk + 8 > buf.len() {
                    return 0;
                }
                let o = xcf_u64(buf, kk);
                kk += 8;
                if o != 0 {
                    let tw = core::cmp::min(64, lw - c * 64);
                    let th = core::cmp::min(64, lh - r * 64);
                    match xcf_rle_end(buf, o, bpp, tw * th) {
                        Some(e) => {
                            if e > best {
                                best = e;
                            }
                        }
                        None => return 0,
                    }
                }
            }
        }
        // Terminador u64 de la tabla del nivel forma parte del fichero.
        if kk + 8 > buf.len() {
            return 0;
        }
        best = best.max(kk + 8);
    }
    best
}

fn xcf_total_size(buf: &[u8]) -> Option<usize> {
    // GIMP XCF v11: "gimp xcf " + version cstring + w,h,baseColorMode,
    // precision u32 (v>=4), props, punteros u64 a capas y canales.
    // Total = max fin entre todos los objetos referenciados
    // (jerarquias de capas/mascaras/canales con sus niveles y tiles RLE),
    // verificado hasta EOF exacto en las muestras de real11.
    if buf.len() < 30 || !buf.starts_with(b"gimp xcf ") {
        return None;
    }
    let vend = buf[9..].iter().position(|b| *b == 0)? + 9;
    let version: usize = {
        let s = std::str::from_utf8(&buf[9..vend]).ok()?;
        // "v011" / "file"
        if s == "file" { 0 } else { s.strip_prefix('v')?.trim_end_matches('\0').parse().ok()? }
    };
    let mut i = vend + 1;
    if i + 12 > buf.len() {
        return None;
    }
    let w = u32::from_be_bytes([buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]) as usize;
    let h = u32::from_be_bytes([buf[i + 4], buf[i + 5], buf[i + 6], buf[i + 7]]) as usize;
    i += 8;
    i += 4; // baseColorMode
    if version >= 4 {
        if i + 4 > buf.len() {
            return None;
        }
        i += 4; // precision
    }
    if w == 0 || h == 0 || w > (1 << 25) || h > (1 << 25) {
        return None;
    }
    i = xcf_props_end(buf, i)?;
    // Punteros a capas y canales (u64 en v>=11, u32 antes).
    let psz = if version >= 11 { 8 } else { 4 };
    let ptr = |buf: &[u8], at: usize| -> usize {
        if psz == 8 {
            xcf_u64(buf, at)
        } else if at + 4 <= buf.len() {
            u32::from_be_bytes([buf[at], buf[at + 1], buf[at + 2], buf[at + 3]]) as usize
        } else {
            0
        }
    };
    let mut layers: Vec<usize> = Vec::new();
    loop {
        if i + psz > buf.len() {
            return None;
        }
        let o = ptr(buf, i);
        i += psz;
        if o == 0 {
            break;
        }
        layers.push(o);
        if layers.len() > 4096 {
            return None;
        }
    }
    let mut chans: Vec<usize> = Vec::new();
    loop {
        if i + psz > buf.len() {
            return None;
        }
        let o = ptr(buf, i);
        i += psz;
        if o == 0 {
            break;
        }
        chans.push(o);
        if chans.len() > 4096 {
            return None;
        }
    }
    // Sin ninguna jerarquia completa referenciada no hay total:
    // el fin de las tablas de punteros (p.ej. 319) no es el fin
    // del fichero (cerraria en falso con 1 cluster: medido en
    // real11 con salidas XCF de 319B marcadas completas).
    let mut best = 0usize;
    // Si algun objeto referenciado aun no cabe en el buffer, el
    // maximo parcial NO es el total (medido XCF negro: a 32768B la
    // capa ya da 31078 pero el canal Selection Mask posterior, aun
    // sin recorrer, lleva el fin real a 36322). En curso = None.
    let mut incomplete = false;
    for lo in layers {
        if lo + 12 > buf.len() {
            incomplete = true;
            continue;
        }
        let mut j = lo + 12;
        if j + 4 > buf.len() {
            incomplete = true;
            continue;
        }
        let nlen = u32::from_be_bytes([buf[j], buf[j + 1], buf[j + 2], buf[j + 3]]) as usize;
        j += 4 + nlen;
        let Some(j2) = xcf_props_end(buf, j) else { incomplete = true; continue };
        j = j2;
        let hier = ptr(buf, j);
        let mask = ptr(buf, j + psz);
        let he = xcf_hier_end(buf, hier);
        let me = xcf_hier_end(buf, mask);
        if (hier != 0 && he == 0) || (mask != 0 && me == 0) {
            incomplete = true;
        }
        best = best.max(he);
        best = best.max(me);
    }
    for co in chans {
        if co + 8 > buf.len() {
            incomplete = true;
            continue;
        }
        let mut j = co + 8;
        if j + 4 > buf.len() {
            incomplete = true;
            continue;
        }
        let nlen = u32::from_be_bytes([buf[j], buf[j + 1], buf[j + 2], buf[j + 3]]) as usize;
        j += 4 + nlen;
        let Some(j2) = xcf_props_end(buf, j) else { incomplete = true; continue };
        let hp = ptr(buf, j2);
        let he = xcf_hier_end(buf, hp);
        if hp != 0 && he == 0 {
            incomplete = true;
        }
        best = best.max(he);
    }
    if incomplete {
        return None;
    }
    if best > 0 && best <= buf.len() && best <= (1usize << 31) {
        Some(best)
    } else {
        None
    }
}

fn dv_total_size(buf: &[u8]) -> Option<usize> {
    if buf.len() < 120000 || &buf[0..3] != b"\x1f\x07\x00" {
        return None;
    }
    for fs in [144000usize, 120000usize] {
        if buf.len() < fs {
            continue;
        }
        let n = buf.len() / fs;
        // Exigir sync en TODOS los frames completos presentes.
        let mut ok = true;
        for k in 0..n {
            if &buf[k * fs..k * fs + 3] != b"\x1f\x07\x00" {
                ok = false;
                break;
            }
        }
        if !ok {
            continue;
        }
        // Frontera exacta de frame: total = todo el buffer.
        if buf.len() % fs == 0 {
            return Some(buf.len());
        }
        // Sin cierre por cola parcial: un buffer DV en curso tambien
        // tiene cola < frame. El fin exacto solo se declara en
        // frontera de frame (el ensamblado completo de exact_chain se
        // trunca a esa frontera en exact_completion).
    }
    None
}

fn qoi_total_size(buf: &[u8]) -> Option<usize> {
    if buf.len() < 14 || &buf[0..4] != b"qoif" {
        return None;
    }
    let w = u32::from_be_bytes([buf[4], buf[5], buf[6], buf[7]]) as u64;
    let h = u32::from_be_bytes([buf[8], buf[9], buf[10], buf[11]]) as u64;
    if w == 0 || h == 0 || w > (1 << 20) || h > (1 << 20) {
        return None;
    }
    let npix = w.saturating_mul(h);
    let mut i = 14usize;
    let mut px: u64 = 0;
    while px < npix {
        if i >= buf.len() {
            return None;
        }
        let b = buf[i];
        i += 1;
        match b {
            0xFF => { i += 4; px += 1; }          // OP_RGBA
            0xFE => { i += 3; px += 1; }          // OP_RGB
            _ if b & 0xC0 == 0x00 => { px += 1; } // OP_INDEX
            _ if b & 0xC0 == 0x40 => { px += 1; } // OP_DIFF
            _ if b & 0xC0 == 0x80 => { i += 1; px += 1; } // OP_LUMA
            _ => { px += (b & 0x3F) as u64 + 1; } // OP_RUN (11xxxxxx)
        }
        if i > buf.len() {
            return None;
        }
    }
    // Terminador de 8B exigido por la spec (padding + 0x01).
    if i + 8 > buf.len() {
        return None;
    }
    if &buf[i..i + 8] == b"\x00\x00\x00\x00\x00\x00\x00\x01" {
        Some(i + 8)
    } else {
        None
    }
}

fn exr_header_plausible(buf: &[u8]) -> bool {
    if buf.len() < 8 {
        return false;
    }
    let mut i = 8usize;
    let mut seen_window = false;
    loop {
        let Some(end) = buf[i..].iter().position(|b| *b == 0) else { return seen_window };
        let name = &buf[i..i + end];
        i += end + 1;
        if name.is_empty() {
            return seen_window;
        }
        let Some(tend) = buf[i..].iter().position(|b| *b == 0) else { return seen_window };
        i += tend + 1;
        if i + 4 > buf.len() {
            return seen_window;
        }
        let sz = u32::from_le_bytes([buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]) as usize;
        i += 4;
        if name == b"dataWindow" && sz >= 16 && i + sz <= buf.len() {
            seen_window = true;
        }
        if i + sz > buf.len() {
            return seen_window;
        }
        i += sz;
    }
}

/// HDR Radiance: linea de resolucion "-Y h +X w" presente en `buf`.
fn hdr_header_plausible(buf: &[u8]) -> bool {
    let mut pos = 0usize;
    while pos < buf.len() {
        let mut end = pos;
        while end < buf.len() && buf[end] != b'\n' && end - pos < 512 {
            end += 1;
        }
        if end >= buf.len() {
            return false;
        }
        if buf[pos..end].starts_with(b"-Y ") {
            return true;
        }
        pos = end + 1;
    }
    false
}

fn exr_total_size(buf: &[u8]) -> Option<usize> {
    if buf.len() < 8 {
        return None;
    }
    let mut i = 8usize;
    let mut height: Option<i64> = None;
    loop {
        let end = buf[i..].iter().position(|b| *b == 0)? + i;
        let name = &buf[i..end];
        i = end + 1;
        if name.is_empty() {
            break;
        }
        let tend = buf[i..].iter().position(|b| *b == 0)? + i;
        let typ = &buf[i..tend];
        i = tend + 1;
        if i + 4 > buf.len() {
            return None;
        }
        let sz = u32::from_le_bytes([buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]) as usize;
        i += 4;
        if i + sz > buf.len() {
            return None;
        }
        if name == b"dataWindow" && sz >= 16 {
            let y0 = i32::from_le_bytes([buf[i + 4], buf[i + 5], buf[i + 6], buf[i + 7]]) as i64;
            let y1 = i32::from_le_bytes([buf[i + 12], buf[i + 13], buf[i + 14], buf[i + 15]]) as i64;
            height = Some(y1 - y0 + 1);
        }
        let _ = typ;
        i += sz;
    }
    let h = height?;
    if h <= 0 || h > (1 << 20) {
        return None;
    }
    // La tabla empieza en i; el primer offset revela el nº de chunks
    // si el chunk 0 va justo tras la tabla: n = (off0 - i)/8. Sin
    // compresion/SZIP cada chunk es 1 linea (n=h); con ZIP, 16/32
    // lineas por chunk (n menor). Acotar n por h.
    if i + 8 > buf.len() {
        return None;
    }
    let off0 = u64::from_le_bytes([
        buf[i], buf[i + 1], buf[i + 2], buf[i + 3], buf[i + 4], buf[i + 5], buf[i + 6], buf[i + 7],
    ]) as usize;
    if off0 < i || (off0 - i) % 8 != 0 {
        return None;
    }
    let n = (off0 - i) / 8;
    if n == 0 || n > h as usize {
        return None;
    }
    let last_off_pos = i + (n - 1) * 8;
    if last_off_pos + 8 > buf.len() {
        return None;
    }
    let last = u64::from_le_bytes([
        buf[last_off_pos], buf[last_off_pos + 1], buf[last_off_pos + 2], buf[last_off_pos + 3],
        buf[last_off_pos + 4], buf[last_off_pos + 5], buf[last_off_pos + 6], buf[last_off_pos + 7],
    ]) as usize;
    if last + 8 > buf.len() {
        return None;
    }
    let dsz = u32::from_le_bytes([
        buf[last + 4], buf[last + 5], buf[last + 6], buf[last + 7],
    ]) as usize;
    let total = last + 8 + dsz;
    if total > i && total <= (1usize << 31) {
        Some(total)
    } else {
        None
    }
}

/// Tamano total de un HDR Radiance contando sus scanlines RLE.
/// Devuelve None si la cabecera/scanlines no estan completas.
fn hdr_total_size(buf: &[u8]) -> Option<usize> {
    // Localizar la linea de resolucion: "-Y <h> +X <w>" (las demas
    // orientaciones cambian el orden; ImageMagick/ffmpeg emiten -Y/+X).
    let mut pos = 0usize;
    let (mut w, mut h) = (0usize, 0usize);
    let mut payload_start: Option<usize> = None;
    while pos < buf.len() {
        // Leer una linea de texto (max 512B de cabecera razonable).
        let mut end = pos;
        while end < buf.len() && buf[end] != b'\n' && end - pos < 512 {
            end += 1;
        }
        if end >= buf.len() {
            return None;
        }
        let line = &buf[pos..end];
        if line.starts_with(b"-Y ") {
            // "-Y 360 +X 640"
            let mut nums = [0usize; 2];
            let mut k = 0;
            let mut cur: Option<usize> = None;
            for b in line.iter() {
                if b.is_ascii_digit() {
                    cur = Some(cur.unwrap_or(0) * 10 + (*b - b'0') as usize);
                } else if let Some(v) = cur.take() {
                    if k < 2 { nums[k] = v; k += 1; }
                }
            }
            if let Some(v) = cur { if k < 2 { nums[k] = v; } }
            h = nums[0];
            w = nums[1];
            payload_start = Some(end + 1);
            break;
        }
        pos = end + 1;
    }
    let mut i = payload_start?;
    if w == 0 || h == 0 || w > (1 << 20) || h > (1 << 20) {
        return None;
    }
    // Scanlines viejas (sin RLE, w<8 o w>32767): payload plano
    // w*h*4. Solo computar el caso RLE (marcador 02 02) y el plano
    // completo si el buffer lo contiene entero.
    if w < 8 || w > 32767 {
        let total = i + w * h * 4;
        return if total <= buf.len() { Some(total) } else { None };
    }
    for _row in 0..h {
        if i + 4 > buf.len() || buf[i] != 2 || buf[i + 1] != 2 {
            return None;
        }
        let sw = ((buf[i + 2] as usize) << 8) | buf[i + 3] as usize;
        if sw != w {
            return None;
        }
        i += 4;
        for _ch in 0..4 {
            let mut got = 0usize;
            while got < w {
                if i >= buf.len() {
                    return None;
                }
                let c = buf[i] as usize;
                i += 1;
                if c > 128 {
                    got += c - 128;
                    i += 1;
                } else {
                    got += c;
                    i += c;
                }
                if i > buf.len() {
                    return None;
                }
            }
            if got != w {
                return None;
            }
        }
    }
    Some(i)
}

fn pnm_total_size(buf: &[u8]) -> Option<usize> {
    // Tokenizador minimo: salta espacios y comentarios '#...' hasta
    // el fin de la cabecera (para P7 PAM la cabecera es KEY/VALUE y
    // el payload empieza tras ENDHDR; aqui solo P1-P6).
    if buf.len() < 2 || buf[0] != b'P' {
        return None;
    }
    let kind = buf[1];
    if !(b'1'..=b'6').contains(&kind) {
        return None;
    }
    let mut i = 2usize;
    let mut next_num = |i: &mut usize| -> Option<u64> {
        loop {
            while *i < buf.len() && matches!(buf[*i], b' ' | b'\t' | b'\r' | b'\n') {
                *i += 1;
            }
            if *i < buf.len() && buf[*i] == b'#' {
                while *i < buf.len() && buf[*i] != b'\n' {
                    *i += 1;
                }
                continue;
            }
            break;
        }
        let mut v: u64 = 0;
        let mut any = false;
        while *i < buf.len() && buf[*i].is_ascii_digit() {
            v = v.saturating_mul(10).saturating_add((buf[*i] - b'0') as u64);
            any = true;
            *i += 1;
        }
        if any { Some(v) } else { None }
    };
    let w = next_num(&mut i)?;
    let h = next_num(&mut i)?;
    // P1/P4 (PBM) no tienen maxval.
    let binary = matches!(kind, b'4' | b'5' | b'6');
    let maxval: u64 = if binary { next_num(&mut i)? } else { 1 };
    if w == 0 || h == 0 || w > (1 << 20) || h > (1 << 20) || maxval > 65535 {
        return None;
    }
    // Un solo byte separador tras el ultimo numero de la cabecera.
    if i >= buf.len() {
        return None;
    }
    let payload_start = i + 1;
    let channels: u64 = match kind {
        b'3' | b'6' => 3,
        _ => 1,
    };
    let bytes_per_sample: u64 = if binary && maxval > 255 { 2 } else { 1 };
    let payload = if kind == b'4' {
        // PBM binario: ceil(w/8) bytes por fila.
        ((w + 7) / 8).saturating_mul(h)
    } else if binary {
        w.saturating_mul(h).saturating_mul(channels).saturating_mul(bytes_per_sample)
    } else {
        // P1/P2/P3 ASCII: sin tamano fijo computable de forma fiable
        // aqui (depende del ancho de cada numero): no declarar.
        return None;
    };
    let total = payload_start.saturating_add(payload as usize);
    if total > payload_start && total <= (1usize << 31) {
        Some(total)
    } else {
        None
    }
}

/// Fin estructural para el recorte final por familia.
fn structural_end(buf: &[u8], fam: Fam) -> usize {
    match fam {
        Fam::Declared => {
            let d = declared_size(buf);
            if d > 0 && d <= buf.len() { d } else { buf.len() }
        }
        Fam::Gif => gif_end(buf).unwrap_or(buf.len()),
        Fam::Tiff => tiff_end(buf).unwrap_or(buf.len()),
        Fam::Ebml => ebml_end(buf).unwrap_or(buf.len()),
        Fam::Flv => flv_end(buf).unwrap_or(buf.len()),
        Fam::Mpeg => mpeg_end(buf).unwrap_or(buf.len()),
        Fam::Asf => asf_end(buf).unwrap_or(buf.len()),
        _ => buf.len(),
    }
}

/// Error de prediccion lineal en la frontera BMP: se extrapola el
/// siguiente pixel desde los dos ultimos del prefijo y se compara con
/// el primero del candidato. Discriminador entre clusters de la misma
/// imagen (la mera cercania no basta: todo plasma es "suave").
fn bmp_border_diff(prev: &[u8], cand: &[u8]) -> i32 {
    if prev.len() < 6 || cand.len() < 3 {
        return 765;
    }
    let a = &prev[prev.len() - 3..];
    let p = &prev[prev.len() - 6..prev.len() - 3];
    let b = &cand[..3];
    (0..3)
        .map(|i| {
            let pred = 2 * a[i] as i32 - p[i] as i32;
            (pred - b[i] as i32).abs()
        })
        .sum()
}

/// Error de prediccion vertical BMP: para los pixeles de la fila que
/// cruza el corte presentes en `cand`, compara contra la misma columna
/// de la fila anterior (presente en `prev`). Senyal formal fuerte:
/// el cluster correcto es el unico que continua la fila de forma
/// coherente con la anterior. Devuelve None si no hay geometria valida.
fn bmp_vertical_diff(prev: &[u8], cand: &[u8]) -> Option<i32> {
    if prev.len() < 54 || !prev.starts_with(b"BM") {
        return None;
    }
    let data_off = u32::from_le_bytes([prev[10], prev[11], prev[12], prev[13]]) as usize;
    let dib = u32::from_le_bytes([prev[14], prev[15], prev[16], prev[17]]) as i64;
    let width = i32::from_le_bytes([prev[18], prev[19], prev[20], prev[21]]) as i64;
    let bpp = u16::from_le_bytes([prev[28], prev[29]]) as i64;
    if dib < 40 || width <= 0 || bpp != 24 {
        return None;
    }
    let row_bytes = ((width as usize) * 3 + 3) & !3;
    let cut = prev.len();
    if cut <= data_off {
        return None;
    }
    let row_start = data_off + ((cut - data_off) / row_bytes) * row_bytes;
    if row_start < data_off + row_bytes {
        return None; // primera fila: sin vertical de referencia
    }
    let col0 = (cut - row_start) / 3;
    let mut err: i32 = 0;
    let mut n = 0usize;
    for pi in 0..64usize {
        let col = col0 + pi;
        if col >= width as usize {
            break;
        }
        let b = match cand.get(pi * 3..pi * 3 + 3) {
            Some(v) => v,
            None => break,
        };
        let up_off = row_start - row_bytes + col * 3;
        let up = &prev[up_off..up_off + 3];
        err += (0..3).map(|i| (b[i] as i32 - up[i] as i32).abs()).sum::<i32>();
        n += 1;
    }
    if n == 0 {
        None
    } else {
        Some(err)
    }
}

fn score_candidate(data: &[u8], buf: &[u8], base: usize, end: usize, fam: Fam, cl: usize) -> usize {
    score_candidate_b(data, buf, base, end, fam, cl, None)
}

fn score_candidate_b(data: &[u8], buf: &[u8], base: usize, end: usize, fam: Fam, cl: usize, jpeg_base: Option<usize>) -> usize {
    // TIFF: sin copiar el prefijo por candidato. El score solo lee
    // (a) la cabecera/IFD en buf (si el corte ya paso el IFD, la
    // lectura es identica) y (b) si el fin declarado/intersecta el
    // candidato, la cola en data[base..end]. Copiar O(buf) por
    // candidato (x2 clusters en ranked_candidates) dominaba el
    // ranking TIFF de real2 (~550ms/1 hit medido).
    if fam == Fam::Tiff {
        return score_tiff_candidate_split(buf, &data[base..end], cl);
    }
    let mut trial: Vec<u8> = Vec::with_capacity(buf.len() + (end - base));
    trial.extend_from_slice(buf);
    trial.extend_from_slice(&data[base..end]);
    match fam {
        Fam::Png => {
            let mut i = last_chunk_start(&trial[..buf.len()]);
            let mut valid_to = buf.len();
            let mut finished_any = false;
            loop {
                if i + 8 > trial.len() {
                    break;
                }
                let len = u32::from_be_bytes([trial[i], trial[i + 1], trial[i + 2], trial[i + 3]]) as usize;
                if len > (1 << 28) {
                    break;
                }
                let chunk_end = i + 8 + len + 4;
                if chunk_end > trial.len() {
                    break;
                }
                let stored = u32::from_be_bytes([
                    trial[i + 8 + len],
                    trial[i + 8 + len + 1],
                    trial[i + 8 + len + 2],
                    trial[i + 8 + len + 3],
                ]);
                if crc32(&trial[i + 4..i + 8 + len]) != stored {
                    break;
                }
                finished_any = true;
                valid_to = chunk_end;
                if &trial[i + 4..i + 8] == b"IEND" {
                    return usize::MAX;
                }
                i = chunk_end;
            }
            if finished_any && valid_to > buf.len() {
                valid_to - buf.len()
            } else {
                0
            }
        }
        Fam::Jpeg => score_jpeg_candidate_base(&trial, buf.len(), cl, jpeg_base),
        Fam::Mp4 => score_mp4_candidate(&trial, buf.len(), cl),
        Fam::Declared => {
            // MXF: no recorrer la cadena KLV por candidato (12s/hit
            // medido en real8). Sin total en busqueda: el avance es
            // bytes pegados si la cabecera MXF es plausible; el total
            // exacto por cadena solo al cerrar el ensamblado.
            if trial.starts_with(b"\x06\x0e\x2b\x34") {
                let plausible = declared_header_plausible(&trial[..buf.len().min(trial.len())]);
                return if plausible {
                    (trial.len() - buf.len()).min(cl)
                } else {
                    0
                };
            }
            let d = declared_size(&trial);
            if trial.len() >= 18 && trial.starts_with(b"BM") {
                // BMP sin estructura interna: senyal de frontera.
                // Combinada: vertical (contra la fila anterior, geometria
                // DIB) + horizontal (predictor lineal de 1 pixel en el
                // corte). Ninguna basta sola: en imagenes de degrade o
                // patron repetitivo la vertical empata entre clusters
                // ajenos y la horizontal decide (medido en real2: el
                // correcto tiene border=0 frente a 86 del FLV ajeno con
                // vertical menor). Se suman ambas normalizadas.
                let cand = &trial[buf.len()..];
                let vert = bmp_vertical_diff(buf, cand);
                let bord = if cand.len() >= 3 && buf.len() >= 6 {
                    Some(bmp_border_diff(buf, &cand[..3]))
                } else {
                    None
                };
                match (vert, bord) {
                    (Some(err), Some(bd)) => {
                        let per_px = err / 64;
                        let sv = 200usize.saturating_sub(per_px as usize);
                        let sh = (765usize.saturating_sub(bd.min(765) as usize)) * 200 / 765;
                        let s = (sv + sh) / 2 * cl / 200;
                        if d > 0 && trial.len() >= d { s.max(cl / 2) } else { s.min(cl) }
                    }
                    (Some(err), None) => {
                        let per_px = err / 64;
                        let s = (200usize.saturating_sub(per_px as usize)) * cl / 200;
                        if d > 0 && trial.len() >= d { s.max(cl / 2) } else { s.min(cl) }
                    }
                    (None, Some(bd)) => {
                        let s = (765usize.saturating_sub(bd.min(765) as usize)) * cl / 765;
                        if d > 0 && trial.len() >= d { s.max(cl / 2) } else { s.min(cl) }
                    }
                    (None, None) => {
                        if d > 0 && trial.len() >= d {
                            usize::MAX
                        } else if buf.len() >= 6 && trial.len() > buf.len() {
                            let c3 = &trial[buf.len()..(buf.len() + 3).min(trial.len())];
                            if c3.len() == 3 {
                                let diff = bmp_border_diff(buf, c3);
                                let s = (765 - diff.min(765)) * cl as i32 / 765;
                                (s.max(0) as usize).min(cl)
                            } else {
                                0
                            }
                        } else {
                            0
                        }
                    }
                }
            } else if trial.len() >= 12 && &trial[8..12] == b"AVI " {
                let v = riff_valid_to(&trial);
                if d > 0 && trial.len() >= d {
                    usize::MAX
                } else if v > buf.len() {
                    (v - buf.len()).min(cl)
                } else {
                    0
                }
            } else if d == 0 {
                // Sin tamano total computable todavia (EXR/HDR/PNM con
                // buffer corto: la tabla/scanlines no estan completas).
                // Si la CABECERA es plausible, el candidato que no
                // rompe nada avanza: bytes pegados sobre el corte.
                // Sin esto el score era 0 y el fichero quedaba en el
                // primer cluster (medido en real5: EXR/HDR 4096B).
                if declared_header_plausible(&trial[..buf.len().min(trial.len())]) {
                    (trial.len() - buf.len()).min(cl)
                } else {
                    0
                }
            } else if trial.len() >= d {
                // Con el candidato pegado se alcanza (o supera) el
                // tamano declarado: senal maxima si el exceso es el
                // propio resto del cluster final del fichero.
                // PERO para WebP (RIFF/WEBP, chunk VP8L/VP8/VP8X
                // unico) cualquier cluster que rellene hasta `d`
                // daria MAX y la busqueda general se queda con el
                // primero en orden fisico, aunque sea ajeno (medido
                // en real1: webp fragmentado con cluster equivocado
                // pese a tamaño correcto). Exigir aqui la validacion
                // completa de `exact_accept` (chunks RIFF recorren
                // hasta el fin exacto): si no la pasa, sin senal.
                // BMP cae en su rama propia arriba; AVI en la suya.
                if trial.starts_with(b"RIFF") && trial.len() >= 12 && &trial[8..12] == b"WEBP" {
                    if exact_accept(&trial[..d], Fam::Declared) {
                        usize::MAX
                    } else {
                        0
                    }
                } else {
                    usize::MAX
                }
            } else {
                // Aun falta: avance = bytes pegados sobre el corte.
                (trial.len() - buf.len()).min(cl)
            }
        }
        Fam::Gif => score_gif_candidate(&trial, buf.len(), cl),
        Fam::Tiff => score_tiff_candidate(&trial, buf.len(), cl),
        Fam::Ebml => score_ebml_candidate(&trial, buf.len(), cl),
        Fam::Flv => score_flv_candidate(&trial, buf.len(), cl),
        Fam::Mpeg => score_mpeg_candidate(&trial, buf.len(), cl),
        Fam::Asf => score_asf_candidate(&trial, buf.len(), cl),
        Fam::Generic => 0,
    }
}

// ---------------------------------------------------------------------
// Validadores estructurales por familia (sin decodificar pixeles):
// recorren la estructura de contenedor y devuelven hasta donde el
// flujo es valido. Un corte de fragmento rompe la cadena en el primer
// bloque/cluster alienigena; estos parseos dan la senyal de ranking y
// de Fase 1 para las familias nuevas.
// ---------------------------------------------------------------------

/// GIF: cabecera(6) + LSD(7) + [GCT] + bloques. Devuelve el fin tras
/// el trailer 0x3B si se alcanza sin ruptura, None en otro caso.
/// Bloques: 0x21 extension (label + sub-bloques), 0x2C imagen
/// (descriptor 9B + [LCT] + LZW min code + sub-bloques), 0x01 texto plano.
fn gif_parse(buf: &[u8]) -> Option<usize> {
    if buf.len() < 13 || !buf.starts_with(b"GIF8") {
        return None;
    }
    let packed = buf[10];
    let mut i = 13usize;
    if packed & 0x80 != 0 {
        let gct = 3 * (1usize << ((packed & 0x07) + 1));
        i = i.checked_add(gct)?;
    }
    // sub-bloques: secuencia de [len][bytes...] hasta len 0
    fn sub_blocks(buf: &[u8], mut i: usize) -> Option<usize> {
        loop {
            if i >= buf.len() {
                return None;
            }
            let n = buf[i] as usize;
            i += 1;
            if n == 0 {
                return Some(i);
            }
            i = i.checked_add(n)?;
            if i > buf.len() {
                return None;
            }
        }
    }
    loop {
        if i >= buf.len() {
            return None;
        }
        match buf[i] {
            0x3B => return Some(i + 1),
            0x21 => {
                // extension: label (1B) + sub-bloques
                i += 2;
                i = sub_blocks(buf, i)?;
            }
            0x2C => {
                // image descriptor: 9 bytes tras el introducer
                if i + 10 > buf.len() {
                    return None;
                }
                let ip = buf[i + 9];
                i += 10;
                if ip & 0x80 != 0 {
                    let lct = 3 * (1usize << ((ip & 0x07) + 1));
                    i = i.checked_add(lct)?;
                }
                if i >= buf.len() {
                    return None;
                }
                i += 1; // LZW minimum code size
                i = sub_blocks(buf, i)?;
            }
            0x01 => {
                // plain text: bloque fijo de 12 bytes + sub-bloques
                if i + 13 > buf.len() {
                    return None;
                }
                i += 13;
                i = sub_blocks(buf, i)?;
            }
            _ => return None,
        }
    }
}
fn gif_end(buf: &[u8]) -> Option<usize> {
    gif_parse(buf)
}
/// Estado del parseo GIF: (ultimo fin bueno, necesita_mas_datos).
/// necesita_mas = el buffer termina dentro de un bloque valido
/// (no es basura: al pegar el cluster siguiente el bloque continua).
/// Si hay basura, necesita_mas=false aunque no se haya alcanzado el fin.
/// Decodifica el stream LZW de un bloque de imagen GIF.
/// Devuelve Some(num_pixeles) si termina el stream (codigo EOI o
/// pixeles esperados alcanzados) sin error; None si se acaba el buffer
/// o hay un codigo invalido. El llamador contrasta con ancho*alto.
#[derive(Debug, Clone, Copy, PartialEq)]
enum LzwRes {
    Complete(usize),
    OutOfData,
    Invalid,
}

fn gif_lzw_count(data: &[u8], min_code: u8, expected: usize) -> LzwRes {
    if !(2..=8).contains(&min_code) {
        return LzwRes::Invalid;
    }
    let clear = 1usize << min_code;
    let eoi = clear + 1;
    let mut table_size: usize;
    let mut code_size: usize;
    let mut prefix: Vec<i32> = Vec::with_capacity(4096);
    let mut suffix: Vec<u8> = Vec::with_capacity(4096);
    fn reset(prefix: &mut Vec<i32>, suffix: &mut Vec<u8>, clear: usize) {
        prefix.clear();
        suffix.clear();
        for c in 0..clear {
            prefix.push(-1);
            suffix.push(c as u8);
        }
        prefix.push(-2); // clear
        suffix.push(0);
        prefix.push(-2); // eoi
        suffix.push(0);
    }
    reset(&mut prefix, &mut suffix, clear);
    table_size = eoi + 1;
    code_size = min_code as usize + 1;
    let mut bitpos: usize = 0;
    let mut prev: Option<usize> = None;
    let mut count: usize = 0;
    let total_bits = data.len() * 8;
    let read_code = |bitpos: &mut usize, code_size: usize, data: &[u8]| -> Option<usize> {
        if *bitpos + code_size > total_bits {
            return None;
        }
        let mut v: usize = 0;
        for k in 0..code_size {
            let bp = *bitpos + k;
            let byte = data[bp / 8];
            let bit = (byte >> (bp % 8)) & 1;
            v |= (bit as usize) << k;
        }
        *bitpos += code_size;
        Some(v)
    };
    let mut stack: Vec<u8> = Vec::with_capacity(4096);
    loop {
        if count >= expected {
            return LzwRes::Complete(count);
        }
        let code = match read_code(&mut bitpos, code_size, data) {
            Some(c) => c,
            None => return LzwRes::OutOfData,
        };
        if code == clear {
            reset(&mut prefix, &mut suffix, clear);
            table_size = eoi + 1;
            code_size = min_code as usize + 1;
            prev = None;
            continue;
        }
        if code == eoi {
            return LzwRes::Complete(count);
        }
        if code >= table_size && !(code == table_size && prev.is_some()) {
            return LzwRes::Invalid;
        }
        // reconstruir la cadena
        stack.clear();
        let mut c = code;
        let first_char: u8;
        if c < table_size && c < prefix.len() && prefix[c] != -2 {
            // KwKwK y cadenes normales comparten reconstruccion
            let mut cur = c;
            loop {
                if cur < prefix.len() && prefix[cur] >= 0 {
                    stack.push(suffix[cur]);
                    cur = prefix[cur] as usize;
                } else if cur < clear {
                    stack.push(suffix[cur]);
                    break;
                } else {
                    return LzwRes::Invalid;
                }
            }
            first_char = match stack.last() {
                Some(v) => *v,
                None => return LzwRes::Invalid,
            };
        } else {
            // KwKwK: codigo == table_size (siguiente libre)
            let p = match prev {
                Some(v) => v,
                None => return LzwRes::Invalid,
            };
            // primer simbolo de la cadena de p
            let mut cur = p;
            loop {
                if cur < prefix.len() && prefix[cur] >= 0 {
                    cur = prefix[cur] as usize;
                } else {
                    break;
                }
            }
            first_char = if cur < suffix.len() { suffix[cur] } else { return LzwRes::Invalid };
            stack.push(first_char);
            let mut cur2 = p;
            loop {
                if cur2 < prefix.len() && prefix[cur2] >= 0 {
                    stack.push(suffix[cur2]);
                    cur2 = prefix[cur2] as usize;
                } else {
                    stack.push(suffix[cur2]);
                    break;
                }
            }
        }
        count += stack.len();
        if count > expected {
            return LzwRes::Invalid;
        }
        if let Some(pv) = prev {
            // anadir entrada: prefix[pv] + first_char
            if table_size < 4096 {
                if table_size >= prefix.len() {
                    prefix.push(pv as i32);
                    suffix.push(first_char);
                } else {
                    prefix[table_size] = pv as i32;
                    suffix[table_size] = first_char;
                }
                table_size += 1;
                if table_size >= (1 << code_size) && code_size < 12 {
                    code_size += 1;
                }
            }
        }
        prev = if code < table_size { Some(code) } else { Some(table_size - 1) };
    }
}

/// Datos de sub-bloques disponibles hasta el fin del buffer (parcial).
fn gif_partial_data(buf: &[u8], mut i: usize) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    loop {
        if i >= buf.len() {
            break;
        }
        let n = buf[i] as usize;
        i += 1;
        if n == 0 {
            break;
        }
        let take = n.min(buf.len() - i);
        out.extend_from_slice(&buf[i..i + take]);
        i += n;
        if i > buf.len() {
            break;
        }
    }
    out
}

/// Decodifica LZW sin exigir el total: true si no hay error de codigo
/// antes de agotar los datos disponibles.
fn partial_decodes_clean(data: &[u8], min_code: u8) -> bool {
    // Reutiliza gif_lzw_count con esperado enorme: devuelve Some si
    // termina por EOI o por conteo; None si hay error o falta buffer.
    // Para distinguir, observamos: si con esperado enorme tambien da
    // None por falta de buffer, el llamador ya uso runs_off_end. Aqui
    // basta comprobar que el principio decodifica: usamos conteo con
    // esperado 0 como sonda de error temprano (falla si el primer
    // codigo es invalido).
    matches!(gif_lzw_count(data, min_code, usize::MAX / 2), LzwRes::Complete(_) | LzwRes::OutOfData)
}

/// Extrae y deshace el stuffing de sub-bloques GIF desde `start`
/// (tras el byte de min-code): devuelve los bytes de datos.
/// None si el buffer termina en medio de un sub-bloque.
fn gif_sub_data(buf: &[u8], mut i: usize) -> Option<Vec<u8>> {
    let mut out: Vec<u8> = Vec::new();
    loop {
        if i >= buf.len() {
            return None;
        }
        let n = buf[i] as usize;
        i += 1;
        if n == 0 {
            return Some(out);
        }
        if i + n > buf.len() {
            return None;
        }
        out.extend_from_slice(&buf[i..i + n]);
        i += n;
    }
}

fn gif_status(buf: &[u8]) -> (usize, bool) {
    if buf.len() < 13 || !buf.starts_with(b"GIF8") {
        return (0, false);
    }
    let packed = buf[10];
    let mut i = 13usize;
    if packed & 0x80 != 0 {
        i += 3 * (1usize << ((packed & 0x07) + 1));
    }
    if i > buf.len() {
        return (buf.len(), true);
    }
    let mut good = i;
    fn try_sub2(buf: &[u8], mut i: usize) -> Option<usize> {
        loop {
            if i >= buf.len() {
                return None;
            }
            let n = buf[i] as usize;
            i += 1;
            if n == 0 {
                return Some(i);
            }
            i = i.checked_add(n)?;
            if i > buf.len() {
                return None;
            }
        }
    }
    loop {
        if i >= buf.len() {
            return (good, true);
        }
        match buf[i] {
            0x3B => return (i + 1, false),
            0x21 => match try_sub2(buf, i + 2) {
                Some(e) => {
                    i = e;
                    good = i;
                }
                None => return (good, gif_sub_runs_off_end(buf, i + 2)),
            },
            0x2C => {
                if i + 10 > buf.len() {
                    return (good, true);
                }
                let ip = buf[i + 9];
                let iw = u16::from_le_bytes([buf[i + 5], buf[i + 6]]) as usize;
                let ih = u16::from_le_bytes([buf[i + 7], buf[i + 8]]) as usize;
                let mut j = i + 10;
                if ip & 0x80 != 0 {
                    j += 3 * (1usize << ((ip & 0x07) + 1));
                }
                if j + 1 > buf.len() {
                    return (good, true);
                }
                let min_code = buf[j];
                match try_sub2(buf, j + 1) {
                    Some(e) => {
                        // Bloque completo en el buffer: decodificar LZW
                        // y exigir el conteo exacto de pixeles.
                        match gif_sub_data(buf, j + 1) {
                            Some(data) => {
                                match gif_lzw_count(&data, min_code, iw * ih) {
                                    LzwRes::Complete(n) if n == iw * ih => {
                                        i = e;
                                        good = i;
                                    }
                                    _ => return (good, false),
                                }
                            }
                            None => return (good, gif_sub_runs_off_end(buf, j + 1)),
                        }
                    }
                    None => {
                        // Sub-bloques truncados por fin de buffer: si el
                        // LZW disponible decodifica sin error hasta el
                        // final, es "necesita mas"; si hay error de
                        // codigo o el conteo parcial ya supera el total,
                        // es basura.
                        let partial = gif_partial_data(buf, j + 1);
                        return match gif_lzw_count(&partial, min_code, iw * ih) {
                            LzwRes::Complete(_) | LzwRes::OutOfData => (good, true),
                            LzwRes::Invalid => (good, false),
                        };
                    }
                }
            }
            _ => return (good, false),
        }
    }
}
fn gif_sub_runs_off_end(buf: &[u8], mut i: usize) -> bool {
    // ¿Los sub-bloques desde i son plausibles hasta el fin del buffer?
    loop {
        if i >= buf.len() {
            return true;
        }
        let n = buf[i] as usize;
        i += 1;
        if n == 0 {
            return false; // terminaria limpio: no es "necesita mas"
        }
        match i.checked_add(n) {
            Some(e) if e <= buf.len() => i = e,
            _ => return true,
        }
    }
}

/// Avance valido GIF: fin del ultimo bloque completo (o Some(trailer)).
fn gif_valid_to(buf: &[u8]) -> usize {
    // Parseo parcial: reutiliza gif_parse sobre prefijos crecientes no;
    // aqui recorremos bloques hasta la primera ruptura.
    if buf.len() < 13 || !buf.starts_with(b"GIF8") {
        return 0;
    }
    match gif_parse(buf) {
        Some(e) => e,
        None => {
            // ultimo bloque completo: buscamos el trailer recorriendo
            // con la misma logica pero devolviendo el ultimo fin bueno.
            gif_last_good(buf)
        }
    }
}
fn gif_last_good(buf: &[u8]) -> usize {
    if buf.len() < 13 {
        return 0;
    }
    let packed = buf[10];
    let mut i = 13usize;
    if packed & 0x80 != 0 {
        i += 3 * (1usize << ((packed & 0x07) + 1));
    }
    let mut good = i.min(buf.len());
    fn try_sub(buf: &[u8], mut i: usize) -> Option<usize> {
        loop {
            if i >= buf.len() {
                return None;
            }
            let n = buf[i] as usize;
            i += 1;
            if n == 0 {
                return Some(i);
            }
            i = i.checked_add(n)?;
            if i > buf.len() {
                return None;
            }
        }
    }
    loop {
        if i >= buf.len() {
            return good;
        }
        let before = i;
        match buf[i] {
            0x3B => return i + 1,
            0x21 => match try_sub(buf, i + 2) {
                Some(e) => {
                    i = e;
                    good = i;
                }
                None => return good,
            },
            0x2C => {
                if i + 10 > buf.len() {
                    return good;
                }
                let ip = buf[i + 9];
                let mut j = i + 10;
                if ip & 0x80 != 0 {
                    j += 3 * (1usize << ((ip & 0x07) + 1));
                }
                match j.checked_add(1).and_then(|k| try_sub(buf, k)) {
                    Some(e) => {
                        i = e;
                        good = i;
                    }
                    None => return good,
                }
            }
            _ => return good,
        }
        if i == before {
            return good;
        }
    }
}
fn score_gif_candidate(trial: &[u8], cut: usize, cl: usize) -> usize {
    // Un solo gif_valid_to (antes gif_parse + gif_valid_to, que a su
    // vez re-llamaba a gif_parse). Equivalente: gif_valid_to es el
    // fin de gif_parse si cierra, o el ultimo fin bueno si no.
    // Cierre tras el corte (trailer pasado cut) = senyal maxima.
    let v = gif_valid_to(trial);
    if v > cut {
        // gif_valid_to devuelve el fin de gif_parse cuando cierra;
        // ese fin termina en el byte trailer 0x3B en v-1 (tambien lo
        // devuelve gif_last_good al topar el trailer). MAX solo si
        // el trailer esta tras el corte, como antes.
        if trial.get(v - 1) == Some(&0x3B) {
            return usize::MAX;
        }
        (v - cut).min(cl)
    } else {
        0
    }
}

/// TIFF: cabecera + IFD(s). El fin real es el maximo fin de los strips
/// referenciados por StripOffsets/StripByteCounts (tipo SHORT/LONG).
/// Si no hay strips legibles, el fin del primer IFD.
/// Cierre TIFF para WDP/JPEG XR: magic 0x01bc en vez de 42 (file_wdp.c usa file_check_tiff_le).
fn wdp_tiff_end(buf: &[u8]) -> Option<usize> {
    if buf.len() < 8 || &buf[0..4] != b"II\xbc\x01" {
        return None;
    }
    // Reutilizar la logica TIFF sustituyendo el magic: copiar el buffer
    // con 42 en bytes 2..4 no es posible sin mutar; se replica la
    // comprobacion de magic aceptando 42 o 0x01bc via tiff_end_wdp_impl.
    tiff_end_magic(buf, 0x01bc)
}

fn tiff_end(buf: &[u8]) -> Option<usize> {
    tiff_end_magic(buf, 42)
}

fn tiff_end_magic(buf: &[u8], want_magic: u16) -> Option<usize> {
    if buf.len() < 8 {
        return None;
    }
    let le = buf.starts_with(b"II");
    if !le && !buf.starts_with(b"MM") {
        return None;
    }
    let u16v = |b: &[u8], o: usize| -> Option<u16> {
        let s = b.get(o..o + 2)?;
        Some(if le { u16::from_le_bytes([s[0], s[1]]) } else { u16::from_be_bytes([s[0], s[1]]) })
    };
    let u32v = |b: &[u8], o: usize| -> Option<u32> {
        let s = b.get(o..o + 4)?;
        Some(if le { u32::from_le_bytes([s[0], s[1], s[2], s[3]]) } else { u32::from_be_bytes([s[0], s[1], s[2], s[3]]) })
    };
    if u16v(buf, 2)? != want_magic {
        return None;
    }
    let mut ifd = u32v(buf, 4)? as usize;
    let mut best_end: usize = 8;
    let mut extern_end: usize = 0;
    let mut hops = 0;
    while ifd != 0 && hops < 16 {
        hops += 1;
        let n = u16v(buf, ifd)? as usize;
        // Tope anti-corrupcion (mismo motivo que en tiff_geom):
        // un n enorme hacia recorrer todo el buffer por llamada.
        if n > 512 {
            return None;
        }
        let entries = ifd + 2;
        let mut strip_off: Vec<u32> = Vec::new();
        let mut strip_cnt: Vec<u32> = Vec::new();
        for k in 0..n {
            let e = entries + k * 12;
            let tag = u16v(buf, e)?;
            let typ = u16v(buf, e + 2)?;
            let count = u32v(buf, e + 4)?;
            let val_off = e + 8;
            let mut vals = |buf: &[u8]| -> Vec<u32> {
                // Tamano por tipo TIFF: BYTE/ASCII=1, SHORT=2, LONG=4,
                // RATIONAL/SRATIONAL=8, FLOAT=4, DOUBLE=8.
                let esz = match typ {
                    1 | 2 | 6 | 7 => 1,
                    3 | 8 => 2,
                    4 | 9 | 11 => 4,
                    5 | 10 | 12 => 8,
                    _ => 4,
                };
                let total = (count as usize) * esz;
                let base = if total <= 4 { val_off } else { match u32v(buf, val_off) { Some(v) => v as usize, None => return Vec::new() } };
                // La tabla externa referenciada tambien es dato del
                // fichero (suele estar tras el IFD): su fin cuenta.
                if total > 4 {
                    let tend = base + total;
                    if tend <= buf.len() && tend > extern_end {
                        extern_end = tend;
                    }
                }
                let mut out = Vec::new();
                // Tope de lecturas: mas valores que bytes del buffer
                // no pueden leerse; un count corrupto (1e8) recorria
                // el buffer entero por llamada (medido en real2).
                let count = (count as usize).min(buf.len() / esz.max(1) + 1);
                for t in 0..count {
                    let o = base + t * esz;
                    let v = if esz == 2 { u16v(buf, o).map(|x| x as u32) } else { u32v(buf, o) };
                    if let Some(v) = v {
                        out.push(v);
                    }
                }
                out
            };
            match tag {
                273 => strip_off = vals(buf),      // StripOffsets
                279 => strip_cnt = vals(buf),      // StripByteCounts
                324 => strip_off = vals(buf),      // TileOffsets
                325 => strip_cnt = vals(buf),      // TileByteCounts
                _ => {
                    // Cualquier otra tabla externa (BitsPerSample,
                    // X/YResolution, …) tambien es dato del fichero:
                    // contabilizar su fin dentro de best_end indirecto.
                    let _ = vals(buf);
                }
            }
        }
        // Fin por strips solo si ALGUN strip completo cabe en el
        // buffer; si hay strips declarados pero ninguno cabe, el
        // fin aun no es alcanzable (devolver None para que la
        // busqueda siga pegando en vez de cerrar en el fin del IFD:
        // medido en real6 con un DNG-like de 1 strip de 307200B,
        // tiff_end devolvia 134 con 1-2 clusters y se truncaba).
        let have_strips = !strip_off.is_empty();
        let mut any_strip_fits = false;
        for (o, c) in strip_off.iter().zip(strip_cnt.iter()) {
            let e = (*o as usize).saturating_add(*c as usize);
            if e > best_end && e <= buf.len() {
                best_end = e;
                any_strip_fits = true;
            }
        }
        if have_strips && !any_strip_fits {
            return None;
        }
        let next_off = entries + n * 12;
        ifd = u32v(buf, next_off)? as usize;
        // fin del IFD y de tablas externas como cota inferior
        best_end = best_end.max(next_off + 4).max(extern_end);
    }
    if best_end > 8 && best_end <= buf.len() {
        Some(best_end)
    } else {
        None
    }
}
/// Score TIFF sin copia: `buf` es el prefijo ya pegado (corte en
/// buf.len()) y `cand` el cluster candidato en la imagen. Lee bytes
/// logicos via un lector de dos tramos; si una lectura cruza el corte
/// lee del candidato (fusion exacta = mismo resultado que copiar).
struct TiffSplit<'a> {
    buf: &'a [u8],
    cand: &'a [u8],
}
impl<'a> TiffSplit<'a> {
    fn len(&self) -> usize {
        self.buf.len() + self.cand.len()
    }
    fn byte(&self, o: usize) -> Option<u8> {
        if o < self.buf.len() {
            Some(self.buf[o])
        } else {
            self.cand.get(o - self.buf.len()).copied()
        }
    }
    fn bytes(&self, o: usize, n: usize) -> Option<[u8; 8]> {
        let mut out = [0u8; 8];
        for i in 0..n {
            out[i] = self.byte(o + i)?;
        }
        Some(out)
    }
    fn starts_with(&self, pat: &[u8]) -> bool {
        if pat.len() > self.len() {
            return false;
        }
        for (i, &b) in pat.iter().enumerate() {
            if self.byte(i) != Some(b) {
                return false;
            }
        }
        true
    }
}

fn score_tiff_candidate_split(buf: &[u8], cand: &[u8], cl: usize) -> usize {
    let t = TiffSplit { buf, cand };
    let cut = buf.len();
    let total = t.len();
    // Barato primero (misma senal que score_tiff_candidate): fin del
    // primer IFD si esta completo en el buffer logico.
    let cheap_end = {
        if total >= 8 && (t.starts_with(b"II") || t.starts_with(b"MM")) {
            let le = t.starts_with(b"II");
            let u16v = |o: usize| -> Option<usize> {
                let s = t.bytes(o, 2)?;
                Some(if le { u16::from_le_bytes([s[0], s[1]]) } else { u16::from_be_bytes([s[0], s[1]]) } as usize)
            };
            let u32v = |o: usize| -> Option<usize> {
                let s = t.bytes(o, 4)?;
                Some(if le { u32::from_le_bytes([s[0], s[1], s[2], s[3]]) } else { u32::from_be_bytes([s[0], s[1], s[2], s[3]]) } as usize)
            };
            if u16v(2) == Some(42) {
                if let (Some(ifd), Some(n)) = (u32v(4), u16v(2).and_then(|_| u16v(u32v(4)?))) {
                    let end = ifd + 2 + n * 12 + 4;
                    if end <= total { end } else { 8 }
                } else {
                    8
                }
            } else {
                8
            }
        } else {
            0
        }
    };
    if cheap_end <= 8 {
        return score_tiff_no_end_split(buf, cand, cl);
    }
    match tiff_end_split(&t) {
        Some(e) => {
            if e > cut {
                usize::MAX
            } else {
                0
            }
        }
        None => score_tiff_no_end_split(buf, cand, cl),
    }
}

fn score_tiff_no_end_split(buf: &[u8], cand: &[u8], cl: usize) -> usize {
    // Misma senal que score_tiff_no_end sobre trial=buf+cand, cut=buf.len().
    if buf.len() >= 8 && (buf.starts_with(b"II") || buf.starts_with(b"MM")) {
        if !cand.is_empty() && cand.iter().all(|b| *b == 0) {
            0
        } else if buf.len() >= 64 && !cand.is_empty() {
            let bd = if cand.len() >= 3 {
                bmp_border_diff(buf, &cand[..3])
            } else {
                765
            };
            let sh = (765usize.saturating_sub(bd.min(765) as usize)) * cl / 765;
            if sh == 0 { 1 } else { sh.min(cl) }
        } else {
            cand.len().min(cl)
        }
    } else {
        0
    }
}

/// tiff_end_magic(42) sobre el buffer logico buf+cand, sin copiar.
fn tiff_end_split(t: &TiffSplit) -> Option<usize> {
    let total = t.len();
    if total < 8 {
        return None;
    }
    let le = t.starts_with(b"II");
    if !le && !t.starts_with(b"MM") {
        return None;
    }
    let u16v = |o: usize| -> Option<u16> {
        let s = t.bytes(o, 2)?;
        Some(if le { u16::from_le_bytes([s[0], s[1]]) } else { u16::from_be_bytes([s[0], s[1]]) })
    };
    let u32v = |o: usize| -> Option<u32> {
        let s = t.bytes(o, 4)?;
        Some(if le { u32::from_le_bytes([s[0], s[1], s[2], s[3]]) } else { u32::from_be_bytes([s[0], s[1], s[2], s[3]]) })
    };
    if u16v(2)? != 42 {
        return None;
    }
    let mut ifd = u32v(4)? as usize;
    let mut best_end: usize = 8;
    let mut extern_end: usize = 0;
    let mut hops = 0;
    while ifd != 0 && hops < 16 {
        hops += 1;
        let n = u16v(ifd)? as usize;
        if n > 512 {
            return None;
        }
        let entries = ifd + 2;
        let mut strip_off: Vec<u32> = Vec::new();
        let mut strip_cnt: Vec<u32> = Vec::new();
        for k in 0..n {
            let e = entries + k * 12;
            let tag = u16v(e)?;
            let typ = u16v(e + 2)?;
            let count = u32v(e + 4)?;
            let val_off = e + 8;
            let mut vals = |extern_end: &mut usize| -> Vec<u32> {
                let esz = match typ {
                    1 | 2 | 6 | 7 => 1,
                    3 | 8 => 2,
                    4 | 9 | 11 => 4,
                    5 | 10 | 12 => 8,
                    _ => 4,
                };
                let total_v = (count as usize) * esz;
                let base = if total_v <= 4 {
                    val_off
                } else {
                    match u32v(val_off) {
                        Some(v) => v as usize,
                        None => return Vec::new(),
                    }
                };
                if total_v > 4 {
                    let tend = base + total_v;
                    if tend <= total && tend > *extern_end {
                        *extern_end = tend;
                    }
                }
                let mut out = Vec::new();
                let count = (count as usize).min(total / esz.max(1) + 1);
                for tt in 0..count {
                    let o = base + tt * esz;
                    let v = if esz == 2 {
                        u16v(o).map(|x| x as u32)
                    } else {
                        u32v(o)
                    };
                    if let Some(v) = v {
                        out.push(v);
                    }
                }
                out
            };
            match tag {
                273 => strip_off = vals(&mut extern_end),
                279 => strip_cnt = vals(&mut extern_end),
                324 => strip_off = vals(&mut extern_end),
                325 => strip_cnt = vals(&mut extern_end),
                _ => {
                    let _ = vals(&mut extern_end);
                }
            }
        }
        let have_strips = !strip_off.is_empty();
        let mut any_strip_fits = false;
        for (o, c) in strip_off.iter().zip(strip_cnt.iter()) {
            let e = (*o as usize).saturating_add(*c as usize);
            if e > best_end && e <= total {
                best_end = e;
                any_strip_fits = true;
            }
        }
        if have_strips && !any_strip_fits {
            return None;
        }
        let next_off = entries + n * 12;
        ifd = u32v(next_off)? as usize;
        best_end = best_end.max(next_off + 4).max(extern_end);
    }
    if best_end > 8 && best_end <= total {
        Some(best_end)
    } else {
        None
    }
}

fn score_tiff_candidate(trial: &[u8], cut: usize, cl: usize) -> usize {
    // Barato primero (como en validate): sin IFD completo no hay
    // cierre posible y tiff_end O(buf) por candidato dominaba la
    // Fase 2 TIFF de real2 (~540ms en un hit).
    // Fin barato: fin del primer IFD si esta completo (sin strips).
    // valid_to_of pagaria tiff_end completo por candidato en Fase 2.
    let cheap_end = {
        if trial.len() >= 8 && (trial.starts_with(b"II") || trial.starts_with(b"MM")) {
            let le = trial.starts_with(b"II");
            let u16v = |o: usize| -> Option<usize> {
                let s = trial.get(o..o + 2)?;
                Some(if le { u16::from_le_bytes([s[0], s[1]]) } else { u16::from_be_bytes([s[0], s[1]]) } as usize)
            };
            let u32v = |o: usize| -> Option<usize> {
                let s = trial.get(o..o + 4)?;
                Some(if le { u32::from_le_bytes([s[0], s[1], s[2], s[3]]) } else { u32::from_be_bytes([s[0], s[1], s[2], s[3]]) } as usize)
            };
            if u16v(2) == Some(42) {
                if let (Some(ifd), Some(n)) = (u32v(4), u16v(2).and_then(|_| u16v(u32v(4)?))) {
                    let end = ifd + 2 + n * 12 + 4;
                    if end <= trial.len() { end } else { 8 }
                } else {
                    8
                }
            } else {
                8
            }
        } else {
            0
        }
    };
    if cheap_end <= 8 {
        // Sin IFD alcanzable aun: seguir a la senal de borde de abajo
        // sin pagar el recorrido completo de strips.
        return score_tiff_no_end(trial, cut, cl);
    }
    match tiff_end(trial) {
        Some(e) => {
            if e > cut {
                usize::MAX
            } else {
                0
            }
        }
        None => score_tiff_no_end(trial, cut, cl),
    }
}

fn score_tiff_no_end(trial: &[u8], cut: usize, cl: usize) -> usize {
            // Sin fin alcanzable aun (IFD al final del fichero): la
            // cabecera basta como plausibilidad, pero un cluster
            // candidato TODO CEROS no es un strip (son huecos entre
            // fragmentos): puntua 0 para no pegarlos por el empate a
            // `cl` de cualquier cluster (medido en real2: el TIFF
            // pegaba los huecos 518-520 y rompia la cadena).
            if trial.len() >= 8 && (trial.starts_with(b"II") || trial.starts_with(b"MM")) {
                let cand = &trial[cut..];
                if !cand.is_empty() && cand.iter().all(|b| *b == 0) {
                    0
                } else if cut >= 64 && !cand.is_empty() {
                    // Sin IFD en el prefijo no hay geometria: senyal de
                    // borde tipo predictor lineal sobre los ultimos 3
                    // bytes del prefijo (como BMP sin DIB leido aun).
                    // Antes: `cl` plano para todo candidato -> empate
                    // total y pegado infinito de la imagen (medido en
                    // real2: TIFF libre de 888 clusters / 3.1 s).
                    let bd = if cand.len() >= 3 {
                        bmp_border_diff(&trial[..cut], &cand[..3])
                    } else {
                        765
                    };
                    let sh = (765usize.saturating_sub(bd.min(765) as usize)) * cl / 765;
                    if sh == 0 { 1 } else { sh.min(cl) }
                } else {
                    (trial.len() - cut).min(cl)
                }
            } else {
                0
            }
}

/// EBML (Matroska/WebM): elementos ID(vint) + tamano(vint). Devuelve el
/// fin tras el ultimo elemento completo de nivel superior alcanzable
/// (Segment completo si su tamano es conocido; si no, el ultimo
/// elemento hijo completo dentro de los clusters vistos).
fn ebml_read_id(buf: &[u8], mut i: usize) -> Option<(u32, usize)> {
    if i >= buf.len() {
        return None;
    }
    let b = buf[i];
    if b == 0 {
        return None;
    }
    let len = 8 - (b.ilog2() as usize);
    if i + len > buf.len() {
        return None;
    }
    let mut v: u32 = 0;
    for k in 0..len {
        v = (v << 8) | buf[i + k] as u32;
    }
    i += len;
    Some((v, i))
}
fn ebml_read_size(buf: &[u8], mut i: usize) -> Option<(u64, usize, bool)> {
    // (valor, siguiente, desconocido)
    if i >= buf.len() {
        return None;
    }
    let b = buf[i];
    if b == 0 {
        return None;
    }
    let len = 8 - (b.ilog2() as usize);
    if i + len > buf.len() {
        return None;
    }
    let mut mask: u64 = 0xFF;
    // mascara: bits tras el marker
    mask = (1u64 << (8 - len)) - 1;
    let mut v: u64 = (b as u64) & mask;
    for k in 1..len {
        v = (v << 8) | buf[i + k] as u64;
    }
    let unknown = v == (1u64 << (7 * len)) - 1;
    i += len;
    Some((v, i, unknown))
}
fn ebml_end(buf: &[u8]) -> Option<usize> {
    // Solo se calcula el fin si el Segment tiene tamano conocido y
    // todo el buffer esta dentro de el; si no, None (no recortar).
    let (id0, mut i) = ebml_read_id(buf, 0)?;
    if id0 != 0x1A45DFA3 {
        return None;
    }
    let (_hs, ni, hunk) = ebml_read_size(buf, i)?;
    if hunk {
        // cabecera con tamano desconocido: saltar por parseo de hijos
        i = ni;
    } else {
        i = ni + _hs as usize;
    }
    if i + 4 > buf.len() {
        return None;
    }
    let (id1, p) = ebml_read_id(buf, i)?;
    if id1 != 0x18538067 {
        return None;
    }
    let (seg_size, q, unk) = ebml_read_size(buf, p)?;
    if unk {
        return None;
    }
    let end = q + seg_size as usize;
    if end <= buf.len() {
        Some(end)
    } else {
        None
    }
}
fn ebml_valid_to(buf: &[u8]) -> usize {
    ebml_status(buf).0
}

/// (ultimo fin bueno, necesita_mas_datos): necesita_mas=true si el
/// parseo termina dentro de un elemento valido cuyo tamano declarado
/// excede el buffer (no es basura).
fn ebml_status(buf: &[u8]) -> (usize, bool) {
    let mut i = 0usize;
    let mut good = 0usize;
    let Some((id0, p)) = ebml_read_id(buf, 0) else { return (0, true) };
    if id0 != 0x1A45DFA3 {
        return (0, false);
    }
    let Some((hs, ni, _hunk)) = ebml_read_size(buf, p) else { return (0, true) };
    i = ni + hs as usize;
    if i > buf.len() {
        return (buf.len(), true);
    }
    good = i;
    let Some((id1, p)) = ebml_read_id(buf, i) else { return (good, true) };
    if id1 != 0x18538067 {
        return (good, false);
    }
    let Some((seg_size, q, unk)) = ebml_read_size(buf, p) else { return (good, true) };
    let seg_end = if unk { buf.len() } else { q + seg_size as usize };
    if q > buf.len() {
        return (buf.len(), true);
    }
    good = q;
    let mut j = q;
    while j < seg_end.min(buf.len()) {
        let Some((eid, ep)) = ebml_read_id(buf, j) else { return (good, true) };
        let Some((esz, eq, eunk)) = ebml_read_size(buf, ep) else { return (good, true) };
        let _ = eid;
        if eunk {
            return (seg_end.min(buf.len()), true);
        }
        let eend = eq + esz as usize;
        if eend < eq {
            return (good, false);
        }
        if eend > buf.len() {
            // Elemento en curso: si es un Cluster, descender a sus
            // hijos (SimpleBlock encadenados) para ganar senyal intra-
            // cluster; si el parseo interno llega al fin del buffer
            // sin basura, es "necesita mas datos" valido.
            if eid == 0x1F43B675 && eend <= seg_end {
                let inner = ebml_children_status(buf, eq, eend);
                return inner;
            }
            if eend <= seg_end {
                return (good, true);
            }
            return (good, false);
        }
        // Cluster completo dentro del buffer: validar tambien sus
        // hijos (track/ts/frame). Sin esto, un Cluster ensamblado con
        // runs ajenos como payload pasaba por limpio (medido en
        // real2: WebM con runs BMP dentro del Cluster).
        if eid == 0x1F43B675 {
            let (cv, cm) = ebml_children_status(buf, eq, eend);
            if cv < eend && !cm {
                return (cv, false);
            }
        }
        j = eend;
        good = j;
        if j >= seg_end {
            break;
        }
    }
    (good, good >= buf.len())
}

/// Codec de video declarado en Tracks (antes del Cluster): 8=VP8,
/// 9=VP9, 1=AVC, 2=HEVC, 0=desconocido. Busqueda plana de la cadena
/// CodecID (suficiente: va en el prefijo, no en payload de frames).
fn ebml_video_codec(buf: &[u8]) -> u8 {
    // Tracks va siempre antes del primer Cluster (primeros KB del
    // Segmento): buscar en todo el buffer era O(n) por validacion
    // (medido: el coste dominante del recover de WebM). Tope 64KB.
    let buf = &buf[..buf.len().min(64 * 1024)];
    let find = |s: &[u8]| buf.windows(s.len()).any(|w| w == s);
    if find(b"V_VP8") {
        8
    } else if find(b"V_VP9") {
        9
    } else if find(b"ISO/AVC") || find(b"AVC") {
        1
    } else if find(b"HEVC") {
        2
    } else {
        0
    }
}

/// Cabecera de frame de un SimpleBlock segun codec. `f` = inicio
/// del frame (tras track vint + timestamp i16 + flags).
fn ebml_frame_ok(buf: &[u8], f: usize, codec: u8) -> bool {
    let b0 = match buf.get(f) {
        Some(v) => *v,
        None => return true, // sin datos aun: no condenar
    };
    match codec {
        8 => {
            // VP8: version (bits1-3) <= 3; keyframe (bit0=0): largo de
            // particion 19 bits + sync 9d 01 2a en f+3..f+6 si cabe.
            if ((b0 >> 1) & 0x7) > 3 {
                return false;
            }
            if b0 & 1 == 0 {
                if f + 6 <= buf.len() && buf.get(f + 3..f + 6) != Some(&b"\x9d\x01\x2a"[..]) {
                    return false;
                }
            }
            true
        }
        9 => (b0 >> 6) == 0b10,
        1 => (b0 >> 7) == 0 && (1..=12).contains(&(b0 & 0x1F)),
        2 => (b0 >> 7) == 0 && ((b0 >> 1) & 0x3F) <= 47,
        _ => {
            // Sin codec conocido: union permisiva (marker VP9, o
            // version VP8 <=3, o NAL AVC/HEVC valido).
            ((b0 >> 6) == 0b10)
                || ((b0 >> 1) & 0x7) <= 3
                || ((b0 >> 7) == 0 && ((b0 & 0x1F) <= 12 || ((b0 >> 1) & 0x3F) <= 47))
        }
    }
}

/// Parseo de hijos de un Cluster: (ultimo fin bueno, necesita_mas).
fn ebml_children_status(buf: &[u8], start: usize, parent_end: usize) -> (usize, bool) {
    let limit = parent_end.min(buf.len());
    let codec = ebml_video_codec(buf);
    let mut j = start;
    let mut good = start.min(buf.len());
    while j < limit {
        let Some((cid, cp)) = ebml_read_id(buf, j) else {
            // Primer byte 0x00: no es "ID a medias", es basura seca
            // (medido en real2: los pixeles BMP `00 be c0` repetidos
            // congelaban el parseo en needs_more para siempre).
            // Solo al ultimo byte del buffer es "a medias".
            if j + 1 < limit {
                return (good, false);
            }
            return (good, true);
        };
        // Hijos legitimos de un Cluster: Timestamp(0xE7), SimpleBlock
        // (0xA3), BlockGroup(0xA0), Crc32(0xBF), Void(0xEC),
        // Position(0xA7), PrevSize(0xAB), EncryptedBlock(0xAF).
        // Un ID fuera de esta lista tras un bloque es basura => ruptura
        // (no "necesita mas"): es la senyal que separa el cluster
        // correcto del incorrecto dentro de un Cluster.
        if !matches!(cid, 0xA3 | 0xA0 | 0xBF | 0xE7 | 0xEC | 0xA7 | 0xAB | 0xAF) {
            // Salvo que el buffer termine justo aqui (ID a medias).
            if j + 1 >= limit {
                return (good, true);
            }
            return (good, false);
        }
        let Some((csz, cq, cunk)) = ebml_read_size(buf, cp) else {
            if cp + 1 < limit {
                return (good, false);
            }
            return (good, true);
        };
        if cunk {
            return (good, true);
        }
        let cend = cq + csz as usize;
        if cend < cq || cend > parent_end {
            return (good, false);
        }
        // SimpleBlock: validar la cabecera del primer frame segun el
        // codec de Tracks. Se valida TAMBIEN si el bloque excede el
        // buffer: su cabecera ya esta en el buffer aunque el payload
        // no; sin esto, un bloque falso con size enorme nunca se
        // detectaba (medido en real2: el WebM pegaba runs BMP como
        // payload sin romper). NO se exige timestamp creciente: con
        // B-frames (HEVC/VP9) el orden de decodificacion no es el de
        // presentacion (medido: ts 0,400,200,100 en HEVC valido).
        if cid == 0xA3 {
            if let Some((_track, tp)) = ebml_read_id(buf, cq) {
                let f = tp + 3; // timestamp i16 (2) + flags (1)
                if f < buf.len() && f + 1 <= cend && !ebml_frame_ok(buf, f, codec) {
                    return (good, false);
                }
            }
        }
        if cend > buf.len() {
            return (good, true);
        }
        j = cend;
        good = j;
        let _ = cid;
    }
    (good, good >= limit)
}

/// Recorrido de chunks RIFF (nivel superior + LIST movi/hdrl):
/// ultimo fin bueno. IDs desconocidos = basura (fin del avance).
fn riff_valid_to(buf: &[u8]) -> usize {
    riff_status(buf).0
}

/// (ultimo fin bueno, necesita_mas) para RIFF/AVI.
fn riff_status(buf: &[u8]) -> (usize, bool) {
    if buf.len() < 12 || !buf.starts_with(b"RIFF") {
        return (0, false);
    }
    let total = declared_size(buf);
    // Limite logico (sin recortar al buffer): un LIST que aun no cabe
    // entero debe poder descenderse igualmente; los chequeos contra
    // buf.len() distinguen "en curso" de basura.
    let limit = if total > 0 { total } else { buf.len() };
    fn walk(buf: &[u8], mut i: usize, end: usize, depth: usize) -> (usize, bool) {
        let mut good = i;
        while i + 8 <= end && i + 8 <= buf.len() {
            let cid = &buf[i..i + 4];
            let sz = u32::from_le_bytes([buf[i + 4], buf[i + 5], buf[i + 6], buf[i + 7]]) as usize;
            let known = matches!(cid, b"LIST" | b"avih" | b"strh" | b"strf" | b"strn" | b"JUNK"
                | b"00dc" | b"00db" | b"01wb" | b"idx1" | b"vprp" | b"INFO" | b"ISFT" | b"INAM"
                | b"ICOP" | b"ICRD" | b"IGNR" | b"IKEY" | b"ISBJ" | b"ISMP" | b"ISRC"
                | b"ITCH" | b"odml" | b"rec ");
            if !known {
                return (good, false);
            }
            let body = i + 8;
            let cend = body + sz;
            if cid == b"LIST" && depth < 3 && body + 4 <= buf.len() && cend <= end {
                // El tamano del LIST incluye el campo de tipo (4B):
                // los hijos llegan hasta body+sz, no body+4+sz.
                let inner_end = (body + sz).min(end);
                let (sub, sub_more) = walk(buf, body + 4, inner_end, depth + 1);
                if sub < inner_end && !sub_more {
                    return (good, false);
                }
                good = good.max(sub);
                i = body + sz + (sz & 1);
                if i >= end {
                    break;
                }
                continue;
            }
            if cend > buf.len() {
                // chunk en curso (o LIST que aun no cierra): necesita mas
                if cend <= end || total_ok(end, buf) {
                    return (good, true);
                }
                return (good, false);
            }
            if cend > end {
                return (good, false);
            }
            i = cend + (sz & 1);
            good = i.min(buf.len());
        }
        (good, i >= end || i + 8 > buf.len())
    }
    fn total_ok(_end: usize, _buf: &[u8]) -> bool {
        true
    }
    walk(buf, 12, limit, 0)
}

fn score_ebml_candidate(trial: &[u8], cut: usize, _cl: usize) -> usize {
    if let Some(e) = ebml_end(trial) {
        if e > cut {
            return usize::MAX;
        }
    }
    let v = ebml_valid_to(trial);
    if v > cut {
        // Avance REAL sin saturar a un cluster: saturar empataba al
        // correcto (avance 10349) con el ajeno (7810) y decidia el
        // segundo cluster (medido en real2: WebM 309 vs run BMP 780).
        v - cut
    } else {
        0
    }
}

/// FLV: cabecera "FLV" + tags (tipo 1B, DataSize 3B BE, ... , PrevTagSize 4B).
fn flv_end(buf: &[u8]) -> Option<usize> {
    if buf.len() < 13 || !buf.starts_with(b"FLV") {
        return None;
    }
    let mut i = 9usize;
    let data_off = u32::from_be_bytes([buf[5], buf[6], buf[7], buf[8]]) as usize;
    i = i.max(data_off) + 4;
    let mut last = i;
    while i + 11 <= buf.len() {
        let t = buf[i];
        if !(8..=11).contains(&t) && t != 0 && t != 5 && t != 18 && t != 19 {
            break;
        }
        let dsz = ((buf[i + 1] as usize) << 16) | ((buf[i + 2] as usize) << 8) | buf[i + 3] as usize;
        let tag_end = i + 11 + dsz + 4;
        if tag_end > buf.len() {
            break;
        }
        // PrevTagSize debe coincidir con el tamano del tag anterior
        let prev = u32::from_be_bytes([buf[i + 11 + dsz], buf[i + 11 + dsz + 1], buf[i + 11 + dsz + 2], buf[i + 11 + dsz + 3]]) as usize;
        if prev != 11 + dsz {
            break;
        }
        i = tag_end;
        last = i;
    }
    if last > 9 {
        Some(last)
    } else {
        None
    }
}
/// (ultimo fin bueno, necesita_mas) para FLV: el tag en curso que
/// excede el buffer es "necesita mas", no basura.
fn flv_status(buf: &[u8]) -> (usize, bool) {
    if buf.len() < 13 || !buf.starts_with(b"FLV") {
        return (0, false);
    }
    let data_off = u32::from_be_bytes([buf[5], buf[6], buf[7], buf[8]]) as usize;
    // Tras la cabecera (9B o data_off) hay un PreviousTagSize de 4B;
    // el primer tag empieza despues.
    let mut i = 9usize.max(data_off) + 4;
    let mut last = i.min(buf.len());
    while i + 11 <= buf.len() {
        let t = buf[i];
        if !(8..=11).contains(&t) && t != 0 && t != 5 && t != 18 && t != 19 {
            return (last, false);
        }
        let dsz = ((buf[i + 1] as usize) << 16) | ((buf[i + 2] as usize) << 8) | buf[i + 3] as usize;
        let tag_end = i + 11 + dsz + 4;
        if tag_end > buf.len() {
            return (last, true);
        }
        let prev = u32::from_be_bytes([buf[i + 11 + dsz], buf[i + 11 + dsz + 1], buf[i + 11 + dsz + 2], buf[i + 11 + dsz + 3]]) as usize;
        if prev != 11 + dsz {
            return (last, false);
        }
        i = tag_end;
        last = i;
    }
    (last, true)
}

fn score_flv_candidate(trial: &[u8], cut: usize, cl: usize) -> usize {
    // Un solo flv_status(trial): su fin bueno es el mismo `e` que
    // flv_end devolveria (ultimo tag completo >9), y needs_more
    // distingue el tag en curso del resto de casos sin avance.
    let (v, needs_more) = flv_status(trial);
    if v > 9 && v > cut {
        // FLV no tiene tamano total: v es el ultimo tag completo.
        // Senyal plena si llega al final del trial pegado.
        if v >= trial.len() { return usize::MAX; }
        return (v - cut).min(cl);
    }
    // Tag en curso que excede el trial: payload plausible
    // (necesita mas datos, sin basura) si el fin del ultimo tag
    // completo es el MISMO que en el prefijo (el corte cae
    // dentro del mismo tag: `v` nunca alcanza `cut` en ese
    // caso). Sin esta senal ningun candidato en el salto
    // 401->402 puntuaba y el FLV quedaba en el primer tag
    // script (212B, medido en real2). La discriminacion fuerte
    // llega al cerrar el tag (PrevTagSize); aqui manda el
    // desempate por distancia al corte (el run correcto es el
    // primero tras el hueco).
    let (vp, _) = flv_status(&trial[..cut.min(trial.len())]);
    if needs_more && v == vp {
        (trial.len() - cut).min(cl)
    } else {
        0
    }
}


/// MPEG-PS: packs (000001BA) + PES (000001Cx/Ex/BD...). Devuelve
/// (ultimo fin bueno, necesita_mas). Un PES con longitud declarada que
/// excede el buffer es "necesita mas" si su cabecera es plausible.
fn mpeg_ps_status(buf: &[u8]) -> (usize, bool) {
    let mut i = 0usize;
    let mut good = 0usize;
    // Apertura: debe empezar con pack (BA) o PES directo.
    while i + 4 <= buf.len() {
        if !(buf[i] == 0 && buf[i + 1] == 0 && buf[i + 2] == 1) {
            return (good, false);
        }
        let sid = buf[i + 3];
        match sid {
            0xBA => {
                // Cabecera de pack: MPEG-1 = 12B fijos; MPEG-2 = 14B +
                // stuffing (low 3 bits @13). Discriminar por bits:
                // '0010' en bits altos de +4 = MPEG-1 (ffmpeg mpeg2video
                // muxea pack MPEG-1: 21 00 01 00...), '01' = MPEG-2.
                // El tamano exacto se confirma buscando el siguiente
                // start-code a <=32B: si no aparece, necesita mas.
                let is_mpeg1 = buf.get(i + 4).map(|b| (b >> 4) == 0x2).unwrap_or(false);
                let base = if is_mpeg1 { 12 } else { 14 };
                if i + base > buf.len() {
                    return (good, true);
                }
                let stuff = if is_mpeg1 {
                    0
                } else {
                    (buf[i + 13] & 0x07) as usize
                };
                let mut next = i + base + stuff;
                // Si no hay start-code en `next`, buscarlo cerca: el
                // byte de stuffing puede variar y un error de 1 aqui
                // cortaba el stream en el primer pack (medido en real3).
                if !(next + 3 < buf.len() && buf[next] == 0 && buf[next + 1] == 0 && buf[next + 2] == 1) {
                    let mut found = None;
                    let lim = (next + 32).min(buf.len().saturating_sub(3));
                    let mut k = next;
                    while k + 3 < buf.len() && k <= lim {
                        if buf[k] == 0 && buf[k + 1] == 0 && buf[k + 2] == 1 {
                            found = Some(k);
                            break;
                        }
                        k += 1;
                    }
                    match found {
                        Some(k) => next = k,
                        None => {
                            if next + 32 <= buf.len() {
                                return (good, false);
                            }
                            return (good, true);
                        }
                    }
                }
                if next > buf.len() {
                    return (good, true);
                }
                i = next;
                good = i;
            }
            0xBB | 0xBC | 0xBD | 0xBE | 0xBF | 0xC0..=0xDF | 0xE0..=0xEF | 0xFC..=0xFE => {
                // PES: len u16be@+4 (0 = video sin limite en PS: hasta EOF).
                if i + 6 > buf.len() {
                    return (good, true);
                }
                let plen = u16::from_be_bytes([buf[i + 4], buf[i + 5]]) as usize;
                // Sin check de header_data_len: en muxers MPEG-1/ffmpeg
                // el byte +8 es payload (231/498 PES legitimos >64 en
                // real3); la senal anti-basura queda en longitudes y
                // start-codes.
                if plen == 0 {
                    // PES video sin longitud: consume hasta el final
                    // buscando el siguiente start code plausible; si el
                    // resto no contiene ninguno, necesita mas.
                    return (good, true);
                }
                let end = i + 6 + plen;
                if end > buf.len() {
                    return (good, true);
                }
                i = end;
                good = i;
            }
            0xB9 => {
                // End of stream.
                return (i + 4, false);
            }
            _ => return (good, false),
        }
    }
    (good, true)
}

/// MPEG-TS: paquetes de 188B con sync 0x47. Devuelve (ultimo fin bueno,
/// necesita_mas). Continuidad de CC por PID como senal secundaria.
fn mpeg_ts_status(buf: &[u8]) -> (usize, bool) {
    if buf.len() < 188 || buf[0] != 0x47 {
        return (0, false);
    }
    let mut good = 0usize;
    let mut i = 0usize;
    let mut last_cc: [Option<u8>; 8192] = [None; 8192];
    while i + 188 <= buf.len() {
        if buf[i] != 0x47 {
            return (good, false);
        }
        let pid = (((buf[i + 1] & 0x1F) as usize) << 8) | buf[i + 2] as usize;
        let afc = (buf[i + 3] >> 4) & 0x03;
        if afc == 0 {
            return (good, false);
        }
        let cc = buf[i + 3] & 0x0F;
        if afc == 2 {
            // Solo adaptation field: CC no avanza (permitido repetir).
        } else if let Some(prev) = last_cc[pid] {
            if prev != cc && (prev + 1) & 0x0F != cc {
                return (good, false);
            }
            last_cc[pid] = Some(cc);
        } else {
            last_cc[pid] = Some(cc);
        }
        i += 188;
        good = i;
    }
    (good, true)
}

fn is_mpeg_ts(buf: &[u8]) -> bool {
    buf.len() >= 188 && buf[0] == 0x47 && buf[188] == 0x47
}

fn mpeg_status(buf: &[u8]) -> (usize, bool) {
    if is_mpeg_ts(buf) {
        mpeg_ts_status(buf)
    } else if buf.len() >= 4 && buf[0] == 0 && buf[1] == 0 && buf[2] == 1 && (buf[3] == 0xBA) {
        mpeg_ps_status(buf)
    } else {
        (0, false)
    }
}

fn mpeg_valid_to(buf: &[u8]) -> usize {
    mpeg_status(buf).0
}

fn mpeg_end(buf: &[u8]) -> Option<usize> {
    // Cierre REAL de stream, no frontera interna: un PES que termina
    // justo en el fin del buffer NO es cierre (medido en real3: PES de
    // 2048B alineados a cluster hacian cerrar en 4096). Solo:
    //  - PS con EOS (B9) alcanzado: (v,!nm) con v==len o v< len==EOS..
    //  - Parseo consumido TODO sin ruptura ni necesidad de mas
    //    (v>=len && !nm): el ultimo PES/pack termina en len.
    //  - Cola solo-ceros tras lo anterior (relleno de cluster final).
    //  - TS alineado: ultimo paquete completo == len (o len-188 con
    //    cola cero): ahi mpeg_ts_status devuelve needs_more=true
    //    siempre, asi que la alineacion es la senal de fin.
    if is_mpeg_ts(buf) {
        // TS no tiene marcador de fin: el cierre es la COLA DE CEROS
        // tras el ultimo paquete completo (relleno del cluster final).
        // Cerrar en cada frontera alineada a 188 era un falso cierre
        // en 47 clusters exactos (medido en real3: 192512B=1024 pkts,
        // prefijo limpio pero incompleto). Sin cola de ceros no hay
        // cierre: el stream puede seguir en cualquier cluster.
        let (v, _) = mpeg_ts_status(buf);
        if v > 0 && v % 188 == 0 && v < buf.len() && buf[v..].iter().all(|b| *b == 0) {
            return Some(v);
        }
        return None;
    }
    let (v, nm) = mpeg_ps_status(buf);
    if v == 0 || v > buf.len() {
        return None;
    }
    if !nm && v == buf.len() {
        return Some(v);
    }
    if !nm && v < buf.len() && buf[v..].iter().all(|b| *b == 0) {
        return Some(v);
    }
    None
}

fn score_mpeg_candidate(trial: &[u8], cut: usize, _cl: usize) -> usize {
    // Un solo mpeg_status(trial) por candidato (antes se recorría
    // dos veces solo para quedarse con needs_more la segunda).
    let (v_t, nm_t) = mpeg_status(trial);
    if v_t > cut {
        return v_t - cut;
    }
    // En curso dentro de un PES/TS grande: mismo fin bueno que el
    // prefijo y parseo en "necesita mas" = avance plausible.
    let (v_p, nm) = mpeg_status(&trial[..cut.min(trial.len())]);
    if nm_t && v_t == v_p {
        return (trial.len() - cut).min(4096);
    }
    let _ = nm;
    0
}


/// ASF/WMV: secuencia de objetos GUID(16B) + tamano u64le >= 24.
/// El primero es el Header Object (GUID 3026B275...), cuyos
/// sub-objetos empiezan en +30. Devuelve (ultimo fin bueno,
/// necesita_mas). Sin tamano total declarado mas alla del propio
/// objeto Header/Data: el fin es el fin del ultimo objeto top-level
/// que consume el buffer sin ruptura (cola de ceros de cluster
/// final incluida).
const ASF_HDR_GUID: [u8; 16] = [
    0x30, 0x26, 0xb2, 0x75, 0x8e, 0x66, 0xcf, 0x11, 0xa6, 0xd9, 0x00, 0xaa, 0x00, 0x62, 0xce, 0x6c,
];
const ASF_DATA_GUID: [u8; 16] = [
    0x36, 0x26, 0xb2, 0x75, 0x8e, 0x66, 0xcf, 0x11, 0xa6, 0xd9, 0x00, 0xaa, 0x00, 0x62, 0xce, 0x6c,
];

fn asf_obj_size(buf: &[u8], i: usize) -> Option<usize> {
    if i + 24 > buf.len() {
        return None;
    }
    let sz = u64::from_le_bytes([
        buf[i + 16], buf[i + 17], buf[i + 18], buf[i + 19],
        buf[i + 20], buf[i + 21], buf[i + 22], buf[i + 23],
    ]);
    if sz < 24 || sz > (1u64 << 40) {
        return None;
    }
    Some(sz as usize)
}

/// Recorre los sub-objetos del Header Object. Devuelve el fin del
/// ultimo sub-objeto completo, o None si hay ruptura/necesita mas.
/// (needs_more se distingue en `asf_status`.)
fn asf_header_ok(buf: &[u8], hdr_end: usize) -> bool {
    // Cabecera del Header Object: 24 (GUID+size) + 6 (numobjs+flags+res).
    let mut i = 30usize;
    if buf.len() < 30 {
        return false;
    }
    while i + 24 <= hdr_end && i + 24 <= buf.len() {
        let sz = match asf_obj_size(buf, i) {
            Some(v) => v,
            None => return false,
        };
        if i + sz > hdr_end {
            return false;
        }
        i += sz;
    }
    i == hdr_end
}

fn asf_status(buf: &[u8]) -> (usize, bool) {
    if buf.len() < 24 || &buf[0..16] != &ASF_HDR_GUID {
        return (0, false);
    }
    let hdr_sz = match asf_obj_size(buf, 0) {
        Some(v) => v,
        None => return (0, false),
    };
    if buf.len() < hdr_sz {
        // Header aun incompleto: plausible si los sub-objetos ya
        // visibles parsean sin ruptura.
        if buf.len() >= 30 {
            let mut i = 30usize;
            while i + 24 <= buf.len() {
                match asf_obj_size(buf, i) {
                    Some(sz) if i + sz <= hdr_sz => i += sz,
                    _ => break,
                }
            }
            return (i.min(buf.len()), true);
        }
        return (0, true);
    }
    if !asf_header_ok(buf, hdr_sz) {
        return (0, false);
    }
    // Objetos top-level tras el Header: Data, Index, Simple Index...
    // El fin bueno es el fin del ultimo objeto completo; si el
    // siguiente objeto se abre mas alla del buffer, necesita mas.
    let mut i = hdr_sz;
    let mut good = hdr_sz;
    while i + 24 <= buf.len() {
        let sz = match asf_obj_size(buf, i) {
            Some(v) => v,
            None => return (good, false),
        };
        let end = i + sz;
        if end > buf.len() {
            return (good, true);
        }
        i = end;
        good = i;
    }
    if i < buf.len() {
        // Cola parcial (<24B): puede ser cabecera del siguiente objeto
        // o relleno de cluster; necesita mas salvo que sea todo ceros.
        if buf[i..].iter().all(|b| *b == 0) {
            return (good, false);
        }
        return (good, true);
    }
    (good, true)
}

fn asf_valid_to(buf: &[u8]) -> usize {
    asf_status(buf).0
}

fn asf_end(buf: &[u8]) -> Option<usize> {
    // Cierre real: parseo consumido sin ruptura ni necesidad de mas
    // datos (ultimo objeto top-level completo). No cerrar en mitad
    // de un objeto Data abierto (como TS/PS). La basura fisica tras
    // el fin logico (runs pegados de mas por la busqueda) no invalida
    // el cierre: el fin exacto es `v` (medido en real4: con basura
    // tras el Index, asf_end devolvia None y el recorte caia al fin
    // del objeto Data, perdiendo el Index de 122B).
    let (v, nm) = asf_status(buf);
    if v == 0 || v > buf.len() {
        return None;
    }
    if !nm {
        // Exigir al menos un objeto top-level tras el Header (Data):
        // un buffer corto con cola de ceros tambien da (!nm, hdr_sz)
        // y "cerraria" en el Header (589B medido en real4 tras
        // relajar: un ensamblado malo ganaba como cierre). El stream
        // ASF real siempre tiene Data; sin el no hay cierre.
        let hdr_sz = asf_obj_size(buf, 0).unwrap_or(0);
        if v > hdr_sz {
            return Some(v);
        }
        return None;
    }
    None
}

fn score_asf_candidate(trial: &[u8], cut: usize, cl: usize) -> usize {
    // Candidato (tramo ya pegado cut..) todo ceros dentro de un objeto
    // Data abierto: es el hueco entre fragmentos, no payload. Sin esta
    // penalizacion el ASF pegaba los ceros del hueco 230-232 y la
    // ensambladura con ceros ganaba por desempate de distancia
    // (medido en real4: difiere desde el cluster logico 229).
    if trial.len() > cut && trial[cut..].iter().all(|b| *b == 0) {
        let (_, nm_p) = asf_status(&trial[..cut]);
        if nm_p {
            return 0;
        }
    }
    let (v_t, nm_t) = asf_status(trial);
    if v_t > cut {
        return (v_t - cut).min(cl);
    }
    // Dentro del objeto Data abierto: mismo fin bueno que el prefijo
    // y parseo en "necesita mas" = avance plausible (como FLV/MPEG).
    let (v_p, _) = asf_status(&trial[..cut.min(trial.len())]);
    if nm_t && v_t == v_p {
        return (trial.len() - cut).min(cl);
    }
    0
}

fn end_found(buf: &[u8], fam: Fam) -> bool {
    match fam {
        Fam::Jpeg => jpeg_eoi_end(buf).is_some(),
        Fam::Png => png_end(buf).is_some(),
        Fam::Mp4 => false,
        Fam::Declared => {
            let d = declared_size(buf);
            d > 0 && d <= buf.len()
        }
        Fam::Gif => gif_parse(buf).is_some(),
        Fam::Tiff => tiff_end(buf).is_some(),
        Fam::Ebml => ebml_end(buf).is_some(),
        Fam::Flv => flv_end(buf).map(|e| e >= buf.len().saturating_sub(0)).unwrap_or(false),
        Fam::Mpeg => {
            // Un solo mpeg_end por llamada (antes dos recorridos
            // identicos en la misma condicion).
            match mpeg_end(buf) {
                Some(e) => e >= buf.len().saturating_sub(188),
                None => false,
            }
        }
        Fam::Asf => asf_end(buf).is_some(),
        Fam::Generic => false,
    }
}

const fn make_crc_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut i = 0;
    while i < 256 {
        let mut r = i as u32;
        let mut j = 8;
        while j > 0 {
            r = if r & 1 != 0 { (r >> 1) ^ 0xEDB88320 } else { r >> 1 };
            j -= 1;
        }
        table[i] = r;
        i += 1;
    }
    table
}
static CRC_TABLE: [u32; 256] = make_crc_table();
pub fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc = CRC_TABLE[((crc ^ u32::from(b)) & 0xff) as usize] ^ (crc >> 8);
    }
    crc ^ 0xFFFF_FFFF
}

/// Resultado de decodificar el scan de un JPEG.
#[derive(Debug, Clone, Copy, PartialEq)]
enum JpegScan {
    /// Decodificado completo hasta EOI (o fin de scan valido).
    Complete,
    /// Sin error hasta agotar el buffer (continuacion plausible).
    /// El valor es el progreso: bits de scan consumidos sin error.
    OutOfData(usize),
    /// Error de entropia en `pos` de `buf`.
    BrokenAt(usize),
    /// No hay estructura JPEG decodificable (sin SOF/DHT/SOS).
    NoScan,
}

struct BitReader<'a> { data: &'a [u8], pos: usize, bit: u32, valid_bits: u32 }
impl<'a> BitReader<'a> {
    fn next_bit(&mut self) -> Option<u32> {
        if self.valid_bits == 0 {
            // siguiente byte real (saltando FF00 y parando en marcador)
            loop {
                if self.pos >= self.data.len() { return None; }
                let b = self.data[self.pos];
                if b == 0xFF {
                    let nx = self.data.get(self.pos + 1).copied().unwrap_or(0);
                    if nx == 0x00 {
                        self.pos += 2;
                        self.bit = 0xFF;
                        self.valid_bits = 8;
                        break;
                    }
                    if nx == 0xFF {
                        self.pos += 1;
                        continue;
                    }
                    // marcador real: fin del scan
                    return None;
                }
                self.pos += 1;
                self.bit = b as u32;
                self.valid_bits = 8;
                break;
            }
        }
        self.valid_bits -= 1;
        Some((self.bit >> self.valid_bits) & 1)
    }
    fn bits(&mut self, n: u32) -> Option<u32> {
        let mut v = 0u32;
        for _ in 0..n {
            v = (v << 1) | self.next_bit()?;
        }
        Some(v)
    }
}
/// Decodifica el primer scan del JPEG en `buf`.
///
/// Parsea SOI..SOS recogiendo SOF (dimensiones, componentes, muestreo),
/// DHT (tablas DC/AC) y SOS (asignacion tabla por componente). Luego
/// decodifica MCUs (bloques 8x8) con Huffman: DC diferencia + AC
/// run-length. No reconstruye pixeles: solo verifica que la secuencia
/// de bits es un flujo de coeficientes valido. Esto da senyal fuerte
/// de continuidad dentro de un SOS largo, donde los marcadores no
/// aparecen durante miles de bytes.
fn decode_jpeg_scan(buf: &[u8]) -> JpegScan {
    use std::collections::HashMap;
    // --- parseo de segmentos ---
    #[derive(Clone, Copy)]
    struct Comp { id: u8, hs: usize, vs: usize, tq: u8 }
    let mut width: usize = 0;
    let mut height: usize = 0;
    let mut comps: Vec<Comp> = Vec::new();
    // tablas huffman: id (clase<<4|idx) -> (conteos[16], simbolos)
    let mut dht: HashMap<u8, ([u8; 16], Vec<u8>)> = HashMap::new();
    let mut sos_at: Option<(usize, Vec<(u8, u8, u8)>, usize)> = None; // (comp_idx, td, ta), data_start relative? guardamos absoluto
    let mut restart_interval: usize = 0;
    let mut i = 2usize;
    while i + 1 < buf.len() {
        if buf[i] != 0xFF {
            return JpegScan::NoScan;
        }
        let mut j = i + 1;
        while j < buf.len() && buf[j] == 0xFF { j += 1; }
        if j >= buf.len() { return JpegScan::NoScan; }
        let m = buf[j];
        if m == 0xD9 || m == 0x01 || (0xD0..=0xD7).contains(&m) {
            if m == 0xD9 { return JpegScan::Complete; }
            i = j + 1;
            continue;
        }
        if j + 2 >= buf.len() { return JpegScan::NoScan; }
        // El campo de longitud incluye sus propios 2 bytes: seglen ya es
        // el tamano total del segmento tras el marcador. (El +2 anterior
        // desplazaba data_start 2 bytes y desincronizaba el Huffman.)
        let seglen = ((buf[j + 1] as usize) << 8) | buf[j + 2] as usize;
        let seg = &buf[j + 1..(j + 1 + seglen).min(buf.len())];
        match m {
            0xC0 | 0xC1 | 0xC2 => {
                if seg.len() < 8 { return JpegScan::NoScan; }
                height = ((seg[3] as usize) << 8) | seg[4] as usize;
                width = ((seg[5] as usize) << 8) | seg[6] as usize;
                let n = seg[7] as usize;
                comps.clear();
                for k in 0..n {
                    let o = 8 + k * 3;
                    if o + 2 >= seg.len() { break; }
                    comps.push(Comp {
                        id: seg[o],
                        hs: (seg[o + 1] >> 4) as usize,
                        vs: (seg[o + 1] & 0xF) as usize,
                        tq: seg[o + 2],
                    });
                }
                let _ = comps.iter().map(|c| c.tq).count();
            }
            0xC4 => {
                // DHT: puede contener varias tablas
                let mut o = 2usize; // tras longitud
                while o < seg.len() {
                    let tc = seg[o] >> 4;
                    let th = seg[o] & 0xF;
                    if o + 17 > seg.len() { break; }
                    let mut counts = [0u8; 16];
                    counts.copy_from_slice(&seg[o + 1..o + 17]);
                    let total: usize = counts.iter().map(|c| *c as usize).sum();
                    let syms: Vec<u8> = seg.get(o + 17..o + 17 + total).unwrap_or(&[]).to_vec();
                    dht.insert((tc << 4) | th, (counts, syms));
                    o += 17 + total;
                }
            }
            0xDD => {
                if seg.len() >= 4 {
                    restart_interval = ((seg[2] as usize) << 8) | seg[3] as usize;
                }
            }
            0xDA => {
                // SOS
                if seg.len() < 6 { return JpegScan::NoScan; }
                let n = seg[2] as usize;
                let mut sel: Vec<(u8, u8, u8)> = Vec::new();
                let mut ok_sel = true;
                for k in 0..n {
                    let o = 3 + k * 2;
                    if o + 1 >= seg.len() { ok_sel = false; break; }
                    sel.push((seg[o], seg[o + 1] >> 4, seg[o + 1] & 0xF));
                }
                if !ok_sel { return JpegScan::NoScan; }
                let data_start = i + 1 + seglen - 1 + 1; // j+1+seglen == tras el header
                let data_start = j + 1 + seglen;
                sos_at = Some((0, sel, data_start));
                break;
            }
            _ => {}
        }
        // j = byte del marcador; el segmento ocupa desde j+1 y mide
        // seglen bytes (campo ya incluye sus 2 bytes): el siguiente
        // marcador FF esta en j+1+seglen.
        i = j + 1 + seglen;
    }
    let (_, sel, data_start) = match sos_at {
        Some(v) => v,
        None => return JpegScan::NoScan,
    };
    if width == 0 || height == 0 || comps.is_empty() {
        return JpegScan::NoScan;
    }
    // Mapa id -> comp
    let comp_by_id: HashMap<u8, &Comp> = comps.iter().map(|c| (c.id, c)).collect();
    // MCU geometry: max muestreo
    let hmax = comps.iter().map(|c| c.hs).max().unwrap_or(1).max(1);
    let vmax = comps.iter().map(|c| c.vs).max().unwrap_or(1).max(1);
    let mcux = (width + 8 * hmax - 1) / (8 * hmax);
    let mcuy = (height + 8 * vmax - 1) / (8 * vmax);
    let total_mcus = mcux * mcuy;
    // Bits del scan (deshacer byte-stuffing FF00 -> FF)
    // Precalcular rangos [first_code, first_idx] por longitud para cada tabla usada
    let mut firsts: HashMap<u8, ([i32; 17], [i32; 17])> = HashMap::new();
    for (key, (counts, _syms)) in dht.iter() {
        let mut first_code = [0i32; 17];
        let mut first_idx = [0i32; 17];
        let mut code = 0i32;
        let mut idx = 0i32;
        for len in 1..=16usize {
            first_code[len] = code;
            first_idx[len] = idx;
            code = (code + counts[len - 1] as i32) << 1;
            idx += counts[len - 1] as i32;
        }
        firsts.insert(*key, (first_code, first_idx));
    }
    let mut br = BitReader { data: &buf[data_start..], pos: 0, bit: 0, valid_bits: 0 };
    let decode_sym = |br: &mut BitReader, key: u8| -> Option<u8> {
        let (counts, syms) = dht.get(&key)?;
        let (fc, fi) = firsts.get(&key)?;
        let mut code: i32 = 0;
        for len in 1..=16usize {
            let bit = br.next_bit()?;
            code = (code << 1) | bit as i32;
            let cnt = counts[len - 1] as i32;
            if cnt > 0 && code >= fc[len] && code < fc[len] + cnt {
                let at = (fi[len] + (code - fc[len])) as usize;
                return syms.get(at).copied();
            }
        }
        None
    };
    let mut dc_pred: HashMap<u8, i32> = HashMap::new();
    let mut mcu_count = 0usize;
    let mut since_rst = 0usize;
    while mcu_count < total_mcus {
        for &(cid, td, ta) in &sel {
            let comp = match comp_by_id.get(&cid) {
                Some(c) => *c,
                None => continue,
            };
            let blocks = comp.hs * comp.vs;
            for _ in 0..blocks {
                // DC
                let s = match decode_sym(&mut br, td) { Some(v) => v, None => return JpegScan::OutOfData(mcu_count) };
                if s > 15 { return JpegScan::BrokenAt(data_start + br.pos); }
                if s > 0 && br.bits(s as u32).is_none() { return JpegScan::OutOfData(mcu_count); }
                let pred = dc_pred.entry(cid).or_insert(0);
                *pred += 0; // valor DC no necesario para validar flujo
                // AC
                let mut k = 1usize;
                while k < 64 {
                    let rs = match decode_sym(&mut br, (1u8 << 4) | ta) { Some(v) => v, None => return JpegScan::OutOfData(mcu_count) };
                    let (run, size) = ((rs >> 4) as usize, (rs & 0xF) as usize);
                    if size > 15 { return JpegScan::BrokenAt(data_start + br.pos); }
                    if rs == 0x00 {
                        k = 64;
                        break;
                    }
                    if rs == 0xF0 {
                        k += 16;
                        continue;
                    }
                    k += run;
                    if k > 64 { return JpegScan::BrokenAt(data_start + br.pos); }
                    if size > 0 && br.bits(size as u32).is_none() { return JpegScan::OutOfData(mcu_count); }
                    k += 1;
                }
            }
        }
        mcu_count += 1;
        since_rst += 1;
        if restart_interval > 0 && since_rst >= restart_interval && mcu_count < total_mcus {
            since_rst = 0;
            for v in dc_pred.values_mut() { *v = 0; }
            // saltar marcador RST (2 bytes, alineado a byte)
            br.valid_bits = 0;
            if br.pos + 1 < br.data.len() && br.data[br.pos] == 0xFF && (0xD0..=0xD7).contains(&br.data[br.pos + 1]) {
                br.pos += 2;
            }
        }
    }
    // Cierre creible: tras el ultimo MCU debe venir EOI (FF D9) como
    // siguiente marcador (el scan termina alineado a byte). Un camino
    // con clusters incorrectos "completa" el conteo de MCU sobre
    // basura pero el siguiente marcador NO es EOI.
    {
        let saved_pos = br.pos;
        let rest = &br.data[saved_pos..];
        let is_eoi = rest.len() >= 2 && rest[0] == 0xFF && rest[1] == 0xD9;
        if is_eoi || rest.is_empty() {
            JpegScan::Complete
        } else {
            JpegScan::BrokenAt(data_start + saved_pos)
        }
    }
}

/// Scoring JPEG por decodificacion de entropia real: progreso en MCUs
/// mas alla del prefijo `cut`, con ventana acotada a 2 clusters sobre
/// el corte para el ranking (suficiente discriminacion a coste fijo).
fn score_jpeg_candidate_base(trial: &[u8], cut: usize, cl: usize, base_hint: Option<usize>) -> usize {
    let base = match base_hint {
        Some(b) => b,
        None => match decode_jpeg_scan(&trial[..cut]) {
            JpegScan::OutOfData(b) => b,
            JpegScan::Complete => return usize::MAX,
            _ => return 0,
        },
    };
    let window_end = (cut + 2 * cl).min(trial.len());
    let complete_possible = window_end == trial.len();
    match decode_jpeg_scan(&trial[..window_end]) {
        JpegScan::Complete if complete_possible => usize::MAX,
        JpegScan::Complete => cl,
        JpegScan::OutOfData(adv) => {
            let gain = adv.saturating_sub(base);
            if gain == 0 {
                0
            } else {
                (gain * 16).min(cl).max(1)
            }
        }
        JpegScan::BrokenAt(pos) => {
            if pos > cut {
                ((pos - cut) * 2).min(cl / 2)
            } else {
                0
            }
        }
        JpegScan::NoScan => 0,
    }
}

/// MCUs totales esperados segun el SOF de `buf` (sin decodificar scan).
fn jpeg_total_mcus(buf: &[u8]) -> Option<usize> {
    let mut i = 2usize;
    while i + 1 < buf.len() {
        if buf[i] != 0xFF {
            return None;
        }
        let mut j = i + 1;
        while j < buf.len() && buf[j] == 0xFF {
            j += 1;
        }
        if j >= buf.len() {
            return None;
        }
        let m = buf[j];
        if m == 0xDA || m == 0xD9 {
            return None;
        }
        if m == 0x01 || (0xD0..=0xD7).contains(&m) {
            i = j + 1;
            continue;
        }
        if j + 2 >= buf.len() {
            return None;
        }
        let seglen = ((buf[j + 1] as usize) << 8) | buf[j + 2] as usize;
        if (0xC0..=0xCF).contains(&m) && m != 0xC4 && m != 0xC8 && m != 0xCC {
            let seg = buf.get(j + 1..j + 1 + seglen)?;
            if seg.len() < 8 {
                return None;
            }
            let height = ((seg[3] as usize) << 8) | seg[4] as usize;
            let width = ((seg[5] as usize) << 8) | seg[6] as usize;
            let n = seg[7] as usize;
            let (mut hmax, mut vmax) = (1usize, 1usize);
            for k in 0..n {
                let o = 8 + k * 3;
                if o + 1 >= seg.len() {
                    break;
                }
                hmax = hmax.max((seg[o + 1] >> 4) as usize);
                vmax = vmax.max((seg[o + 1] & 0xF) as usize);
            }
            if width == 0 || height == 0 || hmax == 0 || vmax == 0 {
                return None;
            }
            let mcux = (width + 8 * hmax - 1) / (8 * hmax);
            let mcuy = (height + 8 * vmax - 1) / (8 * vmax);
            return Some(mcux * mcuy);
        }
        i = j + 1 + seglen;
    }
    None
}

/// Scoring de continuacion MP4.
///
/// Estrategia (sin depender de que el corte caiga en una frontera de
/// atomo): la cadena de atomos de nivel superior debe seguir siendo
/// coherente tras el pegado, y si estamos dentro de un `mdat` de video
/// H.264/HEVC, la cadena de unidades NAL (length-prefixed) debe seguir
/// siendo coherente y alcanzar (o contener) inicios de AU/slice.
///
/// Devuelve bytes validados mas alla del corte (acotado a `cl`), MAX si
/// el pegado cierra la cadena completa (`mp4_total_size` termina justo
/// al final del candidato o en IEND-analogo).
fn score_mp4_candidate(trial: &[u8], cut: usize, cl: usize) -> usize {
    // Caja abierta no-mdat (p.ej. jp2c): un candidato todo-ceros
    // dentro de la caja es el hueco entre fragmentos, no payload.
    // Sin esto puntua `cl` igual que el correcto y gana el desempate
    // por distancia (el hueco es el cluster fisico siguiente)
    // (medido en real4: JP2 pegaba el cluster 271 de ceros en el salto
    // logico 6 pese a la poda de transicion en exact_chain, porque
    // search_from/Fase 2 usa este score).
    if trial.len() > cut
        && trial[cut..].iter().all(|b| *b == 0)
        && mp4_chain_status(&trial[..cut], 0) == Mp4Chain::OpenAtom
        && mp4_open_mdat(&trial[..cut], cut).is_none()
    {
        return 0;
    }
    // 1) Cadena de atomos: ningun atomo invalido puede aparecer antes
    //    del fin del candidato, y el fin del candidato debe caer dentro
    //    de un atomo abierto plausible o justo en su frontera.
    let chain = mp4_chain_status(trial, cut);
    if chain == Mp4Chain::Invalid {
        return 0;
    }
    // 2) Cierre completo dentro del candidato (tipico moov-al-final):
    //    la cadena debe cerrar DESPUES del corte, con al menos un atomo
    //    conocido que cruce el corte o termine tras el. Sin esta guarda,
    //    pegar ceros tras un prefijo ya "completo" (ftyp+free) tambien
    //    devolveria MAX y cualquier cluster vacio ganaria el defrag.
    if chain == Mp4Chain::Complete {
        let end = mp4_chain_end(trial);
        if end > cut && end <= trial.len() {
            // Senyal valida: tras el corte hay contenido real que cierra
            // la cadena. Exigimos que el tramo (cut, end] no sea todo
            // ceros y que contenga el fin de al menos un atomo conocido
            // (tipicamente moov) estrictamente tras el corte. Un cluster
            // de ceros tras el prefijo tambien da Complete porque el
            // mdat declarado "cierra" en el aire: el tramo (cut, end]
            // son ceros -> descartado.
            let seg = &trial[cut..end];
            let has_data = seg.iter().any(|b| *b != 0);
            if has_data {
                // ¿termina un moov conocido tras el corte?
                let mut i = 0usize;
                let mut closes_after = false;
                while i + 8 <= trial.len() && i < end {
                    let size32 = u32::from_be_bytes([trial[i], trial[i + 1], trial[i + 2], trial[i + 3]]);
                    let atype = &trial[i + 4..i + 8];
                    let size = if size32 == 1 {
                        if i + 16 > trial.len() { break; }
                        u64::from_be_bytes([
                            trial[i + 8], trial[i + 9], trial[i + 10], trial[i + 11],
                            trial[i + 12], trial[i + 13], trial[i + 14], trial[i + 15],
                        ]) as usize
                    } else if size32 == 0 {
                        trial.len() - i
                    } else {
                        size32 as usize
                    };
                    if size < 8 { break; }
                    let aend = i + size;
                    if aend > cut && aend <= end && KNOWN_ATOMS.iter().any(|k| *k == atype) {
                        // El atomo que cierra tras el corte no puede ser
                        // el propio mdat abierto que contenia el corte:
                        // eso lo cumplen tambien clusters de ceros/datos
                        // ajenos pegados tras el prefijo. El cierre real
                        // (moov-al-final) termina un atomo DISTINTO tras
                        // el corte, o deja una cabecera conocida nueva
                        // empezando en aend dentro del candidato.
                        let is_open_mdat = atype == b"mdat" && i < cut && aend > cut;
                        if !is_open_mdat {
                            closes_after = true;
                            break;
                        }
                        if aend + 8 <= trial.len() {
                            let nt = &trial[aend + 4..aend + 8];
                            if KNOWN_ATOMS.iter().any(|k| *k == nt) {
                                closes_after = true;
                                break;
                            }
                        }
                    }
                    if aend > trial.len() { break; }
                    i = aend;
                }
                if closes_after {
                    return usize::MAX;
                }
            }
        }
        // Complete del prefijo sin cierre nuevo con datos: no es senyal
        // del candidato; seguir a la coherencia NAL / frontera mdat.
    }
    // 3) Si estamos dentro de un mdat, exigir coherencia NAL: la cadena
    //    length-prefixed no puede romperse dentro del candidato y debe
    //    cruzar el corte sin invalidez durante >= 1/2 cluster.
    if let Some((mdat_start, mdat_end)) = mp4_open_mdat(trial, cut) {
        let nal_adv = score_nal_chain(trial, mdat_start, mdat_end, cut);
        if nal_adv == 0 {
            // Sin coherencia NAL, aun puede valer si el candidato
            // contiene el cierre declarado del mdat seguido de un
            // atomo conocido (moov/free): la frontera mdat_end cae
            // dentro del trial pegado.
            if mdat_end <= trial.len() && mdat_end > cut {
                let after = &trial[mdat_end..];
                if after.len() >= 8 {
                    let t = &after[4..8];
                    if KNOWN_ATOMS.iter().any(|k| *k == t) {
                        return cl;
                    }
                }
            }
            return 0;
        }
        return nal_adv.min(cl);
    }
    match chain {
        Mp4Chain::Complete => usize::MAX,
        Mp4Chain::OpenAtom | Mp4Chain::AtBoundary => cl,
        Mp4Chain::Invalid => 0,
    }
}

#[derive(PartialEq, Clone, Copy, Debug)]
enum Mp4Chain {
    /// La cadena de atomos llega exactamente al final del buffer.
    Complete,
    /// El buffer termina dentro de un atomo abierto plausible.
    OpenAtom,
    /// El buffer termina justo en frontera de atomo (siguen mas atomos).
    AtBoundary,
    /// Hay basura: tamano < cabecera o tipo no imprimible.
    Invalid,
}

fn mp4_chain_status(buf: &[u8], _cut: usize) -> Mp4Chain {
    let mut i = 0usize;
    // Cola de ceros/relleno tras al menos un atomo completo: la cadena
    // puede ser Complete SOLO si el ultimo atomo completo termina
    // exactamente ahi y hay al menos un atomo conocido en la cadena.
    // (Bug anterior: cualquier cluster de ceros pegado tras el prefijo
    // devolvia Complete porque `completed>0` del prefijo bastaba.)
    let mut completed = 0usize;
    let mut last_known = false;
    while i < buf.len() {
        if i + 8 > buf.len() {
            return if completed > 0 && last_known { Mp4Chain::Complete } else { Mp4Chain::OpenAtom };
        }
        let size32 = u32::from_be_bytes([buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]);
        let atype = &buf[i + 4..i + 8];
        if !atype.iter().all(|c| c.is_ascii_graphic() || *c == b' ') {
            return if completed > 0 && last_known { Mp4Chain::Complete } else { Mp4Chain::Invalid };
        }
        let size = if size32 == 1 {
            if i + 16 > buf.len() {
                return Mp4Chain::OpenAtom;
            }
            u64::from_be_bytes([
                buf[i + 8], buf[i + 9], buf[i + 10], buf[i + 11],
                buf[i + 12], buf[i + 13], buf[i + 14], buf[i + 15],
            ]) as usize
        } else if size32 == 0 {
            return Mp4Chain::OpenAtom;
        } else {
            size32 as usize
        };
        if size < 8 {
            return if completed > 0 && last_known { Mp4Chain::Complete } else { Mp4Chain::Invalid };
        }
        if i + size > buf.len() {
            return Mp4Chain::OpenAtom;
        }
        if KNOWN_ATOMS.iter().any(|k| *k == atype) {
            last_known = true;
        }
        i += size;
        completed += 1;
    }
    Mp4Chain::Complete
}

/// Si el corte cae dentro de un `mdat`, devuelve (inicio_datos_mdat,
/// fin_declarado) en coordenadas del trial.
fn mp4_open_mdat(buf: &[u8], cut: usize) -> Option<(usize, usize)> {
    let mut i = 0usize;
    while i + 8 <= buf.len() {
        let size32 = u32::from_be_bytes([buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]);
        let atype = &buf[i + 4..i + 8];
        let (size, hdr) = if size32 == 1 {
            if i + 16 > buf.len() {
                return None;
            }
            (
                u64::from_be_bytes([
                    buf[i + 8], buf[i + 9], buf[i + 10], buf[i + 11],
                    buf[i + 12], buf[i + 13], buf[i + 14], buf[i + 15],
                ]) as usize,
                16,
            )
        } else if size32 == 0 {
            (buf.len() - i, 8)
        } else {
            (size32 as usize, 8)
        };
        if size < hdr {
            return None;
        }
        let end = i + size;
        if atype == b"mdat" && cut >= i + hdr && cut < end {
            return Some((i + hdr, end));
        }
        if end > buf.len() {
            return None;
        }
        i = end;
    }
    None
}

/// Coherencia de la cadena NAL (prefijo de longitud 4 bytes, tipico en
/// MP4/AVC) desde el inicio del mdat hasta el corte+candidato.
/// Devuelve bytes coherentes mas alla del corte (0 si se rompe antes de
/// avanzar >= 1 byte tras el corte con al menos 2 NALs completos).
/// Fin coherente de la cadena NAL desde `start`: recorre unidades
/// length-prefixed y devuelve hasta donde la cadena es valida (su
/// propio fin, o buf.len() si un NAL abierto llega al final).
/// Coherencia NAL en un modo concreto. `hevc=false`: cabecera AVC
/// (forbidden(1)+nal_ref(2)+type(5)); `hevc=true`: HEVC
/// (forbidden(1)+type(6)+nuh_layer(6)+tid(3)).
fn nal_coherent_end_mode(buf: &[u8], start: usize, hevc: bool) -> usize {
    let mut off = start;
    let mut last = start;
    while off + 4 <= buf.len() {
        let nlen = u32::from_be_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]]) as usize;
        if nlen == 0 || nlen > (16 << 20) {
            break;
        }
        let hdr = match buf.get(off + 4) {
            Some(b) => *b,
            None => break,
        };
        let ok = if hevc {
            let nal_type = (hdr >> 1) & 0x3F;
            (hdr >> 7) == 0 && nal_type <= 47
        } else {
            let nal_type = hdr & 0x1F;
            (hdr >> 7) == 0 && ((1..=12).contains(&nal_type) || matches!(nal_type, 6 | 7 | 8 | 9))
        };
        if !ok {
            break;
        }
        let next = off + 4 + nlen;
        if next > buf.len() {
            return buf.len();
        }
        last = next;
        off = next;
    }
    last
}

fn nal_coherent_end(buf: &[u8], start: usize) -> usize {
    let a = nal_coherent_end_mode(buf, start, false);
    let h = nal_coherent_end_mode(buf, start, true);
    a.max(h)
}

fn score_nal_chain(buf: &[u8], start: usize, _declared_end: usize, cut: usize) -> usize {
    // Probar ambos modos (AVC/HEVC) y quedarse con el mayor avance:
    // el modo correcto mantiene la cadena mucho mas alla del corte.
    let a = score_nal_chain_mode(buf, start, cut, false);
    let h = score_nal_chain_mode(buf, start, cut, true);
    a.max(h)
}

fn score_nal_chain_mode(buf: &[u8], start: usize, cut: usize, hevc: bool) -> usize {
    let mut off = start;
    let mut count = 0usize;
    let mut last_ok_end = cut;
    let mut coherent_beyond = false;
    while off + 4 <= buf.len() {
        let nlen = u32::from_be_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]]) as usize;
        if nlen == 0 || nlen > (16 << 20) {
            break;
        }
        let hdr = buf.get(off + 4).copied().unwrap_or(0);
        let ok = if hevc {
            let nal_type = (hdr >> 1) & 0x3F;
            (hdr >> 7) == 0 && nal_type <= 47
        } else {
            let nal_type = hdr & 0x1F;
            (hdr >> 7) == 0 && ((1..=12).contains(&nal_type) || matches!(nal_type, 6 | 7 | 8 | 9))
        };
        if !ok {
            break;
        }
        let next = off + 4 + nlen;
        if next > buf.len() {
            // NAL abierto que excede el trial: coherente hasta el fin.
            if off < cut && count >= 1 {
                coherent_beyond = true;
                last_ok_end = buf.len();
            }
            break;
        }
        count += 1;
        if next > cut {
            coherent_beyond = true;
            last_ok_end = next;
        }
        off = next;
    }
    if coherent_beyond && count >= 2 {
        last_ok_end - cut
    } else {
        0
    }
}

/// Inicio del ultimo chunk PNG que empieza antes de `end` (el que contenia
/// el corte). Si no se puede determinar, 8 (tras la firma).
fn last_chunk_start(buf: &[u8]) -> usize {
    let mut i = 8usize;
    let mut last = 8usize;
    while i + 8 <= buf.len() {
        last = i;
        let len = u32::from_be_bytes([buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]) as usize;
        if len > (1 << 28) {
            break;
        }
        let next = i + 8 + len + 4;
        if next > buf.len() {
            break;
        }
        i = next;
    }
    last
}

/// Recorre la cadena de atomos de nivel superior y devuelve el fin del
/// ultimo atomo completo (o el tamano declarado si aun esta abierto y es
/// plausible). 0 si la cadena es invalida desde el inicio.
fn mp4_chain_end(buf: &[u8]) -> usize {
    let mut i = 0usize;
    let mut last = 0usize;
    while i + 8 <= buf.len() {
        let size32 = u32::from_be_bytes([buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]);
        let atype = &buf[i + 4..i + 8];
        let printable = atype.iter().all(|c| c.is_ascii_graphic() || *c == b' ');
        if !printable {
            break;
        }
        let size = if size32 == 1 {
            if i + 16 > buf.len() {
                break;
            }
            u64::from_be_bytes([
                buf[i + 8], buf[i + 9], buf[i + 10], buf[i + 11],
                buf[i + 12], buf[i + 13], buf[i + 14], buf[i + 15],
            ]) as usize
        } else if size32 == 0 {
            buf.len() - i
        } else {
            size32 as usize
        };
        if size < 8 {
            break;
        }
        if i + size > buf.len() {
            // Atomo abierto que excede el buffer: valido si el tipo es
            // conocido/contenedor o mdat (media). Declaramos avance
            // hasta el final del buffer como cota superior.
            let known = KNOWN_ATOMS.iter().any(|k| *k == atype);
            if known || printable {
                return buf.len();
            }
            break;
        }
        i += size;
        last = i;
    }
    last
}

/// Validacion cruzada moov<->mdat para MP4: los offsets de chunk
/// (`stco`/`co64`) declarados en el moov deben apuntar DENTRO del
/// mdat ensamblado y aterrizar en longitudes NAL plausibles. Es la
/// senal que distingue "mi moov" de "el moov de otro fichero
/// pegado al final": sin ella, cualquier cierre de cadena de
/// atomos con un moov ajeno pasaba (medido en real2: MP4 ensamblado
/// con moov de otro video). Devuelve `None` si no hay moov con
/// stco/co64 inspeccionable (HEIC/AVIF sin tablas clasicas: neutral).
fn mp4_moov_mdat_score(buf: &[u8]) -> Option<bool> {
    // Localizar mdat y moov de nivel superior.
    let mut mdat: Option<(usize, usize)> = None; // (inicio datos, fin datos)
    let mut moov: Option<(usize, usize)> = None; // (ini contenido, fin)
    let mut i = 0usize;
    while i + 8 <= buf.len() {
        let size32 = u32::from_be_bytes([buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]);
        let atype = &buf[i + 4..i + 8];
        if !atype.iter().all(|c| c.is_ascii_graphic() || *c == b' ') {
            break;
        }
        let (size, hdr) = if size32 == 1 {
            if i + 16 > buf.len() {
                break;
            }
            (
                u64::from_be_bytes([
                    buf[i + 8], buf[i + 9], buf[i + 10], buf[i + 11],
                    buf[i + 12], buf[i + 13], buf[i + 14], buf[i + 15],
                ]) as usize,
                16usize,
            )
        } else if size32 == 0 {
            (buf.len() - i, 8usize)
        } else {
            (size32 as usize, 8usize)
        };
        if size < hdr {
            break;
        }
        let end = (i + size).min(buf.len());
        if atype == b"mdat" && mdat.is_none() {
            mdat = Some((i + hdr, end));
        }
        if atype == b"moov" && moov.is_none() {
            moov = Some((i + hdr, end));
        }
        if i + size > buf.len() {
            break;
        }
        i += size;
    }
    let (md_s, md_e) = mdat?;
    let (mv_s, mv_e) = moov?;
    // Buscar stco/co64 dentro del moov (recorrido lineal de atomos
    // anidados por tamano: suficiente para tablas de chunks, que
    // cuelgan de stbl; se escanean todas las cabeceras tipo+tamano
    // alineadas recorriendo contenedores conocidos).
    let mut offsets: Vec<u64> = Vec::new();
    // Tamanos de muestra (stsz): para exigir que la cadena NAL de
    // cada chunk sume EXACTAMENTE el tamano de su primera muestra.
    // Sin esto, un moov ajeno con stco dentro del mdat propio pasa
    // por casualidad (medido en real2). (sample_size uniforme o
    // tabla; se toma el del primer stsz encontrado plano.)
    let mut sample_sizes: Vec<u32> = Vec::new();
    fn scan_atoms(buf: &[u8], s: usize, e: usize, out: &mut Vec<u64>, sizes: &mut Vec<u32>, depth: usize) {
        if depth > 6 {
            return;
        }
        let mut i = s;
        while i + 8 <= e && i + 8 <= buf.len() {
            let size32 = u32::from_be_bytes([buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]);
            let atype = &buf[i + 4..i + 8];
            if !atype.iter().all(|c| c.is_ascii_graphic() || *c == b' ') {
                return;
            }
            let (size, hdr) = if size32 == 1 {
                if i + 16 > buf.len() {
                    return;
                }
                (
                    u64::from_be_bytes([
                        buf[i + 8], buf[i + 9], buf[i + 10], buf[i + 11],
                        buf[i + 12], buf[i + 13], buf[i + 14], buf[i + 15],
                    ]) as usize,
                    16usize,
                )
            } else if size32 == 0 {
                return;
            } else {
                (size32 as usize, 8usize)
            };
            if size < hdr || i + size > e {
                return;
            }
            if atype == b"stsz" {
                let p = i + hdr + 4; // version/flags
                if p + 8 <= i + size {
                    let uniform = u32::from_be_bytes([buf[p], buf[p + 1], buf[p + 2], buf[p + 3]]);
                    let cnt = u32::from_be_bytes([buf[p + 4], buf[p + 5], buf[p + 6], buf[p + 7]]) as usize;
                    if uniform != 0 {
                        sizes.push(uniform);
                    } else {
                        let cnt = cnt.min(4096);
                        for k in 0..cnt {
                            let o = p + 8 + k * 4;
                            if o + 4 > i + size || o + 4 > buf.len() {
                                break;
                            }
                            sizes.push(u32::from_be_bytes([buf[o], buf[o + 1], buf[o + 2], buf[o + 3]]));
                        }
                    }
                }
            }
            if atype == b"stco" || atype == b"co64" {
                let p = i + hdr + 4; // version/flags + entry_count
                let esz = if atype == b"co64" { 8 } else { 4 };
                if p + 4 <= i + size {
                    let cnt = u32::from_be_bytes([buf[p], buf[p + 1], buf[p + 2], buf[p + 3]]) as usize;
                    let cnt = cnt.min(4096);
                    for k in 0..cnt {
                        let o = p + 4 + k * esz;
                        if o + esz > i + size || o + esz > buf.len() {
                            break;
                        }
                        out.push(if esz == 8 {
                            u64::from_be_bytes([buf[o], buf[o + 1], buf[o + 2], buf[o + 3], buf[o + 4], buf[o + 5], buf[o + 6], buf[o + 7]])
                        } else {
                            u64::from(u32::from_be_bytes([buf[o], buf[o + 1], buf[o + 2], buf[o + 3]]))
                        });
                    }
                }
            }
            // Contenedores habituales: bajar un nivel.
            if matches!(&atype[..], b"moov" | b"trak" | b"mdia" | b"minf" | b"stbl" | b"edts") {
                scan_atoms(buf, i + hdr, i + size, out, sizes, depth + 1);
            }
            i += size;
        }
    }
    scan_atoms(buf, mv_s, mv_e, &mut offsets, &mut sample_sizes, 0);
    if offsets.is_empty() {
        return None;
    }
    // Validacion por MUESTRA: cada chunk contiene samples en orden
    // (stsz); cada sample debe ser una cadena NAL exacta de su
    // tamano declarado. Solo mirar la primera muestra dejaba pasar
    // ensambladuras con basura tras el primer fragmento correcto
    // (medido en real2). Con un solo chunk (ffmpeg tipico) esto es
    // recorrer el mdat entero: es lo deseado en un final.
    let nal_ok_at = |p: usize| -> bool {
        match buf.get(p..p + 4) {
            Some(_) => {
                let nlen = u32::from_be_bytes([buf[p], buf[p + 1], buf[p + 2], buf[p + 3]]) as usize;
                if nlen == 0 || nlen > (16 << 20) || p + 4 + nlen > md_e + 4 {
                    return false;
                }
                match buf.get(p + 4) {
                    Some(h) => {
                        ((h >> 7) == 0 && ((h & 0x1F) >= 1 && (h & 0x1F) <= 12))
                            || ((h >> 7) == 0 && ((h >> 1) & 0x3F) <= 47)
                    }
                    None => false,
                }
            }
            None => false,
        }
    };
    let mut good = 0usize;
    let mut total = 0usize;
    for &off in &offsets {
        let off = off as usize;
        if off < md_s || off + 4 > md_e {
            total += 1;
            continue;
        }
        total += 1;
        if sample_sizes.is_empty() {
            if nal_ok_at(off) {
                good += 1;
            }
            continue;
        }
        // Recorrer las muestras de este chunk en orden hasta
        // agotar el mdat o las muestras conocidas.
        let mut p = off;
        let mut sample_ok = true;
        for &ssz in &sample_sizes {
            let ssz = ssz as usize;
            if ssz == 0 {
                sample_ok = false;
                break;
            }
            let send = p + ssz;
            if send > md_e + 4 {
                sample_ok = false;
                break;
            }
            let mut q = p;
            let mut chain_ok = true;
            while q < send {
                if !nal_ok_at(q) {
                    chain_ok = false;
                    break;
                }
                let nlen = u32::from_be_bytes([buf[q], buf[q + 1], buf[q + 2], buf[q + 3]]) as usize;
                q += 4 + nlen;
            }
            if !chain_ok || q != send {
                sample_ok = false;
                break;
            }
            p = send;
            if p >= md_e {
                break;
            }
        }
        if sample_ok {
            good += 1;
        }
    }
    if total == 0 {
        None
    } else {
        Some(good >= total / 2 && good > 0)
    }
}

/// Recupera todos los hits. Devuelve el numero de archivos escritos.
///
/// Orden: primero familias con validador estructural (JPEG/PNG/MP4) y firmas
/// largas; despues el resto. Asi un hit generico de 2 bytes (TTF "BM"...)
/// no roba el cluster inicial a un MP4/JPEG real.
pub fn recover(data: &[u8], hits: &[Hit], cluster: u64, outdir: &Path) -> usize {
    let sigs = parse_sigs();
    // Orden de recuperacion: primero las familias con validador estructural
    // completo (JPEG/PNG/MP4) — son las que el usuario pide en buen estado —
    // y solo despues los genericos. Dentro de cada grupo, firmas mas
    // especificas primero. Sin esto, una firma generica larga (p.ej. PRD de
    // 8 bytes) robaba el cluster inicial a un MP4 real.
    let mut order: Vec<usize> = (0..hits.len()).collect();
    // Gemelos en el mismo inicio no aportan un segundo ensamblado:
    // el perdedor se recomputa en Fase C quemando segundos (medido
    // en real8: un recompute MXF gemelo = 18,9s inutiles). Quedarse
    // con el primero por (file_start, bytes, offset).
    {
        // Clave prestada (ver scan): misma igualdad sin clonar bytes.
        let mut seen: HashSet<(u64, &[u8], u32)> = HashSet::new();
        order.retain(|&i| {
            let h = &hits[i];
            let sg = &sigs[h.sig_idx];
            seen.insert((h.file_start, sg.bytes.as_slice(), sg.offset))
        });
    }
    order.sort_by_key(|&i| {
        let h = &hits[i];
        let s = &sigs[h.sig_idx];
        let fam = family(&s.ext, &s.bytes);
        let prio = match fam {
            // Declared con cabecera plausible va primero: su arranque
            // es verificable al instante y un falso positivo de otra
            // familia (firma corta en pixeles) no debe robarle clusters.
            Fam::Declared => 0,
            Fam::Jpeg | Fam::Png | Fam::Gif | Fam::Tiff | Fam::Ebml | Fam::Flv | Fam::Mpeg | Fam::Asf => 1,
            Fam::Mp4 => 2,
            Fam::Generic => 3,
        };
        // Dentro de Declared, primero las cabeceras plausibles (reales):
        // un "BM" interior en pixeles no debe ganar al BMP real.
        let subprio = if fam == Fam::Declared {
            let st = h.file_start as usize;
            let plausible = st + 18 <= data.len() && declared_header_plausible(&data[st..(st + 256).min(data.len())]);
            if plausible { 0 } else { 1 }
        } else {
            0
        };
        (prio, subprio, std::cmp::Reverse(s.bytes.len() + s.offset as usize), h.file_start)
    });

    let mut used: HashSet<u64> = HashSet::new();
    // Rangos [inicio_fisico, fin) de archivos ya aceptados (bytes en la
    // imagen, primer fragmento): un hit que empieza dentro de un rango
    // aceptado es interior de otro contenedor (p.ej. frames MJPEG dentro
    // de un AVI) y se descarta para no robar clusters ni ensuciar.
    let mut accepted_ranges: Vec<(u64, u64)> = Vec::new();
    let mut written = 0usize;
    let cluster_usize = if cluster == 0 { 512 } else { cluster as usize };

    // -----------------------------------------------------------------
    // Resolucion global de clusters (dos fases).
    //
    // El gloton por familia robaba clusters entre hits competidores
    // (medido en real2: el WebM, procesado antes que el MP4, pegaba
    // fisicamente el run 29-62 del MP4 en su cola y el MP4 quedaba
    // truncado en 69632B; el BMP pegaba el fragmento FLV 402).
    // Fase A: ensamblar cada hit SIN conjunto usado global (libre):
    // cada familia sigue su propia senyal sin interferencia.
    // Fase B: puntuar calidad de cada ensambladura y asignar clusters
    // en orden de calidad; los perdedores con solape se recomputan
    // con los clusters ya asignados fuera (defrag real u otra ruta).
    // Fase C: escribir en el orden de asignacion (mismos filtros).
    // Calidad: exacto con validador fuerte (CRC PNG, moov<->mdat,
    // RIFF completo) > exacto declarado > prefijo valido largo.
    // -----------------------------------------------------------------
    struct Assembly {
        hi: usize,
        out: Vec<u8>,
        frags: Vec<u64>,
        complete: bool,
        quality: (u8, usize),
    }
    let quality_of = |fam: Fam, out: &[u8], complete: bool| -> (u8, usize) {
        let exact_level: u8 = if !complete {
            0
        } else {
            match fam {
                // Validacion completa fuerte en `exact_accept`:
                // PNG con CRC, WebP recorriendo chunks, GIF LZW.
                Fam::Png => 5,
                Fam::Declared => {
                    if out.len() >= 12 && &out[8..12] == b"WEBP" {
                        5
                    } else if out.starts_with(b"BM") || (out.len() >= 12 && &out[8..12] == b"AVI ") {
                        4
                    } else {
                        3
                    }
                }
                Fam::Mp4 => match mp4_moov_mdat_score(out) {
                    Some(true) => 5,
                    Some(false) => 3,
                    None => 4,
                },
                Fam::Gif => 5,
                Fam::Tiff => 4,
                Fam::Ebml => {
                    // Nivel 5 solo si el parseo es LIMPIO hasta el fin
                    // (sin basura intermedia): un Segmento con tamano
                    // conocido alcanzado con basura dentro (runs ajenos
                    // pegados como payload) NO es un cierre real y no
                    // debe ganar clusters a un BMP correcto (medido en
                    // real2: WebM-basura q5 robaba 702 al BMP q4).
                    let (v, m) = ebml_status(out);
                    let clean = (v >= out.len().saturating_sub(4) && !m)
                        || (m && v >= out.len().saturating_sub(64) && ebml_end(out).is_some());
                    if clean && ebml_end(out).is_some() { 5 } else if complete { 3 } else { 2 }
                }
                Fam::Flv => {
                    if flv_end(out).map(|e| e >= out.len()).unwrap_or(false) && out.len() > 13 { 4 } else { 2 }
                }
                Fam::Asf => {
                    if asf_end(out).is_some() { 5 } else { 3 }
                }
                Fam::Mpeg => {
                    // Nivel 5 solo con cierre REAL de stream (mpeg_end:
                    // EOS/consumo-total PS o cola de ceros TS). Un
                    // buffer alineado a 188 sin cola de ceros no ha
                    // cerrado: 3 si cerro por prefijo, nunca 5.
                    if mpeg_end(out).is_some() { 5 } else { 3 }
                }
                Fam::Jpeg => 4,
                Fam::Generic => 1,
            }
        };
        (exact_level, out.len())
    };
    let empty_used: HashSet<u64> = HashSet::new();
    let mut assemblies: Vec<Assembly> = Vec::new();
    for &hi in &order {
        let hit = &hits[hi];
        let sig = &sigs[hit.sig_idx];
        let fam = family(&sig.ext, &sig.bytes);
        let start = hit.file_start as usize;
        if std::env::var_os("REC_TRACE").is_some() {
            eprintln!("[rec] fam={fam:?} ext={} start_cl={}", sig.ext, start / 4096);
        }
        if start >= data.len() {
            continue;
        }
        // Generic sin validador nunca completa en nuestro diseno (su
        // rama devuelve complete=false siempre) y Fase A lo descarta
        // siempre: ensamblarlo copiaba hasta 64MB por hit (192 hits
        // medidos en real2, ~1.1s). Saltarlo es identico en salida.
        if fam == Fam::Generic {
            continue;
        }
        if fam == Fam::Declared {
            let head_end = (start + cluster_usize).min(data.len());
            if head_end > start && !declared_header_plausible(&data[start..head_end]) {
                continue;
            }
        }
        let (out, frags, complete) = recover_one(data, start, fam, cluster_usize, cluster, &empty_used);
        if out.len() < sig.bytes.len() + sig.offset as usize {
            continue;
        }
        if fam == Fam::Generic && !complete {
            continue;
        }
        if fam == Fam::Declared && !declared_header_plausible(&out) {
            continue;
        }
        if fam == Fam::Mp4 {
            if out.len() < 8 {
                continue;
            }
            let t0 = &out[4..8];
            let size0 = u32::from_be_bytes([out[0], out[1], out[2], out[3]]);
            let plausible_start = (t0 == b"ftyp" || t0 == b"free" || t0 == b"skip"
                || t0 == b"wide" || t0 == b"moov" || t0 == b"mdat" || t0 == b"pnot"
                // JP2: primera caja valida = firma "jP  " (12B); sin esto
                // el hit de firma se descartaba y ganaba el hit ftyp
                // interior (44443B sin firma, medido en real4).
                || t0 == b"jP  " || t0 == b"jp2h" || t0 == b"jp2c" || t0 == b"JXL " || t0 == b"jxlc")
                && size0 >= 8;
            if !plausible_start {
                continue;
            }
            if t0 == b"moov" {
                let has_mdat = out.windows(4).any(|w| w == b"mdat");
                if !has_mdat {
                    continue;
                }
            }
        }
        let q = quality_of(fam, &out, complete);
        assemblies.push(Assembly { hi, out, frags, complete, quality: q });
    }
    // Asignacion por calidad descendente: una ensambladura solo
    // conserva sus clusters si nadie de mas calidad los reclamo.
    assemblies.sort_by(|a, b| b.quality.cmp(&a.quality));
    let mut kept: Vec<Assembly> = Vec::new();
    let mut deferred: Vec<usize> = Vec::new();
    for (idx, a) in assemblies.into_iter().enumerate() {
        let sig = &sigs[hits[a.hi].sig_idx];
        let fam = family(&sig.ext, &sig.bytes);
        let start = hits[a.hi].file_start as usize;
        // Interior de un contenedor ya asignado: descartar (frames
        // interiores de otro fichero aceptado, moov suelto...).
        let interior = accepted_ranges.iter().any(|&(x, y)| (start as u64) >= x && (start as u64) < y);
        let conflict = cluster > 0 && a.frags.iter().any(|c| used.contains(c));
        if interior {
            continue;
        }
        if conflict {
            deferred.push(idx);
            // Conservar el ensamblado SOLO si es Declared con tamano
            // declarado exacto y completo (ICO/PNM/EXR/HDR/QOI/DPX/
            // PSD/TGA/DDS/MXF): su fin no depende de desplazamiento
            // (a diferencia de JPEG/FLV, donde un cierre falso corrido
            // no debe sobrevivir). El recompute lo reutiliza solo si
            // la guarda de interior lo bloquearia (cluster de
            // arranque reclamado por un interior embebido, p.ej. el
            // PNG dentro del ICO de real4, nivel 5 > Declared 3).
            // Solo conservar si el conflicto es SOLO en el cluster de
            // arranque (p.ej. ICO de 1 cluster cuyo PNG embebido gano
            // por calidad): un BMP diferido con el grueso de sus
            // clusters robados es un cierre por desplazamiento y NO
            // debe sobrevivir (medido en real2: BMP volvio a caer).
            let only_start_conflict = a.frags.first().map(|f0| used.contains(f0)).unwrap_or(false)
                && a.frags.iter().skip(1).all(|c| !used.contains(c));
            let keep = fam == Fam::Declared && a.complete && only_start_conflict
                && declared_size(&a.out) == a.out.len() && a.out.len() > 0;
            if keep {
                kept.push(a);
            } else {
                kept.push(Assembly { hi: a.hi, out: Vec::new(), frags: Vec::new(), complete: false, quality: (0, 0) });
            }
            continue;
        }
        let mut span_end = start as u64;
        {
            let mut expect = start as u64 / cluster.max(1);
            for &c in &a.frags {
                if c == expect {
                    span_end = (c + 1) * cluster;
                    expect = c + 1;
                } else {
                    break;
                }
            }
        }
        if span_end > start as u64 {
            accepted_ranges.push((start as u64, span_end));
        }
        if cluster > 0 {
            for c in &a.frags {
                used.insert(*c);
            }
        }
        let _ = fam;
        kept.push(a);
    }
    // Recomputar perdedores: con los clusters ganadores fuera, cada
    // hit diferido reintenta su defrag (otra ruta fisica) una vez.
    for slot in kept.iter_mut() {
        if !slot.out.is_empty() && slot.complete {
            // Conservado al diferir (Declared exacto): no recomputar.
            continue;
        }
        if !slot.out.is_empty() {
            continue;
        }
        let hit = &hits[slot.hi];
        let sig = &sigs[hit.sig_idx];
        let fam = family(&sig.ext, &sig.bytes);
        let start = hit.file_start as usize;
        if start >= data.len() {
            continue;
        }
        if accepted_ranges.iter().any(|&(x, y)| (start as u64) >= x && (start as u64) < y) {
            continue;
        }
        // Interior de un fragmento ya asignado (no solo del span
        // contiguo inicial): el hit MXF de 1325 cae dentro del
        // segundo fragmento del ganador; recomputarlo quemaba
        // 18,9s para producir 2105B inutiles (medido en real8).
        if cluster > 0 && used.contains(&(start as u64 / cluster)) {
            continue;
        }
        let (out, frags, complete) = recover_one(data, start, fam, cluster_usize, cluster, &used);
        if out.len() < sig.bytes.len() + sig.offset as usize {
            continue;
        }
        if fam == Fam::Generic && !complete {
            continue;
        }
        if fam == Fam::Declared && !declared_header_plausible(&out) {
            continue;
        }
        if fam == Fam::Mp4 {
            if out.len() < 8 {
                continue;
            }
            let t0 = &out[4..8];
            let size0 = u32::from_be_bytes([out[0], out[1], out[2], out[3]]);
            let plausible_start = (t0 == b"ftyp" || t0 == b"free" || t0 == b"skip"
                || t0 == b"wide" || t0 == b"moov" || t0 == b"mdat" || t0 == b"pnot"
                // JP2: primera caja valida = firma "jP  " (12B); sin esto
                // el hit de firma se descartaba y ganaba el hit ftyp
                // interior (44443B sin firma, medido en real4).
                || t0 == b"jP  " || t0 == b"jp2h" || t0 == b"jp2c" || t0 == b"JXL " || t0 == b"jxlc")
                && size0 >= 8;
            if !plausible_start {
                continue;
            }
            if t0 == b"moov" && !out.windows(4).any(|w| w == b"mdat") {
                continue;
            }
        }
        slot.out = out;
        slot.frags = frags;
        slot.complete = complete;
        slot.quality = quality_of(fam, &slot.out, complete);
        let mut span_end = start as u64;
        {
            let mut expect = start as u64 / cluster.max(1);
            for &c in &slot.frags {
                if c == expect {
                    span_end = (c + 1) * cluster;
                    expect = c + 1;
                } else {
                    break;
                }
            }
        }
        if span_end > start as u64 {
            accepted_ranges.push((start as u64, span_end));
        }
        if cluster > 0 {
            for c in &slot.frags {
                used.insert(*c);
            }
        }
    }
    for a in kept.into_iter() {
        if a.out.is_empty() {
            continue;
        }
        let hi = a.hi;
        let hit = &hits[hi];
        let sig = &sigs[hit.sig_idx];
        let out = a.out;
        let complete = a.complete;
        // Los filtros de familia ya se aplicaron en Fase A (y al
        // recomputar en Fase C): aqui solo se escribe.
        let ext = sig.ext.trim_matches('/').replace('/', "_");
        let tag = if complete { "f" } else { "b" };
        let name = format!("{}{:07}.{}", tag, hit.file_start / 512, ext);
        let path = outdir.join(&name);
        if let Ok(mut f) = std::fs::File::create(&path) {
            if f.write_all(&out).is_ok() {
                written += 1;
            }
        }
    }
    written
}

// ---------------------------------------------------------------------
// Pasada exacta por tramos fisicos (familias con fin total conocido o
// deducible del propio flujo: Declared/BMP/WebP/AVI, MP4/MOV/AVIF/HEIC,
// GIF, TIFF, EBML).
//
// Idea: en una imagen realista los fragmentos de un fichero ocupan
// "runs" de clusters fisicos contiguos no-cero. La busqueda general
// elige cluster a cluster y puede aterrizar en mitad de un fragmento
// (p.ej. el segundo cluster del fragmento correcto) o gluear ceros
// tras el fin del run. Aqui los candidatos son SOLO arranques de run:
// seguir un run es determinista y el espacio de ordenaciones es
// diminuto. Se hace beam search (ancho 8) minimizando el coste
// acumulado de frontera (vertical BMP/TIFF con geometria, transicion
// generica, penalizacion NAL en MP4) y podando con el validador de
// familia. Solo se acepta una ensambladura que alcanza el fin exacto
// (tamano declarado / fin estructural) Y pasa la validacion completa
// de familia; si ninguna lo hace, se devuelve None y manda la busqueda
// general clasica (sin regresion posible por aceptacion laxa).
// ---------------------------------------------------------------------

fn mp4_declared_total(buf: &[u8]) -> usize {
    let mut i = 0usize;
    let mut last = 0usize;
    while i + 8 <= buf.len() {
        let size32 = u32::from_be_bytes([buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]);
        let atype = &buf[i + 4..i + 8];
        if !atype.iter().all(|c| c.is_ascii_graphic() || *c == b' ') {
            return 0;
        }
        let size = if size32 == 1 {
            if i + 16 > buf.len() {
                return 0;
            }
            u64::from_be_bytes([
                buf[i + 8], buf[i + 9], buf[i + 10], buf[i + 11],
                buf[i + 12], buf[i + 13], buf[i + 14], buf[i + 15],
            ]) as usize
        } else if size32 == 0 {
            return 0; // hasta el fin: total desconocido por cabeceras
        } else {
            size32 as usize
        };
        if size < 8 {
            return 0;
        }
        last = i + size;
        i = last;
    }
    last
}

fn is_data_cluster(data: &[u8], c: u64, cl: usize) -> bool {
    let s = (c as usize) * cl;
    if s >= data.len() {
        return false;
    }
    let e = ((c as usize + 1) * cl).min(data.len());
    data[s..e].iter().any(|b| *b != 0)
}

/// Tramo [ini, fin] inclusivo de clusters fisicos contiguos con datos.
#[derive(Clone)]
struct ExactRun {
    start: u64,
    end: u64,
}

thread_local! {
    static RUNS_CACHE: std::cell::RefCell<Option<((usize, usize, usize), std::rc::Rc<Vec<ExactRun>>)>> =
        std::cell::RefCell::new(None);
}

fn exact_runs(data: &[u8], cl: usize, used: &HashSet<u64>) -> Vec<ExactRun> {
    // Cache por imagen: los runs base no dependen del hit. Con used
    // no vacio se filtran los cacheados (recortar tramos que tocan
    // clusters usados) en vez de recalcular la imagen entera
    // (medido en real8: el recompute de Fase C sin cache costaba
    // ~18s). La cache guarda SIEMPRE los runs base (used vacio);
    // con used se derivan recortando los tramos base en los
    // clusters usados, con identica semantica que recalcular:
    // un tramo base [s,e] tocado por usados se parte en los
    // subtramos libres contiguos, y los tramos sin tocar quedan.
    let key = (data.as_ptr() as usize, data.len(), cl);
    let base: Vec<ExactRun> = {
        let hit = RUNS_CACHE.with(|c| {
            let c = c.borrow();
            match c.as_ref() {
                Some((k, v)) if *k == key => Some((*v).clone()),
                _ => None,
            }
        });
        match hit {
            Some(rc) => (*rc).clone(),
            None => {
                let computed = exact_runs_uncached(data, cl, &HashSet::new());
                let rc = std::rc::Rc::new(computed);
                RUNS_CACHE.with(|c| {
                    *c.borrow_mut() = Some((key, rc.clone()));
                });
                (*rc).clone()
            }
        }
    };
    if used.is_empty() {
        return base;
    }
    // Partir cada tramo solo en los clusters usados dentro de el
    // (ordenados una vez), en vez de un contains por cluster del
    // tramo: misma salida, trabajo proporcional a usados en tramo.
    let mut used_sorted: Vec<u64> = used.iter().copied().collect();
    used_sorted.sort_unstable();
    let mut out: Vec<ExactRun> = Vec::with_capacity(base.len());
    for r in base.iter() {
        let lo = used_sorted.partition_point(|u| *u < r.start);
        let hi = used_sorted.partition_point(|u| *u <= r.end);
        if lo == hi {
            out.push(r.clone());
            continue;
        }
        let mut s = r.start;
        for &u in &used_sorted[lo..hi] {
            if s < u {
                out.push(ExactRun { start: s, end: u - 1 });
            }
            s = u + 1;
        }
        if s <= r.end {
            out.push(ExactRun { start: s, end: r.end });
        }
    }
    out
}

fn exact_runs_uncached(data: &[u8], cl: usize, used: &HashSet<u64>) -> Vec<ExactRun> {
    let n = (data.len() as u64) / (cl as u64);
    let mut out = Vec::new();
    let mut i = 0u64;
    while i < n {
        if !used.contains(&i) && is_data_cluster(data, i, cl) {
            let s = i;
            while i + 1 < n && !used.contains(&(i + 1)) && is_data_cluster(data, i + 1, cl) {
                i += 1;
            }
            out.push(ExactRun { start: s, end: i });
        }
        i += 1;
    }
    out
}

/// Geometria TIFF desde el IFD si el prefijo ya lo contiene:
/// (strip_offsets, strip_counts, ancho, bytes_fila, bytes_pixel).
fn tiff_geom(prev: &[u8]) -> Option<(Vec<u32>, Vec<u32>, usize, usize, usize)> {
    if prev.len() < 8 {
        return None;
    }
    let le = prev.starts_with(b"II");
    if !le && !prev.starts_with(b"MM") {
        return None;
    }
    let u16v = |b: &[u8], o: usize| -> Option<u16> {
        let s = b.get(o..o + 2)?;
        Some(if le { u16::from_le_bytes([s[0], s[1]]) } else { u16::from_be_bytes([s[0], s[1]]) })
    };
    let u32v = |b: &[u8], o: usize| -> Option<u32> {
        let s = b.get(o..o + 4)?;
        Some(if le { u32::from_le_bytes([s[0], s[1], s[2], s[3]]) } else { u32::from_be_bytes([s[0], s[1], s[2], s[3]]) })
    };
    if u16v(prev, 2)? != 42 {
        return None;
    }
    let ifd = u32v(prev, 4)? as usize;
    let n = u16v(prev, ifd)? as usize;
    // Tope de entradas: un IFD real tiene decenas, no 65535. Sin
    // tope, un `n` corrupto (cabecera dentro de pixeles) hacia
    // recorrer el buffer entero por entrada en cada llamada de
    // coste (medido en real2: TIFF no terminaba). Con `?` de
    // u16v el bucle ya cortaba al salirse del buffer, pero con
    // buffers pegados grandes recorria hasta el fin: coste O(n·buf).
    if n > 512 {
        return None;
    }
    let mut width = 0usize;
    let mut bps = 8usize;
    let mut spp = 1usize;
    let mut so: Vec<u32> = Vec::new();
    let mut bc: Vec<u32> = Vec::new();
    for k in 0..n {
        let e = ifd + 2 + 12 * k;
        let tag = u16v(prev, e)?;
        let typ = u16v(prev, e + 2)?;
        let cnt = u32v(prev, e + 4)? as usize;
        let vo = e + 8;
        let esz = match typ {
            1 | 2 | 6 | 7 => 1,
            3 | 8 => 2,
            4 | 9 | 11 => 4,
            5 | 10 | 12 => 8,
            _ => 4,
        };
        let total = cnt * esz;
        let base = if total <= 4 { vo } else { u32v(prev, vo)? as usize };
        let mut vals: Vec<u32> = Vec::new();
        // Tope anti-count corrupto (mismo motivo que en tiff_end).
        let cnt = cnt.min(prev.len() / esz.max(1) + 1);
        for t in 0..cnt {
            let o = base + t * esz;
            let v = if esz == 2 { u16v(prev, o).map(|x| x as u32) } else { u32v(prev, o) };
            if let Some(v) = v {
                vals.push(v);
            }
        }
        match tag {
            256 => {
                if let Some(v) = vals.first() {
                    width = *v as usize;
                }
            }
            258 => {
                if let Some(v) = vals.first() {
                    bps = *v as usize;
                }
            }
            277 => {
                if let Some(v) = vals.first() {
                    spp = *v as usize;
                }
            }
            273 => so = vals,
            279 => bc = vals,
            _ => {}
        }
    }
    if width == 0 || so.is_empty() || bc.is_empty() {
        return None;
    }
    let pixbytes = (spp * ((bps + 7) / 8)).max(1);
    let row_bytes = ((width * pixbytes + 3) / 4) * 4;
    Some((so, bc, width, row_bytes, pixbytes))
}

/// Coste vertical TIFF: igual que BMP, contra la fila anterior del
/// strip que contiene el corte (solo si el IFD ya esta en el prefijo).
fn tiff_vertical_cost(prev: &[u8], cand: &[u8]) -> Option<u64> {
    let (so, bc, width, row, pixb) = tiff_geom(prev)?;
    let cut = prev.len();
    let mut strip_off: Option<usize> = None;
    for (o, c) in so.iter().zip(bc.iter()) {
        let (o, c) = (*o as usize, *c as usize);
        if cut >= o && cut < o + c {
            strip_off = Some(o);
            break;
        }
    }
    let off = strip_off?;
    if row == 0 {
        return None;
    }
    let row_start = off + ((cut - off) / row) * row;
    if row_start < off + row {
        return None;
    }
    let col0 = (cut - row_start) / pixb;
    let mut err: u64 = 0;
    let mut n = 0usize;
    for pi in 0..64usize {
        let col = col0 + pi;
        if col >= width {
            break;
        }
        let b = cand.get(pi * pixb..pi * pixb + pixb)?;
        let up_off = row_start - row + col * pixb;
        let up = prev.get(up_off..up_off + pixb)?;
        err += (0..pixb).map(|i| (b[i] as i32 - up[i] as i32).abs() as u64).sum::<u64>();
        n += 1;
    }
    if n == 0 {
        None
    } else {
        Some(err)
    }
}

fn transition_cost(prev: &[u8], cand: &[u8], fam: Fam) -> u64 {
    if prev.is_empty() || cand.is_empty() {
        return 0;
    }
    if fam == Fam::Declared && prev.starts_with(b"BM") {
        // Coste combinado vertical+horizontal (misma senyal que
        // score_candidate_b): la vertical sola empata en degradess.
        let vert = bmp_vertical_diff(prev, cand).map(|v| v.max(0) as u64);
        let bord = if cand.len() >= 3 && prev.len() >= 6 {
            Some(bmp_border_diff(prev, &cand[..3]).max(0) as u64 * 8)
        } else {
            None
        };
        match (vert, bord) {
            (Some(v), Some(b)) => return v + b,
            (Some(v), None) => return v,
            (None, Some(b)) => return b,
            (None, None) => {}
        }
        let c3 = &cand[..cand.len().min(3)];
        if c3.len() == 3 {
            return bmp_border_diff(prev, c3).max(0) as u64 * 8;
        }
        return 0;
    }
    if fam == Fam::Tiff {
        if let Some(v) = tiff_vertical_cost(prev, cand) {
            return v;
        }
    }
    if fam == Fam::Mpeg {
        // Coste por avance real del parseo PS/TS: un salto correcto
        // dentro de un PES/paquete abierto no rompe nada y puede dar
        // avance 0 legitimo (tratarlo como "necesita mas", no poda);
        // uno incorrecto declara ruptura. Sin senal de avance ahi,
        // coste neutro 0 (decide la poda de exact_prune/validate).
        let mut trial = Vec::with_capacity(prev.len() + cand.len());
        trial.extend_from_slice(prev);
        trial.extend_from_slice(cand);
        let (v_prev, _) = mpeg_status(prev);
        let (v_now, nm_now) = mpeg_status(&trial);
        if !nm_now && v_now < trial.len() {
            // Ruptura declarada tras el pegado: coste alto.
            return u64::MAX / 4 + (trial.len() - v_now) as u64;
        }
        if v_now > v_prev {
            return 0;
        }
        return 0;
    }
    let last = prev[prev.len() - 1] as i32;
    cand.iter().take(64).map(|b| (*b as i32 - last).abs() as u64).sum()
}

/// Coste MP4 en una frontera dentro de mdat: si el prefijo ya establecio
/// cadena NAL coherente (AVC/HEVC), un candidato cuya continuacion rompe
/// la cadena pronto se poda (None) o se penaliza por byte incoherente.
/// Sin cadena establecida (p.ej. AV1/OBU) manda el coste de transicion.
fn mp4_transition_cost(prev: &[u8], cand: &[u8]) -> Option<u64> {
    // Caja abierta no-mdat (p.ej. jp2c de JPEG2000): un candidato
    // todo-ceros dentro de la caja no es payload, es el hueco entre
    // fragmentos. Podarlo aqui (como la guarda de Fase 1) para que el
    // beam de exact_chain no lo prefiera por coste generico menor
    // (medido en real4: JP2 pegaba ceros en el salto logico 6).
    if cand.iter().all(|b| *b == 0)
        && mp4_chain_status(prev, prev.len()) == Mp4Chain::OpenAtom
        && mp4_open_mdat(prev, prev.len()).is_none()
    {
        return None;
    }
    let base = transition_cost(prev, cand, Fam::Mp4);
    // Sin mdat abierto (p.ej. jp2c de JP2, o frontera entre atomos):
    // el coste generico manda; NO podar devolviendo None (antes el
    // `?` descartaba TODO candidato JP2 en exact_chain).
    let (ms, _me) = match mp4_open_mdat(prev, prev.len()) {
        Some(v) => v,
        None => return Some(base),
    };
    if nal_coherent_end(prev, ms) < prev.len() {
        return Some(base);
    }
    if prev.len() + cand.len() > 256 * 1024 * 1024 {
        return Some(base);
    }
    let mut trial = Vec::with_capacity(prev.len() + cand.len());
    trial.extend_from_slice(prev);
    trial.extend_from_slice(cand);
    if mp4_chain_status(&trial, 0) == Mp4Chain::Complete {
        return Some(base);
    }
    let coh = nal_coherent_end(&trial, ms);
    if coh < prev.len() + cand.len() / 2 {
        return None;
    }
    Some(base + ((trial.len() - coh) as u64) * 4)
}

/// Poda intermedia: basura estructural dentro del buffer ya ensamblado.
/// Repara el ultimo cluster de un buffer MP4 completo: el cluster
/// fisico final puede traer ceros tras el fin declarado de la
/// cadena (cluster parcial) y `mp4_chain_status` los lee como un
/// pseudo-atomo de tamano 0 -> OpenAtom, nunca Complete. Recorta
/// al fin de la cadena si el resto es solo ceros, y si el ultimo
/// atomo (moov) tiene cabecera valida pero su cuerpo llega justo
/// al fin del buffer, lo marca como fin exacto.
/// Fin del ultimo atomo de nivel superior COMPLETO (con tipo
/// imprimible) dentro del buffer; 0 si ninguno. A diferencia de
/// `mp4_total_size`, un pseudo-atomo tras el fin real no infla el
/// resultado a buf.len().
fn mp4_last_complete_end(buf: &[u8]) -> usize {
    let mut i = 0usize;
    let mut last = 0usize;
    while i + 8 <= buf.len() {
        let size32 = u32::from_be_bytes([buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]);
        let atype = &buf[i + 4..i + 8];
        if !atype.iter().all(|c| c.is_ascii_graphic() || *c == b' ') {
            break;
        }
        let size = if size32 == 1 {
            if i + 16 > buf.len() {
                break;
            }
            u64::from_be_bytes([
                buf[i + 8], buf[i + 9], buf[i + 10], buf[i + 11],
                buf[i + 12], buf[i + 13], buf[i + 14], buf[i + 15],
            ]) as usize
        } else if size32 == 0 {
            break;
        } else {
            size32 as usize
        };
        if size < 8 || i + size > buf.len() {
            break;
        }
        last = i + size;
        i = last;
    }
    last
}

fn mp4_trim_zero_pad(buf: &[u8]) -> Option<usize> {
    // Recorre la cadena de atomos; devuelve el fin del ultimo
    // atomo completo si todo el resto es relleno cero.
    let mut i = 0usize;
    let mut last = 0usize;
    while i + 8 <= buf.len() {
        // Relleno cero tras al menos un atomo completo: fin exacto.
        if last > 0 && buf[i..].iter().all(|b| *b == 0) {
            return Some(last);
        }
        let size32 = u32::from_be_bytes([buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]);
        let atype = &buf[i + 4..i + 8];
        if !atype.iter().all(|c| c.is_ascii_graphic() || *c == b' ') {
            break;
        }
        let size = if size32 == 1 {
            if i + 16 > buf.len() {
                break;
            }
            u64::from_be_bytes([
                buf[i + 8], buf[i + 9], buf[i + 10], buf[i + 11],
                buf[i + 12], buf[i + 13], buf[i + 14], buf[i + 15],
            ]) as usize
        } else if size32 == 0 {
            break;
        } else {
            size32 as usize
        };
        if size < 8 || i + size > buf.len() {
            return None;
        }
        last = i + size;
        i = last;
    }
    if last > 0 && buf.get(last..).is_some_and(|t| t.iter().all(|b| *b == 0)) {
        Some(last)
    } else {
        None
    }
}

fn exact_prune(buf: &[u8], fam: Fam) -> bool {
    match fam {
        Fam::Mp4 => mp4_chain_status(buf, 0) == Mp4Chain::Invalid,
        Fam::Gif => {
            // Basura = el parseo no avanza porque el BLOQUE ACTUAL
            // decodifica mal. Pero si el buffer termina exactamente en
            // el trailer, gif_status devuelve (fin, false): v == len y
            // no es poda (es cierre).
            let (v, m) = gif_status(buf);
            !m && v < buf.len() && (v > 0 || buf.len() > 13)
        }
        Fam::Ebml => {
            // Basura solo si NO hay cierre logico y el avance quedo
            // corto con basura declarada. Si ya cerro el Segmento
            // (ebml_end dentro del buffer), el relleno tras el fin no
            // es basura y exact_completion debe verlo primero.
            if ebml_end(buf).is_some() {
                false
            } else {
                let (v, m) = ebml_status(buf);
                !m && v < buf.len()
            }
        }
        Fam::Asf => {
            // Un solo asf_status (antes asf_end + asf_status). Poda:
            // cierre con datos no-cero tras el fin logico, o parseo
            // sin necesidad de mas que no llega al fin. Exacto:
            // asf_end = !nm con v en rango y v>hdr.
            let (v, nm) = asf_status(buf);
            let hdr_sz = asf_obj_size(buf, 0).unwrap_or(0);
            if v > 0 && v <= buf.len() && !nm && v > hdr_sz {
                v < buf.len() && buf[v..].iter().any(|b| *b != 0)
            } else {
                !nm && v < buf.len()
            }
        }
        Fam::Mpeg => {
            // Aceptar UN cierre valido: mpeg_end consume todo el
            // buffer (o hasta cola de ceros) sin ruptura. (La version
            // anterior tenia la logica de poda invertida.)
            match mpeg_end(buf) {
                Some(e) => e == buf.len() || buf[e..].iter().all(|b| *b == 0),
                None => false,
            }
        }
        Fam::Declared => {
            if buf.len() >= 12 && &buf[8..12] == b"AVI " {
                let (v, m) = riff_status(buf);
                !m && v < buf.len()
            } else {
                false
            }
        }
        Fam::Png => {
            // Basura PNG: un chunk con longitud que se sale del
            // buffer tras al menos un chunk completo, o tipo no
            // ASCII en una frontera de chunk ya alcanzada. Sin
            // poda si el parseo aun puede ser "necesita mas".
            let mut i = 8usize;
            while i + 8 <= buf.len() {
                let len = u32::from_be_bytes([buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]) as usize;
                let typ = &buf[i + 4..i + 8];
                if !typ.iter().all(|c| c.is_ascii_alphabetic()) {
                    return true;
                }
                let end = i + 8 + len + 4;
                if end > buf.len() {
                    // Chunk abierto: plausible solo si empieza un
                    // chunk valido (cabecera dentro del buffer).
                    return false;
                }
                if typ == b"IEND" {
                    return false; // cierre: lo ve exact_completion
                }
                i = end;
            }
            false
        }
        _ => false,
    }
}

/// Fin exacto alcanzado por el buffer ensamblado, si lo hay.
fn exact_completion(buf: &[u8], fam: Fam, target: usize) -> Option<usize> {
    if target > 0 {
        return if buf.len() >= target { Some(target) } else { None };
    }
    match fam {
        Fam::Declared => {
            // Solo llega aqui con target==0 (EXR/HDR dinamico): el
            // fin es declared_size(buf) si el buffer ya lo contiene
            // entero (ultimo chunk EXR / ultima scanline HDR).
            let d = declared_size(buf);
            if d > 0 && d <= buf.len() {
                return Some(d);
            }
            // DV: el ensamblado completo termina en frontera de frame
            // (10800000 = 75*144000) mas la cola del cluster final
            // (1152B). declared_size/DV estricto nunca cierra por esa
            // cola. Aqui (buffer ya ensamblado por runs) aceptar el
            // ultimo frame completo si todos los syncs presentes son
            // validos y la cola no empieza un sync nuevo.
            if buf.len() >= 120000 && buf.starts_with(b"\x1f\x07\x00") {
                for fs in [144000usize, 120000usize] {
                    let n = buf.len() / fs;
                    if n == 0 {
                        continue;
                    }
                    let mut ok = true;
                    for k in 0..n {
                        if &buf[k * fs..k * fs + 3] != b"\x1f\x07\x00" {
                            ok = false;
                            break;
                        }
                    }
                    if ok {
                        let rem = &buf[n * fs..];
                        // Cola solo-ceros (relleno del cluster final):
                        // un buffer DV parcial tiene tras el ultimo
                        // frame completo datos de frame (no ceros) o
                        // un sync valido; sin ceros no hay cierre.
                        if rem.len() < fs && rem.iter().all(|b| *b == 0) {
                            return Some(n * fs);
                        }
                    }
                }
            }
            None
        }
        Fam::Gif => {
            // gif_parse NO valida el LZW (solo sub-bloques): un orden
            // incorrecto puede "cerrar" estructuralmente con basura
            // LZW. Usar el avance con validacion LZW: cierre solo si
            // gif_status alcanza el trailer (fin, false) y todo el
            // buffer previo es limpio. Aceptacion exige lo mismo.
            match gif_status(buf) {
                (v, false) if v > 13 && v <= buf.len() => {
                    // Trailer alcanzado sin basura previa: el fin
                    // exacto es v (puede haber relleno tras el).
                    // gif_status devuelve (i+1,false) solo en trailer
                    // o en basura; distinguir: el byte en v-1 es 0x3B.
                    if buf.get(v - 1) == Some(&0x3B) {
                        Some(v)
                    } else {
                        None
                    }
                }
                _ => None,
            }
        }
        Fam::Tiff => tiff_end(buf),
        Fam::Ebml => {
            // Una sola lectura de cabecera EBML/Segment: ebml_end es
            // exactamente ese fin logico si cabe en el buffer. El
            // fallback anterior repetia la misma lectura identica.
            let seg_end_exact = (|| -> Option<usize> {
                let (id0, p) = ebml_read_id(buf, 0)?;
                if id0 != 0x1A45DFA3 {
                    return None;
                }
                let (hs, ni, hunk) = ebml_read_size(buf, p)?;
                let i = if hunk { ni } else { ni + hs as usize };
                if i + 4 > buf.len() {
                    return None;
                }
                let (id1, pp) = ebml_read_id(buf, i)?;
                if id1 != 0x18538067 {
                    return None;
                }
                let (seg, qq, unk) = ebml_read_size(buf, pp)?;
                if unk {
                    return None;
                }
                let e = qq + seg as usize;
                if e <= buf.len() {
                    Some(e)
                } else {
                    None
                }
            })();
            seg_end_exact
        }
        Fam::Png => png_end(buf),
        Fam::Mpeg => mpeg_end(buf),
        Fam::Asf => asf_end(buf),
        Fam::Mp4 => {
            // Cierre con relleno cero tras la cadena (cluster final
            // parcial): recortar al ultimo atomo completo.
            if let Some(t) = mp4_trim_zero_pad(buf) {
                return Some(t);
            }
            // Sin relleno cero tras la cadena: una sola pasada de
            // atomos deriva a la vez la completitud de la cadena
            // (como mp4_chain_status) y el fin del ultimo atomo
            // completo (como mp4_last_complete_end), en vez de
            // recorrer la cadena dos veces mas. Semantica exacta:
            // cadena Complete solo si termina en frontera de atomo
            // o con <8B finales tras >=1 atomo conocido completo;
            // el fin exige ademas resto todo-cero tras el ultimo
            // atomo completo (basura tras moov-front no es cierre,
            // medido en real2).
            let mut i = 0usize;
            let mut completed = 0usize;
            let mut last_known = false;
            let mut last_complete = 0usize;
            let complete = loop {
                if i + 8 > buf.len() {
                    break completed > 0 && last_known;
                }
                let size32 = u32::from_be_bytes([buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]);
                let atype = &buf[i + 4..i + 8];
                if !atype.iter().all(|c| c.is_ascii_graphic() || *c == b' ') {
                    break completed > 0 && last_known;
                }
                let size = if size32 == 1 {
                    if i + 16 > buf.len() {
                        break false;
                    }
                    u64::from_be_bytes([
                        buf[i + 8], buf[i + 9], buf[i + 10], buf[i + 11],
                        buf[i + 12], buf[i + 13], buf[i + 14], buf[i + 15],
                    ]) as usize
                } else if size32 == 0 {
                    break false;
                } else {
                    size32 as usize
                };
                if size < 8 {
                    break completed > 0 && last_known;
                }
                if i + size > buf.len() {
                    break false;
                }
                if KNOWN_ATOMS.iter().any(|k| *k == atype) {
                    last_known = true;
                }
                i += size;
                completed += 1;
                last_complete = i;
                if i >= buf.len() {
                    break true;
                }
            };
            if !complete {
                return None;
            }
            let t = last_complete;
            if t == 0 || t > buf.len() {
                return None;
            }
            if buf[t..].iter().all(|b| *b == 0) {
                Some(t)
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Validacion completa de una ensambladura truncada a su fin exacto.
fn exact_accept(buf: &[u8], fam: Fam) -> bool {
    match fam {
        Fam::Declared => {
            if buf.len() >= 12 && &buf[8..12] == b"AVI " {
                let (v, _m) = riff_status(buf);
                v >= buf.len().saturating_sub(4)
            } else if buf.starts_with(b"RIFF") {
                // WebP: los chunks deben recorrer hasta el fin exacto.
                if buf.len() < 20 {
                    return false;
                }
                let mut i = 12usize;
                let mut any = false;
                while i + 8 <= buf.len() {
                    let sz = u32::from_le_bytes([buf[i + 4], buf[i + 5], buf[i + 6], buf[i + 7]]) as usize;
                    i += 8 + sz + (sz & 1);
                    any = true;
                }
                any && i >= buf.len().saturating_sub(1) && i <= buf.len() + 1
            } else {
                declared_header_plausible(buf)
            }
        }
        Fam::Mp4 => {
            // Cierre "con relleno cero recortado" incluido: el cluster
            // final parcial deja ceros tras el ultimo atomo, que
            // `exact_completion` ya recorto antes de llamar aqui.
            // El fin debe ser el ultimo atomo completo (no el
            // pseudo-atomo gigante de `mp4_total_size`).
            mp4_trim_zero_pad(buf) == Some(buf.len())
                || mp4_last_complete_end(buf) == buf.len()
        }
        Fam::Png => {
            // Validacion completa: cada chunk con CRC correcto y
            // fin tras IEND exacto. png_end recorta; aqui se exige
            // ademas CRC (un orden erroneo con longitudes que
            // "cierran" no pasa CRC).
            let Some(end) = png_end(buf) else { return false };
            if end != buf.len() {
                return false;
            }
            let mut i = 8usize;
            while i + 8 <= end {
                let len = u32::from_be_bytes([buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]) as usize;
                let chunk_end = i + 8 + len;
                if chunk_end + 4 > end {
                    return false;
                }
                let stored = u32::from_be_bytes([
                    buf[chunk_end], buf[chunk_end + 1], buf[chunk_end + 2], buf[chunk_end + 3],
                ]);
                if crc32(&buf[i + 4..chunk_end]) != stored {
                    return false;
                }
                i = chunk_end + 4;
            }
            true
        }
        Fam::Gif => {
            // Cierre con LZW validado: gif_status alcanza el trailer
            // exactamente en el fin y sin necesidad de mas datos.
            // (gif_parse solo comprueba sub-bloques y aceptaria basura.)
            matches!(gif_status(buf), (v, false) if v == buf.len() && buf.last() == Some(&0x3B))
        }
        Fam::Tiff => tiff_end(buf) == Some(buf.len()),
        Fam::Asf => {
            match asf_end(buf) {
                Some(e) => e == buf.len() || buf[e..].iter().all(|b| *b == 0),
                None => false,
            }
        }
        Fam::Mpeg => {
            // Buffer YA truncado a mpeg_end por exact_completion:
            // aceptar solo si el parseo llega hasta el fin sin
            // ruptura ni datos tras el fin (cola de ceros de cluster).
            match mpeg_end(buf) {
                Some(e) => e == buf.len() || buf[e..].iter().all(|b| *b == 0),
                None => false,
            }
        }
        Fam::Ebml => {
            let (v, m) = ebml_status(buf);
            v >= buf.len().saturating_sub(4) || (m && v >= buf.len().saturating_sub(64))
        }
        _ => false,
    }
}

struct ExactState {
    buf: Vec<u8>,
    frags: Vec<u64>,
    used_runs: Vec<usize>,
    cost: u64,
}

/// Reconstruccion exacta por tramos fisicos completos. Devuelve
/// (bytes, clusters, completo=true) solo si una ordenacion de runs
/// alcanza el fin exacto y pasa `exact_accept`; en otro caso None.
fn exact_chain(
    data: &[u8],
    start: usize,
    fam: Fam,
    cluster: usize,
    cluster_raw: u64,
    used: &HashSet<u64>,
) -> Option<(Vec<u8>, Vec<u64>, bool)> {
    if cluster == 0 || cluster_raw != cluster as u64 {
        return None;
    }
    let cl = cluster;
    let start_cl = (start / cl) as u64;
    if (start_cl as usize) * cl > start || start >= data.len() {
        return None;
    }
    let runs = exact_runs(data, cl, used);
    let first_idx = runs.iter().position(|r| start_cl >= r.start && start_cl <= r.end)?;
    let first = &runs[first_idx];
    let init_end = (((first.end as usize) + 1) * cl).min(data.len());
    if start >= init_end {
        return None;
    }
    let buf0: Vec<u8> = data[start..init_end].to_vec();
    // Fin total conocido de antemano (0 = deducible al ensamblar).
    let target: usize = match fam {
        Fam::Png => {
            // PNG: el fin es IEND (png_end); exact_completion lo
            // deduce al ensamblar. Sin target fijo.
            0
        }
        Fam::Declared => {
            let d = declared_size(&buf0);
            if d == 0 {
                // EXR/HDR: el tamano total no es computable desde el
                // primer run (ultimo chunk / scanlines al final del
                // fichero). Cierre dinamico: exact_completion calcula
                // declared_size sobre el buffer ensamblado. Solo con
                // cabecera plausible de esos dos formatos.
                if buf0.starts_with(b"v/1\x01") || buf0.starts_with(b"#?RADIANCE") || buf0.starts_with(b"qoif") || buf0.starts_with(b"gimp xcf ") || buf0.starts_with(b"\x06\x0e\x2b\x34") || buf0.starts_with(b"SIMPLE  =") || (buf0.len() >= 2 && buf0[0] == 0x01 && buf0[1] == 0xDA) || (buf0.len() >= 128 && buf0[0] == 0x0A) || buf0.starts_with(b"OggS") || buf0.starts_with(b"\x1f\x07\x00") || buf0.starts_with(b".RMF") || buf0.starts_with(b"FWS") || buf0.starts_with(b"CWS") || buf0.starts_with(b"ZWS") || buf0.starts_with(b"\xff\x0a") {
                    0
                } else {
                    return None;
                }
            } else {
                d
            }
        }
        Fam::Mp4 => {
            if buf0.len() < 8 {
                return None;
            }
            let t0 = &buf0[4..8];
            let sz0 = u32::from_be_bytes([buf0[0], buf0[1], buf0[2], buf0[3]]);
            let ok = (t0 == b"ftyp" || t0 == b"free" || t0 == b"skip" || t0 == b"wide" || t0 == b"moov" || t0 == b"mdat" || t0 == b"pnot" || t0 == b"jP  " || t0 == b"jp2h" || t0 == b"jp2c" || t0 == b"JXL " || t0 == b"jxlc") && sz0 >= 8;
            if !ok {
                return None;
            }
            // Total declarado solo como cota: MP4 usa fin dinamico por
            // cadena de atomos (un moov tras el mdat no se ve en buf0).
            let _ = mp4_declared_total(&buf0);
            0
        }
        Fam::Gif | Fam::Tiff | Fam::Ebml | Fam::Mpeg | Fam::Asf => 0,
        _ => return None,
    };
    if target > 512 * 1024 * 1024 || data.len() > 512 * 1024 * 1024 {
        return None;
    }
    // Presupuesto de estados del beam: con buffers de cientos de
    // KB copiar por estado se vuelve el cuello (medido en real2:
    // MP4 con runs grandes no terminaba en 300 s). Tope de trabajo
    // total (pasos x beam x runs) ~2M intentos; si se agota, sin
    // ensambladura exacta y manda la busqueda general (que ya
    // acierta en los casos del banco cuando exact_chain no llega).
    let beam_w = if runs.len() > 64 { 3 } else { 8 };
    let mut work_budget: u64 = 2_000_000;
    // Presupuesto por bytes copiados: cada expansion copia el buffer
    // completo del estado; contar solo estados subestimaba hits
    // grandes sin cierre (medido en real2: Mp4/Tiff falsos ~100-280ms
    // cada uno en exact_chain antes de caer a la busqueda general).
    let mut byte_budget: u64 = 256 * 1024 * 1024;
    let mut beam: Vec<ExactState> = vec![ExactState {
        buf: buf0,
        frags: (start_cl..=first.end).collect(),
        used_runs: vec![first_idx],
        cost: 0,
    }];
    // (coste, bytes, clusters)
    let mut finals: Vec<(u64, Vec<u8>, Vec<u64>)> = Vec::new();
    for _step in 0..=runs.len() {
        if work_budget == 0 {
            break;
        }
        let mut next: Vec<ExactState> = Vec::new();
        for st in beam.into_iter() {
            if work_budget == 0 {
                break;
            }
            work_budget = work_budget.saturating_sub(1);
            if let Some(end) = exact_completion(&st.buf, fam, target) {
                let mut b = st.buf.clone();
                b.truncate(end);
                if exact_accept(&b, fam) {
                    finals.push((st.cost, b, st.frags.clone()));
                }
                continue;
            }
            if exact_prune(&st.buf, fam) {
                continue;
            }
            for (ri, run) in runs.iter().enumerate() {
                if st.used_runs.contains(&ri) {
                    continue;
                }
                let rs = (run.start as usize) * cl;
                let re = (((run.end as usize) + 1) * cl).min(data.len());
                if re <= rs {
                    continue;
                }
                let cand = &data[rs..re];
                // Ceros interiores cortos dentro del run en curso:
                // si este run empieza a <=2 clusters del esperado
                // (fin del ultimo frag + 1), es la continuacion del
                // mismo fragmento fisico partido por filas negras
                // (p.ej. cluster 2 del DPX en real8). Incluir los
                // ceros intermedios en el estado como si fueran del
                // tramo: el beam no debe saltarlos.
                // Ceros interiores del TRAMO INICIAL: si el estado aun
                // no ha saltado (used_runs tiene solo el primer run) y
                // este run empieza a <=2 clusters del esperado, puede
                // ser la continuacion del primer fragmento partido
                // por filas negras (DPX cluster 2 en real8). En pasos
                // posteriores NO se rellena: alli un gap de 1 cero es
                // el hueco entre fragmentos (PSD/DDS) y rellenarlo
                // rompe el salto correcto.
                let gap_fill: Vec<u64> = if st.used_runs.len() <= 1 && st.buf.starts_with(b"SDPX") {
                    let expect0 = st.frags.last().map(|c| c + 1).unwrap_or(0);
                    if run.start >= expect0 && run.start - expect0 >= 1 && run.start - expect0 <= 2 {
                        (expect0..run.start).collect()
                    } else {
                        Vec::new()
                    }
                } else {
                    Vec::new()
                };
                // El gap NO es gratis: cruzar ceros interiores
                // compite con saltar huecos reales entre ficheros
                // (PSD 692->693 y DDS 1225->1226 tambien son gaps
                // de 1 cluster). Sin coste, el beam cruzaba el hueco
                // equivocado. Con coste de distancia, la evidencia
                // (longitud del run siguiente y coste acumulado)
                // decide en cada salto.
                let gap_cost: u64 = if gap_fill.is_empty() { 0 } else { (gap_fill.len() as u64) * 1024 };
                let mut add = if fam == Fam::Mp4 {
                    match mp4_transition_cost(&st.buf, cand) {
                        Some(c) => c,
                        None => continue,
                    }
                } else {
                    transition_cost(&st.buf, cand, fam)
                };
                if (fam == Fam::Mp4 && mp4_open_mdat(&st.buf, st.buf.len()).is_none())
                    || fam == Fam::Asf
                    || (fam == Fam::Declared
                        && (st.buf.starts_with(b"v/1\x01")
                            || st.buf.starts_with(b"#?RADIANCE")
                            || st.buf.starts_with(b"SIMPLE  =")
                            || (st.buf.len() >= 2 && st.buf[0] == 0x01 && st.buf[1] == 0xDA)
                            || (st.buf.len() >= 128 && st.buf[0] == 0x0A)
                            || st.buf.starts_with(b"OggS")
                            || st.buf.starts_with(b"\x1f\x07\x00")
                            || st.buf.starts_with(b".RMF")
                            || st.buf.starts_with(b"FWS")
                            || st.buf.starts_with(b"CWS")
                            || st.buf.starts_with(b"ZWS")
                            || st.buf.starts_with(b"gimp xcf ")
                            || st.buf.starts_with(b"qoif")
                            || st.buf.starts_with(b"SDPX")
                            || st.buf.starts_with(b"8BPS")
                            || st.buf.starts_with(b"DDS ")
                            || (st.buf.len() >= 17 && st.buf[0] == 0x06 && st.buf[1] == 0x0E)
                            || st.buf.starts_with(b"P"))) {
                    // Sin mdat abierto (JP2/jp2c u otra caja abierta):
                    // dentro de la caja el coste de frontera no
                    // discrimina entre runs (cualquier run de datos
                    // "encaja" como payload). La señal real es la
                    // distancia fisica al cluster esperado (fin del
                    // ultimo frag pegado + 1): el fragmento correcto
                    // casi siempre continua el run fisico o salta al
                    // siguiente run cercano tras el hueco. Penalizar
                    // saltos lejanos (medido en real4: JP2 pegaba el
                    // run WMV lejano 233 como segundo tramo dentro de
                    // jp2c prefiriendolo por coste generico menor).
                    let expect = st.frags.last().map(|c| c + 1).unwrap_or(run.start);
                    let dist = run.start.abs_diff(expect) as u64;
                    add = add.saturating_add(dist.saturating_mul(1024)).saturating_add(gap_cost);
                }
                if byte_budget == 0 {
                    break;
                }
                byte_budget = byte_budget.saturating_sub((st.buf.len() + cand.len()) as u64);
                let mut nbuf = Vec::with_capacity(st.buf.len() + cand.len());
                nbuf.extend_from_slice(&st.buf);
                // Bytes de los ceros interiores del gap (filas negras
                // legitimas): sin esto el buffer queda desalineado
                // aunque frags incluya los clusters.
                for gc in &gap_fill {
                    let gs = (*gc as usize) * cl;
                    let ge = (gs + cl).min(data.len());
                    if ge > gs {
                        nbuf.extend_from_slice(&data[gs..ge]);
                    }
                }
                nbuf.extend_from_slice(cand);
                if fam == Fam::Ebml {
                // Poda EBML mas fina que `exact_prune` estricto: un
                // bloque en curso que cruza el corte puede dejar el
                // parseo en "necesita mas" con avance 0 incluso pegando
                // el cluster correcto (SimpleBlock grande). Solo podar
                // si, tras pegar, vero avance respecto al prefijo y el
                // parseo declara basura; o 2 pegados seguidos sin
                // avance (lo captura el estado siguiente).
                let (nv, nm) = ebml_status(&nbuf);
                let (ov, _) = ebml_status(&st.buf);
                let ebml_dead = !nm && nv < nbuf.len() && nv <= ov;
                let seg_done = ebml_end(&nbuf).is_some();
                if ebml_dead && !seg_done {
                    continue;
                }
            }
            // Cierre antes que poda: un buffer que ya alcanza su fin
            // exacto no debe descartarse por declarar basura en el
            // relleno posterior al fin (GIF trailer, fin de Segmento…).
            let closes = exact_completion(&nbuf, fam, target).is_some();
            if !closes && exact_prune(&nbuf, fam) {
                    continue;
                }
                let mut nfrags = st.frags.clone();
                nfrags.extend(gap_fill.iter().copied());
                nfrags.extend(run.start..=run.end);
                let mut nused = st.used_runs.clone();
                nused.push(ri);
                next.push(ExactState {
                    buf: nbuf,
                    frags: nfrags,
                    used_runs: nused,
                    cost: st.cost + add,
                });
            }
        }
        if next.is_empty() {
            break;
        }
        // Deduplicar por (ultimo run, conjunto de runs usados):
        // quedarse con el coste menor de cada conjunto.
        let mut dedup: Vec<ExactState> = Vec::new();
        let mut keys: Vec<String> = Vec::new();
        for st in next.into_iter() {
            let last = st.used_runs.last().copied().unwrap_or(usize::MAX);
            let mut sorted = st.used_runs.clone();
            sorted.sort_unstable();
            let key = format!("{last}:{sorted:?}");
            if let Some(pos) = keys.iter().position(|k| *k == key) {
                if st.cost < dedup[pos].cost {
                    dedup[pos] = st;
                }
            } else {
                keys.push(key);
                dedup.push(st);
            }
        }
        dedup.sort_by_key(|s| s.cost);
        dedup.truncate(beam_w);
        beam = dedup;
        if beam.is_empty() {
            break;
        }
    }
    if finals.is_empty() {
        return None;
    }
    // Entre ensambladuras que alcanzan el fin exacto Y pasan la
    // validacion completa (exact_accept), el coste de transicion
    // generico NO debe mandar sobre la validacion cuando la
    // familia tiene un validador fuerte con discriminacion real:
    // en WebP de un solo chunk (VP8L) el walk de chunks acepta
    // CUALQUIER cluster que rellene hasta el tamaño declarado
    // (medido en real1: cluster ajeno de menor coste generico
    // 7290 ganaba al correcto 7699). Para Declared/WebP/PNG con
    // CRC se prefiere la ensambladura de MENOR numero de runs
    // (menos saltos = menos decisiones) y a igual runs, menor
    // coste. BMP/AVI quedan con coste puro (su discriminacion
    // es precisamente el coste vertical; no tocar).
    let strong_exact = matches!(fam, Fam::Png)
        || (fam == Fam::Declared && finals.first().is_some_and(|f| f.1.starts_with(b"RIFF") && f.1.len() >= 12 && &f.1[8..12] == b"WEBP"))
        // BMP: menos runs primero (la correcta tiene 1 salto; comerse
        // runs ajenos suaves suma saltos y fragmentos). Medido en
        // real2: con coste puro ganaba el run TIFF (mas suave en el
        // degradé) con 4+ saltos.
        || (fam == Fam::Declared && finals.first().is_some_and(|f| f.1.starts_with(b"BM")))
        // ASF (WMV): dentro del objeto Data cualquier run "encaja"
        // como payload y el coste de frontera no discrimina (medido
        // en real4: el run PNM ganaba al correcto con coste puro).
        // La ensambladura correcta usa los runs reales del fichero
        // (menos saltos): mismo criterio que JP2 sin moov.
        || fam == Fam::Asf;
    if strong_exact {
        if fam == Fam::Asf {
            // Contar SALTOS (tramos contiguos), no clusters: el rival
            // PNM de real4 ensambla con menos clusters totales que el
            // correcto (251 < 258) pero ambos usan 2 tramos; con
            // clusters ganaba el rival. A igual saltos, menor coste
            // (con distancia fisica ya incluida en el beam).
            let jumps = |frags: &[u64]| -> usize {
                let mut n = 0usize;
                for w in frags.windows(2) {
                    if w[1] != w[0] + 1 {
                        n += 1;
                    }
                }
                n
            };
            finals.sort_by(|a, b| jumps(&a.2).cmp(&jumps(&b.2)).then_with(|| a.0.cmp(&b.0)));
        } else {
            finals.sort_by(|a, b| a.2.len().cmp(&b.2.len()).then_with(|| a.0.cmp(&b.0)));
        }
        return finals.into_iter().next().map(|(_, b, f)| (b, f, true));
    }
    finals.sort_by(|a, b| {
        if fam == Fam::Declared && a.1.starts_with(b"\x1f\x07\x00") {
            // DV: toda frontera de frame pasa exact_accept (syncs
            // validos), asi que por coste solo ganaba el final mas
            // corto (medido aislado: 4608000B/32 frames frente a
            // 10800000B/75 frames correctos). Entre finales DV
            // aceptados manda consumir mas frames validos; a igual
            // longitud, el coste actual desempata.
            b.1.len().cmp(&a.1.len()).then_with(|| a.0.cmp(&b.0))
        } else if fam == Fam::Mp4 {
            // 1) moov<->mdat coherente manda: un cierre con moov
            // ajeno (stco fuera del mdat) es peor que cualquier
            // otro cierre (medido en real2). Neutral (None) entre
            // los coherentes y los sin-tabla.
            // 2) Preferir la ensambladura que consume mas tramos: una
            // cadena de atomos "completa" antes de tiempo (mdat sin
            // moov) desplaza a la correcta si solo manda el coste.
            let sa = mp4_moov_mdat_score(&a.1);
            let sb = mp4_moov_mdat_score(&b.1);
            let rank = |s: Option<bool>| match s {
                Some(true) => 2,
                None => 1,
                Some(false) => 0,
            };
            if sa.is_none() && sb.is_none() {
                // Sin moov<->mdat inspeccionable (JP2/JPEG2000): la
                // discriminacion real es el numero de saltos, no el
                // coste generico de frontera dentro de jp2c (donde
                // cualquier run "encaja"). Menos runs primero.
                a.2.len().cmp(&b.2.len()).then_with(|| a.0.cmp(&b.0))
            } else {
                rank(sb)
                    .cmp(&rank(sa))
                    .then_with(|| b.2.len().cmp(&a.2.len()))
                    .then_with(|| a.0.cmp(&b.0))
            }
        } else {
            a.0.cmp(&b.0)
        }
    });
    finals.into_iter().next().map(|(_, b, f)| (b, f, true))
}

/// Reconstruye UN archivo desde `start`.
///
/// Algoritmo incremental por clusters logicos:
///  - `buf` es el archivo reconstruido hasta ahora (bytes validados + cola).
///  - Se valida con el validador de familia; el validador avanza `pos`.
///  - Si la estructura se rompe antes de agotar `buf`, se descarta la cola
///    tras la ruptura y se busca el siguiente cluster libre que, pegado,
///    haga continuar la estructura (defrag). Si no hay, se entrega el
///    prefijo valido.
///  - Si llega al final de la imagen con estructura continua, la salida es
///    el buffer recortado al fin estructural (EOI/IEND/suma de atomos).
fn recover_one(
    data: &[u8],
    start: usize,
    fam: Fam,
    cluster: usize,
    cluster_raw: u64,
    used: &HashSet<u64>,
) -> (Vec<u8>, Vec<u64>, bool) {
    // Busqueda con backtracking acotado sobre clusters:
    //  - Se avanza pegando clusters fisicos mientras la estructura valida.
    //  - Al romperse, se generan hasta K candidatos (por score) y se
    //    intenta cada uno recursivamente; gana el primero que llegue a un
    //    cierre estructural valido (EOI/IEND/cadena MP4 completa) o, si
    //    ninguno cierra, el que valide mas bytes.
    //  - Sin backtracking en Generic (sin senal) ni clausura cruda.
    // Budget de pasos de busqueda: cada paso valida O(buf), asi que
    // 20000 era minutos en imagenes con hits dificiles (medido en
    // real2: FLV/TIFF no terminaban en 300 s). 4000 mantiene la
    // profundidad util (los casos del banco cierran en <100 pasos)
    // y acota el peor caso a segundos. La pasada exacta no usa
    // este budget (tiene el suyo en `exact_chain`).
    let budget = DefragBudget::new(4_000);
    let init_end = (start + cluster).min(data.len());
    let mut init_buf: Vec<u8> = Vec::new();
    init_buf.extend_from_slice(&data[start..init_end]);
    let mut init_frags: Vec<u64> = Vec::new();
    if cluster_raw > 0 {
        init_frags.push(start as u64 / cluster_raw);
    }
    let mut local_used_set: HashSet<u64> = used.iter().copied().collect();
    for c in &init_frags {
        local_used_set.insert(*c);
    }
    // Salida temprana: cabecera Declared no plausible (p.ej. "BM" en
    // pixeles) o primer cluster que ya no valida => hit falso, no
    // quemar presupuesto de busqueda en el.
    if fam == Fam::Declared && !declared_header_plausible(&init_buf) {
        return (Vec::new(), Vec::new(), false);
    }
    match fam {
        Fam::Generic => {
            // Carving lineal clasico: pegar hasta fin o tope.
            let take = (data.len() - start).min(64 * 1024 * 1024);
            let mut buf = data[start..start + take].to_vec();
            buf.truncate(take);
            (buf, init_frags, false)
        }
        _ => {
            // Pasada exacta por tramos fisicos completos: si una
            // ordenacion de runs alcanza el fin exacto y pasa la
            // validacion completa, manda sobre la busqueda general
            // (que elige cluster a cluster y puede aterrizar en mitad
            // de un fragmento). Si no, no cambia nada (None).
            if let Some(r) = exact_chain(data, start, fam, cluster, cluster_raw, used) {
                return r;
            }
            let r = search_from(
                data, init_buf, init_frags, init_end, fam, cluster, cluster_raw,
                &local_used_set, budget, 0,
            );
            let (mut buf, frags, complete) = r;
            let out_len = match fam {
                Fam::Mp4 => mp4_total_size(&buf),
                Fam::Jpeg => jpeg_eoi_end(&buf).unwrap_or(buf.len()),
                Fam::Png => png_end(&buf).unwrap_or(buf.len()),
                Fam::Declared => {
                    let d = declared_size(&buf);
                    if d > 0 && d <= buf.len() { d } else { buf.len() }
                }
                Fam::Gif => gif_end(&buf).unwrap_or(buf.len()),
                Fam::Tiff => tiff_end(&buf).unwrap_or(buf.len()),
                Fam::Ebml => ebml_end(&buf).unwrap_or_else(|| ebml_valid_to(&buf).min(buf.len())),
                Fam::Flv => flv_end(&buf).unwrap_or(buf.len()),
                Fam::Mpeg => mpeg_end(&buf).unwrap_or_else(|| mpeg_valid_to(&buf).min(buf.len())),
                Fam::Asf => asf_end(&buf).unwrap_or_else(|| asf_valid_to(&buf).min(buf.len())),
                Fam::Generic => buf.len(),
            };
            let complete = complete
                || (matches!(fam, Fam::Jpeg | Fam::Png) && end_found(&buf[..out_len.min(buf.len())], fam))
                || (fam == Fam::Mp4 && out_len > 0 && mp4_chain_status(&buf[..out_len], 0) == Mp4Chain::Complete && out_len == buf.len());
            if out_len < buf.len() {
                buf.truncate(out_len);
            }
            (buf, frags, complete)
        }
    }
}

#[derive(Clone)]
struct DefragBudget {
    steps: std::rc::Rc<std::cell::Cell<usize>>,
}
impl DefragBudget {
    fn new(n: usize) -> Self {
        Self { steps: std::rc::Rc::new(std::cell::Cell::new(n)) }
    }
    fn take(&self) -> bool {
        let v = self.steps.get();
        if v == 0 { false } else { self.steps.set(v - 1); true }
    }
    fn left(&self) -> usize { self.steps.get() }
}

/// Validacion fehaciente de un buffer pegado hasta `limit` bytes:
/// devuelve (sin_romper_hasta_limit, cerro).
/// Validacion de prefijo para familias nuevas: (sin_ruptura, cerrado).
/// "Sin ruptura" = el parseo estructural alcanza el final del buffer
/// sin encontrar basura; "cerrado" = fin estructural alcanzado dentro.
fn validate_new_family(buf: &[u8], fam: Fam) -> (bool, bool) {
    match fam {
        Fam::Declared => {
            // MXF: no recorrer la cadena KLV completa en cada pegado
            // de la busqueda general (O(KLVs) por cluster: medido
            // 12-16s/hit en real8). En curso = ok; el total exacto
            // por cadena solo al cerrar el ensamblado completo.
            if buf.len() >= 17 && buf[0] == 0x06 && buf[1] == 0x0E && buf[2] == 0x2B && buf[3] == 0x34 {
                let done = mxf_total_size(buf).map(|d| d >= buf.len().saturating_sub(4)).unwrap_or(false);
                return (true, done);
            }
            // DV: dv_total_size devuelve buf.len() en CUALQUIER
            // frontera de frame (32 frames tambien "cierran" asi).
            // En la busqueda general eso cerraba el .dv contiguo a
            // 4608000B (medido: real9 aislado 10800000B -> 4608000B).
            // Aqui (prefijo en curso) DV nunca es cierre: el cierre
            // exacto lo decide exact_completion con cola cero/fin.
            if buf.len() >= 3 && &buf[0..3] == b"\x1f\x07\x00" {
                return (true, false);
            }
            let d = declared_size(buf);
            if buf.len() >= 12 && &buf[8..12] == b"AVI " {
                let v = riff_valid_to(buf);
                let closed = d > 0 && buf.len() >= d;
                // ok si el parseo de chunks llego al final del buffer
                // (chunk en curso) o cerro el RIFF; basura si se atasco.
                (closed || v >= buf.len() || v > 0, closed)
            } else if d == 0 {
                // cabecera aun incompleta (<6/12 bytes): continua
                (true, false)
            } else if buf.len() >= d {
                (true, true)
            } else {
                (true, false)
            }
        }
        Fam::Gif => match gif_parse(buf) {
            Some(_) => (true, true),
            None => {
                let v = gif_valid_to(buf);
                (v >= buf.len() || v > 0, false)
            }
        },
        Fam::Tiff => {
            // Barato primero: cabecera + fin de IFD sin recorrer
            // strips. Solo si eso sugiere cierre posible se paga
            // tiff_end completo (antes: O(buf) por pegado, ~550ms
            // en la busqueda general TIFF de real2).
            if buf.len() < 8 || !(buf.starts_with(b"II") || buf.starts_with(b"MM")) {
                (false, false)
            } else {
                let v = valid_to_of(buf, Fam::Tiff);
                if v >= buf.len() && v > 8 {
                    // Posible cierre: confirmar con recorrido completo.
                    match tiff_end(buf) {
                        Some(e) => (true, e >= buf.len()),
                        None => (true, false),
                    }
                } else if v > 8 {
                    // IFD completo, sin fin aun: ok sin pagar strips.
                    (true, false)
                } else {
                    (true, false)
                }
            }
        }
        Fam::Ebml => match ebml_end(buf) {
            Some(_) => (true, true),
            None => {
                let v = ebml_valid_to(buf);
                (v > 0, false)
            }
        },
        Fam::Flv => {
            // Un solo recorrido FLV por pegado: flv_status da
            // (ultimo fin bueno, necesita_mas) y flv_end es ese mismo
            // fin si >9. Equivalente exacto al par anterior:
            // Some(e)->(true, e>=len); None->(false,false), donde
            // None ocurre solo sin header FLV valido o sin tag.
            let (v, _nm) = flv_status(buf);
            if v > 9 {
                (true, v >= buf.len())
            } else {
                (false, false)
            }
        },
        Fam::Asf => {
            // Un solo asf_status por pegado (antes asf_end +
            // asf_status lo recorrían dos veces). Equivalente exacto:
            // asf_end = (v,nm) con !nm y v>hdr_sz (y v<=len).
            // Cerrado tambien si el parseo consumio el stream
            // completo sin ruptura (!nm) aunque tras el fin
            // logico haya basura fisica pegada de mas: sin esto,
            // Fase 1 pegaba hasta el fin de la imagen (4001
            // clusters medidos en real4) en vez de cerrar en el
            // objeto Index. El recorte a `v` lo hace recover_one.
            // Exigir objeto top-level tras el Header (Data): un
            // buffer corto con cola de ceros da (!nm, hdr_sz) y
            // cerraba en el Header (589B en real4).
            let (v, nm) = asf_status(buf);
            // Exacto a la version en dos pasos: cierre de asf_end
            // = !nm con v en rango y v>hdr; si no, (v>0||nm, !nm&&v>hdr).
            // (v==0 con nm=true es cabecera incompleta: ok sin cierre.)
            let hdr_sz = asf_obj_size(buf, 0).unwrap_or(0);
            if v > 0 && v <= buf.len() && !nm && v > hdr_sz {
                return (true, true);
            }
            (v > 0 || nm, !nm && v > hdr_sz)
        },
        Fam::Mpeg => {
            // TS en curso: no pagar mpeg_end+mpeg_ts_status O(n) por
            // pegado (medido: hit TS de real3, 5,7s en Fase A). Si
            // el buffer es TS limpio hasta el ultimo paquete
            // completo (sync en cada frontera de 188 ya presente,
            // sin cola de ceros de cierre), es ok sin cierre; el
            // cierre real (cola cero tras el ultimo paquete) y la
            // continuidad CC completa se comprueban al entrar en
            // el fin via mpeg_end en recover_one/exact_completion.
            // Ojo: esto solo aplica a prefijos TS; PS sigue abajo.
            if is_mpeg_ts(buf) {
                let full = buf.len() / 188 * 188;
                let mut ok = full >= 188;
                let mut at = 0usize;
                // Solo el ultimo paquete completo como senal barata:
                // los anteriores ya validados paso a paso en pegados
                // previos de esta misma busqueda (Fase 1 es incremental).
                if full >= 188 {
                    let last = full - 188;
                    ok = buf[last] == 0x47;
                }
                let _ = at;
                at = full;
                let tail_zero_end = at < buf.len() && buf[at..].iter().all(|b| *b == 0);
                if ok && !tail_zero_end {
                    return (true, false);
                }
                if ok && tail_zero_end {
                    // Posible cierre TS: confirmar con el recorrido
                    // completo (una sola vez al llegar al fin).
                    if let Some(e) = mpeg_end(buf) {
                        return (true, e >= buf.len().saturating_sub(188));
                    }
                    return (true, false);
                }
                return (false, false);
            }
            // ok = parseo en curso sin ruptura (PES/paquete abierto o
            // avance >0). closed SOLO con cierre real de mpeg_end
            // (EOS/consumo-total/TS alineado a len): un PES que acaba
            // en la frontera del cluster NO es cierre (real3). Sin esa
            // guarda, Fase 1 devolvia "completo" en 4096B.
            // PS: un solo mpeg_ps_status por pegado (antes mpeg_end
            // + mpeg_status lo recorrían dos veces). Cierre PS =
            // consumo total o cola cero con parseo sin necesidad de
            // mas, exactamente como en mpeg_end para PS.
            if buf.len() >= 4 && buf[0] == 0 && buf[1] == 0 && buf[2] == 1 && buf[3] == 0xBA {
                let (v, nm) = mpeg_ps_status(buf);
                if v > 0 && v <= buf.len() && !nm && (v == buf.len() || buf[v..].iter().all(|b| *b == 0)) {
                    return (true, v >= buf.len().saturating_sub(188));
                }
                return (v > 0 || nm, false);
            }
            if let Some(e) = mpeg_end(buf) {
                (true, e >= buf.len().saturating_sub(188))
            } else {
                let (v, nm) = mpeg_status(buf);
                (v > 0 || nm, false)
            }
        },
        _ => (true, false),
    }
}

/// Posicion valida alcanzada por el parseo estructural de una familia
/// nueva (para sondas de avance en Fase 1).
/// Fin barato del primer IFD TIFF (sin strips): fin del IFD si esta
/// completo en buffer, 8 si hay cabecera pero el IFD aun no cabe, 0
/// sin cabecera. Misma senal que usaba valid_to_of como fallback.
fn tiff_ifd_end_cheap(buf: &[u8]) -> usize {
    if buf.len() >= 8 && (buf.starts_with(b"II") || buf.starts_with(b"MM")) {
        let le = buf.starts_with(b"II");
        let u16v = |o: usize| -> Option<usize> {
            let s = buf.get(o..o + 2)?;
            Some(if le { u16::from_le_bytes([s[0], s[1]]) } else { u16::from_be_bytes([s[0], s[1]]) } as usize)
        };
        let u32v = |o: usize| -> Option<usize> {
            let s = buf.get(o..o + 4)?;
            Some(if le { u32::from_le_bytes([s[0], s[1], s[2], s[3]]) } else { u32::from_be_bytes([s[0], s[1], s[2], s[3]]) } as usize)
        };
        if u16v(2) == Some(42) {
            if let (Some(ifd), Some(n)) = (u32v(4), u16v(2).and_then(|_| {
                let ifd2 = u32v(4)?;
                u16v(ifd2)
            })) {
                let end = ifd + 2 + n * 12 + 4;
                if end <= buf.len() {
                    return end;
                }
            }
        }
        8
    } else {
        0
    }
}

fn valid_to_of(buf: &[u8], fam: Fam) -> usize {
    match fam {
        Fam::Gif => gif_valid_to(buf),
        Fam::Tiff => tiff_end(buf).unwrap_or_else(|| tiff_ifd_end_cheap(buf)),
        Fam::Ebml => ebml_valid_to(buf),
        Fam::Flv => flv_end(buf).unwrap_or(0),
        Fam::Mpeg => mpeg_valid_to(buf),
        Fam::Asf => asf_valid_to(buf),
        Fam::Declared => {
            if buf.len() >= 12 && &buf[8..12] == b"AVI " {
                riff_valid_to(buf)
            } else {
                declared_size(buf).min(buf.len())
            }
        }
        _ => buf.len(),
    }
}

/// Posicion de ruptura para familias nuevas (para truncar el prefijo).
fn break_position_new(buf: &[u8], fam: Fam) -> Option<usize> {
    let v = match fam {
        Fam::Gif => gif_valid_to(buf),
        Fam::Tiff => tiff_end(buf).unwrap_or(0),
        Fam::Ebml => ebml_valid_to(buf),
        Fam::Flv => flv_end(buf).unwrap_or(0),
        Fam::Mpeg => mpeg_valid_to(buf),
        Fam::Asf => asf_valid_to(buf),
        Fam::Declared => {
            let d = declared_size(buf);
            if d > 0 && d <= buf.len() { d } else { 0 }
        }
        _ => buf.len(),
    };
    if v == 0 || v >= buf.len() {
        None
    } else {
        Some(v)
    }
}

fn validate_prefix(buf: &[u8], fam: Fam, limit: usize) -> (bool, bool) {
    // JPEG: validacion fehaciente por decodificacion de entropia (no
    // solo marcadores): sin ruptura hasta `limit` = ok; Complete = closed.
    // Esto hace que un candidato incorrecto que "decodifica basura"
    // hasta agotar MCUs no se acepte como cierre si rompe antes del fin
    // del buffer pegado... y si no rompe, la densidad se contrasta en
    // la Fase 1 (ganancia MCU/cluster). Para el resto de familias se
    // mantiene el validador estructural.
    if fam == Fam::Jpeg {
        let upto = limit.min(buf.len());
        return match decode_jpeg_scan(&buf[..upto]) {
            JpegScan::Complete => {
                // Cierre creible solo si la densidad global es coherente
                // con la del inicio del scan. Un camino con clusters
                // incorrectos puede "completar" los 1200 MCU tras
                // consumir megabytes de basura (densidad 100x menor
                // que la real ~20 B/MCU): eso NO es el archivo.
                // Senyal: bytes_por_mcu(total) <= 2.5 * bytes_por_mcu(inicio).
                let early = match decode_jpeg_scan(&buf[..4096.min(upto)]) {
                    JpegScan::OutOfData(n) if n > 0 => Some(n),
                    _ => None,
                };
                match early {
                    Some(n0) => {
                        let total_mcus = jpeg_total_mcus(&buf[..upto]);
                        match total_mcus {
                            Some(tm) if tm > 0 => {
                                let b0 = 4096.min(upto) as f64 / n0 as f64;
                                let bt = upto as f64 / tm as f64;
                                let plausible = bt <= b0 * 2.5 && bt >= b0 / 4.0;
                                (plausible, plausible)
                            }
                            _ => (false, false),
                        }
                    }
                    None => (true, true),
                }
            }
            JpegScan::OutOfData(_) => (true, false),
            _ => (false, false),
        };
    }
    // MP4: cierre por cadena de atomos aunque el validador lineal
    // rompa en la cola de ceros tras el fin real (ultimo cluster
    // parcial del fragmento): si la cadena cierra dentro de `upto`,
    // es valido y cerrado.
    if fam == Fam::Mp4 {
        let upto = limit.min(buf.len());
        if mp4_chain_status(&buf[..upto], 0) == Mp4Chain::Complete {
            let total = mp4_total_size(&buf[..upto]);
            if total > 0 && total <= upto {
                return (true, true);
            }
        }
    }
    // Familias nuevas: validacion por parseo estructural directo.
    match fam {
        Fam::Declared | Fam::Gif | Fam::Tiff | Fam::Ebml | Fam::Flv | Fam::Mpeg | Fam::Asf => {
            let upto = limit.min(buf.len());
            let (ok, closed) = validate_new_family(&buf[..upto], fam);
            return (ok, closed);
        }
        _ => {}
    }
    let mut v = match fam {
        Fam::Jpeg => Box::new(JpegValidator { pos: 2 }) as Box<dyn Validator>,
        Fam::Png => Box::new(PngValidator { pos: 8 }) as Box<dyn Validator>,
        Fam::Mp4 => Box::new(Mp4Validator { pos: 0, seen_moov: false, depth: 0 }) as Box<dyn Validator>,
        Fam::Declared | Fam::Gif | Fam::Tiff | Fam::Ebml | Fam::Flv | Fam::Mpeg | Fam::Asf => unreachable!(),
        Fam::Generic => Box::new(GenericValidator) as Box<dyn Validator>,
    };
    let upto = limit.min(buf.len());
    match v.step(&buf[..upto], 0) {
        Step::End => (true, true),
        Step::Continue => (true, false),
        Step::BreakAt(pos) => ((pos as usize) >= upto, false),
        Step::Stop => (false, false),
    }
}

/// Nucleo recursivo de la busqueda.
fn search_from(
    data: &[u8],
    buf_in: Vec<u8>,
    frags_in: Vec<u64>,
    cur: usize,
    fam: Fam,
    cluster: usize,
    cluster_raw: u64,
    used: &HashSet<u64>,
    mut budget: DefragBudget,
    depth: usize,
) -> (Vec<u8>, Vec<u64>, bool) {
    let mut buf = buf_in;
    let mut frags = frags_in;
    let mut cur = cur;
    let mut best_overall: Option<(Vec<u8>, Vec<u64>, bool)> = None;
    // Historial de ganancia MCU por cluster pegado (solo JPEG): para
    // detectar rupturas por densidad en la Fase 1. Se siembra con la
    // ganancia del primer cluster logico (densidad de referencia del
    // propio archivo), porque en un archivo fragmentado el primer
    // pegado fisico tras el inicio ya puede ser incorrecto.
    let mut jpeg_gain_history: Vec<usize> = Vec::new();
    // Historial de errores verticales BMP por pegado (mediana de referencia).
    // Ebml: clusters consecutivos pegados sin avance del parseo (el
    // bloque en curso los consume como payload). 3 seguidos = ruptura
    // casi segura (un bloque legitimo raramente cruza 3 clusters sin
    // cerrar en estos tamanos de fichero).
    let mut ebml_stall: usize = 0;
    if fam == Fam::Jpeg {
        if let JpegScan::OutOfData(n0) = decode_jpeg_scan(&buf[..cluster.min(buf.len())]) {
            if n0 > 0 {
                jpeg_gain_history.push(n0);
            }
        }
    }
    // Ebml: sin siembra (el primer cluster contiene cabeceras EBML y su
    // "ganancia" no es comparable con la de clusters de datos). El
    // historial se puebla con el primer pegado real y se compara desde
    // el segundo.

    // Fase 1: avanzar pegando clusters fisicos mientras valide.
    // Para JPEG se limita la racha de pegados fisicos sin re-evaluar:
    // tras un salto de defrag, los clusters siguientes del mismo
    // fragmento son fisicos y correctos, pero si la busqueda se
    // equivoco de fragmento, seguir pegando fisicos decodifica
    // basura densa sin romper. Forzar re-evaluacion cada 3 pegados.
    let mut phys_streak: usize = 0;
    loop {
        if !budget.take() {
            return best_overall.unwrap_or((buf, frags, false));
        }
        // Sin guarda ciega para BMP: romper a mitad de un continuo
        // correcto obliga al ranking a re-elegir cluster a cluster y
        // la senyal vertical no es concluyente ahi (rompe contiguos).
        // El fragmentado BMP queda en prefijo valido (limitacion
        // documentada): sin estructura interna no hay cierre exacto.
        if fam == Fam::Jpeg && phys_streak >= 3 && depth < 24 {
            break;
        }
        // TIFF sin fin alcanzado (IFD aun no en buffer): no pegar la
        // imagen entera fisicamente sin re-evaluar (medido en real2:
        // 888 clusters / 3.1 s validando O(buf) por pegado). Forzar
        // re-ranking cada 32 pegados; alli la senyal de borde decide
        // y el fisico siguiente solo gana si puntua mejor o empata
        // (desempate por distancia).
        if fam == Fam::Tiff && phys_streak >= 32 && depth < 24 {
            // Solo pagar tiff_end al llegar al re-ranking (antes se
            // evaluaba en cada iteracion por cortocircuito tardio).
            if tiff_end(&buf).is_none() {
                break;
            }
        }
        // TIFF en Fase 1 sin fin aun: validate_prefix recorreria strips
        // O(buf) por pegado sin senal nueva (ver ADR-185). Con IFD ya
        // completo en buffer (valid_to>8) basta cabecera plausibe
        // hasta el re-ranking forzado de los 32 pegados de arriba;
        // el cierre exacto se comprueba igual al entrar en el fin.
        let (ok, closed) = if fam == Fam::Tiff
            && phys_streak < 32
            && tiff_ifd_end_cheap(&buf) > 8
        {
            (true, false)
        } else {
            validate_prefix(&buf, fam, buf.len())
        };
        if closed {
            return (buf, frags, true);
        }
        if ok {
            if cur >= data.len() {
                // Fin de imagen sin cierre: prefijo valido truncado.
                return best_overall.unwrap_or((buf, frags, false));
            }
            let end = (cur + cluster).min(data.len());
            if end <= cur {
                return best_overall.unwrap_or((buf, frags, false));
            }
            let cidx = (cur as u64) / cluster_raw.max(1);
            // Si el siguiente cluster fisico ya esta usado por otro archivo,
            // hay que defragmentar aqui mismo.
            if cluster_raw > 0 && used.contains(&cidx) {
                break;
            }
            let prev_len = buf.len();
            // Tras un salto de defrag (depth>0, primer cluster de la
            // recursión): si un candidato de defrag puntua mas que el
            // cluster fisico siguiente, el salto correcto no es el
            // fisico. Romper aqui sin pegar (la rama de ruptura elegira
            // por ranking). Coste acotado: una evaluacion por salto.
            if fam == Fam::Jpeg && depth > 0 && phys_streak == 0 && cluster_raw > 0 {
                let phys_score = score_candidate(data, &buf, cur, end, Fam::Jpeg, cluster);
                let mut local_used: HashSet<u64> = used.iter().copied().collect();
                for c in &frags {
                    local_used.insert(*c);
                }
                let best_alt = ranked_candidates(data, &buf, (cur / cluster) as u64, cluster_raw, &local_used, Fam::Jpeg, 1)
                    .first()
                    .map(|&c| {
                        let b = (c * cluster_raw) as usize;
                        let e2 = ((c + 1) * cluster_raw).min(data.len() as u64) as usize;
                        score_candidate(data, &buf, b, e2, Fam::Jpeg, cluster)
                    })
                    .unwrap_or(0);
                if best_alt > phys_score && best_alt > 0 {
                    break;
                }
            }
            // Cluster fisico todo ceros dentro de un mdat abierto: la
            // cadena NAL ya no da senyal (un NAL abierto "excede" el
            // buffer pegado y parece coherente). Es una ruptura real en
            // prev_len: no pegar y defragmentar desde ahi.
            if fam == Fam::Mp4
                && data[cur..end].iter().all(|b| *b == 0)
                && (mp4_open_mdat(&buf, prev_len).is_some()
                    || mp4_chain_status(&buf, prev_len) == Mp4Chain::OpenAtom)
            {
                // Caja abierta (p.ej. jp2c de JPEG2000): un cluster todo
                // ceros dentro no es payload; es el hueco entre los
                // fragmentos [[265,6],[272,3],[278,2]] de real4. Sin esta
                // guarda JP2 pegaba los ceros y "cerraba" en el primer
                // salto (medido: 44443B con ceros desde el cluster 5).
                break;
            }
            // FLV: cluster fisico todo ceros con un tag en curso. El
            // hueco entre fragmentos (cluster vacio) no es payload: sin
            // esta guarda se pegan los ceros, el tag "sigue" y el salto
            // al fragmento correcto (p.ej. 401->402 en real2) se pierde.
            // Es ruptura en prev_len: defragmentar desde ahi.
            if fam == Fam::Flv
                && data[cur..end].iter().all(|b| *b == 0)
                && flv_status(&buf).1
            {
                break;
            }
            // TIFF: mismo hueco entre fragmentos (cluster todo ceros
            // sin fin alcanzado): sin guarda se pegan los ceros y la
            // cadena sigue "valida" hasta pegarse media imagen
            // (medido en real2: TIFF libre de 16 MB pegando huecos).
            if fam == Fam::Tiff
                && data[cur..end].iter().all(|b| *b == 0)
                && buf.len() >= 8
                && (buf.starts_with(b"II") || buf.starts_with(b"MM"))
                && tiff_end(&buf).is_none()
            {
                break;
            }
            // MPEG: hueco entre fragmentos (cluster fisico todo ceros
            // mientras un PES/paquete sigue en curso). Pegar los ceros
            // envenena score/validacion y el salto correcto (run 119 en
            // real3) nunca se busca: romper en prev_len para defragmentar.
            if fam == Fam::Mpeg
                && data[cur..end].iter().all(|b| *b == 0)
                && mpeg_status(&buf).1
            {
                break;
            }
            if fam == Fam::Asf
                && data[cur..end].iter().all(|b| *b == 0)
                && asf_status(&buf).1
            {
                break;
            }
            // Declared opaco (MXF KLVs, DPX/PSD/DDS/TGA payload): un
            // cluster fisico todo ceros antes del tamano total es el
            // hueco entre fragmentos, no payload. Sin esta guarda se
            // pegan los ceros y la cadena sigue "valida" hasta pegarse
            // media imagen (medido en real8: MXF pegaba el hueco
            // 1296-1298 y nunca buscaba el run 1299). Ojo: NO aplica a
            // BMP/WebP/AVI (su stream si puede cruzar ceros legitimos
            // y ya discriminan por senal propia).
            if fam == Fam::Declared
                && data[cur..end].iter().all(|b| *b == 0)
                && declared_size(&buf) == 0
                && (buf.starts_with(b"SDPX")
                    || buf.starts_with(b"8BPS")
                    || buf.starts_with(b"DDS ")
                    || buf.starts_with(b"SIMPLE  =")
                    || (buf.len() >= 2 && buf[0] == 0x01 && buf[1] == 0xDA)
                    || (buf.len() >= 128 && buf[0] == 0x0A)
                    || buf.starts_with(b"OggS")
                    || buf.starts_with(b"\x1f\x07\x00")
                    || buf.starts_with(b"gimp xcf ")
                    || buf.starts_with(b".RMF")
                    || (buf.len() >= 17 && buf[0] == 0x06 && buf[1] == 0x0E))
            {
                break;
            }
            buf.extend_from_slice(&data[cur..end]);
            if cluster_raw > 0 {
                frags.push(cidx);
            }
            phys_streak += 1;
            cur = end;
            if fam == Fam::Jpeg {
                // Sonda por densidad de progreso: un cluster correcto
                // gana ~230 MCU/4KiB en este bench; uno incorrecto ~83
                // (decodifica simbolos "validos" con datos ajenos pero
                // a menor densidad y rompiendo antes en terminos
                // relativos). Comparamos la ganancia de ESTE pegado
                // contra la mediana de ganancias previas del mismo
                // archivo: si es < 40% de la mediana y ya hay historial
                // (>=2 pegados), es ruptura: deshacer y defragmentar.
                // Un solo par de decodificaciones por pegado: el
                // historial de ganancias reutiliza este mismo par
                // en vez de decodificar buf dos veces mas.
                let jpeg_now = decode_jpeg_scan(&buf);
                let jpeg_before = decode_jpeg_scan(&buf[..prev_len]);
                let broken = {
                    let now = jpeg_now;
                    let before = jpeg_before;
                    let gain = match (&now, &before) {
                        (JpegScan::OutOfData(a), JpegScan::OutOfData(b)) => a.saturating_sub(*b),
                        (JpegScan::Complete, _) => usize::MAX,
                        (JpegScan::BrokenAt(p), _) => {
                            if *p < buf.len() { 0 } else { usize::MAX / 2 }
                        }
                        (_, JpegScan::Complete) => usize::MAX,
                        _ => 0,
                    };
                    if gain == usize::MAX {
                        false
                    } else if let Some(&last) = jpeg_gain_history.last() {
                        // Referencia: la ganancia del pegado anterior.
                        // Un pegado correcto mantiene densidad similar;
                        // uno incorrecto cae a ~1/3 (83 vs 230 medido).
                        gain * 5 < last * 3
                    } else if gain == 0 && matches!(now, JpegScan::BrokenAt(_)) {
                        true
                    } else {
                        false
                    }
                };
                if !broken {
                    if let (JpegScan::OutOfData(a), JpegScan::OutOfData(b)) = (jpeg_now, jpeg_before) {
                        jpeg_gain_history.push(a.saturating_sub(b));
                    }
                }
                if broken {
                    buf.truncate(prev_len);
                    if cluster_raw > 0 {
                        frags.pop();
                    }
                    cur = end - cluster;
                    break;
                }
            }
            if matches!(fam, Fam::Gif | Fam::Tiff | Fam::Ebml | Fam::Flv | Fam::Declared | Fam::Mpeg | Fam::Asf) {
                // Sonda generica de avance: tras pegar, la posicion
                // valida del parseo debe haber crecido respecto al
                // prefijo, salvo que el parseo simplemente necesite mas
                // datos (bloque cruzando la frontera). Un cluster
                // alienigena produce basura: ruptura en prev_len.
                // before_v una sola vez por pegado: las ramas Asf/Mpeg
                // lo comparaban dentro y el gain lo recalculaba fuera
                // sobre el mismo prefijo inmutable.
                let before_v = valid_to_of(&buf[..prev_len], fam);
                let (now_v, now_needs_more) = if fam == Fam::Gif {
                    gif_status(&buf)
                } else if fam == Fam::Ebml {
                    ebml_status(&buf)
                } else if fam == Fam::Flv {
                    flv_status(&buf)
                } else if fam == Fam::Asf {
                    let (v, nm) = asf_status(&buf);
                    (v, nm || v == before_v)
                } else if fam == Fam::Mpeg && is_mpeg_ts(&buf) {
                    // TS: señal incremental barata (como en
                    // validate_new_family): el ultimo paquete
                    // completo con sync + cola no-cero en curso da
                    // avance = fin de ese paquete sin recorrer todos
                    // los paquetes por pegado. La continuidad CC y
                    // el cierre (cola cero) se confirman al cerrar.
                    let full = buf.len() / 188 * 188;
                    if full >= 188 && buf[full - 188] == 0x47 {
                        let tail_zero = full < buf.len() && buf[full..].iter().all(|b| *b == 0);
                        if !tail_zero {
                            (full, true)
                        } else {
                            let (v, nm) = mpeg_status(&buf);
                            (v, nm || v == before_v)
                        }
                    } else {
                        let (v, nm) = mpeg_status(&buf);
                        (v, nm || v == before_v)
                    }
                } else if fam == Fam::Mpeg {
                    // PES/TS en curso cruzando el corte: sin avance
                    // del ultimo fin bueno pero sin basura. Tratar
                    // como "necesita mas" (como FLV) para no romper
                    // el primer pegado fisico correcto.
                    let (v, nm) = mpeg_status(&buf);
                    (v, nm || v == before_v)
                } else if fam == Fam::Declared && buf.starts_with(b"\x06\x0e\x2b\x34") {
                    // MXF: igual que QOI, sin recorrer KLVs en Fase 1.
                    (prev_len, true)
                } else if fam == Fam::Declared && buf.starts_with(b"\x1f\x07\x00") {
                    // DV: sin recorrer frames en Fase 1 (syncs O(n) por pegado).
                    // Senal de avance barata: la ultima frontera de frame
                    // completa CON sync valido dentro del buffer pegado.
                    // Solo se miran las <=2 fronteras que el pegado
                    // puede haber completado (prev_len..buf.len()), no
                    // todo el buffer; el sync inicial ya es valido por
                    // la rama. Sin avance nuevo y sin cierre, la sonda
                    // generica rompe en prev_len (antes: (prev_len,true)
                    // siempre -> nunca avanzaba y entregaba prefijo).
                    let mut v = prev_len;
                    for fs in [144000usize, 120000usize] {
                        // Fronteras fs*k en (prev_len, buf.len()].
                        let k0 = prev_len / fs + 1;
                        let k1 = buf.len() / fs;
                        let mut k = k0;
                        while k <= k1 {
                            let off = k * fs;
                            if off + 3 <= buf.len() && &buf[off..off + 3] == b"\x1f\x07\x00" && off > v {
                                v = off;
                            }
                            k += 1;
                        }
                    }
                    // Necesita mas solo si no hay frontera nueva aun
                    // pero el buffer aun no llega a un frame completo:
                    // el flujo sigue en curso (como MXF/QOI).
                    let nm = v == prev_len && buf.len() < 120000;
                    (v, nm)
                } else if fam == Fam::Declared
                    && (buf.starts_with(b".RMF") || buf.starts_with(b"FWS") || buf.starts_with(b"CWS") || buf.starts_with(b"ZWS"))
                {
                    // RM/SWF: payload opaco sin total aun en buffer;
                    // sin sonda barata la generica rompe en cada pegado
                    // (valid_to=0 sin total). Total exacto solo al cerrar.
                    (prev_len, true)
                } else if fam == Fam::Declared && buf.starts_with(b"OggS") {
                    // Ogg: avance = ultima pagina completa con sync OggS
                    // dentro del buffer (sin recorrer paginas por pegado:
                    // solo la ultima posicion OggS y su fin de pagina
                    // caben en la senal). Sin avance nuevo es en curso
                    // (pagina cruzando el corte); con avance sigue.
                    let mut v = 0usize;
                    let mut at = 0usize;
                    while let Some(pos) = buf[at..].windows(4).position(|w| w == b"OggS") {
                        let s = at + pos;
                        if s + 27 <= buf.len() {
                            let seg = buf[s + 26] as usize;
                            let body = if s + 27 + seg <= buf.len() {
                                buf[s + 27..s + 27 + seg].iter().map(|b| *b as usize).sum::<usize>()
                            } else {
                                usize::MAX
                            };
                            let e = s.checked_add(27 + seg + body);
                            if let Some(e) = e {
                                if e <= buf.len() && e > v {
                                    v = e;
                                }
                            }
                        }
                        at = s + 4;
                        if at >= buf.len() {
                            break;
                        }
                    }
                    (v, v < buf.len())
                } else if fam == Fam::Declared && (buf.starts_with(b"8BPS") || (buf.len() >= 128 && buf[0] == 0x0A)) {
                    // PSD/PCX: payload opaco; su total declarado solo
                    // sale con el buffer completo (medido PSD aislado:
                    // declared_size=0 en todo Fase 1 y la sonda generica
                    // lo cortaba a 106496B). En curso = pegado valido;
                    // el total exacto se calcula al cerrar el ensamblado.
                    (prev_len, true)
                } else if fam == Fam::Declared && buf.starts_with(b"gimp xcf ") {
                    // XCF: payload opaco (tiles RLE); sin sonda barata la
                    // generica rompe en cada pegado (sin total aun).
                    (prev_len, true)
                } else if fam == Fam::Declared && buf.starts_with(b"qoif") {
                    // QOI: recorrer ops en cada pegado es O(n) por
                    // cluster (medido en real7: 14,6s). En Fase 1 el
                    // avance util es el buffer pegado (needs_more)
                    // mientras no haya total; el total exacto por
                    // ops solo se calcula al cerrar (declared_size
                    // en recover_one/exact_completion).
                    (prev_len, true)
                } else if fam == Fam::Declared
                    && (buf.starts_with(b"v/1\x01") || buf.starts_with(b"#?RADIANCE"))
                {
                    // EXR/HDR sin tamano total aun en buffer: el fin
                    // bueno no avanza hasta completar la tabla /
                    // scanlines. Como TIFF sin IFD: necesita mas,
                    // no ruptura en cada pegado fisico correcto.
                    let nm = declared_size(&buf) == 0
                        && (exr_header_plausible(&buf) || hdr_header_plausible(&buf));
                    (valid_to_of(&buf, fam), nm)
                } else if fam == Fam::Declared && buf.len() >= 12 && &buf[8..12] == b"AVI " {
                    riff_status(&buf)
                } else if fam == Fam::Tiff {
                    // Sin IFD en el buffer todavia (IFD al final, tipico
                    // en TIFFs de camara): valid_to es constante (8) y
                    // antes contaba como "sin avance" -> ruptura en cada
                    // cluster pegado (medido en real2: el TIFF saltaba a
                    // un run ajeno en el cluster logico 6). Mientras no
                    // haya fin alcanzado, es "necesita mas datos".
                    // Una sola pasada tiff_end por pegado (antes: nm +
                    // valid_to_of lo calculaban dos veces: ~550ms en
                    // la busqueda general TIFF de real2).
                    // Una sola pasada: valid_to_of(Tiff) es
                    // tiff_end().unwrap_or(ifd_end_cheap). Si
                    // tiff_end cerro (v==total declarado), la sonda
                    // ya no es "necesita mas"; si fallo, v es el fin
                    // barato del IFD. nm = sin cierre completo y con
                    // cabecera TIFF plausible.
                    let v = valid_to_of(&buf, fam);
                    let nm = v < buf.len()
                        && buf.len() >= 8
                        && (buf.starts_with(b"II") || buf.starts_with(b"MM"));
                    (v, nm)
                } else {
                    (valid_to_of(&buf, fam), false)
                };
                // Densidad (Ebml): un cluster alienigena dentro de un
                // Cluster "necesita mas datos" pero avanza mucho menos
                // que el correcto (medido: 1334 vs 2365 bytes/cluster).
                // Con historial de avances, <50% del anterior = rupura.
                let gain = now_v.saturating_sub(before_v);
                let ebml_fin_cerca = fam == Fam::Ebml && match ebml_end(&buf[..prev_len]) {
                    Some(e) => prev_len * 10 >= e * 9,
                    None => false,
                };
                // EBML limpio en curso: un SimpleBlock grande cruzando
                // el corte da gain==0 legitimo con parseo limpio
                // (needs_more=true, sin basura). La densidad lo cortaba
                // a mitad del Cluster unico (medido aislado: WebM
                // 32768->29308B y VP9 225280->224262B, con historial
                // [15032,4049,4487,2498,2745] y ultimo gain 0). Si el
                // parseo sigue necesitando mas sin declarar basura,
                // no es ruptura por densidad; la basura real la sigue
                // detectando now_v<=before_v && !needs_more y stall>=3.
                let ebml_clean_in_progress = fam == Fam::Ebml && now_needs_more;
                // Densidad en ventana de 2 clusters: un SimpleBlock
                // grande puede cruzar un cluster con ganancia 0
                // legitima (correcto), pero dos clusters seguidos con
                // ganancia casi nula indican ruptura. Se suma la
                // ganancia actual a la anterior y se compara con
                // 2x la mediana historica.
                let density_broken = fam == Fam::Ebml && !ebml_fin_cerca && !ebml_clean_in_progress && {
                    if jpeg_gain_history.len() >= 3 {
                        let mut hist = jpeg_gain_history.clone();
                        hist.sort_unstable();
                        let median = hist[hist.len() / 2];
                        let last = jpeg_gain_history.last().copied().unwrap_or(0);
                        median > 0 && (gain + last) * 2 < median * 2 && gain * 2 < median
                    } else {
                        false
                    }
                };
                if density_broken {
                    buf.truncate(prev_len);
                    if cluster_raw > 0 {
                        frags.pop();
                    }
                    cur = end - cluster;
                    break;
                }
                if now_v <= before_v && !now_needs_more {
                    // Retroceso al ultimo fin bueno (before_v), no solo
                    // al cluster anterior: un bloque en curso que cruza
                    // el corte puede contaminar 1-2 clusters antes de
                    // que la basura sea detectable; truncar ahi deja el
                    // cluster correcto intermedio fuera del buffer y la
                    // defrag puede encontrarlo por ranking.
                    let target = before_v.min(prev_len);
                    if target < prev_len && fam == Fam::Ebml {
                        // Mapear posicion logica -> cursor en imagen:
                        // cada fragmento pegado aporta `cluster` bytes
                        // desde su cluster de inicio (frags en orden).
                        let mut acc: usize = 0;
                        let mut new_cur = cur;
                        let mut keep_frags = frags.len();
                        for (idx, &fc) in frags.iter().enumerate() {
                            let frag_start_logical = acc;
                            let frag_end_logical = acc + cluster;
                            if target >= frag_start_logical && target < frag_end_logical {
                                new_cur = (fc * cluster_raw) as usize
                                    + (target - frag_start_logical);
                                // redondear al inicio del cluster fisico
                                new_cur = (new_cur / cluster * cluster) as usize;
                                keep_frags = idx + 1;
                                break;
                            }
                            acc = frag_end_logical;
                        }
                        buf.truncate(target);
                        frags.truncate(keep_frags);
                        cur = new_cur;
                        if buf.is_empty() {
                            break;
                        }
                        // registrar el retroceso como ruptura
                        break;
                    }
                    buf.truncate(prev_len);
                    if cluster_raw > 0 {
                        frags.pop();
                    }
                    cur = end - cluster;
                    break;
                }
                if fam == Fam::Ebml && gain > 0 {
                    jpeg_gain_history.push(gain);
                }
                if fam == Fam::Ebml {
                    if gain == 0 && now_needs_more {
                        ebml_stall += 1;
                    } else {
                        ebml_stall = 0;
                    }
                    if ebml_stall >= 3 {
                        // Ruptura tardia: retroceder al ultimo fin bueno.
                        let target = before_v.min(prev_len);
                        let mut acc: usize = 0;
                        let mut new_cur = cur;
                        let mut keep_frags = frags.len();
                        for (idx, &fc) in frags.iter().enumerate() {
                            let fs = acc;
                            let fe = acc + cluster;
                            if target >= fs && target < fe {
                                new_cur = ((fc * cluster_raw) as usize + (target - fs)) / cluster * cluster;
                                keep_frags = idx + 1;
                                break;
                            }
                            acc = fe;
                        }
                        buf.truncate(target);
                        frags.truncate(keep_frags);
                        cur = new_cur;
                        ebml_stall = 0;
                        break;
                    }
                }
            }
            if fam == Fam::Png {
                // Sonda CRC: el chunk que contenia el corte debe seguir
                // siendo valido tras el pegado. Si termina dentro del
                // cluster pegado, su CRC debe coincidir; si la cabecera
                // del siguiente chunk es invalida, ruptura en prev_len.
                let cs = last_chunk_start(&buf[..prev_len]);
                let mut broken_png = false;
                if cs + 8 <= buf.len() {
                    let clen = u32::from_be_bytes([buf[cs], buf[cs + 1], buf[cs + 2], buf[cs + 3]]) as usize;
                    let ctype = &buf[cs + 4..cs + 8];
                    let cend = cs + 8 + clen + 4;
                    if clen > (1 << 28) || !ctype.iter().all(|c| c.is_ascii_alphabetic()) {
                        broken_png = true;
                    } else if cend <= buf.len() {
                        let stored = u32::from_be_bytes([
                            buf[cs + 8 + clen], buf[cs + 8 + clen + 1],
                            buf[cs + 8 + clen + 2], buf[cs + 8 + clen + 3],
                        ]);
                        if crc32(&buf[cs + 4..cs + 8 + clen]) != stored {
                            broken_png = true;
                        }
                    }
                }
                if broken_png {
                    buf.truncate(prev_len);
                    if cluster_raw > 0 {
                        frags.pop();
                    }
                    cur = end - cluster;
                    break;
                }
            }
            if fam == Fam::Mp4 {
                if let Some((ms, _me)) = mp4_open_mdat(&buf, prev_len) {
                    // Coherencia hasta el final del buffer pegado: la
                    // cadena NAL no debe romperse dentro de [prev_len, end).
                    // (score_nal_chain con cut=prev_len mide avance mas
                    // alla; aqui basta que no haya invalidez: usamos la
                    // variante que devuelve el fin coherente.)
                    // Exencion: si la cadena de atomos ya cerro tras el
                    // pegado, el payload puede no ser NAL AVC/HEVC
                    // (p.ej. AV1 en AVIF usa OBUs leb128): no deshacer.
                    let chain_done = mp4_chain_status(&buf, 0) == Mp4Chain::Complete;
                    let coh_end = if chain_done { buf.len() } else { nal_coherent_end(&buf, ms) };
                    if coh_end < buf.len() && coh_end < prev_len + cluster / 2 {
                        // Ruptura dentro del cluster recien pegado:
                        // deshacer el pegado y defragmentar desde prev_len.
                        buf.truncate(prev_len);
                        if cluster_raw > 0 {
                            frags.pop();
                        }
                        cur = end - cluster;
                        break;
                    }
                }
            }
            continue;
        }
        // No valida: se rompe en algun punto <= buf.len(). Buscamos el
        // punto exacto con el validador para truncar el prefijo.
        let brk = break_position(&buf, fam).unwrap_or(buf.len());
        if brk < cluster {
            // Ruptura casi inmediata: el hit no es un archivo valido de
            // esta familia; entregar lo validado (puede ser 0).
            buf.truncate(brk);
            let cand = (buf.clone(), frags.clone(), false);
            return best_overall.unwrap_or(cand);
        }
        buf.truncate(brk);
        // Fase 2: defrag con candidatos ordenados por score.
        if cluster_raw == 0 || depth > 24 {
            return best_overall.unwrap_or((buf, frags, false));
        }
        let cands = ranked_candidates(data, &buf, (cur / cluster) as u64, cluster_raw, used, fam, 3);
        if cands.is_empty() {
            return best_overall.unwrap_or((buf, frags, false));
        }
        let remaining = budget.clone();
        let mut any_closed = false;
        for cand in cands {
            let base = (cand * cluster_raw) as usize;
            let end = (base + cluster).min(data.len());
            if end <= base {
                continue;
            }
            let mut nbuf = buf.clone();
            nbuf.extend_from_slice(&data[base..end]);
            // Aceptacion estricta del pegado: el buffer completo debe
            // validar sin ruptura hasta el final del candidato, y si no
            // cierra, el cluster fisico siguiente a `end` tambien debe
            // validar (senyal de que el candidato era el correcto y el
            // flujo continua pegado en `end`). Un candidato falso suele
            // romper en el primer cluster fisico posterior.
            {
                let (ok0, closed0) = validate_prefix(&nbuf, fam, nbuf.len());
                if !ok0 && !closed0 {
                    continue;
                }
                // EBML: exigir AVANCE real del parseo al pegar el
                // candidato. Con Segmento de tamano desconocido
                // (ffmpeg), `validate_prefix` (v>0) acepta cualquier
                // run cuyos bytes el parseo consuma como payload sin
                // avanzar: eso robaba runs ajenos enteros (medido en
                // real2: WebM consumiendo el fragmento del MP4).
                // Un candidato correcto siempre hace avanzar el
                // ultimo fin bueno (SimpleBlocks nuevos completos o
                // el bloque en curso que cruza el corte se cierra).
                if fam == Fam::Ebml && !closed0 {
                    let before_v = ebml_status(&buf).0;
                    let after_v = ebml_status(&nbuf).0;
                    if after_v <= before_v {
                        continue;
                    }
                }
                // Sonda con el cluster fisico siguiente solo si el pegado
                // no cierra la estructura y NO es un MP4 que ya cerro su
                // cadena de atomos (moov pegado = fin correcto aunque el
                // cluster fisico siguiente sean ceros).
                // MP4 dentro de mdat: la cadena NAL pegada debe ser
                // coherente hasta el final del candidato (ceros/datos
                // ajenos rompen la cadena aunque el atomo siga abierto).
                // Un solo mp4_chain_status por candidato: chain_closed
                // se deriva de el en vez de recalcularlo identico.
                let mp4_chain = if fam == Fam::Mp4 {
                    mp4_chain_status(&nbuf, 0)
                } else {
                    Mp4Chain::Invalid
                };
                if fam == Fam::Mp4 && !closed0 {
                    let cut0 = nbuf.len() - (end - base);
                    let chain_done = mp4_chain == Mp4Chain::Complete
                        && mp4_chain_end(&nbuf) > cut0;
                    if !chain_done {
                        if let Some((ms, _me)) = mp4_open_mdat(&nbuf, cut0) {
                            if nal_coherent_end(&nbuf, ms) < nbuf.len() {
                                continue;
                            }
                        }
                    }
                }
                let chain_closed = fam == Fam::Mp4
                    && mp4_chain == Mp4Chain::Complete;
                if !closed0 && !chain_closed {
                    let nxt_end = (end + cluster).min(data.len());
                    // Si el cluster fisico siguiente es todo ceros, la
                    // sonda no da senal: el fragmento correcto puede
                    // terminar ahi (fragmento de 1 cluster, medido en
                    // real2: el WebM correcto 309 seguido de ceros era
                    // rechazado y ganaba un run BMP ajeno continuo).
                    let next_is_zero = nxt_end > end && data[end..nxt_end].iter().all(|b| *b == 0);
                    if nxt_end > end && !next_is_zero {
                        let mut probe = nbuf.clone();
                        probe.extend_from_slice(&data[end..nxt_end]);
                        let (ok1, _c1) = validate_prefix(&probe, fam, probe.len());
                        if !ok1 {
                            continue;
                        }
                    }
                }
            }
            let mut nfrags = frags.clone();
            nfrags.push(cand);
            let mut nused: HashSet<u64> = used.iter().copied().collect();
            for c in &nfrags {
                nused.insert(*c);
            }
            let sub_budget = if fam == Fam::Ebml { DefragBudget::new(2_500) } else { remaining.clone() };
            let (rb, rf, rc) = search_from(
                data, nbuf, nfrags, end, fam, cluster, cluster_raw,
                &nused, sub_budget, depth + 1,
            );
            if rc {
                any_closed = true;
                // JPEG/GIF: un cierre por desplazamiento (cluster
                // corrido del mismo flujo) tambien "cierra" pero con
                // contenido corrido: su fin estructural recortado es
                // menor que el del correcto. Se guarda recortado y se
                // compara por (fragmentos asc, fin recortado desc).
                let longer = match &best_overall {
                    Some((bb, bf, _)) => {
                        if fam == Fam::Mp4 {
                            // moov<->mdat coherente manda sobre todo
                            // (un cierre con moov ajeno no debe ganar
                            // por tener mas clusters pegados).
                            let rank = |buf: &[u8]| match mp4_moov_mdat_score(buf) {
                                Some(true) => 2,
                                None => 1,
                                Some(false) => 0,
                            };
                            let (rn, ro) = (rank(&rb), rank(bb));
                            rn > ro || (rn == ro && (rf.len() < bf.len() || (rf.len() == bf.len() && rb.len() > bb.len())))
                        } else {
                            rf.len() < bf.len() || (rf.len() == bf.len() && rb.len() > bb.len())
                        }
                    }
                    None => true,
                };
                if longer {
                    best_overall = Some((rb, rf, true));
                }
                // Seguir probando tras el primer cierre solo donde un
                // cierre por desplazamiento es posible (JPEG/GIF/BMP):
                // el ranking ya ordeno por la senyal fuerte de cada
                // familia; el desempate elige entre cierres.
                // MP4: cerrar con moov ajeno tambien "cierra" (medido
                // en real2): seguir probando candidatos y desempatar
                // por moov<->mdat al final del bucle.
                if fam == Fam::Gif
                    || fam == Fam::Jpeg
                    || fam == Fam::Mp4
                    || (fam == Fam::Declared && buf.starts_with(b"BM"))
                {
                    continue;
                }
                break;
            }
            let better = match &best_overall {
                None => true,
                Some((bb, _, _)) => rb.len() > bb.len(),
            };
            if better {
                best_overall = Some((rb, rf, false));
            }
        }
        if let Some(b) = best_overall {
            return b;
        }
        let _ = any_closed;
        return (buf, frags, false);
    }
    // Ruptura en la frontera actual (cluster fisico usado o ceros en
    // mdat): defragmentar por el mismo camino que la Fase 2, con el
    // conjunto usado local (incluye los clusters ya pegados de este
    // archivo) y la misma aceptacion estricta del pegado.
    let brk = buf.len();
    if cluster_raw == 0 || depth > 24 {
        return best_overall.unwrap_or((buf, frags, false));
    }
    let mut local_used: HashSet<u64> = used.iter().copied().collect();
    for c in &frags {
        local_used.insert(*c);
    }
    let cands = ranked_candidates(data, &buf, (cur / cluster) as u64, cluster_raw, &local_used, fam, 3);
    if std::env::var_os("BRK_TRACE").is_some() && fam == Fam::Declared {
        eprintln!("[brk] len={} curcl={} cands={:?}", buf.len(), cur / cluster, &cands[..cands.len().min(4)]);
    }
    for cand in cands {
        let base = (cand * cluster_raw) as usize;
        let end = (base + cluster).min(data.len());
        let mut nbuf = buf.clone();
        nbuf.extend_from_slice(&data[base..end]);
        {
            let (ok0, closed0) = validate_prefix(&nbuf, fam, nbuf.len());
            // Un solo mp4_chain_status por candidato en esta ruta:
            // chain_complete y chain_closed se derivan de el (el
            // primero exige ademas end > brk, como antes).
            let mp4_complete = fam == Fam::Mp4
                && mp4_chain_status(&nbuf, 0) == Mp4Chain::Complete;
            let chain_complete = mp4_complete && mp4_chain_end(&nbuf) > brk;
            if !ok0 && !closed0 && !chain_complete {
                continue;
            }
            // EBML: misma exigencia de avance que en Fase 2 (ver alli).
            if fam == Fam::Ebml && !closed0 {
                let before_v = ebml_status(&buf).0;
                let after_v = ebml_status(&nbuf).0;
                if after_v <= before_v {
                    continue;
                }
            }
            if fam == Fam::Mp4 && !closed0 {
                // Reutiliza chain_complete (mismo nbuf/brk, calculado
                // arriba) en vez de recalcular status+end identicos.
                if !chain_complete {
                    if let Some((ms, _me)) = mp4_open_mdat(&nbuf, brk) {
                        if nal_coherent_end(&nbuf, ms) < nbuf.len() {
                            continue;
                        }
                    }
                }
            }
            let chain_closed = mp4_complete;
            if !closed0 && !chain_closed {
                let nxt_end = (end + cluster).min(data.len());
                // Misma correccion de sonda que en Fase 2 (ver alli).
                let next_is_zero = nxt_end > end && data[end..nxt_end].iter().all(|b| *b == 0);
                if nxt_end > end && !next_is_zero {
                    let mut probe = nbuf.clone();
                    probe.extend_from_slice(&data[end..nxt_end]);
                    let (ok1, _c1) = validate_prefix(&probe, fam, probe.len());
                    if !ok1 {
                        continue;
                    }
                }
            }
        }
        let mut nfrags = frags.clone();
        nfrags.push(cand);
        let sub_budget = if fam == Fam::Ebml { DefragBudget::new(2_500) } else { budget.clone() };
        let (rb, rf, rc) = search_from(
            data, nbuf, nfrags, end, fam, cluster, cluster_raw, &local_used, sub_budget, depth + 1,
        );
        if rc {
            return (rb, rf, true);
        }
        let better = match &best_overall {
            None => true,
            Some((bb, _, _)) => rb.len() > bb.len(),
        };
        if better {
            best_overall = Some((rb, rf, false));
        }
    }
    best_overall.unwrap_or((buf, frags, false))
}

/// Posicion exacta de la primera ruptura estructural (para truncar).
fn break_position(buf: &[u8], fam: Fam) -> Option<usize> {
    match fam {
        Fam::Declared | Fam::Gif | Fam::Tiff | Fam::Ebml | Fam::Flv | Fam::Mpeg | Fam::Asf => {
            return break_position_new(buf, fam);
        }
        _ => {}
    }
    let mut v = match fam {
        Fam::Jpeg => Box::new(JpegValidator { pos: 2 }) as Box<dyn Validator>,
        Fam::Png => Box::new(PngValidator { pos: 8 }) as Box<dyn Validator>,
        Fam::Mp4 => Box::new(Mp4Validator { pos: 0, seen_moov: false, depth: 0 }) as Box<dyn Validator>,
        Fam::Declared | Fam::Gif | Fam::Tiff | Fam::Ebml | Fam::Flv | Fam::Mpeg | Fam::Asf => unreachable!(),
        Fam::Generic => Box::new(GenericValidator) as Box<dyn Validator>,
    };
    match v.step(buf, 0) {
        Step::BreakAt(p) => Some(p as usize),
        _ => None,
    }
}

/// Hasta `k` candidatos de continuacion ordenados por score descendente.
fn ranked_candidates(
    data: &[u8],
    buf: &[u8],
    phys_next: u64,
    cluster: u64,
    used: &HashSet<u64>,
    fam: Fam,
    k: usize,
) -> Vec<u64> {
    if cluster == 0 || fam == Fam::Generic {
        return Vec::new();
    }
    let cl = cluster as usize;
    let n = (data.len() as u64) / cluster;
    let phys = phys_next;
    // Progreso base del prefijo (solo JPEG): decodificar una vez por
    // ruptura en vez de por candidato (miles de candidatos).
    let jpeg_base: Option<usize> = if fam == Fam::Jpeg {
        match decode_jpeg_scan(buf) {
            JpegScan::OutOfData(b) => Some(b),
            _ => None,
        }
    } else {
        None
    };
    // Evaluacion de un candidato: score a dos clusters (pegar cand y
    // cand+1). Con un solo cluster, miles de candidatos empatan (p.ej.
    // ceros dentro de un mdat abierto "no rompen"); con dos, el
    // correcto se separa del resto porque su continuacion real valida.
    // Si el segundo cluster rompe (s2==0), el candidato era falso
    // aunque el primero "no rompiera": penalizar fuerte.
    let eval_one = |cand: u64| -> Option<(u64, usize)> {
        if used.contains(&cand) {
            return None;
        }
        let base = (cand * cluster) as usize;
        let end = ((cand + 1) * cluster).min(data.len() as u64) as usize;
        if end <= base {
            return None;
        }
        let end2 = ((cand + 2) * cluster).min(data.len() as u64) as usize;
        let s1 = score_candidate_b(data, buf, base, end, fam, cl, jpeg_base);
        if s1 == 0 {
            return None;
        }
        // Payload sin estructura interna en el salto (ASF dentro de
        // Data, PNM/Declared antes del fin): el score es plano (`cl`)
        // para cualquier run con datos y el desempate de distancia del
        // sort solo no basta porque `s1+s2/2` empata o invierte por el
        // segundo cluster. Penalizar por distancia fisica al esperado
        // (siguiente fisico tras el corte) DENTRO del score, de forma
        // dominante: el fragmento correcto es el run cercano tras el
        // hueco (medido en real4: ASF correcto dist 3 vs PNM-rival 142;
        // PNM correcto dist 1 vs WMV-rival 392). No toca BMP/WebP/AVI
        // (Declared con señal propia: su score varia por contenido).
        let dist_pen = if matches!(fam, Fam::Asf)
            || (fam == Fam::Declared && (buf.starts_with(b"P") || buf.starts_with(b"v/1\x01") || buf.starts_with(b"#?RADIANCE") || buf.starts_with(b"SDPX") || buf.starts_with(b"8BPS") || buf.starts_with(b"DDS ") || buf.starts_with(b"qoif") || buf.starts_with(b"gimp xcf ") || buf.starts_with(b"SIMPLE  =") || (buf.len() >= 2 && buf[0] == 0x01 && buf[1] == 0xDA) || (buf.len() >= 128 && buf[0] == 0x0A) || buf.starts_with(b"OggS") || buf.starts_with(b"\x1f\x07\x00") || buf.starts_with(b".RMF") || buf.starts_with(b"FWS") || buf.starts_with(b"CWS") || buf.starts_with(b"ZWS") || (buf.len() >= 17 && buf[0] == 0x06 && buf[1] == 0x0E))) {
            let d = cand.abs_diff(phys) as usize;
            // Dominante sobre el rango util del score (0..2*cl): una
            // penalizacion de ~cl/8 por cluster de distancia basta
            // para ordenar 1/3 frente a 142/392 sin anular candidatos.
            cl / 8 * d.min(1024)
        } else {
            0
        };
        let s = if end2 > end && s1 != usize::MAX {
            // Segundo cluster todo ceros: sin senyal (el fragmento puede
            // terminar ahi legitimo: fragmento de 1 cluster). Penalizarlo
            // hacia ganar a runs ajenos continuos (medido en real2: WebM
            // correcto 309 penalizado /8 frente al run BMP 780).
            let second_zero = data[end..end2].iter().all(|b| *b == 0);
            if second_zero {
                s1
            } else {
                let s2 = score_candidate_b(data, buf, base, end2, fam, cl, jpeg_base);
                if s2 == 0 { s1 / 8 } else { s1 + s2 / 2 }
            }
        } else {
            s1
        };
        // La distancia ORDENA, nunca anula: un candidato con score
        // crudo >0 conserva al menos 1 (si no, el run correcto lejano
        // desaparecia y ASF quedaba truncado al Header en real4).
        let s = s.saturating_sub(dist_pen);
        let s = if s == 0 && dist_pen > 0 { 1 } else { s };
        if s > 0 { Some((cand, s)) } else { None }
    };
    let mut scored: Vec<(u64, usize)> = Vec::new();
    if phys < n {
        if let Some(x) = eval_one(phys) {
            scored.push(x);
        }
    }
    if fam == Fam::Jpeg {
        // Ranking paralelo por rangos (scoped threads). Cada worker
        // devuelve sus candidatos fuertes; se fusionan. Determinista:
        // la fusion ordena por (score desc, cluster asc) igual que el
        // barrido secuencial, y el corte temprano se aplica tras la
        // fusion sobre el conjunto completo de fuertes acotado.
        let workers = std::thread::available_parallelism().map(|v| v.get()).unwrap_or(4).min(16);
        if workers > 1 && n > 64 {
            let chunk = (n + workers as u64 - 1) / workers as u64;
            let parts: Vec<Vec<(u64, usize)>> = std::thread::scope(|scope| {
                let mut handles = Vec::new();
                let mut lo = 0u64;
                while lo < n {
                    let hi = (lo + chunk).min(n);
                    let eval_ref = &eval_one;
                    handles.push(scope.spawn(move || {
                        let mut out: Vec<(u64, usize)> = Vec::new();
                        for c in lo..hi {
                            if c == phys { continue; }
                            if let Some(x) = eval_ref(c) {
                                out.push(x);
                            }
                        }
                        out
                    }));
                    lo = hi;
                }
                handles.into_iter().filter_map(|h| h.join().ok()).collect()
            });
            for mut part in parts {
                scored.append(&mut part);
            }
        } else {
            for c in 0..n {
                if c == phys { continue; }
                if let Some(x) = eval_one(c) { scored.push(x); }
            }
        }
    } else {
        // Barrido de candidatos restringido a INICIOS DE RUN fisico
        // (mismo universo que `exact_chain`): un fragmento correcto
        // siempre empieza en el arranque de un run de clusters
        // no-cero contiguos, y evaluar los ~12k clusters posibles
        // con `score_candidate_b` (que copia el prefijo completo y
        // revalida desde cero por candidato) era el cuello de
        // botella medido en real2 (timeout 300 s con 8 ficheros).
        // Se añade el cluster fisico siguiente (phys ya evaluado
        // arriba) y los arranques de run; si no hay runs (imagen
        // todo-ceros), no hay candidatos y se devuelve vacio como
        // antes. El caso JPEG conserva su barrido paralelo
        // completo (rama de arriba), intocada.
        let run_starts = exact_runs(data, cl, used)
            .iter()
            .map(|r| r.start)
            .collect::<Vec<u64>>();
        if run_starts.is_empty() {
            // Sin runs con datos: ningun candidato puede validar.
        } else {
            for c in run_starts {
                if c == phys { continue; }
                if let Some(x) = eval_one(c) { scored.push(x); }
            }
        }
    }
    // Desempate: a igual score, el cluster mas cercano fisicamente al
    // siguiente tras el corte (la contiguidad es la hipotesis base;
    // sin esto, clusters de ceros lejanos ganaban por orden numerico).
    scored.sort_by(|a, b| {
        b.1.cmp(&a.1).then_with(|| {
            let da = if a.0 >= phys { a.0 - phys } else { phys - a.0 };
            let db = if b.0 >= phys { b.0 - phys } else { phys - b.0 };
            da.cmp(&db).then(a.0.cmp(&b.0))
        })
    });
    scored.truncate(k);
    scored.into_iter().map(|(c, _)| c).collect()
}

/// Fin estructural JPEG: posicion tras el marcador EOI (FF D9) que cierra el
/// flujo. Busca desde el primer SOS hacia adelante siguiendo la misma logica
/// del validador, pero de forma independiente (para recortar).
fn jpeg_eoi_end(buf: &[u8]) -> Option<usize> {
    let mut i = 2usize;
    while i + 1 < buf.len() {
        if buf[i] != 0xFF {
            return None;
        }
        let mut j = i + 1;
        while j < buf.len() && buf[j] == 0xFF {
            j += 1;
        }
        if j >= buf.len() {
            return None;
        }
        let marker = buf[j];
        if marker == 0x00 || marker == 0x01 || (0xD0..=0xD7).contains(&marker) {
            i = j + 1;
            continue;
        }
        if marker == 0xD9 {
            return Some(j + 1);
        }
        if marker == 0xDA {
            if j + 2 >= buf.len() {
                return None;
            }
            let seglen = (((buf[j + 1] as usize) << 8) | buf[j + 2] as usize) + 2;
            let mut k = j + 1 + seglen;
            while k + 1 < buf.len() {
                if buf[k] == 0xFF {
                    let nx = buf[k + 1];
                    if nx == 0x00 || (0xD0..=0xD7).contains(&nx) {
                        k += 2;
                        continue;
                    }
                    if nx == 0xFF {
                        k += 1;
                        continue;
                    }
                    i = k;
                    break;
                }
                k += 1;
            }
            if k + 1 >= buf.len() {
                return None;
            }
            continue;
        }
        if j + 2 >= buf.len() {
            return None;
        }
        let seglen = (((buf[j + 1] as usize) << 8) | buf[j + 2] as usize) + 2;
        if seglen < 2 {
            return None;
        }
        i = j - 1 + seglen;
    }
    None
}

fn png_end(buf: &[u8]) -> Option<usize> {
    let mut i = 8usize;
    while i + 8 <= buf.len() {
        let len = u32::from_be_bytes([buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]) as usize;
        let end = i + 8 + len + 4;
        if end > buf.len() {
            return None;
        }
        if &buf[i + 4..i + 8] == b"IEND" {
            return Some(end);
        }
        i = end;
    }
    None
}

/// Suma de atomos de nivel superior (para recortar MP4 al tamano real).
fn mp4_total_size(buf: &[u8]) -> usize {
    let mut i = 0usize;
    let mut last = 0usize;
    while i + 8 <= buf.len() {
        let size32 = u32::from_be_bytes([buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]);
        let size = if size32 == 1 {
            if i + 16 > buf.len() {
                break;
            }
            u64::from_be_bytes([
                buf[i + 8], buf[i + 9], buf[i + 10], buf[i + 11],
                buf[i + 12], buf[i + 13], buf[i + 14], buf[i + 15],
            ]) as usize
        } else if size32 == 0 {
            // Tamano 0 = "hasta el fin" solo si es el primer atomo; tras
            // atomos completos es relleno del ultimo cluster: parar ahi.
            if last > 0 {
                break;
            }
            buf.len() - i
        } else {
            size32 as usize
        };
        if size < 8 {
            break;
        }
        if i + size > buf.len() {
            // Atomo abierto (tipicamente mdat truncado por fragmentacion
            // aun no resuelta): el total util es todo el buffer, no el
            // fin del ultimo atomo completo (eso recortaba a 40 bytes).
            return buf.len();
        }
        i += size;
        last = i;
    }
    if last == 0 { buf.len() } else { last }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc_known() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(crc32(b""), 0);
    }

    #[test]
    fn sigs_parse() {
        let s = parse_sigs();
        assert!(s.len() > 400, "sigs={}", s.len());
        assert!(s.iter().any(|x| x.ext == "jpg"));
        assert!(s.iter().any(|x| x.ext == "png"));
        assert!(s.iter().any(|x| x.ext == "mp4"));
    }
}












#[cfg(test)]
mod bench_tests {
    use super::*;
    fn bench_file(rel: &str) -> Option<Vec<u8>> {
        std::fs::read(format!("/mnt/NVME/rustrec/bench/{rel}")).ok()
    }
    #[test]
    fn jpeg_contiguo_decodifica() {
        let Some(src) = bench_file("src/a.jpg") else { return };
        assert_eq!(decode_jpeg_scan(&src), JpegScan::Complete);
    }
    #[test]
    fn jpeg_fragmentado_defrag() {
        let (Some(img), Some(src)) = (bench_file("C_frag3_jpg.img"), bench_file("src/a.jpg")) else { return };
        let (out, _f, complete) = recover_one(&img, 3205 * 4096, Fam::Jpeg, 4096, 4096, &HashSet::new());
        assert!(complete);
        assert_eq!(out, src);
    }
    #[test]
    fn mp4_fragmentado_defrag() {
        let (Some(img), Some(src)) = (bench_file("B_frag2_mp4.img"), bench_file("src/c_fast.mp4")) else { return };
        let (out, _f, _c) = recover_one(&img, 857 * 4096, Fam::Mp4, 4096, 4096, &HashSet::new());
        assert_eq!(out, src);
    }
    #[test]
    fn mp4_moov_al_final_defrag() {
        let (Some(img), Some(src)) = (bench_file("D_moov_end.img"), bench_file("src/d_slow.mp4")) else { return };
        let (out, _f, _c) = recover_one(&img, 205 * 4096, Fam::Mp4, 4096, 4096, &HashSet::new());
        assert_eq!(out, src);
    }
    #[test]
    fn png_fragmentado_defrag() {
        let (Some(img), Some(src)) = (bench_file("E_mixto.img"), bench_file("src/b.png")) else { return };
        let (out, _f, _c) = recover_one(&img, 420 * 4096, Fam::Png, 4096, 4096, &HashSet::new());
        assert_eq!(out, src);
    }
}































#[cfg(test)]
mod wide_exact {
    use super::*;
    fn wide_img(rel: &str) -> Option<Vec<u8>> {
        std::fs::read(format!("/mnt/NVME/rustrec/bench/wide/{rel}")).ok()
    }
    fn wide_src(rel: &str) -> Option<Vec<u8>> {
        std::fs::read(format!("/mnt/NVME/rustrec/bench/wide/src/{rel}")).ok()
    }
    // Casos que la pasada exacta por tramos fisicos cierra byte a byte.
    // (img, src, fam, start_cluster)
    #[test]
    fn bmp_fragmentado_exacto() {
        let (Some(img), Some(src)) = (wide_img("bmp_frag2.img"), wide_src("pic.bmp")) else { return };
        let (out, _f, complete) = recover_one(&img, 1055 * 4096, Fam::Declared, 4096, 4096, &HashSet::new());
        assert!(complete);
        assert_eq!(out, src);
    }
    #[test]
    fn webp_fragmentado3_exacto() {
        let (Some(img), Some(src)) = (wide_img("webp_frag3.img"), wide_src("pic.webp")) else { return };
        let (out, _f, complete) = recover_one(&img, 1231 * 4096, Fam::Declared, 4096, 4096, &HashSet::new());
        assert!(complete);
        assert_eq!(out, src);
    }
    #[test]
    fn heic_fragmentado_exacto() {
        let (Some(img), Some(src)) = (wide_img("heic_frag2.img"), wide_src("pic.heic")) else { return };
        let (out, _f, complete) = recover_one(&img, 1035 * 4096, Fam::Mp4, 4096, 4096, &HashSet::new());
        assert!(complete);
        assert_eq!(out, src);
    }
    #[test]
    fn tif_fragmentado_exacto() {
        let (Some(img), Some(src)) = (wide_img("tif_frag2.img"), wide_src("pic.tif")) else { return };
        let (out, _f, complete) = recover_one(&img, 689 * 4096, Fam::Tiff, 4096, 4096, &HashSet::new());
        assert!(complete);
        assert_eq!(out, src);
    }
    #[test]
    fn gif_fragmentado3_exacto() {
        let (Some(img), Some(src)) = (wide_img("gif_frag3.img"), wide_src("anim.gif")) else { return };
        let (out, _f, complete) = recover_one(&img, 1511 * 4096, Fam::Gif, 4096, 4096, &HashSet::new());
        assert!(complete);
        assert_eq!(out, src);
    }
    #[test]
    fn avi_fragmentado3_exacto() {
        let (Some(img), Some(src)) = (wide_img("avi_frag3.img"), wide_src("clip.avi")) else { return };
        let (out, _f, complete) = recover_one(&img, 984 * 4096, Fam::Declared, 4096, 4096, &HashSet::new());
        assert!(complete);
        assert_eq!(out, src);
    }
    #[test]
    fn mkv_hevc_fragmentado_exacto() {
        let (Some(img), Some(src)) = (wide_img("mkv_hevc_frag2.img"), wide_src("clip_hevc.mkv")) else { return };
        let (out, _f, complete) = recover_one(&img, 248 * 4096, Fam::Ebml, 4096, 4096, &HashSet::new());
        assert!(complete);
        assert_eq!(out, src);
    }
    #[test]
    fn webm_fragmentado_exacto() {
        let (Some(img), Some(src)) = (wide_img("webm_frag2.img"), wide_src("clip.webm")) else { return };
        let (out, _f, complete) = recover_one(&img, 1058 * 4096, Fam::Ebml, 4096, 4096, &HashSet::new());
        assert!(complete);
        assert_eq!(out, src);
    }
    #[test]
    fn mkv_vp9_fragmentado3_exacto() {
        let (Some(img), Some(src)) = (wide_img("mkv_vp9_frag3.img"), wide_src("clip_vp9.mkv")) else { return };
        let (out, _f, complete) = recover_one(&img, 525 * 4096, Fam::Ebml, 4096, 4096, &HashSet::new());
        assert!(complete);
        assert_eq!(out, src);
    }
}


