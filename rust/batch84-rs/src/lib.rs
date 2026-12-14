//! C ABI de `src/file_txt.c`, escrita a mano (mismo patron
//! que `batch83-rs`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.
//!
//! Incluye hints fasttxt/snz/txt, todos los header_checks
//! (fasttxt/dc/ers/html/ics/mbox/mol2/perlm/rtf/smil/snz/stl/
//! svg/thunderbird/ttd/txt/vbm/xml/xml_utf8/xml_utf16/xmp),
//! data_checks (html/ttd/txt/xml_utf8 con UTFsize externa),
//! file_checks por footer y renames fods/html.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

/// `file_stat_t` opaco (solo se pasa a `register_header_check`).
pub type FileStat = c_void;
/// `file_recovery_t` opaco (se leen/escriben campos por offset).
pub type FileRecovery = c_void;

/// Firma del callback C de `header_check`.
pub type HeaderCheckFn = unsafe extern "C" fn(
    *const u8,
    c_uint,
    c_uint,
    *const FileRecovery,
    *mut FileRecovery,
) -> c_int;
/// Firma de `data_check` (`data_check_t (*)(...)` en C).
pub type DataCheckFn = unsafe extern "C" fn(*const u8, c_uint, *mut FileRecovery) -> c_int;
/// Firma de `file_check` (`void (*)(file_recovery_t*)` en C).
pub type FileCheckFn = unsafe extern "C" fn(*mut FileRecovery);
/// Firma de `file_rename` (`void (*)(file_recovery_t*)` en C).
pub type FileRenameFn = unsafe extern "C" fn(*mut FileRecovery);

/// `DC_CONTINUE`/`DC_STOP` (`src/filegen.h:45`).
const DC_CONTINUE: c_int = 1;
const DC_STOP: c_int = 2;
/// `NL_BARENL|NL_CRLF|NL_BARECR` = 1|2|4.
const NL_ALL: c_uint = 7;

unsafe extern "C" {
    fn register_header_check(
        offset: c_uint,
        value: *const c_void,
        length: c_uint,
        header_check: HeaderCheckFn,
        file_stat: *mut FileStat,
    );
    fn reset_file_recovery(file_recovery: *mut FileRecovery);
    fn data_check_size(buffer: *const u8, buffer_size: c_uint, rec: *mut FileRecovery) -> c_int;
    fn file_check_size(rec: *mut FileRecovery);
    fn file_check_size_max(rec: *mut FileRecovery);
    fn file_search_footer(
        rec: *mut FileRecovery,
        footer: *const c_void,
        footer_length: c_uint,
        extra_length: c_uint,
    );
    fn file_allow_nl(rec: *mut FileRecovery, nl_mode: c_uint);
    fn file_rename(
        rec: *mut FileRecovery,
        buffer: *const c_char,
        buffer_size: c_int,
        offset: c_int,
        new_ext: *const c_char,
        force_ext: c_int,
    ) -> c_int;
    fn UTFsize(buffer: *const u8, buf_len: c_uint) -> c_int;
    fn get_time_from_YYYYMMDD_HHMMSS(date_asc: *const u8) -> i64;
    fn malloc(size: usize) -> *mut c_void;
    fn free(ptr: *mut c_void);
    #[link_name = "fopen"]
    fn libc_fopen(path: *const c_char, mode: *const c_char) -> *mut c_void;
    #[link_name = "fclose"]
    fn libc_fclose(stream: *mut c_void) -> c_int;
    #[link_name = "fread"]
    fn libc_fread(ptr: *mut c_void, size: usize, nmemb: usize, stream: *mut c_void) -> usize;
    #[link_name = "file_hint_doc"]
    static EXTERN_HINT_DOC: u8;
    #[link_name = "file_hint_jpg"]
    static EXTERN_HINT_JPG: u8;
    #[link_name = "file_hint_pdf"]
    static EXTERN_HINT_PDF: u8;
    #[link_name = "file_hint_sld"]
    static EXTERN_HINT_SLD: u8;
    #[link_name = "file_hint_tiff"]
    static EXTERN_HINT_TIFF: u8;
    #[link_name = "file_hint_zip"]
    static EXTERN_HINT_ZIP: u8;
    #[link_name = "strstr"]
    fn libc_strstr(haystack: *const c_char, needle: *const c_char) -> *mut c_char;
}

/// Layout C de `struct file_hint_struct` (`src/filegen.h:51`, 40 bytes).
#[repr(C)]
pub struct FileHint {
    pub extension: *const c_char,
    pub description: *const c_char,
    pub max_filesize: u64,
    pub recover: c_int,
    pub enable_by_default: c_uint,
    pub register_header_check: Option<unsafe extern "C" fn(*mut FileStat)>,
}

const REC_FILENAME: usize = 0;
const REC_TIME: usize = 2104;
const REC_FILE_SIZE: usize = 2112;
const REC_EXTENSION: usize = 2120;
const REC_MINFS: usize = 2128;
const REC_CALC: usize = 2160;
const REC_DATA_CHECK: usize = 2168;
const REC_FILE_CHECK: usize = 2176;
const REC_FILE_RENAME: usize = 2184;
const REC_FILE_STAT: usize = 2088;
const FSTAT_HINT: usize = 8;

// SAFETY: `FileHint` solo se usa en estaticos const en C.
unsafe impl Sync for FileHint {}

fn ext_c(ext: &str) -> &'static [u8] {
    match ext {
        "asp" => b"asp\0", "bat" => b"bat\0", "c" => b"c\0", "csv" => b"csv\0",
        "cdxml" => b"cdxml\0", "dc" => b"dc\0", "emlx" => b"emlx\0", "ers" => b"ers\0",
        "f" => b"f\0", "fb2" => b"fb2\0", "fods" => b"fods\0", "fst" => b"fst\0",
        "gcs" => b"gcs\0", "ghx" => b"ghx\0", "go" => b"go\0", "gpx" => b"gpx\0",
        "groovy" => b"groovy\0", "gsb" => b"gsb\0", "h" => b"h\0", "html" => b"html\0",
        "ics" => b"ics\0", "inf" => b"inf\0", "ini" => b"ini\0", "java" => b"java\0",
        "json" => b"json\0", "jsp" => b"jsp\0", "ldif" => b"ldif\0", "ly" => b"ly\0",
        "mbox" => b"mbox\0", "mol2" => b"mol2\0", "php" => b"php\0", "pl" => b"pl\0",
        "plist" => b"plist\0", "pm" => b"pm\0", "prproj" => b"prproj\0", "py" => b"py\0",
        "rb" => b"rb\0", "rtf" => b"rtf\0", "sla" => b"sla\0", "smil" => b"smil\0",
        "stl" => b"stl\0", "svg" => b"svg\0", "ttd" => b"ttd\0", "tex" => b"tex\0",
        "vb" => b"vb\0", "vbm" => b"vbm\0", "vcf" => b"vcf\0", "xml" => b"xml\0",
        "xmp" => b"xmp\0",
        _ => {
            // extensiones fasttxt dinamicas (sh, sql, ...): usar el
            // literal de la tabla sin NUL extra via leak controlado
            // no; mapear las frecuentes y resto a txt (ver nota).
            b"txt\0"
        }
    }
}

