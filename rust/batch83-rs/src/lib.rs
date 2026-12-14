//! C ABI de `src/file_doc.c`, escrita a mano (mismo patron
//! que `batch82-rs`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.
//!
//! Incluye hint `file_hint_doc` (firma CFB), `header_check_doc`
//! (validez + extensión por directorio/dirty), `file_check_doc`
//! + `file_check_doc_aux` exportada (FAT/DIF, fat2size, chequeo
//! de entradas) y `file_rename_doc` completo (SummaryInformation
//! vía FAT/MiniFAT, título, fecha con set_date externa).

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
/// Firma de `file_check` (`void (*)(file_recovery_t*)` en C).
pub type FileCheckFn = unsafe extern "C" fn(*mut FileRecovery);

unsafe extern "C" {
    fn register_header_check(
        offset: c_uint,
        value: *const c_void,
        length: c_uint,
        header_check: HeaderCheckFn,
        file_stat: *mut FileStat,
    );
    fn reset_file_recovery(file_recovery: *mut FileRecovery);
    fn my_fseek(stream: *mut c_void, offset: i64, whence: c_int) -> c_int;
    fn set_date(filename: *const c_char, atime: i64, mtime: i64) -> c_int;
    fn file_rename(
        rec: *mut FileRecovery,
        buffer: *const c_char,
        buffer_size: c_int,
        offset: c_int,
        new_ext: *const c_char,
        force_ext: c_int,
    ) -> c_int;
    fn malloc(size: usize) -> *mut c_void;
    fn free(ptr: *mut c_void);
    #[link_name = "fopen"]
    fn libc_fopen(path: *const c_char, mode: *const c_char) -> *mut c_void;
    #[link_name = "fclose"]
    fn libc_fclose(stream: *mut c_void) -> c_int;
    #[link_name = "fread"]
    fn libc_fread(ptr: *mut c_void, size: usize, nmemb: usize, stream: *mut c_void) -> usize;
    #[link_name = "strstr"]
    fn libc_strstr(haystack: *const c_char, needle: *const c_char) -> *mut c_char;
    #[link_name = "strcmp"]
    fn libc_strcmp(a: *const c_char, b: *const c_char) -> c_int;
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
const REC_FILE_SIZE: usize = 2112;
const REC_EXTENSION: usize = 2120;
const REC_FILE_CHECK: usize = 2176;
const REC_FILE_RENAME: usize = 2184;

// SAFETY: `FileHint` solo se usa en el estatico `file_hint_doc`.
unsafe impl Sync for FileHint {}

type FileRenameFn = unsafe extern "C" fn(*mut FileRecovery);

fn g16(b: &[u8], off: usize) -> u16 {
    b.get(off..off + 2)
        .map(|s| u16::from_le_bytes([s[0], s[1]]))
        .unwrap_or(0)
}
fn g32(b: &[u8], off: usize) -> u32 {
    b.get(off..off + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
        .unwrap_or(0)
}
fn g64(b: &[u8], off: usize) -> u64 {
    b.get(off..off + 8)
        .map(|s| u64::from_le_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]]))
        .unwrap_or(0)
}

/// `OLE_read_block` (`src/file_doc.c:102`).
/// # Safety (C ABI): handle valido, buf con 1<<shift bytes.
unsafe fn ole_read_block_impl(
    handle: *mut c_void,
    buf: &mut [u8],
    shift: u32,
    block: u32,
    offset: u64,
) -> bool {
    if block == 0xFFFF_FFFF || block == 0xFFFF_FFFE {
        return false;
    }
    let size = 1usize << shift;
    // SAFETY: contrato C.
    unsafe {
        let pos = offset.wrapping_add(((1u64 + u64::from(block)) << shift) as u64);
        if my_fseek(handle, pos as i64, 0) < 0 {
            return false;
        }
        libc_fread(buf.as_mut_ptr().cast::<c_void>(), size, 1, handle) == 1
    }
}

