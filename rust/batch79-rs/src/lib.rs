//! C ABI de `src/file_tiff_le.c`, escrita a mano (mismo patron
//! que `batch78-rs`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.
//!
//! Incluye `header_check_tiff_le` (extension dinamica + guardas
//! RAF/JPG contra hints externas reales), `file_check_tiff_le`
//! (+ aux recursivo sobre el handle con FILE* libc),
//! `parse_strip_le` y los helpers exportados
//! `find_tag_from_tiff_header_le` / `tiff_type2size` no
//! re-exportados aqui (batch73 ya los verifica); este crate
//! enlaza ademas `get_date_from_tiff_header` externa de batch73
//! via el arbol C en el harness cuando procede.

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
    fn reset_file_recovery(file_recovery: *mut FileRecovery);
    fn header_ignored(rec: *const FileRecovery);
    fn header_ignored_adv(old: *const FileRecovery, new: *const FileRecovery) -> c_int;
    fn get_date_from_tiff_header(buffer: *const u8, buffer_size: c_uint) -> i64;
    #[link_name = "file_hint_raf"]
    static EXTERN_HINT_RAF: u8;
    #[link_name = "file_hint_jpg"]
    static EXTERN_HINT_JPG: u8;
    #[link_name = "file_hint_tiff"]
    static EXTERN_HINT_TIFF: u8;
    #[link_name = "fseek"]
    fn libc_fseek(stream: *mut c_void, offset: std::ffi::c_long, whence: c_int) -> c_int;
    #[link_name = "fread"]
    fn libc_fread(ptr: *mut c_void, size: usize, nmemb: usize, stream: *mut c_void) -> usize;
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
const REC_TIME: usize = 2104;
const REC_FILE_SIZE: usize = 2112;
const REC_EXTENSION: usize = 2120;
const REC_FILE_CHECK: usize = 2176;
const REC_FILE_STAT: usize = 2088;
const FSTAT_HINT: usize = 8;

// SAFETY: `FileHint` solo se usa en estaticos const en C.
unsafe impl Sync for FileHint {}

fn le16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2).map(|s| u16::from_le_bytes([s[0], s[1]]))
}
fn le32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

fn ext_c(ext: &str) -> &'static [u8] {
    match ext {
        "cr2" => b"cr2\0",
        "dng" => b"dng\0",
        "sr2" => b"sr2\0",
        "arw" => b"arw\0",
        "nef" => b"nef\0",
        _ => b"tif\0",
    }
}

fn hint_addr_of(sym: *const u8) -> *const u8 {
    sym
}

/// `parse_strip_le_aux` (`src/file_tiff_le.c:211`) sobre slices.
fn parse_strip_aux(offsets: &[u32], sizes: &[u32]) -> u64 {
    let mut max_offset: u64 = 0;
    for (o, s) in offsets.iter().zip(sizes.iter()) {
        let tmp = u64::from(*o) + u64::from(*s);
        if max_offset < tmp {
            max_offset = tmp;
        }
    }
    max_offset
}

/// `parse_strip_le` (`src/file_tiff_le.c:239`) sobre el handle.
/// Devuelve TIFF_ERROR en los mismos casos que el C.
/// # Safety (C ABI): handle valido; entradas dentro de un IFD leido.
unsafe fn parse_strip_le_impl(
    handle: *mut c_void,
    off_entry: &[u8],
    size_entry: &[u8],
) -> u64 {
    // SAFETY: contrato C (entradas de 12B leidas del IFD).
    unsafe {
        let off_count = le32_at(off_entry, 4).unwrap_or(0);
        let size_count = le32_at(size_entry, 4).unwrap_or(0);
        if off_count != size_count {
            return port::TIFF_ERROR;
        }
        let nbr = off_count.min(2048) as usize;
        let off_type = le16_at(off_entry, 2).unwrap_or(0);
        let size_type = le16_at(size_entry, 2).unwrap_or(0);
        let off_off = le32_at(off_entry, 8).unwrap_or(0);
        let size_off = le32_at(size_entry, 8).unwrap_or(0);
        if nbr == 0 || off_type != 4 || size_type != 4 {
            return port::TIFF_ERROR;
        }
        let mut offs = vec![0u8; nbr * 4];
        let mut szs = vec![0u8; nbr * 4];
        if libc_fseek(handle, off_off as std::ffi::c_long, 0) < 0
            || libc_fread(offs.as_mut_ptr().cast::<c_void>(), 4, nbr, handle) != nbr
        {
            return port::TIFF_ERROR;
        }
        if libc_fseek(handle, size_off as std::ffi::c_long, 0) < 0
            || libc_fread(szs.as_mut_ptr().cast::<c_void>(), 4, nbr, handle) != nbr
        {
            return port::TIFF_ERROR;
        }
        let ov: Vec<u32> = offs
            .chunks_exact(4)
            .map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect();
        let sv: Vec<u32> = szs
            .chunks_exact(4)
            .map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect();
        parse_strip_aux(&ov, &sv)
    }
}

