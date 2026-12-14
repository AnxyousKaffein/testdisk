//! C ABI de `src/file_mp3.c`, escrita a mano (mismo patron que
//! `batch77-rs`: el bridge dejo la unidad keep-in-C por
//! ownership del callback `header_check` y de
//! `file_recovery_t`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.
//!
//! Incluye `header_check_id3`, `header_check_mp3` (con guardas
//! contra hints externas `file_hint_mkv` y `file_hint_tiff`
//! enlazadas reales), `data_check_mp3` (frames MPEG, LYRICS3,
//! APE, TAGv1, ID3v2, MMT) y `data_check_id3` conmutando a
//! `data_check_mp3` al terminar el padding.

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
/// Firma de `file_check_size` (`void (*)(file_recovery_t*)` en C).
pub type FileCheckFn = unsafe extern "C" fn(*mut FileRecovery);

/// `DC_CONTINUE`/`DC_STOP` (`src/filegen.h:45`).
const DC_CONTINUE: c_int = 1;
const DC_STOP: c_int = 2;

unsafe extern "C" {
    fn register_header_check(
        offset: c_uint,
        value: *const c_void,
        length: c_uint,
        header_check: HeaderCheckFn,
        file_stat: *mut FileStat,
    );
    fn reset_file_recovery(file_recovery: *mut FileRecovery);
    fn file_check_size(rec: *mut FileRecovery);
    fn header_ignored(rec: *const FileRecovery);
    fn header_ignored_adv(old: *const FileRecovery, new: *mut FileRecovery) -> c_int;
    /// Hints externas reales (definidas en file_mkv.c / file_tiff.c).
    #[link_name = "file_hint_mkv"]
    static EXTERN_HINT_MKV: u8;
    #[link_name = "file_hint_tiff"]
    static EXTERN_HINT_TIFF: u8;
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

const REC_EXTENSION: usize = 2120;
const REC_MINFS: usize = 2128;
const REC_FILE_SIZE: usize = 2112;
const REC_CALC: usize = 2160;
const REC_DATA_CHECK: usize = 2168;
const REC_FILE_CHECK: usize = 2176;
const REC_BLOCKSIZE: usize = 2204;
const REC_FILE_STAT: usize = 2088;
const FSTAT_HINT: usize = 8;

// SAFETY: `FileHint` solo se usa en el estatico `file_hint_mp3`
// (const en C, nunca escrito tras la inicializacion estatica).
unsafe impl Sync for FileHint {}

/// Direccion del propio hint mp3 segun la feature (para la guarda).
#[cfg(feature = "shadow")]
fn mp3_hint_addr() -> *const u8 {
    std::ptr::addr_of!(rust_anything_file_hint_mp3_obj) as *const u8
}
#[cfg(not(feature = "shadow"))]
fn mp3_hint_addr() -> *const u8 {
    std::ptr::addr_of!(file_hint_mp3) as *const u8
}

/// Direccion de la hint mkv externa (guarda).
fn mkv_hint_addr() -> *const u8 {
    // SAFETY: simbolo externo del arbol C (file_mkv.c).
    unsafe { std::ptr::addr_of!(EXTERN_HINT_MKV) }
}

/// Direccion de la hint tiff externa (guarda).
fn tiff_hint_addr() -> *const u8 {
    // SAFETY: simbolo externo del arbol C (file_tiff.c).
    unsafe { std::ptr::addr_of!(EXTERN_HINT_TIFF) }
}

/// `data_check_mp3` (`src/file_mp3.c:274`).
///
/// # Safety (C ABI)
/// `buffer` legible con `buffer_size` (>=32) bytes y `rec` valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn data_check_mp3_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        let mut calc = (base.add(REC_CALC) as *const u64).read_unaligned();
        let file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let half = u64::from(buffer_size / 2);
        let slice = std::slice::from_raw_parts(buffer, buffer_size as usize);
        while calc + half >= file_size && calc + 16 < file_size + half {
            let i = (calc + half - file_size) as usize;
            if slice.get(i) == Some(&0xFF)
                && slice.get(i + 1).is_some_and(|b| (b & 0xE0) == 0xE0)
            {
                let Some((version, layer, br_k, sr_k, padding)) =
                    port::mp3_hdr_keys(slice, i)
                else {
                    std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                    return DC_STOP;
                };
                let flen = port::mp3_frame_length(version, layer, br_k, sr_k, padding);
                if flen < 3 {
                    std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                    return DC_STOP;
                }
                calc += u64::from(flen);
            } else if slice.get(i..i + 11) == Some(&b"LYRICSBEGIN"[..]) {
                // Lyrics3 / v2
                if i + 5100 > slice.len() {
                    std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                    return DC_STOP;
                }
                let win200 = &slice[i..(i + 4096).min(slice.len())];
                let pos = port::pos_in_mem(win200, b"LYRICS200");
                if pos != 0 {
                    calc += pos as u64;
                } else {
                    let winend = &slice[i..(i + 5100).min(slice.len())];
                    let pos2 = port::pos_in_mem(winend, b"LYRICSEND");
                    if pos2 != 0 {
                        calc += pos2 as u64;
                    } else {
                        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                        return DC_STOP;
                    }
                }
            } else if slice.get(i..i + 8) == Some(&b"APETAGEX"[..]) {
                let ape = u64::from(u32::from_le_bytes([
                    slice[i + 12],
                    slice[i + 13],
                    slice[i + 14],
                    slice[i + 15],
                ]))
                + 32;
                calc += ape;
            } else if slice.get(i..i + 3) == Some(&b"TAG"[..]) {
                calc += 128;
            } else if slice.get(i) == Some(&b'I')
                && slice.get(i + 1) == Some(&b'D')
                && slice.get(i + 2) == Some(&b'3')
                && matches!(slice.get(i + 3), Some(2 | 3 | 4))
                && slice.get(i + 4) == Some(&0)
            {
                let sub = &slice[i..(i + 10).min(slice.len())];
                if sub.len() < 10 {
                    std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                    return DC_STOP;
                }
                calc += port::mp3_id3_offset(sub);
            } else {
                let mmt = port::search_mmt(slice, i);
                if mmt == 0 {
                    std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                    return DC_STOP;
                }
                calc += mmt as u64;
            }
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
    }
    DC_CONTINUE
}