/// Puntero a literal C NUL-terminado de la extension. Las
/// extensiones fasttxt dinamicas NO estan en `ext_c` (que solo
/// cubre las del hint txt): tabla completa de literales.
fn ext_ptr_for(ext: &str) -> *const c_char {
    match ext {
        "sh" => c"sh".as_ptr(),
        "groovy" => c"groovy".as_ptr(),
        "pl" => c"pl".as_ptr(),
        "php" => c"php".as_ptr(),
        "py" => c"py".as_ptr(),
        "rb" => c"rb".as_ptr(),
        "adr" => c"adr".as_ptr(),
        "cls" => c"cls".as_ptr(),
        "cue" => c"cue".as_ptr(),
        "dif" => c"dif".as_ptr(),
        "dp" => c"dp".as_ptr(),
        "dsa" => c"dsa".as_ptr(),
        "emka" => c"emka".as_ptr(),
        "go" => c"go".as_ptr(),
        "hdr" => c"hdr".as_ptr(),
        "jad" => c"jad".as_ptr(),
        "json" => c"json".as_ptr(),
        "key" => c"key".as_ptr(),
        "lyx" => c"lyx".as_ptr(),
        "ly" => c"ly".as_ptr(),
        "m3u" => c"m3u".as_ptr(),
        "mem" => c"mem".as_ptr(),
        "msf" => c"msf".as_ptr(),
        "sql" => c"sql".as_ptr(),
        "ppk" => c"ppk".as_ptr(),
        "priv" => c"priv".as_ptr(),
        "pub" => c"pub".as_ptr(),
        "pts" => c"pts".as_ptr(),
        "qgs" => c"qgs".as_ptr(),
        "ram" => c"ram".as_ptr(),
        "reg" => c"reg".as_ptr(),
        "rpp" => c"rpp".as_ptr(),
        "SeeNezSST" => c"SeeNezSST".as_ptr(),
        "slk" => c"slk".as_ptr(),
        "stp" => c"stp".as_ptr(),
        "url" => c"url".as_ptr(),
        "vbm" => c"vbm".as_ptr(),
        "wpl" => c"wpl".as_ptr(),
        "sessionstore.js" => c"sessionstore.js".as_ptr(),
        "mdl" => c"mdl".as_ptr(),
        "Desktop.ini" => c"Desktop.ini".as_ptr(),
        "mcf" => c"mcf".as_ptr(),
        "wallet" => c"wallet".as_ptr(),
        _ => ext_c(ext).as_ptr() as *const c_char,
    }
}

//// Escribe extension+checks comunes tras reset (como el C). */
/// # Safety (C ABI): `rec` valido (2216 bytes).
unsafe fn set_common(
    rec: *mut FileRecovery,
    ext: &str,
    data_check: Option<DataCheckFn>,
    file_check: Option<FileCheckFn>,
) {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        if let Some(dc) = data_check {
            std::ptr::write_unaligned(base.add(REC_DATA_CHECK) as *mut DataCheckFn, dc);
        }
        if let Some(fc) = file_check {
            std::ptr::write_unaligned(base.add(REC_FILE_CHECK) as *mut FileCheckFn, fc);
        }
        std::ptr::write_unaligned(
            base.add(REC_EXTENSION) as *mut *const c_char,
            ext_ptr_for(ext),
        );
    }
}

fn has_sub(haystack: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty()
        && haystack.len() >= needle.len()
        && haystack.windows(needle.len()).any(|w| w == needle)
}

/// `data_check_html` (`src/file_txt.c:719`).
/// # Safety (C ABI): buffer legible con buffer_size bytes y rec valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn data_check_html_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        let file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let slice = std::slice::from_raw_parts(buffer, buffer_size as usize);
        const END: &[u8] = b"</html>";
        if buffer_size as usize / 2 > END.len() {
            let mut j = buffer_size as usize / 2 - END.len();
            while j + END.len() < slice.len() {
                if slice[j] == b'<' && slice[j..j + END.len()].eq_ignore_ascii_case(END) {
                    j += END.len();
                    while j < slice.len() && (slice[j] == b'\n' || slice[j] == b'\r') {
                        j += 1;
                    }
                    std::ptr::write_unaligned(
                        base.add(REC_CALC) as *mut u64,
                        (base.add(REC_CALC) as *const u64).read_unaligned()
                            + (j - buffer_size as usize / 2) as u64,
                    );
                    return DC_STOP;
                }
                j += 1;
            }
        }
        let i = UTFsize(buffer.add(buffer_size as usize / 2), buffer_size / 2);
        if i >= 0 && (i as usize) < buffer_size as usize / 2 {
            if i >= 10 {
                std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, file_size + i as u64);
            }
            return DC_STOP;
        }
        std::ptr::write_unaligned(
            base.add(REC_CALC) as *mut u64,
            file_size + (buffer_size / 2) as u64,
        );
    }
    DC_CONTINUE
}

/// `data_check_ttd` (`src/file_txt.c:768`). # Safety como html.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn data_check_ttd_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        let file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let slice = std::slice::from_raw_parts(buffer, buffer_size as usize);
        let half = slice.len() / 2;
        for i in half..slice.len() {
            let car = slice[i];
            if car.is_ascii_hexdigit() || car == b' ' || car == b'\n' {
                continue;
            }
            std::ptr::write_unaligned(
                base.add(REC_CALC) as *mut u64,
                file_size + (i - half) as u64,
            );
            return DC_STOP;
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, file_size + half as u64);
    }
    DC_CONTINUE
}

/// `data_check_txt` (`src/file_txt.c:795`). # Safety como html.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn data_check_txt_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        let file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let half = buffer_size / 2;
        let i = UTFsize(buffer.add(half as usize), half) as usize;
        if i < half as usize {
            if i >= 10 {
                std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, file_size + i as u64);
            }
            return DC_STOP;
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, file_size + half as u64);
    }
    DC_CONTINUE
}

/// `data_check_xml_utf8` (`src/file_txt.c:817`). # Safety como html.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn data_check_xml_utf8_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    if buffer_size <= 8 {
        return DC_CONTINUE;
    }
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        let file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let half = buffer_size / 2;
        let i = (UTFsize(buffer.add(half as usize + 4), half - 4) as usize) + 4;
        if i < half as usize {
            std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, file_size + i as u64);
            return DC_STOP;
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, file_size + half as u64);
        std::ptr::write_unaligned(
            base.add(REC_DATA_CHECK) as *mut DataCheckFn,
            data_check_txt_impl,
        );
    }
    DC_CONTINUE
}