/// `file_check_tiff_le_aux` (`src/file_tiff_le.c:429`).
/// # Safety (C ABI): rec valido con handle posicionable y extension.
unsafe fn file_check_tiff_le_aux_impl(
    base: *mut u8,
    handle: *mut c_void,
    ext_is_arw: bool,
    tiff_diroff: u32,
    depth: u32,
    count: u32,
) -> u64 {
    if depth > 4 || count > 16 {
        return port::TIFF_ERROR;
    }
    // SAFETY: contrato C.
    unsafe {
        if (tiff_diroff as usize) < port::TIFF_HEADER_SIZE {
            return port::TIFF_ERROR;
        }
        if libc_fseek(handle, tiff_diroff as std::ffi::c_long, 0) < 0 {
            return port::TIFF_ERROR;
        }
        let mut buffer = [0u8; 8192];
        let data_read = libc_fread(buffer.as_mut_ptr().cast::<c_void>(), 1, 8192, handle) as i64;
        if data_read < 2 {
            return port::TIFF_ERROR;
        }
        let dr = data_read as usize;
        let n = u32::from(buffer[0]) | (u32::from(buffer[1]) << 8);
        if n == 0 {
            return port::TIFF_ERROR;
        }
        let mut max_offset: u64 = 0;
        let mut alphaoffset: u64 = 0;
        let mut alphabytecount: u64 = 0;
        let mut imageoffset: u64 = 0;
        let mut imagebytecount: u64 = 0;
        let mut jpegifoffset: u64 = 0;
        let mut jpegifbytecount: u64 = 0;
        let mut strip_offsets_v: u64 = 0;
        let mut strip_bytecounts_v: u64 = 0;
        let mut tile_offsets_v: u64 = 0;
        let mut tile_bytecounts_v: u64 = 0;
        let mut entry_strip_offsets: Option<[u8; 12]> = None;
        let mut entry_strip_bytecounts: Option<[u8; 12]> = None;
        let mut entry_tile_offsets: Option<[u8; 12]> = None;
        let mut entry_tile_bytecounts: Option<[u8; 12]> = None;
        let limit = ((dr - 2) / 12).min(n as usize);
        for i in 0..limit {
            let e = 2 + i * 12;
            let entry = &buffer[e..e + 12];
            let tdir_tag = le16_at(entry, 0).unwrap_or(0);
            let tdir_type = le16_at(entry, 2).unwrap_or(0);
            let tdir_count = le32_at(entry, 4).unwrap_or(0);
            let tdir_offset = le32_at(entry, 8).unwrap_or(0);
            let val = u64::from(tdir_count) * u64::from(port::tiff_type2size(u32::from(tdir_type)));
            if val > 4 {
                let new_offset = u64::from(tdir_offset) + val;
                if new_offset == 0 {
                    return port::TIFF_ERROR;
                }
                if max_offset < new_offset {
                    max_offset = new_offset;
                }
            }
            if tdir_count == 1 && val <= 4 {
                let tmp = port::tiff_le_read(&entry[8..12], tdir_type);
                match tdir_tag {
                    port::TAG_ALPHABYTECOUNT => alphabytecount = u64::from(tmp),
                    port::TAG_ALPHAOFFSET => alphaoffset = u64::from(tmp),
                    port::TAG_IMAGEBYTECOUNT => imagebytecount = u64::from(tmp),
                    port::TAG_IMAGEOFFSET => imageoffset = u64::from(tmp),
                    port::TAG_JPEGIFBYTECOUNT => jpegifbytecount = u64::from(tmp),
                    port::TAG_JPEGIFOFFSET => jpegifoffset = u64::from(tmp),
                    port::TAG_STRIPBYTECOUNTS => strip_bytecounts_v = u64::from(tmp),
                    port::TAG_STRIPOFFSETS => strip_offsets_v = u64::from(tmp),
                    port::TAG_TILEBYTECOUNTS => tile_bytecounts_v = u64::from(tmp),
                    port::TAG_TILEOFFSETS => tile_offsets_v = u64::from(tmp),
                    port::TAG_EXIFIFD | 33424 => {
                        let new_offset = file_check_tiff_le_aux_impl(
                            base, handle, ext_is_arw, tmp, depth + 1, 0,
                        );
                        if new_offset == port::TIFF_ERROR {
                            return port::TIFF_ERROR;
                        }
                        if max_offset < new_offset {
                            max_offset = new_offset;
                        }
                    }
                    port::TAG_SUBIFD => {
                        if ext_is_arw {
                            if max_offset < u64::from(tmp) {
                                max_offset = u64::from(tmp);
                            }
                        } else {
                            let new_offset = file_check_tiff_le_aux_impl(
                                base, handle, ext_is_arw, tmp, depth + 1, 0,
                            );
                            if new_offset == port::TIFF_ERROR {
                                return port::TIFF_ERROR;
                            }
                            if max_offset < new_offset {
                                max_offset = new_offset;
                            }
                        }
                    }
                    _ => {}
                }
            } else if tdir_count > 1 {
                match tdir_tag {
                    port::TAG_EXIFIFD | 33424 | port::TAG_SUBIFD => {
                        if tdir_type == 4 {
                            let nbr = tdir_count.min(32) as usize;
                            let mut subbuf = vec![0u8; nbr * 4];
                            if libc_fseek(handle, tdir_offset as std::ffi::c_long, 0) < 0
                                || libc_fread(subbuf.as_mut_ptr().cast::<c_void>(), 4, nbr, handle) != nbr
                            {
                                return port::TIFF_ERROR;
                            }
                            for j in 0..nbr {
                                let sub = le32_at(&subbuf, j * 4).unwrap_or(0);
                                let new_offset = file_check_tiff_le_aux_impl(
                                    base, handle, ext_is_arw, sub, depth + 1, 0,
                                );
                                if new_offset == port::TIFF_ERROR {
                                    return port::TIFF_ERROR;
                                }
                                if max_offset < new_offset {
                                    max_offset = new_offset;
                                }
                            }
                        }
                    }
                    port::TAG_STRIPOFFSETS => entry_strip_offsets = Some(entry.try_into().unwrap()),
                    port::TAG_STRIPBYTECOUNTS => {
                        entry_strip_bytecounts = Some(entry.try_into().unwrap())
                    }
                    port::TAG_TILEBYTECOUNTS => {
                        entry_tile_bytecounts = Some(entry.try_into().unwrap())
                    }
                    port::TAG_TILEOFFSETS => entry_tile_offsets = Some(entry.try_into().unwrap()),
                    _ => {}
                }
            }
        }
        if alphabytecount > 0 && max_offset < alphaoffset + alphabytecount {
            max_offset = alphaoffset + alphabytecount;
        }
        if imagebytecount > 0 && max_offset < imageoffset + imagebytecount {
            max_offset = imageoffset + imagebytecount;
        }
        if jpegifbytecount > 0 && max_offset < jpegifoffset + jpegifbytecount {
            max_offset = jpegifoffset + jpegifbytecount;
        }
        if strip_bytecounts_v > 0 && strip_offsets_v != 0xFFFF_FFFF && max_offset < strip_offsets_v + strip_bytecounts_v {
            max_offset = strip_offsets_v + strip_bytecounts_v;
        }
        if tile_bytecounts_v > 0 && tile_offsets_v != 0xFFFF_FFFF && max_offset < tile_offsets_v + tile_bytecounts_v {
            max_offset = tile_offsets_v + tile_bytecounts_v;
        }
        if let (Some(eo), Some(ec)) = (entry_strip_offsets, entry_strip_bytecounts) {
            let tmp = parse_strip_le_impl(handle, &eo, &ec);
            if tmp == port::TIFF_ERROR {
                return port::TIFF_ERROR;
            }
            if max_offset < tmp {
                max_offset = tmp;
            }
        }
        if let (Some(eo), Some(ec)) = (entry_tile_offsets, entry_tile_bytecounts) {
            let tmp = parse_strip_le_impl(handle, &eo, &ec);
            if tmp == port::TIFF_ERROR {
                return port::TIFF_ERROR;
            }
            if max_offset < tmp {
                max_offset = tmp;
            }
        }
        if dr < 4 {
            return max_offset;
        }
        let offset_ptr_offset = 2 + 12 * n as usize;
        if offset_ptr_offset > dr - 4 {
            return max_offset;
        }
        let next_diroff = le32_at(&buffer, offset_ptr_offset).unwrap_or(0);
        if next_diroff == 0 {
            return max_offset;
        }
        let new_offset = file_check_tiff_le_aux_impl(
            base, handle, ext_is_arw, next_diroff, depth + 1, count + 1,
        );
        if new_offset != port::TIFF_ERROR && max_offset < new_offset {
            max_offset = new_offset;
        }
        max_offset
    }
}

