//! C ABI del lote gif/journal/jsonlz4/lit/m2ts, escrita a
//! mano (mismo patron que `batch89-rs`). Todo el `unsafe`
//! vive en este fichero; `port.rs` es safe Rust.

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

/// `DC_CONTINUE`/`DC_STOP`/`DC_ERROR` (`src/filegen.h:45`).
const DC_CONTINUE: c_int = 1;
const DC_STOP: c_int = 2;
const DC_ERROR: c_int = 3;
/// `PHOTOREC_MAX_FILE_SIZE` para topes de data_check gif.
const MAX_FS: u64 = (1u64 << 41) - 1;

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
    fn header_ignored(rec: *const FileRecovery);
    fn file_rename(
        rec: *mut FileRecovery,
        buffer: *const c_char,
        buffer_size: c_int,
        offset: c_int,
        new_ext: *const c_char,
        force_ext: c_int,
    ) -> c_int;
    fn my_fseek(stream: *mut c_void, offset: i64, whence: c_int) -> c_int;
    #[link_name = "fopen"]
    fn libc_fopen(path: *const c_char, mode: *const c_char) -> *mut c_void;
    #[link_name = "fclose"]
    fn libc_fclose(stream: *mut c_void) -> c_int;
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
const REC_HANDLE: usize = 2096;
const REC_TIME: usize = 2104;
const REC_FILE_SIZE: usize = 2112;
const REC_EXTENSION: usize = 2120;
const REC_MINFS: usize = 2128;
const REC_CALC: usize = 2160;
const REC_DATA_CHECK: usize = 2168;
const REC_FILE_CHECK: usize = 2176;
const REC_FILE_RENAME: usize = 2184;
const REC_BLOCKSIZE: usize = 2204;
const REC_FILE_STAT: usize = 2088;
const FSTAT_HINT: usize = 8;

// SAFETY: `FileHint` solo se usa en estaticos const en C.
unsafe impl Sync for FileHint {}

/// Dirección del propio hint m2ts segun la feature (guarda).
#[cfg(feature = "shadow")]
fn m2ts_hint_addr() -> *const u8 {
    std::ptr::addr_of!(rust_anything_file_hint_m2ts_obj) as *const u8
}
#[cfg(not(feature = "shadow"))]
fn m2ts_hint_addr() -> *const u8 {
    std::ptr::addr_of!(file_hint_m2ts) as *const u8
}

/// Escribe extension+calc/minfs+checks tras reset.
/// # Safety (C ABI): `rec` valido (2216 bytes).
unsafe fn set_result(
    rec: *mut FileRecovery,
    ext: *const c_char,
    calc: Option<u64>,
    minfs: Option<u64>,
    data_check: Option<DataCheckFn>,
    file_check: Option<FileCheckFn>,
) {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        std::ptr::write_unaligned(base.add(REC_EXTENSION) as *mut *const c_char, ext);
        if let Some(c) = calc {
            std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, c);
        }
        if let Some(m) = minfs {
            std::ptr::write_unaligned(base.add(REC_MINFS) as *mut u64, m);
        }
        if let Some(dc) = data_check {
            std::ptr::write_unaligned(base.add(REC_DATA_CHECK) as *mut DataCheckFn, dc);
        }
        if let Some(fc) = file_check {
            std::ptr::write_unaligned(base.add(REC_FILE_CHECK) as *mut FileCheckFn, fc);
        }
    }
}

/// `file_check_gif` (`src/file_gif.c`): verifica footer 00 3b.
/// # Safety (C ABI): rec valido con handle posicionable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_check_gif_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        let handle = (base.add(REC_HANDLE) as *const *mut c_void).read_unaligned();
        let calc = (base.add(REC_CALC) as *const u64).read_unaligned();
        let fs_ptr = base.add(REC_FILE_SIZE) as *mut u64;
        if handle.is_null()
            || calc < 2
            || calc >= 0x8000_0000_0000_0000
            || my_fseek(handle, (calc - 2) as i64, 0) < 0
        {
            fs_ptr.write_unaligned(0);
            return;
        }
        let mut buffer = [0u8; 2];
        if libc_fread(buffer.as_mut_ptr().cast::<c_void>(), 2, 1, handle) != 1 || buffer != [0x00, 0x3b] {
            fs_ptr.write_unaligned(0);
            return;
        }
        fs_ptr.write_unaligned(calc);
    }
}

