//! C ABI de `src/file_exe.c`, escrita a mano (mismo patron que
//! `batch80-rs`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.
//!
//! Incluye `header_check_exe` (+ msdos), `file_rename_pe_exe`
//! con el recorrido de recursos RT_VERSION y el parseo
//! completo de VS_VERSIONINFO/StringFileInfo/StringTable.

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
    fn file_rename_unicode(
        rec: *mut FileRecovery,
        buffer: *const c_void,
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
    #[link_name = "fseek"]
    fn libc_fseek(stream: *mut c_void, offset: std::ffi::c_long, whence: c_int) -> c_int;
    #[link_name = "fread"]
    fn libc_fread(ptr: *mut c_void, size: usize, nmemb: usize, stream: *mut c_void) -> usize;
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
const REC_EXTENSION: usize = 2120;
const REC_MINFS: usize = 2128;
const REC_CALC: usize = 2160;
const REC_DATA_CHECK: usize = 2168;
const REC_FILE_CHECK: usize = 2176;
const REC_FILE_RENAME: usize = 2184;

// SAFETY: `FileHint` solo se usa en el estatico `file_hint_exe`
// (const en C, nunca escrito tras la inicializacion estatica).
unsafe impl Sync for FileHint {}

type FileRenameFn = unsafe extern "C" fn(*mut FileRecovery);

fn le16_at(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2).map(|s| u16::from_le_bytes([s[0], s[1]]))
}
fn le32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

/// `parse_String` (`src/file_exe.c:108`): devuelve len o -1.
/// Puede invocar `file_rename_unicode` si la clave coincide.
/// # Safety (C ABI): `rec` valido, buffer legible con `end` bytes.
unsafe fn parse_string_impl(
    rec: *mut FileRecovery,
    buffer: &[u8],
    end: usize,
    needle: &[u8],
    force_ext: c_int,
) -> i32 {
    // SAFETY: contrato C.
    unsafe {
        if end < 6 {
            return -1;
        }
        let len = le16_at(buffer, 0).unwrap_or(0) as usize;
        let val_len = le16_at(buffer, 2).unwrap_or(0) as usize;
        let ty = le16_at(buffer, 4).unwrap_or(0);
        if len > end || 6 + 2 * val_len > len {
            return -1;
        }
        if 6 + needle.len() < end
            && ty == 1
            && buffer.get(6..6 + needle.len()) == Some(needle)
        {
            if 6 + needle.len() + 2 * val_len > len {
                return -1;
            }
            file_rename_unicode(
                rec,
                buffer.as_ptr().cast::<c_void>(),
                end as c_int,
                (6 + needle.len()) as c_int,
                std::ptr::null(),
                force_ext,
            );
        }
        len as i32
    }
}

/// `parse_StringArray` (`src/file_exe.c:153`). # Safety como parse_string.
unsafe fn parse_string_array_impl(
    rec: *mut FileRecovery,
    buffer: &[u8],
    end: usize,
    needle: &[u8],
    force_ext: c_int,
) -> i32 {
    let mut pos = 0usize;
    while pos < end {
        // SAFETY: contrato C.
        let res = unsafe { parse_string_impl(rec, &buffer[pos..], end - pos, needle, force_ext) };
        if res <= 0 {
            return -1;
        }
        pos += res as usize;
        if pos & 0x03 != 0 {
            pos += 2;
        }
    }
    0
}

/// `parse_StringTable` (`src/file_exe.c:186`). # Safety como parse_string.
unsafe fn parse_string_table_impl(
    rec: *mut FileRecovery,
    buffer: &[u8],
    end: usize,
    needle: &[u8],
    force_ext: c_int,
) -> i32 {
    if end < 6 {
        return -1;
    }
    let len = le16_at(buffer, 0).unwrap_or(0) as usize;
    if len > end {
        return -1;
    }
    let pos = 6 + 2 * 8 + 2;
    if pos > len {
        return -1;
    }
    // SAFETY: contrato C.
    unsafe { parse_string_array_impl(rec, &buffer[pos..], len - pos, needle, force_ext) }
}