/// `OLE_load_FAT` (`src/file_doc.c:135`): devuelve la FAT como Vec<u32>.
/// # Safety (C ABI): handle valido, header 512B leido.
unsafe fn ole_load_fat_impl(handle: *mut c_void, header: &[u8], offset: u64) -> Option<Vec<u32>> {
    let shift = g16(header, port::HDR_SECTORSHIFT);
    let num_fat = g32(header, port::HDR_NUMFAT) as usize;
    let num_extra = g32(header, port::HDR_NUMEXTRA) as usize;
    let dif_size = 109 * 4 + (num_extra << shift);
    // SAFETY: contrato C (malloc de libc).
    unsafe {
        let data_ptr = malloc(dif_size.max(1));
        if data_ptr.is_null() {
            return None;
        }
        let data = std::slice::from_raw_parts_mut(data_ptr as *mut u8, dif_size);
        data[..109 * 4].copy_from_slice(&header[port::HDR_FAT0..port::HDR_FAT0 + 109 * 4]);
        if num_extra > 0 {
            for i in 0..num_extra {
                let data_offset = 109 * 4 + i * ((1usize << shift) - 4);
                let block = if i == 0 {
                    g32(header, port::HDR_FATNEXT)
                } else {
                    g32(data, data_offset)
                };
                let mut blk = vec![0u8; 1 << shift];
                if !ole_read_block_impl(handle, &mut blk, u32::from(shift), block, offset) {
                    free(data_ptr);
                    return None;
                }
                data[data_offset..data_offset + blk.len()].copy_from_slice(&blk);
            }
        }
        let fat_len = num_fat << shift;
        let fat_ptr = malloc(fat_len.max(4));
        if fat_ptr.is_null() {
            free(data_ptr);
            return None;
        }
        let fat_bytes = std::slice::from_raw_parts_mut(fat_ptr as *mut u8, fat_len);
        let dif: Vec<u32> = data
            .chunks_exact(4)
            .map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect();
        for j in 0..num_fat {
            let mut blk = vec![0u8; 1 << shift];
            if !ole_read_block_impl(handle, &mut blk, u32::from(shift), dif[j], offset) {
                free(fat_ptr);
                free(data_ptr);
                return None;
            }
            fat_bytes[j << shift..(j + 1) << shift].copy_from_slice(&blk);
        }
        let out: Vec<u32> = fat_bytes
            .chunks_exact(4)
            .map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect();
        free(fat_ptr);
        free(data_ptr);
        Some(out)
    }
}

/// `OLE_load_MiniFAT` (`src/file_doc.c:813`).
/// # Safety (C ABI): como ole_load_fat.
unsafe fn ole_load_minifat_impl(
    handle: *mut c_void,
    header: &[u8],
    fat: &[u32],
    fat_entries: usize,
    offset: u64,
) -> Option<Vec<u32>> {
    let shift = g16(header, port::HDR_SECTORSHIFT);
    let csect = g32(header, port::HDR_CSECTMINIFAT) as usize;
    if csect == 0 {
        return None;
    }
    let mut out: Vec<u32> = Vec::with_capacity(csect << shift >> 2);
    let mut block = g32(header, port::HDR_MINIFATBLOCK);
    for _ in 0..csect {
        if (block as usize) >= fat_entries {
            return None;
        }
        // SAFETY: contrato C.
        let mut blk = vec![0u8; 1 << shift];
        unsafe {
            if !ole_read_block_impl(handle, &mut blk, u32::from(shift), block, offset) {
                return None;
            }
        }
        out.extend(blk.chunks_exact(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])));
        block = fat[block as usize];
    }
    Some(out)
}

/// `OLE_read_stream` (`src/file_doc.c:759`) sobre el handle.
/// # Safety (C ABI): como ole_load_fat.
unsafe fn ole_read_stream_impl(
    handle: *mut c_void,
    fat: &[u32],
    fat_entries: usize,
    shift: u32,
    block_start: u32,
    len: usize,
    offset: u64,
) -> Option<Vec<u8>> {
    let sector = 1usize << shift;
    let i_max = (len + sector - 1) >> shift;
    let mut out = vec![0u8; i_max << shift];
    let mut block = block_start;
    for i in 0..i_max {
        if (block as usize) >= fat_entries {
            return None;
        }
        // SAFETY: contrato C.
        unsafe {
            let buf = &mut out[i << shift..(i + 1) << shift];
            if !ole_read_block_impl(handle, buf, shift, block, offset) {
                return None;
            }
        }
        block = fat[block as usize];
    }
    Some(out)
}