/// Busca footer y permite NL (patron de los file_check_*).
/// # Safety (C ABI): rec valido.
unsafe fn footer_check_impl(rec: *mut FileRecovery, footer: &[u8]) {
    // SAFETY: contrato C.
    unsafe {
        file_search_footer(rec, footer.as_ptr().cast::<c_void>(), footer.len() as c_uint, 0);
        file_allow_nl(rec, NL_ALL);
    }
}

/// `file_check_emlx` (`src/file_txt.c:950`). # Safety: rec valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_check_emlx_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        let fs_ptr = base.add(REC_FILE_SIZE) as *mut u64;
        let calc = (base.add(REC_CALC) as *const u64).read_unaligned();
        let fs = fs_ptr.read_unaligned();
        if fs < calc {
            fs_ptr.write_unaligned(0);
        } else {
            if fs > calc + 2048 {
                fs_ptr.write_unaligned(calc + 2048);
            }
            file_search_footer(rec, b"</plist>\n".as_ptr().cast::<c_void>(), 9, 0);
        }
    }
}

/// `file_check_ers` (`src/file_txt.c:969`). # Safety: rec valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_check_ers_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe { footer_check_impl(rec, b"DatasetHeader End") }
}
/// `file_check_gpx` (`src/file_txt.c:982`). # Safety: rec valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_check_gpx_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe { footer_check_impl(rec, b"</gpx>") }
}
/// `file_check_svg` (`src/file_txt.c:995`). # Safety: rec valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_check_svg_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe { footer_check_impl(rec, b"</svg>") }
}
/// `file_check_smil` (`src/file_txt.c:1008`). # Safety: rec valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_check_smil_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe { footer_check_impl(rec, b"</smil>") }
}
/// `file_check_vbm` (`src/file_txt.c:1021`). # Safety: rec valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_check_vbm_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe { footer_check_impl(rec, b"</BackupMeta>") }
}
/// `file_check_xml` (`src/file_txt.c:1034`). # Safety: rec valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_check_xml_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe { footer_check_impl(rec, b">") }
}

/// `file_rename_fods` (`src/file_txt.c:838`).
/// # Safety (C ABI): rec valido con filename NUL-terminated.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_rename_fods_impl(rec: *mut FileRecovery) {
    const META_TITLE: &[u8] = b"<office:meta><dc:title>";
    // SAFETY: contrato C.
    unsafe {
        let name_ptr = (rec as *const u8).add(REC_FILENAME) as *const c_char;
        let file = libc_fopen(name_ptr, b"rb\0".as_ptr() as *const c_char);
        if file.is_null() {
            return;
        }
        let mut buffer = vec![0u8; 4096];
        let lu = libc_fread(buffer.as_mut_ptr().cast::<c_void>(), 1, 4095, file);
        libc_fclose(file);
        if lu == 0 {
            return;
        }
        buffer[lu] = 0;
        let buf = &buffer[..lu];
        let mut pos = 0usize;
        loop {
            let rel = match buf[pos..].iter().position(|b| *b == b'<') {
                Some(r) => pos + r,
                None => return,
            };
            if buf.len() >= rel + META_TITLE.len()
                && buf[rel..rel + META_TITLE.len()].eq_ignore_ascii_case(META_TITLE)
            {
                let title_start = rel + META_TITLE.len();
                let title_end = buf[title_start..]
                    .iter()
                    .position(|b| *b == b'<')
                    .map(|r| title_start + r)
                    .unwrap_or(buf.len());
                let tlen = title_end - title_start;
                file_rename(
                    rec,
                    buf.as_ptr().add(title_start) as *const c_char,
                    tlen as c_int,
                    0,
                    std::ptr::null(),
                    1,
                );
                return;
            }
            pos = rel + 1;
            if pos >= buf.len() {
                return;
            }
        }
    }
}

/// `file_rename_html` (`src/file_txt.c:894`).
/// # Safety (C ABI): como fods.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_rename_html_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let name_ptr = (rec as *const u8).add(REC_FILENAME) as *const c_char;
        let file = libc_fopen(name_ptr, b"rb\0".as_ptr() as *const c_char);
        if file.is_null() {
            return;
        }
        let mut buffer = vec![0u8; 4096];
        let lu = libc_fread(buffer.as_mut_ptr().cast::<c_void>(), 1, 4095, file);
        libc_fclose(file);
        if lu == 0 {
            return;
        }
        buffer[lu] = 0;
        let buf = &buffer[..lu];
        let mut pos = 0usize;
        loop {
            let rel = match buf[pos..].iter().position(|b| *b == b'<') {
                Some(r) => pos + r,
                None => return,
            };
            if buf.len() >= rel + 5 && buf[rel..rel + 5].eq_ignore_ascii_case(b"</head") {
                return;
            }
            if buf.len() >= rel + 7 && buf[rel..rel + 7].eq_ignore_ascii_case(b"<title>") {
                let ts = rel + 7;
                let te = buf[ts..]
                    .iter()
                    .position(|b| *b == b'<')
                    .map(|r| ts + r)
                    .unwrap_or(buf.len());
                file_rename(
                    rec,
                    buf.as_ptr().add(ts) as *const c_char,
                    (te - ts) as c_int,
                    0,
                    std::ptr::null(),
                    1,
                );
                return;
            }
            pos = rel + 1;
            if pos >= buf.len() {
                return;
            }
        }
    }
}

/// Direcciones de hints externas / propias (guardas por identidad).
#[cfg(feature = "shadow")]
fn fasttxt_hint_addr() -> *const u8 {
    std::ptr::addr_of!(rust_anything_file_hint_fasttxt_obj) as *const u8
}
#[cfg(not(feature = "shadow"))]
fn fasttxt_hint_addr() -> *const u8 {
    std::ptr::addr_of!(file_hint_fasttxt) as *const u8
}
#[cfg(feature = "shadow")]
fn txt_hint_addr() -> *const u8 {
    std::ptr::addr_of!(rust_anything_file_hint_txt_obj) as *const u8
}
#[cfg(not(feature = "shadow"))]
fn txt_hint_addr() -> *const u8 {
    std::ptr::addr_of!(file_hint_txt) as *const u8
}

fn old_hint_is(file_recovery: *const FileRecovery, addr: *const u8) -> bool {
    if file_recovery.is_null() {
        return false;
    }
    // SAFETY: contrato C (file_stat/hint legibles si no nulos).
    unsafe {
        let base = file_recovery as *const u8;
        let fstat = (base.add(REC_FILE_STAT) as *const *const u8).read_unaligned();
        if fstat.is_null() {
            return false;
        }
        let hint = (fstat.add(FSTAT_HINT) as *const *const u8).read_unaligned();
        hint == addr
    }
}

