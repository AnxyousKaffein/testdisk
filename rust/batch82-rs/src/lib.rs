//! C ABI de `src/file_zip.c`, escrita a mano (mismo patron que
//! `batch81-rs`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.
//!
//! Incluye hint `file_hint_zip` (2 firmas), `header_check_zip`
//! (guardas doc/zip externas reales), `header_check_winzip`,
//! `file_check_zip` con el parseo completo de entradas
//! (estado global con Mutex: first_filename,
//! expected_compressed_size, msoffice/sh3d) y `file_rename_zip`.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};
use std::sync::Mutex;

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
/// Firma de `file_check` (`void (*)(file_recovery_t*)` en C).
pub type FileCheckFn = unsafe extern "C" fn(*mut FileRecovery);
/// Firma de `file_rename` (`void (*)(file_recovery_t*)` en C).
pub type FileRenameFn = unsafe extern "C" fn(*mut FileRecovery);

unsafe extern "C" {
    fn register_header_check(
        offset: c_uint,
        value: *const c_void,
        length: c_uint,
        header_check: HeaderCheckFn,
        file_stat: *mut FileStat,
    );
    fn reset_file_recovery(file_recovery: *mut FileRecovery);
    fn header_ignored_adv(old: *const FileRecovery, new: *const FileRecovery) -> c_int;
    fn date_dos2unix(f_time: u16, f_date: u16) -> i64;
    fn my_fseek(stream: *mut c_void, offset: i64, whence: c_int) -> c_int;
    fn file_rename(
        rec: *mut FileRecovery,
        buffer: *const c_char,
        buffer_size: c_int,
        offset: c_int,
        new_ext: *const c_char,
        force_ext: c_int,
    ) -> c_int;
    #[link_name = "file_hint_doc"]
    static EXTERN_HINT_DOC: u8;
    #[link_name = "fopen"]
    fn libc_fopen(path: *const c_char, mode: *const c_char) -> *mut c_void;
    #[link_name = "fclose"]
    fn libc_fclose(stream: *mut c_void) -> c_int;
    #[link_name = "fread"]
    fn libc_fread(ptr: *mut c_void, size: usize, nmemb: usize, stream: *mut c_void) -> usize;
    #[link_name = "feof"]
    fn libc_feof(stream: *mut c_void) -> c_int;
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
const REC_HANDLE: usize = 2096;
const REC_TIME: usize = 2104;
const REC_FILE_SIZE: usize = 2112;
const REC_EXTENSION: usize = 2120;
const REC_MINFS: usize = 2128;
const REC_OFFSET_OK: usize = 2136;
const REC_OFFSET_ERROR: usize = 2144;
const REC_FILE_CHECK: usize = 2176;
const REC_FILE_RENAME: usize = 2184;
const REC_FILE_STAT: usize = 2088;
const FSTAT_HINT: usize = 8;
const LIMIT: u64 = 0x8000_0000_0000_0000;

// SAFETY: `FileHint` solo se usa en el estatico `file_hint_zip`.
unsafe impl Sync for FileHint {}

/// Estado global del parseo ZIP (equivalente a los estaticos C).
struct ZipState {
    first_filename: [u8; 256],
    expected_compressed_size: u64,
    msoffice: bool,
    sh3d: bool,
    ext_msoffice: Option<&'static str>,
}
static ZIP_STATE: Mutex<ZipState> = Mutex::new(ZipState {
    first_filename: [0; 256],
    expected_compressed_size: 0,
    msoffice: false,
    sh3d: false,
    ext_msoffice: None,
});

fn le16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2).map(|s| u16::from_le_bytes([s[0], s[1]]))
}
fn le32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}
fn le64_at(b: &[u8], off: usize) -> Option<u64> {
    b.get(off..off + 8)
        .map(|s| u64::from_le_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]]))
}

fn ext_c(ext: &str) -> &'static [u8] {
    match ext {
        "apk" => b"apk\0",
        "bbdoc" => b"bbdoc\0",
        "celtx" => b"celtx\0",
        "docx" => b"docx\0",
        "epub" => b"epub\0",
        "FCStd" => b"FCStd\0",
        "jar" => b"jar\0",
        "kmz" => b"kmz\0",
        "kra" => b"kra\0",
        "indd" => b"indd\0",
        "mctx" => b"mctx\0",
        "mmap" => b"mmap\0",
        "notebook" => b"notebook\0",
        "numbers" => b"numbers\0",
        "odg" => b"odg\0",
        "odp" => b"odp\0",
        "ods" => b"ods\0",
        "odt" => b"odt\0",
        "ora" => b"ora\0",
        "pages" => b"pages\0",
        "pptx" => b"pptx\0",
        "sb3" => b"sb3\0",
        "sh3d" => b"sh3d\0",
        "sketch" => b"sketch\0",
        "sxc" => b"sxc\0",
        "sxd" => b"sxd\0",
        "sxi" => b"sxi\0",
        "sxw" => b"sxw\0",
        "vsdx" => b"vsdx\0",
        "xd" => b"xd\0",
        "xlsx" => b"xlsx\0",
        "xpi" => b"xpi\0",
        "xrns" => b"xrns\0",
        _ => b"zip\0",
    }
}