/// `doc_check_entries` (`src/file_doc.c:250`).
fn doc_check_entries_impl(
    dir_sector: &[u8],
    shift: u32,
    cutoff: u32,
    fat_entries: u64,
    doc_file_size: u64,
    offset: u64,
) -> bool {
    let per = (1usize << shift) / port::DIR_ENTRY_SIZE;
    for sid in 0..per {
        let e = &dir_sector[sid * port::DIR_ENTRY_SIZE..(sid + 1) * port::DIR_ENTRY_SIZE];
        if e[port::DIR_TYPE] == port::NO_ENTRY {
            break;
        }
        let start_block = u64::from(g32(e, port::DIR_START));
        let size = u64::from(g32(e, port::DIR_SIZE));
        if offset + start_block > 0
            && size > 0
            && ((size >= u64::from(cutoff) && start_block > fat_entries) || size > doc_file_size)
        {
            return true;
        }
    }
    false
}

/// `file_check_doc_aux` (`src/file_doc.c:279`), exportada en C.
/// # Safety (C ABI): rec valido con handle posicionable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_check_doc_aux_impl(rec: *mut FileRecovery, offset_in: u64) {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        let handle = (base.add(REC_HANDLE) as *const *mut c_void).read_unaligned();
        let fs_ptr = base.add(REC_FILE_SIZE) as *mut u64;
        let doc_size_org = fs_ptr.read_unaligned();
        fs_ptr.write_unaligned(offset_in);
        if handle.is_null() {
            return;
        }
        let mut header_buf = [0u8; 512];
        // el C lee en offset (no en 0): my_fseek(handle, offset)
        if my_fseek(handle, offset_in as i64, 0) < 0
            || libc_fread(header_buf.as_mut_ptr().cast::<c_void>(), 512, 1, handle) != 1
        {
            return;
        }
        let shift = g16(&header_buf, port::HDR_SECTORSHIFT);
        let num_fat = g32(&header_buf, port::HDR_NUMFAT);
        if shift != 9 && shift != 12 {
            return;
        }
        let num_extra = g32(&header_buf, port::HDR_NUMEXTRA);
        if num_fat == 0 || num_extra > 50 {
            return;
        }
        if num_fat > 109 + num_extra * (((1u32 << shift) / 4) - 1) {
            return;
        }
        let Some(fat) = ole_load_fat_impl(handle, &header_buf, offset_in) else {
            return;
        };
        // fat2size
        let val_max = ((num_fat as usize) << shift) / 4 - 1;
        let mut freesect = 0usize;
        while freesect < val_max {
            let j = val_max - freesect;
            if fat[j] != 0xFFFF_FFFF {
                break;
            }
            freesect += 1;
        }
        let block_last = val_max - freesect + 1;
        let doc_file_size = offset_in + (((1u64 + block_last as u64) << shift) as u64);
        if doc_file_size > doc_size_org {
            return;
        }
        let fat_entries: u64 = if num_fat == 0 {
            109
        } else {
            ((num_fat as usize) << shift) as u64 / 4
        };
        let cutoff = g32(&header_buf, port::HDR_CUTOFF);
        let mut block = g32(&header_buf, port::HDR_ROOTBLOCK);
        let mut i = 0u64;
        while block != 0xFFFF_FFFE && i < fat_entries {
            if u64::from(block) >= fat_entries {
                return;
            }
            let mut dir_sector = vec![0u8; 1 << shift];
            if !ole_read_block_impl(handle, &mut dir_sector, u32::from(shift), block, offset_in) {
                return;
            }
            if doc_check_entries_impl(&dir_sector, u32::from(shift), cutoff, fat_entries, doc_file_size, offset_in) {
                return;
            }
            block = fat[block as usize];
            i += 1;
        }
        fs_ptr.write_unaligned(doc_file_size);
    }
}

/// `file_check_doc` (`src/file_doc.c:438`).
/// # Safety (C ABI): como file_check_doc_aux.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_check_doc_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe { file_check_doc_aux_impl(rec, 0) }
}