/// `data_check_id3` (`src/file_mp3.c:415`): salta ceros de
/// padding y conmuta a `data_check_mp3` instalandolo en rec.
/// # Safety (C ABI) como data_check_mp3 (buffer>=32).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn data_check_id3_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        let mut calc = (base.add(REC_CALC) as *const u64).read_unaligned();
        let file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let half = u64::from(buffer_size / 2);
        let slice = std::slice::from_raw_parts(buffer, buffer_size as usize);
        while calc + half >= file_size && calc + 1 < file_size + half {
            let i = (calc + half - file_size) as usize;
            if slice.get(i) == Some(&0) {
                calc += 1;
            } else {
                std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                std::ptr::write_unaligned(
                    base.add(REC_DATA_CHECK) as *mut DataCheckFn,
                    data_check_mp3_impl,
                );
                let r = data_check_mp3_impl(buffer, buffer_size, rec);
                return if r == DC_CONTINUE { DC_CONTINUE } else { DC_STOP };
            }
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
    }
    DC_CONTINUE
}

/// `header_check_id3` (`src/file_mp3.c:462`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 10 bytes legibles y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_id3_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let ok = slice.get(0) == Some(&b'I')
        && slice.get(1) == Some(&b'D')
        && slice.get(2) == Some(&b'3')
        && matches!(slice.get(3), Some(2 | 3 | 4))
        && slice.get(4) == Some(&0);
    if !ok {
        return 0;
    }
    let calc = port::mp3_id3_offset(&slice[..10.min(slice.len())]);
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(file_recovery_new);
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
        std::ptr::write_unaligned(base.add(REC_MINFS) as *mut u64, 287);
        std::ptr::write_unaligned(
            base.add(REC_DATA_CHECK) as *mut DataCheckFn,
            data_check_id3_impl,
        );
        std::ptr::write_unaligned(
            base.add(REC_EXTENSION) as *mut *const c_char,
            c"mp3".as_ptr(),
        );
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_size,
        );
    }
    1
}