/// Convierte extensión lógica a su cuerpo C (para `*ext` del C,
/// que apunta a literales `"ext"`).
fn ext_str_c(ext: &'static str) -> *const c_char {
    ext_c(ext).as_ptr() as *const c_char
}

/// `file_get_pos` (`src/file_zip.c:203`): busca `needle` desde la
/// posición actual del handle; devuelve posición absoluta o -1 y
/// deja el handle en needle+? como el C (fseek(count-read, CUR)).
/// # Safety (C ABI): handle valido, needle legible.
unsafe fn file_get_pos_impl(handle: *mut c_void, needle: &[u8]) -> i64 {
    let size = needle.len() as i64;
    if size <= 0 || size > 4096 {
        return -1;
    }
    // SAFETY: contrato C (lectura secuencial con solape size-1).
    unsafe {
        let mut total: i64 = 0;
        loop {
            if libc_feof(handle) != 0 {
                return -1;
            }
            let mut buffer = [0u8; 4096];
            let read_size = libc_fread(buffer.as_mut_ptr().cast::<c_void>(), 1, 4096, handle) as i64;
            if read_size <= 0 || total > i64::MAX - 4096 {
                return -1;
            }
            if read_size >= size {
                let count_max = (read_size - size) as usize;
                let mut count = 0usize;
                while count <= count_max {
                    if buffer[count] == needle[0]
                        && &buffer[count..count + needle.len()] == needle
                    {
                        if my_fseek(handle, count as i64 - read_size, 1) < 0 {
                            return -1;
                        }
                        return total + count as i64;
                    }
                    count += 1;
                }
                total += (count_max + 1) as i64;
            }
            if libc_feof(handle) != 0 || my_fseek(handle, 1 - size, 1) < 0 {
                return -1;
            }
        }
    }
}