/// `ole_get_file_extension` (`src/file_doc.c:605`) sobre el buffer
/// inicial (512B+): recorre el directorio raíz en el buffer y la
/// cadena FAT en las primeras entradas. Devuelve None o extensión.
fn ole_get_file_extension_impl(buffer: &[u8], header: &[u8]) -> Option<&'static str> {
    let buffer_size = buffer.len();
    if buffer_size < 512 {
        return None;
    }
    let shift = g16(header, port::HDR_SECTORSHIFT);
    let num_fat = g32(header, port::HDR_NUMFAT) as usize;
    let fat_entries = (num_fat << shift) / 4;
    let mut block = g32(header, port::HDR_ROOTBLOCK) as usize;
    let mut i = 0usize;
    while block < fat_entries && block != 0xFFFF_FFFE && i < fat_entries {
        let offset_root_dir = ((1u64 + block as u64) << shift) as usize;
        if offset_root_dir + 512 > buffer_size {
            return None;
        }
        let dir_entries = &buffer[offset_root_dir..offset_root_dir + 512];
        let mut ext: Option<&'static str> = None;
        let mut is_db = 0i32;
        for sid in 0..512 / port::DIR_ENTRY_SIZE {
            let e = &dir_entries[sid * port::DIR_ENTRY_SIZE..(sid + 1) * port::DIR_ENTRY_SIZE];
            if e[port::DIR_TYPE] == port::NO_ENTRY {
                break;
            }
            if let Some(t) = port::entry2ext(e) {
                return Some(t);
            }
            let namsiz = g16(e, port::DIR_NAMSIZ);
            let name = &e[port::DIR_NAME..];
            match namsiz {
                4 => {
                    if sid == 1 && &name[..4] == b"1\0\0\0" {
                        is_db = 1;
                    } else if is_db == 1 && sid == 2 && &name[..4] == b"2\0\0\0" {
                        is_db = 2;
                    }
                }
                16 => {
                    if sid == 1 && &name[..16] == b"d\0o\0c\0.\0d\0e\0t\0\0\0" {
                        ext = Some("psmodel");
                    } else if sid == 1 && &name[..16] == b"V\0e\0r\0s\0i\0o\0n\0\0\0" {
                        ext = Some("snt");
                    } else if is_db == 1 && sid == 2 && &name[..16] == b"C\0a\0t\0a\0l\0o\0g\0\0\0" {
                        is_db = 2;
                    }
                }
                18 => {
                    if name[..18] == *b"W\0o\0r\0k\0b\0o\0o\0k\0\0\0" {
                        ext = Some("xls");
                    }
                }
                36 => {
                    if &name[..36] == b"S\0t\0a\0r\0D\0r\0a\0w\0D\0o\0c\0u\0m\0e\0n\0t\0003\0\0\0" {
                        return Some("sda");
                    }
                }
                _ => {}
            }
            if sid == 1 && name.len() >= 6 && &name[..6] == b"D\0g\0n" {
                return Some("dgn");
            }
        }
        if let Some(e) = ext {
            return Some(e);
        }
        if is_db == 2 {
            return Some("db");
        }
        // siguiente bloque via primera entrada FAT en el buffer (header+1)
        let fat0_off = port::HDR_FAT0;
        let fat_block0 = g32(buffer, fat0_off) as usize;
        let fat_offset = ((1u64 + fat_block0 as u64) << shift) as usize;
        if fat_offset >= buffer_size {
            return None;
        }
        let fat_test_size = fat_offset + block * 4;
        if fat_test_size + 4 > buffer_size {
            return None;
        }
        block = g32(buffer, fat_test_size) as usize;
        i += 1;
    }
    None
}

fn ext_c(ext: &str) -> &'static [u8] {
    match ext {
        "albm" => b"albm\0",
        "amb" => b"amb\0",
        "apr" => b"apr\0",
        "camrec" => b"camrec\0",
        "db" => b"db\0",
        "dgn" => b"dgn\0",
        "doc" => b"doc\0",
        "emb" => b"emb\0",
        "et" => b"et\0",
        "fla" => b"fla\0",
        "ipt" => b"ipt\0",
        "jnb" => b"jnb\0",
        "max" => b"max\0",
        "mdb" => b"mdb\0",
        "mws" => b"mws\0",
        "msg" => b"msg\0",
        "p65" => b"p65\0",
        "prt" => b"prt\0",
        "ppt" => b"ppt\0",
        "psmodel" => b"psmodel\0",
        "pub" => b"pub\0",
        "qbb" => b"qbb\0",
        "qdf-backup" => b"qdf-backup\0",
        "qpw" => b"qpw\0",
        "rvt" => b"rvt\0",
        "sda" => b"sda\0",
        "sdc" => b"sdc\0",
        "sdd" => b"sdd\0",
        "sdw" => b"sdw\0",
        "sldprt" => b"sldprt\0",
        "snt" => b"snt\0",
        "tcw" => b"tcw\0",
        "vsd" => b"vsd\0",
        "wps" => b"wps\0",
        "xlr" => b"xlr\0",
        "xls" => b"xls\0",
        "wdb" => b"wdb\0",
        _ => b"doc\0",
    }
}