/// `parse_StringFileInfo` (`src/file_exe.c:224`). # Safety como parse_string.
unsafe fn parse_string_file_info_impl(
    rec: *mut FileRecovery,
    buffer: &[u8],
    end: usize,
    needle: &[u8],
    force_ext: c_int,
) -> i32 {
    if end < 6 {
        return -1;
    }
    let len = le16_at(buffer, 0).unwrap_or(0) as usize;
    let val_len = le16_at(buffer, 2).unwrap_or(0);
    if len > end {
        return -1;
    }
    if 6 + port::STRING_FILE_INFO.len() > end {
        return 0;
    }
    if buffer.get(6..6 + port::STRING_FILE_INFO.len()) != Some(&port::STRING_FILE_INFO[..]) {
        return 0;
    }
    if val_len != 0 {
        return -1;
    }
    let pos = 6 + port::STRING_FILE_INFO.len();
    if pos > len {
        return -1;
    }
    // SAFETY: contrato C.
    unsafe { parse_string_table_impl(rec, &buffer[pos..], len - pos, needle, force_ext) }
}

/// `parse_VS_VERSIONINFO` (`src/file_exe.c:268`). # Safety como parse_string.
unsafe fn parse_vs_version_info_impl(
    rec: *mut FileRecovery,
    buffer: &[u8],
    end: usize,
    needle: &[u8],
    force_ext: c_int,
) -> i32 {
    if end < 6 {
        return -1;
    }
    let len = le16_at(buffer, 0).unwrap_or(0) as usize;
    let val_len = le16_at(buffer, 2).unwrap_or(0) as usize;
    if len == 0 && val_len == 0 {
        return -1;
    }
    if val_len > len || len > end {
        return -1;
    }
    let mut pos = 6usize;
    if pos + port::VS_VERSION_INFO.len() >= len {
        return -1;
    }
    if buffer.get(pos..pos + port::VS_VERSION_INFO.len()) != Some(&port::VS_VERSION_INFO[..]) {
        return -1;
    }
    pos += port::VS_VERSION_INFO.len();
    if pos & 3 != 0 {
        pos += 2;
    }
    pos += val_len;
    if pos & 3 != 0 {
        pos += 2;
    }
    if pos > len {
        return -1;
    }
    // SAFETY: contrato C.
    unsafe {
        if parse_string_file_info_impl(rec, &buffer[pos..], len - pos, needle, force_ext) < 0 {
            return -1;
        }
    }
    0
}

/// `PEVersion` (`src/file_exe.c:327`).
/// # Safety (C ABI): `file` FILE* posicionable, `rec` valido.
unsafe fn pe_version_impl(
    file: *mut c_void,
    offset: u32,
    length: u32,
    rec: *mut FileRecovery,
) {
    // SAFETY: contrato C.
    unsafe {
        if length == 0 || length > 1024 * 1024 {
            return;
        }
        if libc_fseek(file, offset as std::ffi::c_long, 0) < 0 {
            return;
        }
        let mut buffer = vec![0u8; length as usize];
        if libc_fread(buffer.as_mut_ptr().cast::<c_void>(), length as usize, 1, file) != 1 {
            return;
        }
        if parse_vs_version_info_impl(rec, &buffer, buffer.len(), &port::ORIGINAL_FILENAME, 0) == 0 {
            return;
        }
        let _ = parse_vs_version_info_impl(rec, &buffer, buffer.len(), &port::INTERNAL_NAME, 1);
    }
}

/// `pe_resource_language_aux` (`src/file_exe.c:360`).
/// # Safety (C ABI): file/sections validos.
unsafe fn pe_resource_language_aux_impl(
    file: *mut c_void,
    base: u32,
    sections: &[u8],
    nbr_sections: usize,
    rec: *mut FileRecovery,
    rsrc_pos: u32,
) -> i32 {
    // SAFETY: contrato C.
    unsafe {
        if libc_fseek(file, (base + (rsrc_pos & 0x7fff_ffff)) as std::ffi::c_long, 0) < 0 {
            return -1;
        }
        let mut buffer = [0u8; 8];
        if libc_fread(buffer.as_mut_ptr().cast::<c_void>(), 1, 8, file) != 8 {
            return -1;
        }
        let off = le32_at(&buffer, 0).unwrap_or(0);
        let len = le32_at(&buffer, 4).unwrap_or(0);
        for j in 0..nbr_sections {
            let sec = &sections[j * port::SEC_SIZE..(j + 1) * port::SEC_SIZE];
            let virt_addr_start = le32_at(sec, port::SEC_VADDR).unwrap_or(0);
            let virt_addr_end = u64::from(virt_addr_start)
                + u64::from(le32_at(sec, port::SEC_RAWSIZE).unwrap_or(0));
            if virt_addr_end <= 0xffff_ffff
                && u64::from(virt_addr_start) <= u64::from(off)
                && u64::from(off) < virt_addr_end
                && u64::from(off) - u64::from(virt_addr_start) + u64::from(base) <= 0xffff_ffff
            {
                pe_version_impl(file, off - virt_addr_start + base, len, rec);
                return 0;
            }
        }
        1
    }
}