fn old_ext_is_mbox(file_recovery: *const FileRecovery) -> bool {
    if file_recovery.is_null() {
        return false;
    }
    // SAFETY: contrato C.
    unsafe {
        let base = file_recovery as *const u8;
        let ext = (base.add(REC_EXTENSION) as *const *const c_char).read_unaligned();
        !ext.is_null() && std::ffi::CStr::from_ptr(ext).to_bytes() == b"mbox"
    }
}

/// `header_check_dc` (`src/file_txt.c:1053`). # Safety: buffer>=2, rec valido.
pub unsafe extern "C" fn header_check_dc_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    if buffer_size < 2 {
        return 0;
    }
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    if slice[0] != b'0' || slice[1] != b'0' {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_common(new_rec, "dc", Some(data_check_txt_impl), Some(file_check_size));
    }
    1
}

/// `header_check_ers` (`src/file_txt.c:1086`). # Safety: rec valido.
pub unsafe extern "C" fn header_check_ers_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_common(new_rec, "ers", Some(data_check_txt_impl), Some(file_check_ers_impl));
    }
    1
}

/// `header_check_fasttxt` (`src/file_txt.c:1111`). # Safety: buffer, rec validos.
pub unsafe extern "C" fn header_check_fasttxt_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    for (pat, ext) in port::FASTTXT_HEADERS {
        if slice.len() >= pat.len() && &slice[..pat.len()] == *pat {
            if slice.get(pat.len()) == Some(&0) {
                return 0;
            }
            // SAFETY: contrato C.
            unsafe {
                reset_file_recovery(new_rec);
                set_common(new_rec, ext, Some(data_check_txt_impl), Some(file_check_size));
                let base = new_rec as *mut u8;
                std::ptr::write_unaligned(base.add(REC_MINFS) as *mut u64, (pat.len() + 1) as u64);
            }
            return 1;
        }
    }
    0
}

/// `header_check_html` (`src/file_txt.c:1167`). # Safety: buffer>=15.
pub unsafe extern "C" fn header_check_html_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    if buffer_size < 15 {
        return 0;
    }
    if old_hint_is(old, fasttxt_hint_addr()) && old_ext_is_mbox(old) {
        return 0;
    }
    // SAFETY: contrato C.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    if slice.get(14) == Some(&0) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_common(new_rec, "html", Some(data_check_html_impl), Some(file_check_size));
        let base = new_rec as *mut u8;
        std::ptr::write_unaligned(
            base.add(REC_FILE_RENAME) as *mut FileRenameFn,
            file_rename_html_impl,
        );
    }
    1
}

/// `header_check_ics` (`src/file_txt.c:1200`). # Safety: buffer>=22.
pub unsafe extern "C" fn header_check_ics_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    if buffer_size < 22 {
        return 0;
    }
    // SAFETY: contrato C.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    if slice.get(15) == Some(&0) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_common(new_rec, "ics", Some(data_check_txt_impl), Some(file_check_size));
        let base = new_rec as *mut u8;
        // fecha DTSTART (busqueda en copia NUL-terminada como el C)
        let mut copy = slice.to_vec();
        copy.push(0);
        let text = &copy[..copy.len() - 1];
        if let Some(p) = text.windows(7).position(|w| w == b"DTSTART") {
            if let Some(colon_rel) = text[p..].iter().position(|b| *b == b':') {
                let dp = p + colon_rel + 1;
                if dp + 14 < text.len() {
                    // el C llama get_time... con date_asc+1 (tras ':')
                    let t = get_time_from_YYYYMMDD_HHMMSS(text.as_ptr().add(dp));
                    std::ptr::write_unaligned(base.add(REC_TIME) as *mut i64, t);
                }
            }
        }
    }
    1
}

/// `header_check_mbox` (`src/file_txt.c:1281`). # Safety: buffer>=200.
pub unsafe extern "C" fn header_check_mbox_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    if buffer_size < 200 {
        return 0;
    }
    if old_hint_is(old, fasttxt_hint_addr()) && old_ext_is_mbox(old) {
        return 0;
    }
    // SAFETY: contrato C.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    for i in 0..64 {
        if slice[i] == 0 {
            return 0;
        }
    }
    if slice[..5] == *b"From " && slice[..19] != *b"From MAILER-DAEMON " {
        let mut i = 5usize;
        while i < 200 && slice[i] != b' ' && slice[i] != b'@' {
            i += 1;
        }
        if slice.get(i) != Some(&b'@') {
            return 0;
        }
    }
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_common(new_rec, "mbox", Some(data_check_txt_impl), Some(file_check_size));
    }
    1
}

/// `header_check_mol2` (`src/file_txt.c:1332`). # Safety: rec valido.
pub unsafe extern "C" fn header_check_mol2_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_common(new_rec, "mol2", Some(data_check_txt_impl), Some(file_check_size));
    }
    1
}

/// `header_check_perlm` (`src/file_txt.c:1354`). # Safety: buffer>=128.
pub unsafe extern "C" fn header_check_perlm_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    if buffer_size < 128 {
        return 0;
    }
    // SAFETY: contrato C.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let mut i = 0usize;
    while i < 128 && slice[i] != b';' && slice[i] != b'\n' {
        i += 1;
    }
    if slice.get(i) != Some(&b';') {
        return 0;
    }
    let test = &slice[..(buffer_size as usize).min(2048)];
    let ext = if has_sub(test, b"class")
        || has_sub(test, b"private static")
        || has_sub(test, b"public interface")
    {
        "java"
    } else {
        "pm"
    };
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_common(new_rec, ext, Some(data_check_txt_impl), Some(file_check_size));
    }
    1
}

/// `header_check_rtf` (`src/file_txt.c:1400`). # Safety: buffer>=16.
pub unsafe extern "C" fn header_check_rtf_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    if buffer_size < 16 {
        return 0;
    }
    // SAFETY: contrato C.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    for i in 0..16 {
        if slice[i] == 0 {
            return 0;
        }
    }
    if old_hint_is(old, std::ptr::addr_of!(EXTERN_HINT_DOC)) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_common(new_rec, "rtf", Some(data_check_txt_impl), Some(file_check_size));
    }
    1
}

/// `header_check_smil` (`src/file_txt.c:1442`). # Safety: rec valido.
pub unsafe extern "C" fn header_check_smil_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_common(new_rec, "smil", Some(data_check_txt_impl), Some(file_check_smil_impl));
    }
    1
}

/// `header_check_snz` (`src/file_txt.c:1467`). # Safety: buffer, rec validos.
pub unsafe extern "C" fn header_check_snz_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let test = &slice[..slice.len().min(512)];
    let pos = match test.windows(4).position(|w| w == b".snz") {
        Some(p) => p,
        None => return 0,
    };
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_common(new_rec, "snz", Some(data_check_txt_impl), Some(file_check_size));
        let base = new_rec as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MINFS) as *mut u64, pos as u64);
    }
    1
}