/// Parseo de PropertySet sobre un stream ya en memoria
/// (`OLE_parse_PropertySet_entry` + software/title/filetime).
fn ole_parse_propertyset_impl(
    buffer: &[u8],
    ext: &mut Option<&'static str>,
    title: &mut Vec<u8>,
    file_time: &mut i64,
) {
    if buffer.len() < 8 {
        return;
    }
    let num_entries = g32(buffer, 4) as usize;
    let size = buffer.len();
    if num_entries == 0 || num_entries > 1024 * 1024 {
        return;
    }
    if 8 + num_entries * 8 > size {
        return;
    }
    for i in 0..num_entries {
        let eo = 8 + 8 * i;
        if eo + 8 > size {
            return;
        }
        let tag = g32(buffer, eo);
        let off = g32(buffer, eo + 4) as usize;
        if off >= size.saturating_sub(4) {
            continue;
        }
        let ty = g32(buffer, off);
        // software VT_LPSTR
        if tag == 0x12 && ty == 30 {
            if off + 8 <= size {
                let count = g32(buffer, off + 4) as usize;
                let osoft = off + 8;
                if count > 0 && count <= size && osoft + count <= size {
                    if let Some(e) = port::software2ext(*ext, &buffer[osoft..osoft + count]) {
                        *ext = Some(e);
                    }
                }
            }
            continue;
        }
        if tag == 0x12 && ty == 31 {
            if off + 8 <= size {
                let count = g32(buffer, off + 4) as usize;
                let osoft = off + 8;
                if count > 0 && count <= size / 2 && 2 * count <= size - osoft {
                    if let Some(e) = port::software_uni2ext(&buffer[osoft..osoft + 2 * count], count) {
                        *ext = Some(e);
                    }
                }
            }
            continue;
        }
        if tag == 0x02 && ty == 30 && title.is_empty() {
            if off + 8 <= size {
                let count = g32(buffer, off + 4) as usize;
                let otmp = off + 8;
                if count > 1 && count <= size && otmp + count <= size {
                    let take = count.min(1023);
                    title.clear();
                    title.extend_from_slice(&buffer[otmp..otmp + take]);
                    title.push(0);
                }
            }
            continue;
        }
        if tag == 0x0d && ty == 64 {
            if off + 12 <= size {
                let tmp = g64(buffer, off + 4) / 10_000_000;
                if tmp > 134_774u64 * 24 * 3600 {
                    *file_time = (tmp - 134_774u64 * 24 * 3600) as i64;
                }
            }
            continue;
        }
    }
}

/// `OLE_parse_summary_aux` sobre el stream en memoria.
fn ole_parse_summary_aux_impl(
    data: &[u8],
    ext: &mut Option<&'static str>,
    title: &mut Vec<u8>,
    file_time: &mut i64,
) {
    if data.len() < 48 || data[0] != 0xfe || data[1] != 0xff {
        return;
    }
    let pos = g32(data, 44) as usize;
    if pos > data.len().saturating_sub(8) {
        return;
    }
    let size = g32(data, pos) as usize;
    if size <= 8 || size > data.len() || pos + size > data.len() {
        return;
    }
    ole_parse_propertyset_impl(&data[pos..pos + size], ext, title, file_time);
}