/// `data_check_gif2` (`src/file_gif.c`) transliterado (conmuta a gif).
/// # Safety (C ABI): buffer legible con buffer_size bytes y rec valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn data_check_gif2_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        let calc_ptr = base.add(REC_CALC) as *mut u64;
        let mut calc = calc_ptr.read_unaligned();
        let file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let half = u64::from(buffer_size / 2);
        let slice = std::slice::from_raw_parts(buffer, buffer_size as usize);
        while calc + half >= file_size && calc + 1 < file_size + half {
            let i = (calc + half - file_size) as usize;
            let b = slice.get(i).copied().unwrap_or(0);
            calc += 1 + u64::from(b);
            if calc >= MAX_FS {
                calc_ptr.write_unaligned(calc);
                return DC_STOP;
            }
            if b == 0 {
                calc_ptr.write_unaligned(calc);
                std::ptr::write_unaligned(
                    base.add(REC_DATA_CHECK) as *mut DataCheckFn,
                    data_check_gif_impl,
                );
                return data_check_gif_impl(buffer, buffer_size, rec);
            }
        }
        calc_ptr.write_unaligned(calc);
    }
    DC_CONTINUE
}

/// `data_check_gif` (`src/file_gif.c`). # Safety como gif2.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn data_check_gif_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        let calc_ptr = base.add(REC_CALC) as *mut u64;
        let mut calc = calc_ptr.read_unaligned();
        let file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let half = u64::from(buffer_size / 2);
        let slice = std::slice::from_raw_parts(buffer, buffer_size as usize);
        if calc + half >= file_size && calc + 1 < file_size + half {
            let i = (calc + half - file_size) as usize;
            match slice.get(i).copied().unwrap_or(0) {
                0x21 => {
                    calc += 2;
                    calc_ptr.write_unaligned(calc);
                    if calc >= MAX_FS {
                        return DC_STOP;
                    }
                    std::ptr::write_unaligned(
                        base.add(REC_DATA_CHECK) as *mut DataCheckFn,
                        data_check_gif2_impl,
                    );
                    return data_check_gif2_impl(buffer, buffer_size, rec);
                }
                0x2c => {
                    if i + 20 < slice.len() {
                        let j = port::image_separator_size(slice[i + 9]);
                        calc += j;
                        calc_ptr.write_unaligned(calc);
                        if calc >= MAX_FS {
                            return DC_STOP;
                        }
                        std::ptr::write_unaligned(
                            base.add(REC_DATA_CHECK) as *mut DataCheckFn,
                            data_check_gif2_impl,
                        );
                        return data_check_gif2_impl(buffer, buffer_size, rec);
                    }
                    return DC_CONTINUE;
                }
                0x3b => {
                    calc += 1;
                    calc_ptr.write_unaligned(calc);
                    return DC_STOP;
                }
                _ => return DC_ERROR,
            }
        }
        calc_ptr.write_unaligned(calc);
    }
    DC_CONTINUE
}

/// `file_rename_ts_188` (`src/file_m2ts.c`).
/// # Safety (C ABI): rec valido con filename NUL-terminated.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_rename_ts_188_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let name_ptr = (rec as *const u8).add(REC_FILENAME) as *const c_char;
        let file = libc_fopen(name_ptr, b"rb\0".as_ptr() as *const c_char);
        if file.is_null() {
            return;
        }
        let mut buffer = [0u8; 188];
        if my_fseek(file, 0, 0) < 0 || libc_fread(buffer.as_mut_ptr().cast::<c_void>(), 188, 1, file) != 1 {
            libc_fclose(file);
            return;
        }
        libc_fclose(file);
        let pid = ((u32::from(buffer[1]) << 8) | u32::from(buffer[2])) & 0x1fff;
        let mut pidbuf = [0u8; 32];
        let name = format!("pid_{pid}");
        pidbuf[..name.len()].copy_from_slice(name.as_bytes());
        pidbuf[name.len()] = 0;
        file_rename(rec, pidbuf.as_ptr() as *const c_char, name.len() as c_int, 0, std::ptr::null(), 1);
    }
}