/// `header_check_stl` (`src/file_txt.c:1497`). # Safety: buffer, rec validos.
pub unsafe extern "C" fn header_check_stl_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let test = &slice[..slice.len().min(512)];
    if !has_sub(test, b"facet normal") {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_common(new_rec, "stl", Some(data_check_txt_impl), Some(file_check_size));
    }
    1
}

/// `header_check_svg` (`src/file_txt.c:1527`). # Safety: rec valido.
pub unsafe extern "C" fn header_check_svg_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_common(new_rec, "svg", None, Some(file_check_svg_impl));
    }
    1
}

/// `header_check_thunderbird` (`src/file_txt.c:1551`). # Safety: buffer>=64.
pub unsafe extern "C" fn header_check_thunderbird_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    if buffer_size < 64 {
        return 0;
    }
    if old_hint_is(old, fasttxt_hint_addr()) && old_ext_is_mbox(old) {
        return 0;
    }
    // SAFETY: contrato C.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    for i in 0..64 {
        if slice[i] == 0 {
            return 0;
        }
    }
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_common(new_rec, "mbox", Some(data_check_txt_impl), Some(file_check_size));
    }
    1
}

/// `header_check_ttd` (`src/file_txt.c:1589`). # Safety: buffer>=57.
pub unsafe extern "C" fn header_check_ttd_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (el registro garantiza >=57 por la firma).
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let b = match slice.get(56) {
        Some(v) => *v,
        None => return 0,
    };
    if !b.is_ascii_digit() {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_common(new_rec, "ttd", Some(data_check_ttd_impl), Some(file_check_size_max));
    }
    1
}

/// `header_check_vbm` (`src/file_txt.c:1987`). # Safety: rec valido.
pub unsafe extern "C" fn header_check_vbm_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_common(new_rec, "vbm", Some(data_check_txt_impl), Some(file_check_vbm_impl));
    }
    1
}

/// `header_check_xml_aux` (`src/file_txt.c:2024`): ajusta ext/checks.
/// # Safety (C ABI): rec valido, buf NUL-terminado.
unsafe fn header_check_xml_aux_impl(buf: &[u8], new_rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let base = new_rec as *mut u8;
        let set_ext = |e: &str, base: *mut u8| {
            std::ptr::write_unaligned(
                base.add(REC_EXTENSION) as *mut *const c_char,
                ext_ptr_for(e),
            );
        };
        let mut pos = match buf.iter().position(|b| *b == b'<') {
            Some(p) => p,
            None => return,
        };
        while pos < buf.len() && buf[pos] != 0 {
            let rest = &buf[pos..];
            let has_ci = |pat: &[u8]| {
                rest.len() >= pat.len() && rest[..pat.len()].eq_ignore_ascii_case(pat)
            };
            if has_ci(b"<Grisbi>") {
                set_ext("gsb", base);
                return;
            } else if has_ci(b"<collection type=\"GC") {
                set_ext("gcs", base);
                return;
            } else if has_ci(b"<html") {
                std::ptr::write_unaligned(
                    base.add(REC_DATA_CHECK) as *mut DataCheckFn,
                    data_check_html_impl,
                );
                set_ext("html", base);
                std::ptr::write_unaligned(
                    base.add(REC_FILE_RENAME) as *mut FileRenameFn,
                    file_rename_html_impl,
                );
                return;
            } else if has_ci(b"<Version>QBFSD") {
                set_ext("fst", base);
                return;
            } else if has_ci(b"<svg") {
                set_ext("svg", base);
                std::ptr::write_unaligned(
                    base.add(REC_FILE_CHECK) as *mut FileCheckFn,
                    file_check_svg_impl,
                );
                return;
            } else if has_ci(b"<!DOCTYPE CDXML") {
                set_ext("cdxml", base);
                return;
            } else if has_ci(b"<!DOCTYPE plist ") {
                set_ext("plist", base);
                return;
            } else if has_ci(b"<gpx ") {
                set_ext("gpx", base);
                std::ptr::write_unaligned(
                    base.add(REC_FILE_CHECK) as *mut FileCheckFn,
                    file_check_gpx_impl,
                );
                return;
            } else if has_ci(b"<PremiereData Version=") {
                std::ptr::write_unaligned(base.add(REC_DATA_CHECK) as *mut Option<DataCheckFn>, None);
                set_ext("prproj", base);
                return;
            } else if has_ci(b"<SCRIBUS") {
                set_ext("sla", base);
                return;
            } else if has_ci(b"<FictionBook") {
                set_ext("fb2", base);
                return;
            } else if has_ci(b"<office:document") {
                set_ext("fods", base);
                std::ptr::write_unaligned(base.add(REC_DATA_CHECK) as *mut Option<DataCheckFn>, None);
                std::ptr::write_unaligned(
                    base.add(REC_FILE_RENAME) as *mut FileRenameFn,
                    file_rename_fods_impl,
                );
                return;
            }
            pos += 1;
            match buf[pos..].iter().position(|b| *b == b'<') {
                Some(r) => pos += r,
                None => return,
            }
        }
    }
}

/// `header_check_xml` (`src/file_txt.c:2143`). # Safety: buffer, rec validos.
pub unsafe extern "C" fn header_check_xml_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (copia con NUL como el C).
    unsafe {
        let mut buf = std::slice::from_raw_parts(buffer, buffer_size as usize).to_vec();
        buf.push(0);
        reset_file_recovery(new_rec);
        set_common(new_rec, "xml", Some(data_check_txt_impl), Some(file_check_xml_impl));
        header_check_xml_aux_impl(&buf, new_rec);
    }
    1
}

/// `get_extension_from_xml_utf8` (`src/file_txt.c:2165`).
fn get_ext_xml_utf8(buf: &[u8]) -> &'static str {
    let mut pos = match buf.iter().position(|b| *b == b'<') {
        Some(p) => p,
        None => return "xml",
    };
    while pos < buf.len() && buf[pos] != 0 {
        if buf.len() - pos >= 8 && buf[pos..pos + 8].eq_ignore_ascii_case(b"<Archive ") {
            // el C compara 8 bytes "<Archive " (con espacio) y luego
            // name="Root"> en el resto: reproducimos su strncasecmp(8)
        }
        if buf[pos..].len() >= 21 && buf[pos..pos + 21].eq_ignore_ascii_case(b"<Archive name=\"Root\">") {
            return "ghx";
        }
        // Equivalente fiel al literal C de 8 bytes:
        if buf.len() - pos >= 8 && buf[pos..pos + 8].eq_ignore_ascii_case(b"<Archive ") {
            return "ghx";
        }
        pos += 1;
    }
    "xml"
}