/// `OLE_parse_summary` (`src/file_doc.c:1547`): lee el stream
/// (mini o regular) y parsea el PropertySet.
/// # Safety (C ABI): handle/fat/header validos.
unsafe fn ole_parse_summary_impl(
    handle: *mut c_void,
    fat: &[u32],
    fat_entries: usize,
    header: &[u8],
    ministream_block: u32,
    ministream_size: u32,
    block: u32,
    len: u32,
    ext: &mut Option<&'static str>,
    title: &mut Vec<u8>,
    file_time: &mut i64,
) {
    let len = len as usize;
    if len < 48 || len > 1024 * 1024 {
        return;
    }
    let shift = g16(header, port::HDR_SECTORSHIFT);
    let cutoff = g32(header, port::HDR_CUTOFF) as usize;
    let summary: Option<Vec<u8>> = if len < cutoff {
        let csect_mini = g32(header, port::HDR_CSECTMINIFAT) as usize;
        if csect_mini == 0 || ministream_size == 0 {
            return;
        }
        if ministream_size as usize > 1024 * 1024 || csect_mini > 2048 {
            return;
        }
        // SAFETY: contrato C.
        unsafe {
            let Some(minifat) = ole_load_minifat_impl(handle, header, fat, fat_entries, 0) else {
                return;
            };
            let mini_entries = (csect_mini << shift) / 4;
            let ministream = ole_read_stream_impl(
                handle, fat, fat_entries, u32::from(shift), ministream_block, ministream_size as usize, 0,
            );
            let mut out = None;
            if let Some(ms) = ministream {
                // OLE_read_ministream
                let mshift: u32 = 6;
                let msector = 1usize << mshift;
                let mut data = vec![0u8; ((len + msector - 1) / msector) * msector];
                let mut mblock = block as usize;
                let mut ok = true;
                let mut sr = 0usize;
                while sr < len {
                    if mblock >= mini_entries || mblock >= (ministream_size as usize >> mshift) {
                        ok = false;
                        break;
                    }
                    data[sr..sr + msector]
                        .copy_from_slice(&ms[mblock << mshift..(mblock << mshift) + msector]);
                    sr += msector;
                    mblock = minifat[mblock] as usize;
                }
                if ok {
                    out = Some(data);
                }
            }
            out
        }
    } else {
        // SAFETY: contrato C.
        unsafe {
            ole_read_stream_impl(handle, fat, fat_entries, u32::from(shift), block, len, 0)
        }
    };
    if let Some(s) = summary {
        ole_parse_summary_aux_impl(&s[..len.min(s.len())], ext, title, file_time);
    }
}