/// `file_check_tiff_le` (`src/file_tiff_le.c:749`).
///
/// # Safety (C ABI)
/// `rec` valido con `handle` FILE* posicionable y extension valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_check_tiff_le_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        let handle = (base.add(REC_HANDLE) as *const *mut c_void).read_unaligned();
        if handle.is_null() {
            std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, 0);
            return;
        }
        let ext_ptr = (base.add(REC_EXTENSION) as *const *const c_char).read_unaligned();
        let ext_is = |s: &str| {
            !ext_ptr.is_null() && {
                let cs = std::ffi::CString::new(s).unwrap();
                libc_strcmp(ext_ptr, cs.as_ptr()) == 0
            }
        };
        let mut buffer = [0u8; 8];
        if libc_fseek(handle, 0, 0) < 0
            || libc_fread(buffer.as_mut_ptr().cast::<c_void>(), 8, 1, handle) != 1
        {
            std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, 0);
            return;
        }
        let magic = le16_at(&buffer, 0).unwrap_or(0);
        let mut calculated: u64 = 0;
        if magic == port::TIFF_LITTLEENDIAN {
            let diroff = le32_at(&buffer, 4).unwrap_or(0);
            calculated = file_check_tiff_le_aux_impl(base, handle, ext_is("arw"), diroff, 0, 0);
        }
        let file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        if file_size < calculated || calculated == 0 || calculated == port::TIFF_ERROR {
            std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, 0);
            return;
        }
        // Excepciones RAW: fijar el calculado sin recortar al tamanio.
        let raw_ext = ext_is("cr2") || ext_is("dcr") || ext_is("nef") || ext_is("orf")
            || ext_is("pef") || ext_is("wdp")
            || (ext_is("tif") && calculated > 1024 * 1024 * 1024);
        if raw_ext {
            std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, calculated);
        }
        // En el resto el C no toca file_size (queda como estaba).
    }
}