/// `file_rename_ts_192` (`src/file_m2ts.c`). # Safety como 188.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_rename_ts_192_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let name_ptr = (rec as *const u8).add(REC_FILENAME) as *const c_char;
        let file = libc_fopen(name_ptr, b"rb\0".as_ptr() as *const c_char);
        if file.is_null() {
            return;
        }
        let mut buffer = [0u8; 192];
        if my_fseek(file, 0, 0) < 0 || libc_fread(buffer.as_mut_ptr().cast::<c_void>(), 192, 1, file) != 1 {
            libc_fclose(file);
            return;
        }
        libc_fclose(file);
        let pid = ((u32::from(buffer[5]) << 8) | u32::from(buffer[6])) & 0x1fff;
        let mut pidbuf = [0u8; 32];
        let name = format!("pid_{pid}");
        pidbuf[..name.len()].copy_from_slice(name.as_bytes());
        pidbuf[name.len()] = 0;
        file_rename(rec, pidbuf.as_ptr() as *const c_char, name.len() as c_int, 0, std::ptr::null(), 1);
    }
}

/// `data_check_ts_192` (`src/file_m2ts.c`). # Safety como gif.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn data_check_ts_192_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        let calc_ptr = base.add(REC_CALC) as *mut u64;
        let mut calc = calc_ptr.read_unaligned();
        let file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let half = u64::from(buffer_size / 2);
        let slice = std::slice::from_raw_parts(buffer, buffer_size as usize);
        while calc + half >= file_size && calc + 5 < file_size + half {
            let i = (calc + half - file_size) as usize;
            if slice.get(i + 4) != Some(&0x47) {
                calc_ptr.write_unaligned(calc);
                return DC_STOP;
            }
            calc += 192;
        }
        calc_ptr.write_unaligned(calc);
    }
    DC_CONTINUE
}

/// `data_check_ts_188` (`src/file_m2ts.c`). # Safety como gif.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn data_check_ts_188_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        let calc_ptr = base.add(REC_CALC) as *mut u64;
        let mut calc = calc_ptr.read_unaligned();
        let file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let half = u64::from(buffer_size / 2);
        let slice = std::slice::from_raw_parts(buffer, buffer_size as usize);
        while calc + half >= file_size && calc < file_size + half {
            let i = (calc + half - file_size) as usize;
            if slice.get(i) != Some(&0x47) {
                calc_ptr.write_unaligned(calc);
                return DC_STOP;
            }
            calc += 188;
        }
        calc_ptr.write_unaligned(calc);
    }
    DC_CONTINUE
}

/// `header_m2ts` (`src/file_m2ts.c:155`).
/// # Safety (C ABI): buffer>=0xec, rec valido.
unsafe fn header_m2ts_impl(new_rec: *mut FileRecovery, buffer: &[u8]) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        let ext = port::m2ts_extension(buffer);
        let ext_ptr = match ext {
            "m2ts" => c"m2ts".as_ptr(),
            "tod" => c"tod".as_ptr(),
            _ => c"ts".as_ptr(),
        };
        set_result(new_rec, ext_ptr, None, Some(192), None, None);
        let base = new_rec as *mut u8;
        std::ptr::write_unaligned(
            base.add(REC_FILE_RENAME) as *mut FileRenameFn,
            file_rename_ts_192_impl,
        );
        let bs = (base.add(REC_BLOCKSIZE) as *const c_uint).read_unaligned();
        if bs < 5 {
            return 1;
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, 0);
        std::ptr::write_unaligned(
            base.add(REC_DATA_CHECK) as *mut DataCheckFn,
            data_check_ts_192_impl,
        );
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_size_max,
        );
    }
    1
}

/// `header_check_gif` (`src/file_gif.c`). # Safety: buffer>=18, rec valido.
pub unsafe extern "C" fn header_check_gif_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let Some(offset) = port::accept_gif(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        let bs = ((new_rec as *const u8).add(REC_BLOCKSIZE) as *const c_uint).read_unaligned();
        if bs < 2 {
            set_result(new_rec, c"gif".as_ptr(), None, Some(42), None, None);
            return 1;
        }
        set_result(
            new_rec,
            c"gif".as_ptr(),
            Some(offset),
            Some(42),
            Some(data_check_gif_impl),
            Some(file_check_gif_impl),
        );
    }
    1
}

/// `header_check_journal` (`src/file_journal.c`).
/// # Safety (C ABI): buffer>=272, rec valido.
pub unsafe extern "C" fn header_check_journal_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let Some((minfs, calc, time)) = port::accept_journal(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_result(new_rec, c"journal".as_ptr(), Some(calc), Some(minfs), Some(data_check_size), Some(file_check_size));
        let base = new_rec as *mut u8;
        std::ptr::write_unaligned(base.add(REC_TIME) as *mut i64, time);
    }
    1
}