/// `file_rename_doc` (`src/file_doc.c:1629`).
///
/// # Safety (C ABI)
/// `rec` valido con `filename` NUL-terminated, como en C.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_rename_doc_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let name_ptr = (rec as *const u8).add(REC_FILENAME) as *const c_char;
        let mut ext: Option<&'static str> = if !libc_strstr(name_ptr, c".sdd".as_ptr()).is_null() {
            Some("sdd")
        } else {
            None
        };
        let mut title: Vec<u8> = Vec::new();
        let mut file_time: i64 = 0;
        let file = libc_fopen(name_ptr, b"rb\0".as_ptr() as *const c_char);
        if file.is_null() {
            return;
        }
        let mut header_buf = [0u8; 512];
        if my_fseek(file, 0, 0) < 0
            || libc_fread(header_buf.as_mut_ptr().cast::<c_void>(), 512, 1, file) != 1
        {
            libc_fclose(file);
            return;
        }
        let shift = g16(&header_buf, port::HDR_SECTORSHIFT);
        let num_fat = g32(&header_buf, port::HDR_NUMFAT);
        if (shift != 9 && shift != 12) || g16(&header_buf, port::HDR_MINISHIFT) != 6 {
            libc_fclose(file);
            return;
        }
        let num_extra = g32(&header_buf, port::HDR_NUMEXTRA);
        if num_fat == 0 || num_extra > 50 {
            libc_fclose(file);
            return;
        }
        if num_fat > 109 + num_extra * (((1u32 << shift) / 4) - 1) {
            libc_fclose(file);
            return;
        }
        let Some(fat) = ole_load_fat_impl(file, &header_buf, 0) else {
            libc_fclose(file);
            return;
        };
        let fat_entries = if num_fat == 0 {
            109usize
        } else {
            ((num_fat as usize) << shift) / 4
        };
        let mut ministream_block: u32 = 0;
        let mut ministream_size: u32 = 0;
        const SUMMARY_INFO: [u8; 40] = [
            0x05, 0, b'S', 0, b'u', 0, b'm', 0, b'm', 0, b'a', 0, b'r', 0, b'y', 0,
            b'I', 0, b'n', 0, b'f', 0, b'o', 0, b'r', 0, b'm', 0, b'a', 0, b't', 0,
            b'i', 0, b'o', 0, b'n', 0, 0, 0,
        ];
        let mut block = g32(&header_buf, port::HDR_ROOTBLOCK) as usize;
        let mut i = 0usize;
        while block < fat_entries && block != 0xFFFF_FFFE && i < fat_entries {
            let mut dir_sector = vec![0u8; 1 << shift];
            if !ole_read_block_impl(file, &mut dir_sector, u32::from(shift), block as u32, 0) {
                libc_fclose(file);
                return;
            }
            let mut is_db = 0i32;
            if i == 0 {
                let e0 = &dir_sector[..port::DIR_ENTRY_SIZE];
                ministream_block = g32(e0, port::DIR_START);
                ministream_size = g32(e0, port::DIR_SIZE);
            }
            let per = (1usize << shift) / port::DIR_ENTRY_SIZE;
            for sid in 0..per {
                let e = &dir_sector[sid * port::DIR_ENTRY_SIZE..(sid + 1) * port::DIR_ENTRY_SIZE];
                if e[port::DIR_TYPE] != port::NO_ENTRY {
                    if let Some(t) = port::entry2ext(e) {
                        ext = Some(t);
                    }
                    let namsiz = g16(e, port::DIR_NAMSIZ) as usize;
                    let nm = &e[port::DIR_NAME..];
                    match namsiz {
                        4 => {
                            if sid == 1 && &nm[..4] == b"1\0\0\0" {
                                is_db = 1;
                            } else if is_db == 1 && sid == 2 && &nm[..4] == b"2\0\0\0" {
                                is_db = 2;
                            }
                        }
                        16 => {
                            if sid == 1 && &nm[..16] == b"d\0o\0c\0.\0d\0e\0t\0\0\0" {
                                ext = Some("psmodel");
                            } else if sid == 1 && &nm[..16] == b"V\0e\0r\0s\0i\0o\0n\0\0\0" {
                                ext = Some("snt");
                            } else if is_db == 1 && sid == 2 && &nm[..16] == b"C\0a\0t\0a\0l\0o\0g\0\0\0" {
                                is_db = 2;
                            }
                        }
                        18 => {
                            if ext.is_none() && &nm[..18] == b"W\0o\0r\0k\0b\0o\0o\0k\0\0\0" {
                                ext = Some("xls");
                            }
                        }
                        36 => {
                            if ext != Some("sdd")
                                && &nm[..36] == b"S\0t\0a\0r\0D\0r\0a\0w\0D\0o\0c\0u\0m\0e\0n\0t\0003\0\0\0"
                            {
                                ext = Some("sda");
                            }
                        }
                        40 => {
                            if &nm[..40] == &SUMMARY_INFO[..] {
                                ole_parse_summary_impl(
                                    file, &fat, fat_entries, &header_buf,
                                    ministream_block, ministream_size,
                                    g32(e, port::DIR_START), g32(e, port::DIR_SIZE),
                                    &mut ext, &mut title, &mut file_time,
                                );
                            }
                        }
                        42 => {
                            if sid == 1 && &nm[..8] == b"2\0005\0006\000_\000" {
                                ext = Some("db");
                            }
                        }
                        _ => {}
                    }
                    if sid == 1 && namsiz >= 6 && &nm[..6] == b"D\0g\0n" {
                        ext = Some("dgn");
                    }
                }
            }
            if ext.is_none() && is_db == 2 {
                ext = Some("db");
            }
            block = fat[block] as usize;
            i += 1;
        }
        libc_fclose(file);
        if file_time != 0 && file_time != -1 {
            set_date(name_ptr, file_time, file_time);
        }
        let ext_c = ext.map(|e| ext_c(e).as_ptr() as *const c_char);
        if !title.is_empty() && title[0] != 0 {
            let tlen = title.iter().position(|b| *b == 0).unwrap_or(title.len());
            file_rename(rec, title.as_ptr() as *const c_char, tlen as c_int, 0, ext_c.unwrap_or(std::ptr::null()), 1);
        } else {
            file_rename(rec, std::ptr::null(), 0, 0, ext_c.unwrap_or(std::ptr::null()), 1);
        }
    }
}