/// `header_check_xml_utf8` (`src/file_txt.c:2202`). # Safety: buffer, rec validos.
pub unsafe extern "C" fn header_check_xml_utf8_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let mut buf = std::slice::from_raw_parts(buffer, buffer_size as usize).to_vec();
        buf.push(0);
        reset_file_recovery(new_rec);
        if buffer_size >= 10 {
            let base = new_rec as *mut u8;
            std::ptr::write_unaligned(
                base.add(REC_DATA_CHECK) as *mut DataCheckFn,
                data_check_xml_utf8_impl,
            );
        }
        let ext = get_ext_xml_utf8(&buf);
        set_common(new_rec, ext, None, Some(file_check_xml_impl));
        if buffer_size >= 10 {
            let base = new_rec as *mut u8;
            std::ptr::write_unaligned(
                base.add(REC_DATA_CHECK) as *mut DataCheckFn,
                data_check_xml_utf8_impl,
            );
        }
    }
    1
}

/// `header_check_xml_utf16` (`src/file_txt.c:2232`). # Safety: rec valido.
pub unsafe extern "C" fn header_check_xml_utf16_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe: c_uint,
    old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    if old_hint_is(old, std::ptr::addr_of!(EXTERN_HINT_DOC)) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_common(new_rec, "xml", None, None);
    }
    1
}

/// `header_check_xmp` (`src/file_txt.c:2261`). # Safety: buffer>=36.
pub unsafe extern "C" fn header_check_xmp_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (firma garantiza >=36; guarda de longitud).
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    if slice.get(35) == Some(&0) {
        return 0;
    }
    if old_hint_is(old, std::ptr::addr_of!(EXTERN_HINT_JPG))
        || old_hint_is(old, std::ptr::addr_of!(EXTERN_HINT_PDF))
        || old_hint_is(old, std::ptr::addr_of!(EXTERN_HINT_TIFF))
    {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_common(new_rec, "xmp", Some(data_check_txt_impl), Some(file_check_size));
    }
    1
}

/// `header_check_txt` (`src/file_txt.c:1649`).
/// # Safety (C ABI): buffer>=512, recs validos (2216B).
pub unsafe extern "C" fn header_check_txt_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    safe_header_only: c_uint,
    file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    if buffer_size < 512 {
        return 0;
    }
    // SAFETY: contrato C.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    // emlx: digitos + '\n' + Return-Path/Received
    {
        let mut tmp: u64 = 0;
        let mut i = 0usize;
        while i < 10 && slice.get(i).is_some_and(|b| b.is_ascii_digit()) {
            tmp = tmp * 10 + u64::from(slice[i] - b'0');
            i += 1;
        }
        if slice.get(i) == Some(&0x0a)
            && (slice.get(i + 1..i + 14) == Some(&b"Return-Path: "[..])
                || slice.get(i + 1..i + 15) == Some(&b"Received: from"[..]))
            && !(old_hint_is(file_recovery, fasttxt_hint_addr()) && old_ext_is_mbox(file_recovery))
        {
            // SAFETY: contrato C.
            unsafe {
                reset_file_recovery(file_recovery_new);
                let base = file_recovery_new as *mut u8;
                std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, tmp + i as u64 + 1);
                std::ptr::write_unaligned(base.add(REC_DATA_CHECK) as *mut Option<DataCheckFn>, None);
                std::ptr::write_unaligned(
                    base.add(REC_FILE_CHECK) as *mut FileCheckFn,
                    file_check_emlx_impl,
                );
                std::ptr::write_unaligned(
                    base.add(REC_EXTENSION) as *mut *const c_char,
                    ext_ptr_for("emlx"),
                );
            }
            return 1;
        }
    }
    let starts_ci = |pat: &[u8]| {
        slice.len() >= pat.len() && slice[..pat.len()].eq_ignore_ascii_case(pat)
    };
    if starts_ci(b"@echo off") {
        if slice.get(9) == Some(&0) {
            return 0;
        }
        // SAFETY: contrato C.
        unsafe {
            reset_file_recovery(file_recovery_new);
            set_common(file_recovery_new, "bat", Some(data_check_txt_impl), Some(file_check_size));
        }
        return 1;
    }
    if starts_ci(b"<%@ language=\"vbscript") {
        if slice.get(22) == Some(&0) {
            return 0;
        }
        // SAFETY: contrato C.
        unsafe {
            reset_file_recovery(file_recovery_new);
            set_common(file_recovery_new, "asp", Some(data_check_txt_impl), Some(file_check_size));
        }
        return 1;
    }
    if starts_ci(b"version 4.00\r\nbegin") {
        if slice.get(19) == Some(&0) {
            return 0;
        }
        // SAFETY: contrato C.
        unsafe {
            reset_file_recovery(file_recovery_new);
            set_common(file_recovery_new, "vb", Some(data_check_txt_impl), Some(file_check_size));
        }
        return 1;
    }
    if starts_ci(b"begin:vcard") {
        if slice.get(11) == Some(&0) {
            return 0;
        }
        // SAFETY: contrato C.
        unsafe {
            reset_file_recovery(file_recovery_new);
            set_common(file_recovery_new, "vcf", Some(data_check_txt_impl), Some(file_check_size));
        }
        return 1;
    }
    if slice.get(0) == Some(&b'#') && slice.get(1) == Some(&b'!') {
        let hay = &slice[2..];
        let ll = hay.iter().position(|b| *b == b'\n').unwrap_or((512 - 2).min(hay.len()));
        let first_line = &hay[..ll.min(hay.len())];
        if let Some(ext) = port::she_bang_to_ext(first_line) {
            // SAFETY: contrato C.
            unsafe {
                reset_file_recovery(file_recovery_new);
                set_common(file_recovery_new, ext, Some(data_check_txt_impl), Some(file_check_size));
            }
            return 1;
        }
    }
    if safe_header_only != 0 {
        return 0;
    }
    // SAFETY: contrato C (guarda por file_stat viejo).
    unsafe {
        if !file_recovery.is_null() {
            let base_old = file_recovery as *const u8;
            let fstat = (base_old.add(REC_FILE_STAT) as *const *const u8).read_unaligned();
            if !fstat.is_null() {
                let hint = (fstat.add(FSTAT_HINT) as *const *const u8).read_unaligned();
                if hint == fasttxt_hint_addr() || hint == txt_hint_addr() {
                    let fname = (base_old.add(REC_FILENAME) as *const c_char);
                    if libc_strstr(fname, c".html".as_ptr()).is_null() {
                        return 0;
                    }
                } else {
                    return 0;
                }
            }
        }
    }
    let test_len = (buffer_size as usize).min(2048);
    let mut lower = vec![0u8; test_len + 16];
    let l = port::utf2lat(&mut lower, &slice[..test_len]);
    if l < 10 {
        return 0;
    }
    let lowered = &lower[..l];
    if !port::has_newline(lowered) {
        return 0;
    }
    if starts_ci(b"rem ") {
        // SAFETY: contrato C.
        unsafe {
            reset_file_recovery(file_recovery_new);
            set_common(file_recovery_new, "bat", Some(data_check_txt_impl), Some(file_check_size));
        }
        return 1;
    }
    if starts_ci(b"dn: ") {
        // SAFETY: contrato C.
        unsafe {
            reset_file_recovery(file_recovery_new);
            set_common(file_recovery_new, "ldif", Some(data_check_txt_impl), Some(file_check_size));
        }
        return 1;
    }
    let ind_random = port::is_random(lowered);
    let mut ext: Option<&'static str> = None;
    let has = |pat: &[u8]| has_sub(lowered, pat);
    if has(b"[autorun]") {
        ext = Some("inf");
    } else if lowered.first() == Some(&b'[') && l > 50 && port::is_ini(lowered) {
        ext = Some("ini");
    } else if has(b"<?php") {
        ext = Some("php");
    } else if port::is_csv(lowered) {
        ext = Some("csv");
    } else if has(b"\\begin{") {
        ext = Some("tex");
    } else if has(b"#include") {
        ext = Some("c");
    } else if l > 20 && has(b"<%@") {
        ext = Some("jsp");
    } else if l > 20 && has(b"<%=") {
        ext = Some("jsp");
    } else if l > 20 && has(b"<% ") {
        ext = Some("asp");
    } else if has(b"<html") {
        ext = Some("html");
    } else if has(b"private static") || has(b"public interface") {
        ext = Some("java");
    } else if has(b"\nimport (") {
        ext = Some("go");
    } else if let Some(p) = lowered.windows(8).position(|w| w == b"\nimport ") {
        let mut i = p + 8;
        while i < l && lowered[i] != b'\n' && lowered[i] != b';' {
            i += 1;
        }
        ext = Some(if lowered.get(i) == Some(&b';') { "java" } else { "py" });
    } else if has(b"class ") && (l >= 100 || file_recovery.is_null() || {
        // SAFETY: contrato C (file_stat nulo).
        unsafe {
            let base_old = file_recovery as *const u8;
            (base_old.add(REC_FILE_STAT) as *const *const u8).read_unaligned().is_null()
        }
    }) {
        ext = Some("java");
    } else if ind_random < 0.9 && port::is_fortran(lowered) {
        ext = Some("f");
    } else if has(b"\\score {") {
        ext = Some("ly");
    } else if has(b"/*") && l > 50 {
        ext = Some("h");
    } else if l < 100 || ind_random < 0.03 || ind_random > 0.90 {
        ext = None;
    } else if lowered.len() >= 2 && &lowered[..2] == b"{\""
    {
        ext = Some("json");
    } else if has(b"<br>") || has(b"<p>") {
        ext = Some("html");
    } else {
        ext = Some("txt");
    }
    let ext = match ext {
        Some(e) => e,
        None => return 0,
    };
    // Guardas por hint viejo (fasttxt/txt con .html, doc con \r seco)
    // SAFETY: contrato C.
    unsafe {
        if !file_recovery.is_null() {
            let base_old = file_recovery as *const u8;
            let fstat = (base_old.add(REC_FILE_STAT) as *const *const u8).read_unaligned();
            if !fstat.is_null() {
                let hint = (fstat.add(FSTAT_HINT) as *const *const u8).read_unaligned();
                if hint == fasttxt_hint_addr() || hint == txt_hint_addr() {
                    let mut low2 = lowered.to_vec();
                    if low2.len() > 511 {
                        low2[511] = 0;
                    }
                    if !has_sub(&low2[..low2.len().min(512)], b"<html") {
                        return 0;
                    }
                } else if hint == std::ptr::addr_of!(EXTERN_HINT_DOC) {
                    if ind_random > 0.20 {
                        return 0;
                    }
                    let mut i = 0usize;
                    while i + 1 < l {
                        if lowered[i] == b'\r' && lowered[i + 1] != b'\n' {
                            return 0;
                        }
                        i += 1;
                    }
                    let mut txt_nl = 0usize;
                    let mut j = 0usize;
                    while j < l && j < 512 {
                        if lowered[j] == b'\n' {
                            txt_nl += 1;
                        }
                        j += 1;
                    }
                    if txt_nl <= 1 {
                        return 0;
                    }
                }
            }
        }
        reset_file_recovery(file_recovery_new);
        if ext == "html" {
            let base = file_recovery_new as *mut u8;
            std::ptr::write_unaligned(
                base.add(REC_FILE_RENAME) as *mut FileRenameFn,
                file_rename_html_impl,
            );
            set_common(file_recovery_new, ext, Some(data_check_html_impl), Some(file_check_size));
        } else {
            set_common(file_recovery_new, ext, Some(data_check_txt_impl), Some(file_check_size));
        }
    }
    1
}