/// `zip_parse_file_entry_fn` (`src/file_zip.c:401`).
/// # Safety (C ABI): rec/handle validos; entry de 26B ya leido.
unsafe fn zip_parse_file_entry_fn_impl(
    base: *mut u8,
    handle: *mut c_void,
    ext_out: &mut Option<&'static str>,
    file_nbr: u32,
    entry: &[u8],
    len: usize,
) -> i32 {
    // SAFETY: contrato C.
    unsafe {
        let mut filename = vec![0u8; len + 1];
        if libc_fread(filename.as_mut_ptr().cast::<c_void>(), len, 1, handle) != 1 {
            return -1;
        }
        filename[len] = 0;
        let fs_ptr = base.add(REC_FILE_SIZE) as *mut u64;
        let mut fs = fs_ptr.read_unaligned();
        fs += len as u64;
        fs_ptr.write_unaligned(fs);
        {
            let mut st = ZIP_STATE.lock().unwrap();
            if st.first_filename[0] == 0 {
                let lt = len.min(255);
                st.first_filename[..lt].copy_from_slice(&filename[..lt]);
                st.first_filename[lt] = 0;
            }
        }
        if len == 17 && &filename[..17] == b"encrypted-package" {
            return 1;
        }
        if ext_out.is_some() {
            return 0;
        }
        {
            let mut st = ZIP_STATE.lock().unwrap();
            if file_nbr == 0 {
                st.msoffice = false;
                st.sh3d = false;
                st.ext_msoffice = None;
            }
        }
        if len == 19 && &filename[..19] == b"[Content_Types].xml" {
            ZIP_STATE.lock().unwrap().msoffice = true;
        } else if file_nbr == 0 {
            if len == 8 && &filename[..8] == b"mimetype" {
                let compressed_size = le32_at(entry, port::ZIP_ENTRY_CSIZE).unwrap_or(0) as usize;
                let to_read_i = compressed_size.min(128);
                let extra_length = le16_at(entry, port::ZIP_ENTRY_EXTRALEN).unwrap_or(0) as i64;
                if my_fseek(handle, extra_length, 1) < 0 {
                    return -1;
                }
                let mut mbuf = [0u8; 128];
                if libc_fread(mbuf.as_mut_ptr().cast::<c_void>(), to_read_i, 1, handle) != 1 {
                    return -1;
                }
                if my_fseek(handle, -(to_read_i as i64 + extra_length), 1) < 0 {
                    return -1;
                }
                *ext_out = Some(port::zip_mimetype_ext(&mbuf[..compressed_size.min(128)]));
            } else if len == 7 && &filename[..7] == b"doc.kml" {
                *ext_out = Some("kmz");
            } else if len == 4 && &filename[..4] == b"Home" {
                ZIP_STATE.lock().unwrap().sh3d = true;
            } else if len == 9 && &filename[..9] == b"local.rdf" {
                *ext_out = Some("celtx");
            } else if len == 12 && &filename[..12] == b"Document.xml" {
                *ext_out = Some("FCStd");
            } else if len == 12 && &filename[..12] == b"project.json" {
                *ext_out = Some("sb3");
            } else if len == 13 && &filename[..13] == b"document.json" {
                *ext_out = Some("sketch");
            } else if len > 16 && &filename[..16] == b"atlases/atlas_ID" {
                *ext_out = Some("bbdoc");
            }
        } else if file_nbr == 1 && ZIP_STATE.lock().unwrap().sh3d {
            if len == 1 && filename[0] == b'0' {
                *ext_out = Some("sh3d");
            }
        }
        if filename.starts_with(b"word/") {
            ZIP_STATE.lock().unwrap().ext_msoffice = Some("docx");
        } else if filename.starts_with(b"xl/") {
            ZIP_STATE.lock().unwrap().ext_msoffice = Some("xlsx");
        } else if filename.starts_with(b"ppt/") {
            ZIP_STATE.lock().unwrap().ext_msoffice = Some("pptx");
        } else if filename.starts_with(b"visio/") {
            ZIP_STATE.lock().unwrap().ext_msoffice = Some("vsdx");
        }
        {
            let st = ZIP_STATE.lock().unwrap();
            if st.msoffice {
                if let Some(e) = st.ext_msoffice {
                    *ext_out = Some(e);
                }
            }
        }
        if ext_out.is_some() {
            return 0;
        }
        if len == 23 && &filename[..23] == b"QuickLook/Thumbnail.jpg" {
            *ext_out = Some("pages");
        } else if len == 20
            && filename[..20].eq_ignore_ascii_case(b"META-INF/MANIFEST.MF")
        {
            *ext_out = Some("jar");
        } else if len == 15 && filename[..15].eq_ignore_ascii_case(b"chrome.manifest") {
            *ext_out = Some("xpi");
        } else if len == 15 && &filename[..15] == b"imsmanifest.xml" {
            *ext_out = Some("notebook");
        } else if len == 18 && &filename[..18] == b"Index/Document.iwa" {
            *ext_out = Some("numbers");
        } else if len == 19 && &filename[..19] == b"AndroidManifest.xml" {
            *ext_out = Some("apk");
        } else if len == 21 && &filename[..21] == b"mathcad/worksheet.xml" {
            *ext_out = Some("mctx");
        } else if len == 30 && &filename[..30] == b"xsd/MindManagerApplication.xsd" {
            *ext_out = Some("mmap");
        }
        0
    }
}