/// `header_check_jsonlz4` (`src/file_jsonlz4.c`). # Safety: buffer>=12.
pub unsafe extern "C" fn header_check_jsonlz4_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let Some(calc) = port::accept_jsonlz4(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_result(new_rec, c"jsonlz4".as_ptr(), Some(calc), None, Some(data_check_size), Some(file_check_size_max));
    }
    1
}

/// `header_check_lit` (`src/file_lit.c`). # Safety: rec valido.
pub unsafe extern "C" fn header_check_lit_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_result(new_rec, c"lit".as_ptr(), None, None, None, None);
    }
    1
}

/// `header_check_m2ts` (`src/file_m2ts.c`). # Safety: buffer>=0xec.
pub unsafe extern "C" fn header_check_m2ts_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    file_recovery: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let mut i = 4usize;
    while i < slice.len() {
        if slice[i] != 0x47 {
            return 0;
        }
        i += 192;
    }
    // SAFETY: contrato C (guarda de recovery viejo m2ts).
    unsafe {
        if !file_recovery.is_null() {
            let base_old = file_recovery as *const u8;
            let fstat = (base_old.add(REC_FILE_STAT) as *const *const u8).read_unaligned();
            let fc = (base_old.add(REC_FILE_CHECK) as *const usize).read_unaligned();
            let dc = (base_old.add(REC_DATA_CHECK) as *const usize).read_unaligned();
            if !fstat.is_null() && fc != 0 {
                let hint = (fstat.add(FSTAT_HINT) as *const *const u8).read_unaligned();
                if hint == m2ts_hint_addr() && dc == data_check_ts_192_impl as *const () as usize {
                    header_ignored(new_rec);
                    return 0;
                }
            }
        }
        header_m2ts_impl(new_rec, slice)
    }
}

/// `header_check_m2t` (`src/file_m2ts.c`). # Safety: buffer>=0x18f.
pub unsafe extern "C" fn header_check_m2t_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    file_recovery: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    // SAFETY: guarda de recovery viejo (data_check 188 + calc==size).
    unsafe {
        if !file_recovery.is_null() {
            let base_old = file_recovery as *const u8;
            let fstat = (base_old.add(REC_FILE_STAT) as *const *const u8).read_unaligned();
            let dc = (base_old.add(REC_DATA_CHECK) as *const usize).read_unaligned();
            let calc = (base_old.add(REC_CALC) as *const u64).read_unaligned();
            let fs = (base_old.add(REC_FILE_SIZE) as *const u64).read_unaligned();
            if !fstat.is_null()
                && dc == data_check_ts_188_impl as *const () as usize
                && calc == fs
            {
                return 0;
            }
        }
    }
    let mut i = 0usize;
    while i < slice.len() {
        if slice[i] != 0x47 {
            return 0;
        }
        i += 188;
    }
    let ext = if slice.get(0x18b..0x18b + 4) == Some(&port::SIG_TSHV[..]) {
        "m2t"
    } else {
        "ts"
    };
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_result(
            new_rec,
            if ext == "m2t" { c"m2t".as_ptr() } else { c"ts".as_ptr() },
            Some(0),
            Some(188),
            Some(data_check_ts_188_impl),
            Some(file_check_size_max),
        );
        let base = new_rec as *mut u8;
        std::ptr::write_unaligned(
            base.add(REC_FILE_RENAME) as *mut FileRenameFn,
            file_rename_ts_188_impl,
        );
    }
    1
}

/// Registros (orden de cada register_* C).
pub unsafe extern "C" fn register_header_check_gif_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0, port::SIG_GIF87.as_ptr().cast::<c_void>(), 6, header_check_gif_impl, file_stat);
        register_header_check(0, port::SIG_GIF89.as_ptr().cast::<c_void>(), 6, header_check_gif_impl, file_stat);
    }
}
/// Registro journal.
pub unsafe extern "C" fn register_header_check_journal_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0, port::SIG_JOURNAL.as_ptr().cast::<c_void>(), 8, header_check_journal_impl, file_stat);
    }
}
/// Registro jsonlz4.
pub unsafe extern "C" fn register_header_check_jsonlz4_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0, b"mozLz40\0".as_ptr().cast::<c_void>(), 8, header_check_jsonlz4_impl, file_stat);
    }
}
/// Registro lit.
pub unsafe extern "C" fn register_header_check_lit_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0, port::SIG_LIT.as_ptr().cast::<c_void>(), 12, header_check_lit_impl, file_stat);
    }
}
/// Registro m2ts (4 firmas).
pub unsafe extern "C" fn register_header_check_m2ts_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0xd7, port::SIG_HDMV.as_ptr().cast::<c_void>(), 4, header_check_m2ts_impl, file_stat);
        register_header_check(0xd7, port::SIG_HDPR.as_ptr().cast::<c_void>(), 4, header_check_m2ts_impl, file_stat);
        register_header_check(0xd7, port::SIG_SDVS.as_ptr().cast::<c_void>(), 4, header_check_m2ts_impl, file_stat);
        register_header_check(0x18b, port::SIG_TSHV.as_ptr().cast::<c_void>(), 4, header_check_m2t_impl, file_stat);
    }
}
/// Registro ts (2 firmas).
pub unsafe extern "C" fn register_header_check_ts_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0, b"G".as_ptr().cast::<c_void>(), 1, header_check_m2t_impl, file_stat);
        register_header_check(4, b"G".as_ptr().cast::<c_void>(), 1, header_check_m2ts_impl, file_stat);
    }
}