/// `header_check_tiff_le` (`src/file_tiff_le.c:801`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 18 bytes legibles, `file_recovery`
/// valido (su file_stat/file_check se leen) y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_tiff_le_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza (salvo adv/ignored).
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let diroff = le32_at(slice, port::TIFF_DIROFF_OFF).unwrap_or(0);
    if (diroff as usize) < port::TIFF_HEADER_SIZE {
        return 0;
    }
    // SAFETY: contrato C (guardas).
    unsafe {
        if !file_recovery.is_null() {
            let base_old = file_recovery as *const u8;
            let fstat = (base_old.add(REC_FILE_STAT) as *const *const u8).read_unaligned();
            let fc = (base_old.add(REC_FILE_CHECK) as *const usize).read_unaligned();
            if !fstat.is_null() && fc != 0 {
                let hint = (fstat.add(FSTAT_HINT) as *const *const u8).read_unaligned();
                if hint == hint_addr_of(std::ptr::addr_of!(EXTERN_HINT_RAF))
                    && slice.get(..15) == Some(&port::RAF_FP[..])
                {
                    header_ignored(file_recovery_new);
                    return 0;
                }
                if hint == hint_addr_of(std::ptr::addr_of!(EXTERN_HINT_JPG))
                    && header_ignored_adv(file_recovery, file_recovery_new) == 0
                {
                    return 0;
                }
            }
        }
        reset_file_recovery(file_recovery_new);
        let base = file_recovery_new as *mut u8;
        let ext = port::tiff_le_extension(slice);
        std::ptr::write_unaligned(
            base.add(REC_EXTENSION) as *mut *const c_char,
            ext_c(ext).as_ptr() as *const c_char,
        );
        let t = get_date_from_tiff_header(buffer, buffer_size);
        std::ptr::write_unaligned(base.add(REC_TIME) as *mut i64, t);
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_tiff_le_impl,
        );
    }
    let _ = REC_FILENAME;
    1
}

/// Getter harness de `header_check_tiff_le`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_tiff_le() -> HeaderCheckFn {
    header_check_tiff_le_impl
}

/// Getter harness de `file_check_tiff_le`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_tiff_le() -> FileCheckFn {
    file_check_tiff_le_impl
}