/// `zip_parse_file_entry` (`src/file_zip.c:621`).
/// # Safety (C ABI): rec/handle validos.
unsafe fn zip_parse_file_entry_impl(
    base: *mut u8,
    handle: *mut c_void,
    ext_out: &mut Option<&'static str>,
    file_nbr: u32,
) -> i32 {
    // SAFETY: contrato C.
    unsafe {
        let mut b_file = [0u8; port::ZIP_ENTRY_SIZE];
        if libc_fread(b_file.as_mut_ptr().cast::<c_void>(), port::ZIP_ENTRY_SIZE, 1, handle) != 1 {
            return -1;
        }
        let fs_ptr = base.add(REC_FILE_SIZE) as *mut u64;
        let mut fs = fs_ptr.read_unaligned() + port::ZIP_ENTRY_SIZE as u64;
        fs_ptr.write_unaligned(fs);
        // fecha DOS mas reciente
        let lt = le16_at(&b_file, port::ZIP_ENTRY_TIME).unwrap_or(0);
        let ld = le16_at(&b_file, port::ZIP_ENTRY_DATE).unwrap_or(0);
        if lt != 0 || ld != 33 {
            let tmp = date_dos2unix(lt, ld);
            let time_ptr = base.add(REC_TIME) as *mut i64;
            if time_ptr.read_unaligned() < tmp {
                time_ptr.write_unaligned(tmp);
            }
        }
        if fs + 65535 >= LIMIT {
            return -1;
        }
        let mut fn_status: i32 = 0;
        let len_fn = le16_at(&b_file, port::ZIP_ENTRY_FNLEN).unwrap_or(0) as usize;
        if len_fn > 0 {
            fn_status = zip_parse_file_entry_fn_impl(base, handle, ext_out, file_nbr, &b_file, len_fn);
            if fn_status < 0 {
                return -1;
            }
            fs = fs_ptr.read_unaligned();
        }
        let extra_len = le16_at(&b_file, port::ZIP_ENTRY_EXTRALEN).unwrap_or(0) as usize;
        let mut b_extra = [0u8; port::ZIP64_EXTRA_SIZE];
        if extra_len > 0 {
            if fs + 65535 >= LIMIT {
                return -1;
            }
            let _ = libc_fread(b_extra.as_mut_ptr().cast::<c_void>(), port::ZIP64_EXTRA_SIZE, 1, handle);
            // el C hace fseek(fr->file_size, SET) y luego fseek(len, CUR):
            // equivale a.seek(fs + extra_len) desde el inicio logico.
            if my_fseek(handle, fs as i64, 0) == -1 || my_fseek(handle, extra_len as i64, 1) == -1 {
                return -1;
            }
            fs += extra_len as u64;
            fs_ptr.write_unaligned(fs);
        }
        let mut len = u64::from(le32_at(&b_file, port::ZIP_ENTRY_CSIZE).unwrap_or(0));
        if len == 0xFFFF_FFFF && le16_at(&b_extra, 0).unwrap_or(0) == 1 {
            len = le64_at(&b_extra, 12).unwrap_or(0);
            if len >= LIMIT {
                return -1;
            }
            if fs.wrapping_add(len) < fs {
                return -1;
            }
        }
        let ext_now = *ext_out;
        if ext_now == Some("kra") && len == 0x5A49_5343 && le32_at(&b_file, port::ZIP_ENTRY_USIZE).unwrap_or(0) == 0x5A49_5355 {
            len = 19;
        }
        if len > 0 {
            if fs + len >= LIMIT {
                return -1;
            }
            if my_fseek(handle, len as i64, 1) == -1 {
                return -1;
            }
            fs += len;
            fs_ptr.write_unaligned(fs);
        }
        ZIP_STATE.lock().unwrap().expected_compressed_size = len;
        let flags = le16_at(&b_file, port::ZIP_ENTRY_FLAGS).unwrap_or(0);
        let compression = le16_at(&b_file, port::ZIP_ENTRY_COMPRESSION).unwrap_or(0);
        if flags & 0x08 != 0 && (compression == 8 || compression == 9) {
            const DESC_HDR: [u8; 4] = [0x50, 0x4B, 0x07, 0x08];
            let pos = file_get_pos_impl(handle, &DESC_HDR);
            if pos < 0 {
                return -1;
            }
            if pos > 0 {
                if fs + pos as u64 > i64::MAX as u64 {
                    return -1;
                }
                fs += pos as u64;
                fs_ptr.write_unaligned(fs);
                ZIP_STATE.lock().unwrap().expected_compressed_size = pos as u64;
            }
        }
        if fn_status == 1 {
            return 1;
        }
        0
    }
}

/// `zip_parse_central_dir` (`src/file_zip.c:788`).
/// # Safety (C ABI): rec/handle validos.
unsafe fn zip_parse_central_dir_impl(base: *mut u8, handle: *mut c_void) -> i32 {
    // SAFETY: contrato C.
    unsafe {
        if my_fseek(handle, 2, 1) == -1 {
            return -1;
        }
        let fs_ptr = base.add(REC_FILE_SIZE) as *mut u64;
        let mut fs = fs_ptr.read_unaligned() + 2;
        fs_ptr.write_unaligned(fs);
        let mut buf_file = [0u8; port::ZIP_ENTRY_SIZE];
        if libc_fread(buf_file.as_mut_ptr().cast::<c_void>(), port::ZIP_ENTRY_SIZE, 1, handle) != 1 {
            return -1;
        }
        fs += port::ZIP_ENTRY_SIZE as u64;
        fs_ptr.write_unaligned(fs);
        let mut buf_dir = [0u8; port::ZIP_CENTRAL_DIR_SIZE];
        if libc_fread(buf_dir.as_mut_ptr().cast::<c_void>(), port::ZIP_CENTRAL_DIR_SIZE, 1, handle) != 1 {
            return -1;
        }
        fs += port::ZIP_CENTRAL_DIR_SIZE as u64;
        fs_ptr.write_unaligned(fs);
        let len = u32::from(le16_at(&buf_file, port::ZIP_ENTRY_EXTRALEN).unwrap_or(0))
            + u32::from(le16_at(&buf_dir, 0).unwrap_or(0))
            + u32::from(le16_at(&buf_file, port::ZIP_ENTRY_FNLEN).unwrap_or(0));
        if my_fseek(handle, len as i64, 1) == -1 {
            return -1;
        }
        fs += u64::from(len);
        fs_ptr.write_unaligned(fs);
        0
    }
}