/// Genera estatico + getters harness para un formato.
macro_rules! define_hint {
    ($impl_check:ident, $impl_reg:ident,
     $hint_name:ident, $shadow_name:ident,
     $getter_check:ident, $getter_reg:ident,
     $ext_c:expr, $desc_c:expr, $hint:expr) => {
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
        /// Getter harness.
        #[unsafe(no_mangle)]
        pub extern "C" fn $getter_check() -> HeaderCheckFn { $impl_check }
        /// Getter harness del registro.
        #[unsafe(no_mangle)]
        pub extern "C" fn $getter_reg(f: *mut FileStat) {
            // SAFETY: contrato C.
            unsafe { $impl_reg(f) };
        }
    };
}

define_hint!(header_check_gif_impl, register_header_check_gif_impl,
    file_hint_gif, rust_anything_file_hint_gif_obj,
    rust_anything_header_check_gif, rust_anything_register_header_check_gif,
    c"gif", c"Graphic Interchange Format", port::HINT_GIF);
define_hint!(header_check_journal_impl, register_header_check_journal_impl,
    file_hint_journal, rust_anything_file_hint_journal_obj,
    rust_anything_header_check_journal, rust_anything_register_header_check_journal,
    c"journal", c"Systemd journal", port::HINT_JOURNAL);
define_hint!(header_check_jsonlz4_impl, register_header_check_jsonlz4_impl,
    file_hint_jsonlz4, rust_anything_file_hint_jsonlz4_obj,
    rust_anything_header_check_jsonlz4, rust_anything_register_header_check_jsonlz4,
    c"jsonlz4", c"Mozilla bookmarks", port::HINT_JSONLZ4);
define_hint!(header_check_lit_impl, register_header_check_lit_impl,
    file_hint_lit, rust_anything_file_hint_lit_obj,
    rust_anything_header_check_lit, rust_anything_register_header_check_lit,
    c"lit", c"Microsoft ITOL/ITLS", port::HINT_LIT);
define_hint!(header_check_m2ts_impl, register_header_check_m2ts_impl,
    file_hint_m2ts, rust_anything_file_hint_m2ts_obj,
    rust_anything_header_check_m2ts, rust_anything_register_header_check_m2ts,
    c"m2ts", c"Blu-ray MPEG-2", port::HINT_M2TS);
define_hint!(header_check_m2t_impl, register_header_check_ts_impl,
    file_hint_ts, rust_anything_file_hint_ts_obj,
    rust_anything_header_check_m2t, rust_anything_register_header_check_ts,
    c"ts", c"MPEG transport stream (TS)", port::HINT_TS);

/// Getter harness de `data_check_gif`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_gif() -> DataCheckFn { data_check_gif_impl }
/// Getter harness de `data_check_gif2`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_gif2() -> DataCheckFn { data_check_gif2_impl }
/// Getter harness de `data_check_ts_188`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_ts_188() -> DataCheckFn { data_check_ts_188_impl }
/// Getter harness de `data_check_ts_192`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_ts_192() -> DataCheckFn { data_check_ts_192_impl }
/// Getter harness de `file_check_gif`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_gif() -> FileCheckFn { file_check_gif_impl }
/// Getter harness de `file_rename_ts_188`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_rename_ts_188() -> FileRenameFn { file_rename_ts_188_impl }
/// Getter harness de `file_rename_ts_192`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_rename_ts_192() -> FileRenameFn { file_rename_ts_192_impl }