/// Lee cabecera de directorio de recurso (16B) y devuelve entradas.
/// # Safety (C ABI): file posicionable.
unsafe fn read_rsrc_dir_impl(
    file: *mut c_void,
    dir_start: u32,
    base_seek: Option<u32>,
) -> Option<Vec<[u8; 8]>> {
    // SAFETY: contrato C.
    unsafe {
        let seek_pos = base_seek.unwrap_or(dir_start);
        if libc_fseek(file, seek_pos as std::ffi::c_long, 0) < 0 {
            return None;
        }
        let mut buffer = [0u8; 16];
        if libc_fread(buffer.as_mut_ptr().cast::<c_void>(), 1, 16, file) != 16 {
            return None;
        }
        let name_entries = u32::from(buffer[12]) | (u32::from(buffer[13]) << 8);
        let id_entries = u32::from(buffer[14]) | (u32::from(buffer[15]) << 8);
        let count = name_entries + id_entries;
        if count == 0 || count > 1024 {
            return None;
        }
        let ptr = malloc(count as usize * port::RSRC_ENTRY_SIZE);
        if ptr.is_null() {
            return None;
        }
        let ok = libc_fread(ptr, port::RSRC_ENTRY_SIZE, count as usize, file) == count as usize;
        let mut out: Vec<[u8; 8]> = Vec::new();
        if ok {
            let raw = std::slice::from_raw_parts(ptr as *const u8, count as usize * 8);
            for i in 0..count as usize {
                out.push(raw[i * 8..i * 8 + 8].try_into().unwrap());
            }
        }
        free(ptr);
        if ok { Some(out) } else { None }
    }
}

/// `pe_resource_language` (`src/file_exe.c:412`).
/// # Safety (C ABI): como pe_resource_language_aux.
unsafe fn pe_resource_language_impl(
    file: *mut c_void,
    base: u32,
    dir_start: u32,
    sections: &[u8],
    nbr_sections: usize,
    rec: *mut FileRecovery,
) {
    // SAFETY: contrato C.
    unsafe {
        let Some(entries) = read_rsrc_dir_impl(file, dir_start, Some(base + dir_start)) else {
            return;
        };
        for e in &entries {
            let pos = le32_at(e, 4).unwrap_or(0);
            let res = pe_resource_language_aux_impl(file, base, sections, nbr_sections, rec, pos);
            if res <= 0 {
                return;
            }
        }
    }
}

/// `pe_resource_id` (`src/file_exe.c:480`). # Safety como arriba.
unsafe fn pe_resource_id_impl(
    file: *mut c_void,
    base: u32,
    dir_start: u32,
    sections: &[u8],
    nbr_sections: usize,
    rec: *mut FileRecovery,
) {
    // SAFETY: contrato C.
    unsafe {
        let Some(entries) = read_rsrc_dir_impl(file, dir_start, Some(base + dir_start)) else {
            return;
        };
        for e in &entries {
            let pos = le32_at(e, 4).unwrap_or(0);
            if pos & 0x8000_0000 != 0 {
                pe_resource_language_impl(file, base, pos & 0x7fff_ffff, sections, nbr_sections, rec);
            }
        }
    }
}