/// `zip64_parse_end_central_dir` (`src/file_zip.c:859`).
/// # Safety (C ABI): rec/handle validos.
unsafe fn zip64_parse_end_central_dir_impl(base: *mut u8, handle: *mut c_void) -> i32 {
    // SAFETY: contrato C.
    unsafe {
        let mut buffer = [0u8; port::ZIP64_ENDCD_SIZE];
        if libc_fread(buffer.as_mut_ptr().cast::<c_void>(), port::ZIP64_ENDCD_SIZE, 1, handle) != 1 {
            return -1;
        }
        let fs_ptr = base.add(REC_FILE_SIZE) as *mut u64;
        let mut fs = fs_ptr.read_unaligned() + port::ZIP64_ENDCD_SIZE as u64;
        fs_ptr.write_unaligned(fs);
        let end_size = le64_at(&buffer, 0).unwrap_or(0);
        if end_size > 0 {
            let len = end_size;
            if len >= LIMIT - port::ZIP64_ENDCD_SIZE as u64 - 4 {
                return -1;
            }
            if fs.wrapping_add(len) <= fs {
                return -1;
            }
            if my_fseek(handle, len as i64, 1) == -1 {
                return -1;
            }
            fs += len;
            fs_ptr.write_unaligned(fs);
        }
        0
    }
}

/// `zip_parse_end_central_dir` (`src/file_zip.c:909`).
/// # Safety (C ABI): rec/handle validos.
unsafe fn zip_parse_end_central_dir_impl(base: *mut u8, handle: *mut c_void) -> i32 {
    // SAFETY: contrato C.
    unsafe {
        let mut buffer = [0u8; port::ZIP_ENDCD_SIZE];
        if libc_fread(buffer.as_mut_ptr().cast::<c_void>(), port::ZIP_ENDCD_SIZE, 1, handle) != 1 {
            return -1;
        }
        let fs_ptr = base.add(REC_FILE_SIZE) as *mut u64;
        let mut fs = fs_ptr.read_unaligned() + port::ZIP_ENDCD_SIZE as u64;
        fs_ptr.write_unaligned(fs);
        let comment_length = le16_at(&buffer, port::ZIP_ENDCD_COMMENT_OFF).unwrap_or(0);
        if comment_length > 0 {
            if my_fseek(handle, i64::from(comment_length), 1) == -1 {
                return -1;
            }
            fs += u64::from(comment_length);
            fs_ptr.write_unaligned(fs);
        }
        0
    }
}

/// `zip_parse_data_desc` (`src/file_zip.c:953`).
/// # Safety (C ABI): rec/handle validos.
unsafe fn zip_parse_data_desc_impl(base: *mut u8, handle: *mut c_void) -> i32 {
    // SAFETY: contrato C.
    unsafe {
        let mut buffer = [0u8; port::ZIP_DESC_SIZE];
        if libc_fread(buffer.as_mut_ptr().cast::<c_void>(), port::ZIP_DESC_SIZE, 1, handle) != 1 {
            return -1;
        }
        let fs_ptr = base.add(REC_FILE_SIZE) as *mut u64;
        fs_ptr.write_unaligned(fs_ptr.read_unaligned() + port::ZIP_DESC_SIZE as u64);
        let csz = le32_at(&buffer, 4).unwrap_or(0) as u64;
        if csz != ZIP_STATE.lock().unwrap().expected_compressed_size {
            return -1;
        }
        0
    }
}

/// `zip_parse_signature` (`src/file_zip.c:989`).
/// # Safety (C ABI): rec/handle validos.
unsafe fn zip_parse_signature_impl(base: *mut u8, handle: *mut c_void) -> i32 {
    // SAFETY: contrato C.
    unsafe {
        let mut buffer = [0u8; 2];
        if libc_fread(buffer.as_mut_ptr().cast::<c_void>(), 2, 1, handle) != 1 {
            return -1;
        }
        let fs_ptr = base.add(REC_FILE_SIZE) as *mut u64;
        let mut fs = fs_ptr.read_unaligned() + 2;
        fs_ptr.write_unaligned(fs);
        let len = le16_at(&buffer, 0).unwrap_or(0);
        if len > 0 {
            if my_fseek(handle, i64::from(len), 1) == -1 {
                return -1;
            }
            fs += u64::from(len);
            fs_ptr.write_unaligned(fs);
        }
        0
    }
}