/// `header_check_mp3` (`src/file_mp3.c:511`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 6 bytes legibles, `file_recovery`
/// valido (su file_stat/file_check se leen) y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_mp3_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza (salvo adv/ignored).
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let sync_ok = slice.get(0) == Some(&0xFF)
        && matches!(slice.get(1).map(|b| b & 0xFE), Some(0xFA | 0xF2 | 0xE2));
    if !sync_ok {
        return 0;
    }
    let bufsz = slice.len() as u64;
    let mut potential: u64 = 0;
    let mut nbr: u32 = 0;
    while potential + 1 < bufsz && potential + 1 < 8192 {
        let po = potential as usize;
        if slice.get(po) != Some(&0xFF) {
            return 0;
        }
        let Some((version, layer, br_k, sr_k, padding)) = port::mp3_hdr_keys(slice, po) else {
            return 0;
        };
        let flen = port::mp3_frame_length(version, layer, br_k, sr_k, padding);
        if flen < 3 {
            return 0;
        }
        potential += u64::from(flen);
        nbr += 1;
    }
    if nbr <= 1 {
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
                if hint == mp3_hint_addr() || hint == mkv_hint_addr() {
                    header_ignored(file_recovery_new);
                    return 0;
                }
                if hint == tiff_hint_addr()
                    && slice.get(0) == slice.get(3)
                    && slice.get(1) == slice.get(4)
                    && slice.get(2) == slice.get(5)
                {
                    if header_ignored_adv(file_recovery, file_recovery_new) == 0 {
                        return 0;
                    }
                }
            }
        }
        reset_file_recovery(file_recovery_new);
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, potential);
        std::ptr::write_unaligned(base.add(REC_MINFS) as *mut u64, 287);
        std::ptr::write_unaligned(
            base.add(REC_EXTENSION) as *mut *const c_char,
            c"mp3".as_ptr(),
        );
        let new_bs = (base.add(REC_BLOCKSIZE) as *const c_uint).read_unaligned();
        if new_bs >= 16 {
            std::ptr::write_unaligned(
                base.add(REC_DATA_CHECK) as *mut DataCheckFn,
                data_check_mp3_impl,
            );
            std::ptr::write_unaligned(
                base.add(REC_FILE_CHECK) as *mut FileCheckFn,
                file_check_size,
            );
        }
    }
    1
}

/// `register_header_check_mp3` (`src/file_mp3.c:629`): 7 firmas.
pub unsafe extern "C" fn register_header_check_mp3_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0, b"ID3".as_ptr().cast::<c_void>(), 3, header_check_id3_impl, file_stat);
        const H1: [u8; 2] = [0xFF, 0xFA];
        const H2: [u8; 2] = [0xFF, 0xFB];
        const H3: [u8; 2] = [0xFF, 0xF2];
        const H4: [u8; 2] = [0xFF, 0xF3];
        const H5: [u8; 2] = [0xFF, 0xE2];
        const H6: [u8; 2] = [0xFF, 0xE3];
        register_header_check(0, H1.as_ptr().cast::<c_void>(), 2, header_check_mp3_impl, file_stat);
        register_header_check(0, H2.as_ptr().cast::<c_void>(), 2, header_check_mp3_impl, file_stat);
        register_header_check(0, H3.as_ptr().cast::<c_void>(), 2, header_check_mp3_impl, file_stat);
        register_header_check(0, H4.as_ptr().cast::<c_void>(), 2, header_check_mp3_impl, file_stat);
        register_header_check(0, H5.as_ptr().cast::<c_void>(), 2, header_check_mp3_impl, file_stat);
        register_header_check(0, H6.as_ptr().cast::<c_void>(), 2, header_check_mp3_impl, file_stat);
    }
}

// SAFETY: ver nota de Sync. `FileHint` es const en C.
#[cfg(not(feature = "shadow"))]
#[unsafe(no_mangle)]
pub static file_hint_mp3: FileHint = FileHint {
    extension: c"mp3".as_ptr(),
    description: c"MP3 audio (MPEG ADTS, layer III, v1)".as_ptr(),
    max_filesize: port::HINT_MP3.max_filesize,
    recover: port::HINT_MP3.recover,
    enable_by_default: port::HINT_MP3.enable_by_default,
    register_header_check: Some(register_header_check_mp3_impl),
};

#[cfg(feature = "shadow")]
#[unsafe(no_mangle)]
pub static rust_anything_file_hint_mp3_obj: FileHint = FileHint {
    extension: c"mp3".as_ptr(),
    description: c"MP3 audio (MPEG ADTS, layer III, v1)".as_ptr(),
    max_filesize: port::HINT_MP3.max_filesize,
    recover: port::HINT_MP3.recover,
    enable_by_default: port::HINT_MP3.enable_by_default,
    register_header_check: Some(register_header_check_mp3_impl),
};

/// Getter harness de `header_check_id3`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_id3() -> HeaderCheckFn {
    header_check_id3_impl
}

/// Getter harness de `header_check_mp3`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_mp3() -> HeaderCheckFn {
    header_check_mp3_impl
}

/// Getter harness de `data_check_mp3`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_mp3() -> DataCheckFn {
    data_check_mp3_impl
}

/// Getter harness de `data_check_id3`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_id3() -> DataCheckFn {
    data_check_id3_impl
}

/// Getter harness del registro mp3.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_register_header_check_mp3(f: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe { register_header_check_mp3_impl(f) };
}