/// `pe_resource_type` (`src/file_exe.c:549`). # Safety como arriba.
unsafe fn pe_resource_type_impl(
    file: *mut c_void,
    base: u32,
    dir_size: u32,
    sections: &[u8],
    nbr_sections: usize,
    rec: *mut FileRecovery,
) {
    let _ = dir_size;
    if base > 0x7fff_ffff {
        return;
    }
    // SAFETY: contrato C.
    unsafe {
        let Some(entries) = read_rsrc_dir_impl(file, base, None) else {
            return;
        };
        for e in &entries {
            let rtype = le32_at(e, 0).unwrap_or(0);
            let pos = le32_at(e, 4).unwrap_or(0);
            if rtype == 16 && pos & 0x8000_0000 != 0 {
                pe_resource_id_impl(file, base, pos & 0x7fff_ffff, sections, nbr_sections, rec);
            }
        }
    }
}

/// `file_rename_pe_exe` (`src/file_exe.c:629`).
///
/// # Safety (C ABI)
/// `rec` valido con `filename` NUL-terminated, como en C.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_rename_pe_exe_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let name_ptr = (rec as *const u8).add(REC_FILENAME) as *const c_char;
        let file = libc_fopen(name_ptr, b"rb\0".as_ptr() as *const c_char);
        if file.is_null() {
            return;
        }
        let mut buffer = [0u8; 4096];
        let buffer_size = libc_fread(buffer.as_mut_ptr().cast::<c_void>(), 1, 4096, file) as i32;
        if buffer_size < port::DOS_SIZE as i32 {
            libc_fclose(file);
            return;
        }
        let buf = &buffer[..buffer_size as usize];
        if &buf[..2] != b"MZ" {
            libc_fclose(file);
            return;
        }
        let e_lfanew = le32_at(buf, port::DOS_LFANEW).unwrap_or(0) as usize;
        if e_lfanew == 0 || e_lfanew + port::PE_SIZE > buf.len() {
            libc_fclose(file);
            return;
        }
        let pe = &buf[e_lfanew..];
        if le32_at(pe, port::PE_MAGIC).unwrap_or(0) != port::IMAGE_NT_SIGNATURE {
            libc_fclose(file);
            return;
        }
        let opt_size = le16_at(pe, port::PE_OPTHDR).unwrap_or(0) as usize;
        let nsec_raw = le16_at(pe, port::PE_NSEC).unwrap_or(0) as usize;
        let nbr_sections = nsec_raw.min(96);
        if nbr_sections == 0 {
            libc_fclose(file);
            return;
        }
        let offset_sections = e_lfanew + port::PE_SIZE + opt_size;
        let mut sections_buf = vec![0u8; nbr_sections * port::SEC_SIZE];
        if libc_fseek(file, offset_sections as std::ffi::c_long, 0) < 0
            || libc_fread(
                sections_buf.as_mut_ptr().cast::<c_void>(),
                port::SEC_SIZE,
                nbr_sections,
                file,
            ) != nbr_sections
        {
            libc_fclose(file);
            return;
        }
        for i in 0..nbr_sections {
            let sec = &sections_buf[i * port::SEC_SIZE..(i + 1) * port::SEC_SIZE];
            if le32_at(sec, port::SEC_RAWSIZE).unwrap_or(0) > 0
                && &sec[port::SEC_NAME..port::SEC_NAME + 6] == b".rsrc\0"
            {
                pe_resource_type_impl(
                    file,
                    le32_at(sec, port::SEC_RAWPTR).unwrap_or(0),
                    le32_at(sec, port::SEC_RAWSIZE).unwrap_or(0),
                    &sections_buf,
                    nbr_sections,
                    rec,
                );
                libc_fclose(file);
                return;
            }
        }
        libc_fclose(file);
    }
}

/// `header_check_msdos_exe` (`src/file_exe.c:757`).
/// # Safety (C ABI): buffer>=2, rec nuevo valido.
pub unsafe extern "C" fn header_check_msdos_exe_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    if let Some(coff) = port::exe_coff_offset(slice) {
        // SAFETY: contrato C.
        unsafe {
            reset_file_recovery(file_recovery_new);
            let base = file_recovery_new as *mut u8;
            std::ptr::write_unaligned(
                base.add(REC_EXTENSION) as *mut *const c_char,
                c"exe".as_ptr(),
            );
            std::ptr::write_unaligned(base.add(REC_MINFS) as *mut u64, coff + 2);
        }
        return 1;
    }
    0
}