/// `zip64_parse_end_central_dir_locator` (`src/file_zip.c:1031`).
/// # Safety (C ABI): rec/handle validos.
unsafe fn zip64_parse_end_central_dir_locator_impl(base: *mut u8, handle: *mut c_void) -> i32 {
    // SAFETY: contrato C.
    unsafe {
        let mut buffer = [0u8; port::ZIP64_LOC_SIZE];
        if libc_fread(buffer.as_mut_ptr().cast::<c_void>(), port::ZIP64_LOC_SIZE, 1, handle) != 1 {
            return -1;
        }
        let fs_ptr = base.add(REC_FILE_SIZE) as *mut u64;
        fs_ptr.write_unaligned(fs_ptr.read_unaligned() + port::ZIP64_LOC_SIZE as u64);
        0
    }
}

/// Bucle principal compartido de `file_check_zip` / `file_rename_zip`
/// (devuelve (status, header, ext, file_nbr, offset_ok)) — el C duplica
/// el bucle con diferencias menores (rename para al detectar ext).
/// # Safety (C ABI): base/handle validos (handle ya posicionado en 0).
unsafe fn zip_walk_impl(
    base: *mut u8,
    handle: *mut c_void,
    stop_on_ext: bool,
    original_file_size: u64,
) -> (Option<&'static str>, u32) {
    // SAFETY: contrato C.
    unsafe {
        let fs_ptr = base.add(REC_FILE_SIZE) as *mut u64;
        let oe_ptr = base.add(REC_OFFSET_ERROR) as *mut u64;
        let ok_ptr = base.add(REC_OFFSET_OK) as *mut u64;
        let mut ext: Option<&'static str> = None;
        let mut file_nbr: u32 = 0;
        {
            let mut st = ZIP_STATE.lock().unwrap();
            st.first_filename = [0; 256];
        }
        loop {
            let mut buf_header = [0u8; 4];
            if libc_fread(buf_header.as_mut_ptr().cast::<c_void>(), 4, 1, handle) != 1 {
                oe_ptr.write_unaligned(fs_ptr.read_unaligned());
                fs_ptr.write_unaligned(0);
                return (ext, file_nbr);
            }
            let header = le32_at(&buf_header, 0).unwrap_or(0);
            let mut fs = fs_ptr.read_unaligned() + 4;
            fs_ptr.write_unaligned(fs);
            let file_size_old = fs;
            let status: i32 = match header {
                port::ZIP_CENTRAL_DIR => zip_parse_central_dir_impl(base, handle),
                port::ZIP_CENTRAL_DIR64 => zip64_parse_end_central_dir_impl(base, handle),
                port::ZIP_END_CENTRAL_DIR => zip_parse_end_central_dir_impl(base, handle),
                port::ZIP_END_CENTRAL_DIR64 => zip64_parse_end_central_dir_locator_impl(base, handle),
                port::ZIP_DATA_DESCRIPTOR => zip_parse_data_desc_impl(base, handle),
                port::ZIP_FILE_ENTRY => {
                    let st = zip_parse_file_entry_impl(base, handle, &mut ext, file_nbr);
                    file_nbr = file_nbr.wrapping_add(1);
                    if stop_on_ext && ext.is_some() {
                        return (ext, file_nbr);
                    }
                    st
                }
                port::ZIP_SIGNATURE => zip_parse_signature_impl(base, handle),
                _ => -1,
            };
            fs = fs_ptr.read_unaligned();
            let _ = file_size_old;
            if header == port::ZIP_FILE_ENTRY && status == 1 && !stop_on_ext {
                fs_ptr.write_unaligned(original_file_size);
                return (ext, file_nbr);
            }
            if status < 0 {
                oe_ptr.write_unaligned(fs);
                fs_ptr.write_unaligned(0);
                return (ext, file_nbr);
            }
            if header == port::ZIP_END_CENTRAL_DIR {
                return (ext, file_nbr);
            }
            if !stop_on_ext {
                ok_ptr.write_unaligned(file_size_old);
            }
            if file_nbr >= 0xFFFF_FFFF || fs >= LIMIT - 4 {
                oe_ptr.write_unaligned(fs);
                fs_ptr.write_unaligned(0);
                return (ext, file_nbr);
            }
        }
    }
}