/// Crea un estatico de hint con registro dado.
macro_rules! define_hint {
    ($impl_reg:ident, $hint_name:ident, $shadow_name:ident, $hint:expr, $ext_c:expr, $desc_c:expr) => {
        #[cfg(not(feature = "shadow"))]
        #[unsafe(no_mangle)]
        pub static $hint_name: FileHint = FileHint {
            extension: $ext_c.as_ptr(),
            description: $desc_c.as_ptr(),
            max_filesize: $hint.max_filesize,
            recover: $hint.recover,
            enable_by_default: $hint.enable_by_default,
            register_header_check: Some($impl_reg),
        };
        #[cfg(feature = "shadow")]
        #[unsafe(no_mangle)]
        pub static $shadow_name: FileHint = FileHint {
            extension: $ext_c.as_ptr(),
            description: $desc_c.as_ptr(),
            max_filesize: $hint.max_filesize,
            recover: $hint.recover,
            enable_by_default: $hint.enable_by_default,
            register_header_check: Some($impl_reg),
        };
    };
}

/// `register_header_check_fasttxt` (`src/file_txt.c:2285`).
pub unsafe extern "C" fn register_header_check_fasttxt_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C (tabla + firmas fijas en orden).
    unsafe {
        for (pat, _ext) in port::FASTTXT_HEADERS {
            register_header_check(0, pat.as_ptr().cast::<c_void>(), pat.len() as c_uint, header_check_fasttxt_impl, file_stat);
        }
        register_header_check(4, b"SC V10".as_ptr().cast::<c_void>(), 6, header_check_dc_impl, file_stat);
        register_header_check(0, b"DatasetHeader Begin".as_ptr().cast::<c_void>(), 19, header_check_ers_impl, file_stat);
        register_header_check(0, b"\n<!DOCTYPE html".as_ptr().cast::<c_void>(), 15, header_check_html_impl, file_stat);
        register_header_check(0, b"<!DOCTYPE html".as_ptr().cast::<c_void>(), 14, header_check_html_impl, file_stat);
        register_header_check(0, b"<!DOCTYPE HTML".as_ptr().cast::<c_void>(), 14, header_check_html_impl, file_stat);
        register_header_check(0, b"BEGIN:VCALENDAR".as_ptr().cast::<c_void>(), 15, header_check_ics_impl, file_stat);
        register_header_check(0, b"From - ".as_ptr().cast::<c_void>(), 7, header_check_thunderbird_impl, file_stat);
        register_header_check(0, b"From ".as_ptr().cast::<c_void>(), 5, header_check_mbox_impl, file_stat);
        register_header_check(0, b"Message-ID: ".as_ptr().cast::<c_void>(), 12, header_check_mbox_impl, file_stat);
        register_header_check(0, b"MIME-Version:".as_ptr().cast::<c_void>(), 13, header_check_mbox_impl, file_stat);
        register_header_check(0, b"Received: from ".as_ptr().cast::<c_void>(), 15, header_check_mbox_impl, file_stat);
        register_header_check(0, b"Reply-To: ".as_ptr().cast::<c_void>(), 10, header_check_mbox_impl, file_stat);
        register_header_check(0, b"Return-path: ".as_ptr().cast::<c_void>(), 13, header_check_mbox_impl, file_stat);
        register_header_check(0, b"Return-Path: ".as_ptr().cast::<c_void>(), 13, header_check_mbox_impl, file_stat);
        register_header_check(0, b"package ".as_ptr().cast::<c_void>(), 8, header_check_perlm_impl, file_stat);
        register_header_check(0, b"package\t".as_ptr().cast::<c_void>(), 8, header_check_perlm_impl, file_stat);
        register_header_check(0, b"{\\rtf".as_ptr().cast::<c_void>(), 5, header_check_rtf_impl, file_stat);
        register_header_check(0, b"<smil>".as_ptr().cast::<c_void>(), 6, header_check_smil_impl, file_stat);
        register_header_check(0, b"solid ".as_ptr().cast::<c_void>(), 6, header_check_stl_impl, file_stat);
        register_header_check(0, b"<?xml version=".as_ptr().cast::<c_void>(), 14, header_check_xml_impl, file_stat);
        const H8: [u8; 17] = [0xef, 0xbb, 0xbf, b'<', b'?', b'x', b'm', b'l', b' ', b'v', b'e', b'r', b's', b'i', b'o', b'n', b'='];
        register_header_check(0, H8.as_ptr().cast::<c_void>(), 17, header_check_xml_utf8_impl, file_stat);
        const H16: [u8; 30] = [0xff, 0xfe, b'<', 0, b'?', 0, b'x', 0, b'm', 0, b'l', 0, b' ', 0, b'v', 0, b'e', 0, b'r', 0, b's', 0, b'i', 0, b'o', 0, b'n', 0, b'=', 0];
        register_header_check(0, H16.as_ptr().cast::<c_void>(), 30, header_check_xml_utf16_impl, file_stat);
        register_header_check(0, b"<BackupMeta Version=".as_ptr().cast::<c_void>(), 20, header_check_vbm_impl, file_stat);
        register_header_check(0, b"FF 09 FF FF FF FF FF FF FF FF FF FF FF FF FF FF FFFF 00".as_ptr().cast::<c_void>(), 55, header_check_ttd_impl, file_stat);
        register_header_check(0, b"<x:xmpmeta xmlns:x=\"adobe:ns:meta/\"".as_ptr().cast::<c_void>(), 35, header_check_xmp_impl, file_stat);
        register_header_check(0, b"<svg xmlns=\"http://www.w3.org/2000/svg\"".as_ptr().cast::<c_void>(), 39, header_check_svg_impl, file_stat);
        register_header_check(0, b"@<TRIPOS>MOLECULE".as_ptr().cast::<c_void>(), 17, header_check_mol2_impl, file_stat);
    }
}