/// `header_check_doc` (`src/file_doc.c:2008`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 512 bytes legibles (sizeof OLE_HDR=76,
/// el C exige buffer_size >= sizeof) y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_doc_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    if slice.len() < 76 || !port::is_valid_doc_header(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(file_recovery_new);
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_doc_impl,
        );
        std::ptr::write_unaligned(
            base.add(REC_FILE_RENAME) as *mut FileRenameFn,
            file_rename_doc_impl,
        );
        let ext = ole_get_file_extension_impl(slice, &slice[..512.min(slice.len())]);
        let ext_str: &str = match ext {
            Some(e) => e,
            None => port::ole_dirty_extension(slice),
        };
        let mut final_ext = ext_str.to_string();
        if final_ext == "sda" {
            if slice.windows(11).any(|w| w == b"StarImpress") {
                final_ext = "sdd".to_string();
            }
        } else if final_ext == "wps" {
            if slice.windows(19).any(|w| w == b"Microsoft Publisher") {
                final_ext = "pub".to_string();
            }
        }
        let ext_bytes: &'static [u8] = match final_ext.as_str() {
            "albm" => b"albm\0",
            "amb" => b"amb\0",
            "apr" => b"apr\0",
            "camrec" => b"camrec\0",
            "db" => b"db\0",
            "dgn" => b"dgn\0",
            "doc" => b"doc\0",
            "emb" => b"emb\0",
            "et" => b"et\0",
            "fla" => b"fla\0",
            "ipt" => b"ipt\0",
            "jnb" => b"jnb\0",
            "max" => b"max\0",
            "mdb" => b"mdb\0",
            "mws" => b"mws\0",
            "msg" => b"msg\0",
            "p65" => b"p65\0",
            "prt" => b"prt\0",
            "ppt" => b"ppt\0",
            "psmodel" => b"psmodel\0",
            "pub" => b"pub\0",
            "qbb" => b"qbb\0",
            "qdf-backup" => b"qdf-backup\0",
            "qpw" => b"qpw\0",
            "rvt" => b"rvt\0",
            "sda" => b"sda\0",
            "sdc" => b"sdc\0",
            "sdd" => b"sdd\0",
            "sdw" => b"sdw\0",
            "sldprt" => b"sldprt\0",
            "snt" => b"snt\0",
            "tcw" => b"tcw\0",
            "vsd" => b"vsd\0",
            "wps" => b"wps\0",
            "xlr" => b"xlr\0",
            "xls" => b"xls\0",
            "wdb" => b"wdb\0",
            _ => b"doc\0",
        };
        std::ptr::write_unaligned(
            base.add(REC_EXTENSION) as *mut *const c_char,
            ext_bytes.as_ptr() as *const c_char,
        );
    }
    1
}

/// `register_header_check_doc` (`src/file_doc.c:2044`): 1 firma.
pub unsafe extern "C" fn register_header_check_doc_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::OLE_HEADER.as_ptr().cast::<c_void>(),
            8,
            header_check_doc_impl,
            file_stat,
        );
    }
}

// SAFETY: ver nota de Sync. `FileHint` es const en C.
#[cfg(not(feature = "shadow"))]
#[unsafe(no_mangle)]
pub static file_hint_doc: FileHint = FileHint {
    extension: c"doc".as_ptr(),
    description: c"Microsoft Office Document (doc/xls/ppt/vsd/...), 3ds Max, MetaStock, Wilcom ES".as_ptr(),
    max_filesize: port::HINT_DOC.max_filesize,
    recover: port::HINT_DOC.recover,
    enable_by_default: port::HINT_DOC.enable_by_default,
    register_header_check: Some(register_header_check_doc_impl),
};

#[cfg(feature = "shadow")]
#[unsafe(no_mangle)]
pub static rust_anything_file_hint_doc_obj: FileHint = FileHint {
    extension: c"doc".as_ptr(),
    description: c"Microsoft Office Document (doc/xls/ppt/vsd/...), 3ds Max, MetaStock, Wilcom ES".as_ptr(),
    max_filesize: port::HINT_DOC.max_filesize,
    recover: port::HINT_DOC.recover,
    enable_by_default: port::HINT_DOC.enable_by_default,
    register_header_check: Some(register_header_check_doc_impl),
};

/// Getter harness de `header_check_doc`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_doc() -> HeaderCheckFn {
    header_check_doc_impl
}

/// Getter harness de `file_check_doc`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_doc() -> FileCheckFn {
    file_check_doc_impl
}

/// Getter harness de `file_rename_doc`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_rename_doc() -> FileRenameFn {
    file_rename_doc_impl
}

/// Getter harness del registro.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_register_header_check_doc(f: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe { register_header_check_doc_impl(f) };
}