/// `file_check_zip` (`src/file_zip.c:1055`).
///
/// # Safety (C ABI)
/// `rec` valido con `handle` FILE* posicionable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_check_zip_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        let handle = (base.add(REC_HANDLE) as *const *mut c_void).read_unaligned();
        let fs_ptr = base.add(REC_FILE_SIZE) as *mut u64;
        let original = fs_ptr.read_unaligned();
        fs_ptr.write_unaligned(0);
        (base.add(REC_OFFSET_ERROR) as *mut u64).write_unaligned(0);
        (base.add(REC_OFFSET_OK) as *mut u64).write_unaligned(0);
        (base.add(REC_TIME) as *mut i64).write_unaligned(0);
        if handle.is_null() || my_fseek(handle, 0, 0) < 0 {
            return;
        }
        let _ = zip_walk_impl(base, handle, false, original);
    }
}

/// `file_rename_zip` (`src/file_zip.c:1181`).
///
/// # Safety (C ABI)
/// `rec` valido con `filename` NUL-terminated, como en C.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_rename_zip_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let name_ptr = (rec as *const u8).add(REC_FILENAME) as *const c_char;
        let file = libc_fopen(name_ptr, b"rb\0".as_ptr() as *const c_char);
        if file.is_null() {
            return;
        }
        // fr temporal sobre la pila: buffer de 2216B zeroed (como C).
        let mut fr_raw = vec![0xffu8; 2216];
        let fr_base = fr_raw.as_mut_ptr();
        reset_file_recovery(fr_base.cast::<c_void>());
        (fr_base.add(REC_HANDLE) as *mut *mut c_void).write_unaligned(file);
        (fr_base.add(REC_FILE_SIZE) as *mut u64).write_unaligned(0);
        (fr_base.add(REC_OFFSET_ERROR) as *mut u64).write_unaligned(0);
        {
            let mut st = ZIP_STATE.lock().unwrap();
            st.first_filename = [0; 256];
        }
        if my_fseek(file, 0, 0) < 0 {
            libc_fclose(file);
            return;
        }
        let (ext, _nbr) = zip_walk_impl(fr_base, file, true, 0);
        libc_fclose(file);
        if let Some(e) = ext {
            file_rename(rec, std::ptr::null(), 0, 0, ext_str_c(e), 1);
            return;
        }
        // Sin extension detectada: renombrar por el primer filename
        // (solo si el walk llego al end central dir limpio).
        let fs = (fr_base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let oe = (fr_base.add(REC_OFFSET_ERROR) as *const u64).read_unaligned();
        if fs == 0 || oe != 0 {
            return;
        }
        let first = {
            let st = ZIP_STATE.lock().unwrap();
            st.first_filename
        };
        let mut len = 0usize;
        while len < 32 && first[len] != 0 && first[len] != b'.' && first[len] != b'/' && first[len] != b'\\' {
            len += 1;
        }
        file_rename(
            rec,
            first.as_ptr() as *const c_char,
            len as c_int,
            0,
            c"zip".as_ptr(),
            0,
        );
    }
}

/// Dirección del propio hint zip / doc externos (guardas).
#[cfg(feature = "shadow")]
fn zip_hint_addr() -> *const u8 {
    std::ptr::addr_of!(rust_anything_file_hint_zip_obj) as *const u8
}
#[cfg(not(feature = "shadow"))]
fn zip_hint_addr() -> *const u8 {
    std::ptr::addr_of!(file_hint_zip) as *const u8
}