/// `register_header_check_snz` (`src/file_txt.c:2339`).
pub unsafe extern "C" fn register_header_check_snz_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0, b"DEFAULT\n".as_ptr().cast::<c_void>(), 8, header_check_snz_impl, file_stat);
        register_header_check(0, b"DEFAULT\r\n".as_ptr().cast::<c_void>(), 9, header_check_snz_impl, file_stat);
    }
}

/// `register_header_check_txt` (`src/file_txt.c:2348`): una firma por byte de `ascii_char` que pasa filtre o es del conjunto UTF8.
pub unsafe extern "C" fn register_header_check_txt_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C (ascii_char estatico 0..255).
    unsafe {
        static ASCII: [u8; 256] = {
            let mut a = [0u8; 256];
            let mut i = 0;
            while i < 256 {
                a[i] = i as u8;
                i += 1;
            }
            a
        };
        for i in 0..256u32 {
            if port::filtre(i) || matches!(i, 0xE2 | 0xC2 | 0xC3 | 0xC5 | 0xC6 | 0xCB) {
                register_header_check(0, ASCII.as_ptr().add(i as usize).cast::<c_void>(), 1, header_check_txt_impl, file_stat);
            }
        }
    }
}

define_hint!(
    register_header_check_fasttxt_impl,
    file_hint_fasttxt, rust_anything_file_hint_fasttxt_obj,
    port::HINT_FASTTXT, c"tx?",
    c"Text files with header: rtf,xml,xhtml,mbox/imm,pm,ram,reg,sh,slk,stp,jad,url"
);
define_hint!(
    register_header_check_snz_impl,
    file_hint_snz, rust_anything_file_hint_snz_obj,
    port::HINT_SNZ, c"snz", c"Olfaction SeeNez odorama"
);
define_hint!(
    register_header_check_txt_impl,
    file_hint_txt, rust_anything_file_hint_txt_obj,
    port::HINT_TXT, c"txt",
    c"Other text files: txt,html,asp,bat,C,jsp,perl,php,py/emlx... scripts"
);

/// Getter harness de `header_check_fasttxt`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_fasttxt() -> HeaderCheckFn { header_check_fasttxt_impl }
/// Getter harness de `header_check_txt`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_txt() -> HeaderCheckFn { header_check_txt_impl }
/// Getter harness de `header_check_html`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_html() -> HeaderCheckFn { header_check_html_impl }
/// Getter harness de `header_check_xml`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_xml() -> HeaderCheckFn { header_check_xml_impl }
/// Getter harness de `data_check_txt`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_txt() -> DataCheckFn { data_check_txt_impl }
/// Getter harness de `data_check_html`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_html() -> DataCheckFn { data_check_html_impl }
/// Getter harness de `file_check_emlx`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_emlx() -> FileCheckFn { file_check_emlx_impl }
/// Getter harness del registro fasttxt.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_register_header_check_fasttxt(f: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe { register_header_check_fasttxt_impl(f) };
}
/// Getter harness del registro txt.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_register_header_check_txt(f: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe { register_header_check_txt_impl(f) };
}
/// Getter harness del registro snz.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_register_header_check_snz(f: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe { register_header_check_snz_impl(f) };
}