/// `header_check_exe` (`src/file_exe.c:826`).
///
/// # Safety (C ABI)
/// `buffer` legible con `buffer_size` bytes y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_exe_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    safe_header_only: c_uint,
    file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza (salvo reset en PE).
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    if slice.get(..2) != Some(&b"MZ"[..]) {
        return header_check_msdos_exe_impl(buffer, buffer_size, safe_header_only, file_recovery, file_recovery_new);
    }
    let e_lfanew = le32_at(slice, port::DOS_LFANEW).unwrap_or(0);
    if e_lfanew == 0 || (e_lfanew as usize) + port::PE_SIZE > slice.len() {
        return header_check_msdos_exe_impl(buffer, buffer_size, safe_header_only, file_recovery, file_recovery_new);
    }
    let pe_off = e_lfanew as usize;
    let magic = le32_at(slice, pe_off).unwrap_or(0);
    if (magic & 0xffff) == port::IMAGE_WIN16_SIGNATURE {
        // SAFETY: contrato C.
        unsafe {
            reset_file_recovery(file_recovery_new);
            let base = file_recovery_new as *mut u8;
            std::ptr::write_unaligned(
                base.add(REC_EXTENSION) as *mut *const c_char,
                c"exe".as_ptr(),
            );
            std::ptr::write_unaligned(
                base.add(REC_MINFS) as *mut u64,
                u64::from(e_lfanew) + port::PE_SIZE as u64,
            );
        }
        return 1;
    }
    if (magic & 0xffff) != port::IMAGE_NT_SIGNATURE {
        return header_check_msdos_exe_impl(buffer, buffer_size, safe_header_only, file_recovery, file_recovery_new);
    }
    let chars = le16_at(slice, pe_off + port::PE_CHAR).unwrap_or(0);
    let is_dll = chars & 0x2000 != 0;
    let is_exe = chars & 0x02 != 0;
    if !is_dll && !is_exe {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(file_recovery_new);
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(
            base.add(REC_EXTENSION) as *mut *const c_char,
            if is_dll { c"dll".as_ptr() } else { c"exe".as_ptr() },
        );
        let (time, calc) = port::exe_pe_size(slice).unwrap_or((0, 0));
        std::ptr::write_unaligned(base.add(REC_TIME) as *mut u32, time);
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
        std::ptr::write_unaligned(
            base.add(REC_DATA_CHECK) as *mut DataCheckFn,
            data_check_size,
        );
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_size,
        );
        std::ptr::write_unaligned(
            base.add(REC_FILE_RENAME) as *mut FileRenameFn,
            file_rename_pe_exe_impl,
        );
    }
    1
}

/// `register_header_check_exe` (`src/file_exe.c:962`): 1 firma.
pub unsafe extern "C" fn register_header_check_exe_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            b"MZ".as_ptr().cast::<c_void>(),
            2,
            header_check_exe_impl,
            file_stat,
        );
    }
}

// SAFETY: ver nota de Sync. `FileHint` es const en C.
#[cfg(not(feature = "shadow"))]
#[unsafe(no_mangle)]
pub static file_hint_exe: FileHint = FileHint {
    extension: c"exe".as_ptr(),
    description: c"MS Windows executable".as_ptr(),
    max_filesize: port::HINT_EXE.max_filesize,
    recover: port::HINT_EXE.recover,
    enable_by_default: port::HINT_EXE.enable_by_default,
    register_header_check: Some(register_header_check_exe_impl),
};

#[cfg(feature = "shadow")]
#[unsafe(no_mangle)]
pub static rust_anything_file_hint_exe_obj: FileHint = FileHint {
    extension: c"exe".as_ptr(),
    description: c"MS Windows executable".as_ptr(),
    max_filesize: port::HINT_EXE.max_filesize,
    recover: port::HINT_EXE.recover,
    enable_by_default: port::HINT_EXE.enable_by_default,
    register_header_check: Some(register_header_check_exe_impl),
};

/// Getter harness de `header_check_exe`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_exe() -> HeaderCheckFn {
    header_check_exe_impl
}

/// Getter harness de `header_check_msdos_exe`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_msdos_exe() -> HeaderCheckFn {
    header_check_msdos_exe_impl
}

/// Getter harness de `file_rename_pe_exe`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_rename_pe_exe() -> FileRenameFn {
    file_rename_pe_exe_impl
}

/// Getter harness del registro.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_register_header_check_exe(f: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe { register_header_check_exe_impl(f) };
}