/// `header_check_zip` (`src/file_zip.c:1357`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 85 bytes legibles, `file_recovery`
/// valido (su file_stat/file_check se leen) y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_zip_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    safe_header_only: c_uint,
    file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza (salvo adv).
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let entry = slice.get(4..4 + port::ZIP_ENTRY_SIZE).unwrap_or(&[]);
    let len = le16_at(entry, port::ZIP_ENTRY_FNLEN).unwrap_or(0) as usize;
    if len == 0 || len > 4096 {
        return 0;
    }
    if le16_at(entry, port::ZIP_ENTRY_VERSION).unwrap_or(0) < 10 {
        return 0;
    }
    // SAFETY: contrato C (guardas).
    unsafe {
        if !file_recovery.is_null() {
            let base_old = file_recovery as *const u8;
            let fstat = (base_old.add(REC_FILE_STAT) as *const *const u8).read_unaligned();
            if !fstat.is_null() {
                let hint = (fstat.add(FSTAT_HINT) as *const *const u8).read_unaligned();
                if hint == std::ptr::addr_of!(EXTERN_HINT_DOC)
                    && header_ignored_adv(file_recovery, file_recovery_new) == 0
                {
                    return 0;
                }
            }
            let fc = (base_old.add(REC_FILE_CHECK) as *const usize).read_unaligned();
            if fc == file_check_zip_impl as usize && safe_header_only == 0 {
                if header_ignored_adv(file_recovery, file_recovery_new) == 0 {
                    return 0;
                }
            }
        }
        reset_file_recovery(file_recovery_new);
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MINFS) as *mut u64, 30);
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_zip_impl,
        );
        let name_at = |n: &[u8]| slice.get(30..30 + n.len()) == Some(n);
        let mut ext: &'static str = "zip";
        let mut rename = true;
        if len == 8
            && name_at(b"mimetype")
            && le16_at(entry, port::ZIP_ENTRY_EXTRALEN).unwrap_or(0) == 0
        {
            let csz = le32_at(entry, port::ZIP_ENTRY_CSIZE).unwrap_or(0) as usize;
            let mime = slice.get(38..38 + csz.min(slice.len().saturating_sub(38))).unwrap_or(&[]);
            ext = port::zip_mimetype_ext(mime);
            rename = false;
        } else if len == 19 && name_at(b"[Content_Types].xml") {
            if port::pos_in_mem(slice, b"word/") != 0 {
                ext = "docx";
            } else if port::pos_in_mem(&slice[..slice.len().min(2000)], b"xl/") != 0 {
                ext = "xlsx";
            } else if port::pos_in_mem(slice, b"ppt/") != 0 {
                ext = "pptx";
            } else if port::pos_in_mem(slice, b"visio/") != 0 {
                ext = "vsdx";
            } else {
                ext = "docx";
            }
        } else if len == 8 && name_at(b"Song.xml") {
            ext = "xrns";
            rename = false;
        } else if len == 4 && name_at(b"Home") {
            ext = "sh3d";
            rename = false;
        } else if len == 12 && name_at(b"project.json") {
            ext = "sb3";
            rename = false;
        } else if len == 18 && name_at(b"Index/Document.iwa") {
            ext = "numbers";
            rename = false;
        }
        std::ptr::write_unaligned(
            base.add(REC_EXTENSION) as *mut *const c_char,
            ext_c(ext).as_ptr() as *const c_char,
        );
        if rename {
            std::ptr::write_unaligned(
                base.add(REC_FILE_RENAME) as *mut FileRenameFn,
                file_rename_zip_impl,
            );
        }
    }
    1
}

/// `header_check_winzip` (`src/file_zip.c:1439`).
/// # Safety (C ABI): `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_winzip_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(file_recovery_new);
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_zip_impl,
        );
        std::ptr::write_unaligned(
            base.add(REC_EXTENSION) as *mut *const c_char,
            c"zip".as_ptr(),
        );
    }
    1
}

/// `register_header_check_zip` (`src/file_zip.c:1476`): 2 firmas.
pub unsafe extern "C" fn register_header_check_zip_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::ZIP_HEADER.as_ptr().cast::<c_void>(),
            4,
            header_check_zip_impl,
            file_stat,
        );
        register_header_check(
            0,
            port::ZIP_HEADER2.as_ptr().cast::<c_void>(),
            8,
            header_check_winzip_impl,
            file_stat,
        );
    }
}

// SAFETY: ver nota de Sync. `FileHint` es const en C.
#[cfg(not(feature = "shadow"))]
#[unsafe(no_mangle)]
pub static file_hint_zip: FileHint = FileHint {
    extension: c"zip".as_ptr(),
    description: c"zip archive including OpenOffice and MSOffice 2007".as_ptr(),
    max_filesize: port::HINT_ZIP.max_filesize,
    recover: port::HINT_ZIP.recover,
    enable_by_default: port::HINT_ZIP.enable_by_default,
    register_header_check: Some(register_header_check_zip_impl),
};

#[cfg(feature = "shadow")]
#[unsafe(no_mangle)]
pub static rust_anything_file_hint_zip_obj: FileHint = FileHint {
    extension: c"zip".as_ptr(),
    description: c"zip archive including OpenOffice and MSOffice 2007".as_ptr(),
    max_filesize: port::HINT_ZIP.max_filesize,
    recover: port::HINT_ZIP.recover,
    enable_by_default: port::HINT_ZIP.enable_by_default,
    register_header_check: Some(register_header_check_zip_impl),
};

/// Getter harness de `header_check_zip`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_zip() -> HeaderCheckFn {
    header_check_zip_impl
}

/// Getter harness de `header_check_winzip`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_winzip() -> HeaderCheckFn {
    header_check_winzip_impl
}

/// Getter harness de `file_check_zip`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_zip() -> FileCheckFn {
    file_check_zip_impl
}

/// Getter harness de `file_rename_zip`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_rename_zip() -> FileRenameFn {
    file_rename_zip_impl
}

/// Getter harness del registro.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_register_header_check_zip(f: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe { register_header_check_zip_impl(f) };
}

#[allow(dead_code)]
fn _zip_hint_unused() -> *const u8 {
    zip_hint_addr()
}
