//! C ABI de `src/file_mov.c`, escrita a mano (mismo patron que
//! `batch75-rs`: el bridge dejo la unidad keep-in-C por
//! ownership del callback `header_check` y de
//! `file_recovery_t`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.
//!
//! Incluye DOS hints (`file_hint_mov` con 17 firmas y
//! `file_hint_mov_mdat` con 1), `header_check_mov` con guarda
//! de recovery viejo, `header_check_mov_aux` transliterado
//! (atomos pnot/wide/moov/ftyp/mdat con extension dinamica),
//! `data_check_mov` y `file_rename_mov`.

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
/// Firma de `file_rename` (`void (*)(file_recovery_t*)` en C).
pub type FileRenameFn = unsafe extern "C" fn(*mut FileRecovery);
/// Firma de `file_check_size` (`void (*)(file_recovery_t*)` en C).
pub type FileCheckFn = unsafe extern "C" fn(*mut FileRecovery);

/// `DC_CONTINUE`/`DC_STOP` (`src/filegen.h:45`).
const DC_CONTINUE: c_int = 1;
const DC_STOP: c_int = 2;

/// `LOG_LEVEL_WARNING` (`src/log.h`).
const LOG_LEVEL_WARNING: c_uint = 1 << 6;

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
    fn header_ignored(rec: *const FileRecovery);
    fn file_rename(
        rec: *mut FileRecovery,
        buffer: *const c_char,
        buffer_size: c_int,
        offset: c_int,
        new_ext: *const c_char,
        force_ext: c_int,
    ) -> c_int;
    fn log_redirect(level: c_uint, format: *const c_char, ...) -> c_int;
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
const REC_EXTENSION: usize = 2120;
const REC_MINFS: usize = 2128;
const REC_FILE_SIZE: usize = 2112;
const REC_CALC: usize = 2160;
const REC_DATA_CHECK: usize = 2168;
const REC_FILE_CHECK: usize = 2176;
const REC_FILE_RENAME: usize = 2184;
const REC_BLOCKSIZE: usize = 2204;
const REC_FILE_STAT: usize = 2088;
const FSTAT_HINT: usize = 8;

// SAFETY: `FileHint` solo se usa en los estaticos `file_hint_*` (const
// en C, nunca escritos tras la inicializacion estatica); los punteros
// apuntan a literales inmutables. Compartirlos entre hilos es seguro.
unsafe impl Sync for FileHint {}

/// Direccion del propio hint mov segun la feature (para la guarda).
#[cfg(feature = "shadow")]
fn mov_hint_addr() -> *const u8 {
    std::ptr::addr_of!(rust_anything_file_hint_mov_obj) as *const u8
}
#[cfg(not(feature = "shadow"))]
fn mov_hint_addr() -> *const u8 {
    std::ptr::addr_of!(file_hint_mov) as *const u8
}

/// Extension C literal segun el resultado clasificado.
fn ext_c(ext: &str) -> &'static [u8] {
    match ext {
        "mp4" => b"mp4\0",
        "m4a" => b"m4a\0",
        "3gp" => b"3gp\0",
        "3g2" => b"3g2\0",
        "heic" => b"heic\0",
        "jp2" => b"jp2\0",
        "cr3" => b"cr3\0",
        _ => b"mov\0",
    }
}

fn be32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4).map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}
fn be64_at(b: &[u8], off: usize) -> Option<u64> {
    b.get(off..off + 8).map(|s| u64::from_be_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]]))
}

/// Tamano de atomo (be32/be64) o None si invalido/corto.
fn atom_size_at(b: &[u8], off: usize) -> Option<u64> {
    let size32 = be32_at(b, off)?;
    if size32 == 1 {
        let size64 = be64_at(b, off + 8)?;
        if size64 < 16 {
            return None;
        }
        Some(size64)
    } else if size32 < 8 {
        None
    } else {
        Some(u64::from(size32))
    }
}

/// Escribe extension + rename en `rec` (tras reset, como el C).
/// # Safety (C ABI): `rec` valido (2216 bytes).
unsafe fn set_ext_rename(rec: *mut FileRecovery, ext: &str, rename: bool) {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        std::ptr::write_unaligned(
            base.add(REC_EXTENSION) as *mut *const c_char,
            ext_c(ext).as_ptr() as *const c_char,
        );
        if rename {
            std::ptr::write_unaligned(
                base.add(REC_FILE_RENAME) as *mut FileRenameFn,
                file_rename_mov_impl,
            );
        }
    }
}

/// `file_rename_mov` (`src/file_mov.c:89`).
///
/// # Safety (C ABI)
/// `rec` valido con `filename` NUL-terminated, como en C.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_rename_mov_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let name_ptr = (rec as *const u8).add(REC_FILENAME) as *const c_char;
        let file = libc_fopen(name_ptr, b"rb\0".as_ptr() as *const c_char);
        if file.is_null() {
            return;
        }
        let mut buffer = [0u8; 512];
        if libc_fread(buffer.as_mut_ptr().cast::<c_void>(), 512, 1, file) != 1 {
            libc_fclose(file);
            return;
        }
        libc_fclose(file);
        buffer[8] = 0;
        file_rename(
            rec,
            buffer.as_ptr() as *const c_char,
            512,
            4,
            std::ptr::null(),
            1,
        );
    }
}

/// `data_check_mov` (`src/file_mov.c:145`).
///
/// # Safety (C ABI)
/// `buffer` legible con `buffer_size` (>=16) bytes y `rec` valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn data_check_mov_impl(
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
        while calc + half >= file_size && calc + 8 <= file_size + half {
            let i = (calc + half - file_size) as usize;
            let Some(atom_size) = atom_size_at(slice, i) else {
                // C: size64<16 o size<8 -> DC_STOP (sin escribir calc en
                // la rama atom_size==1; el C lo devuelve sin guardar, el
                // buffer de salida ya refleja calc acumulado previo al
                // bucle aqui porque no lo escribimos aun).
                std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                return DC_STOP;
            };
            if atom_size >= port::MOV_ATOM_MAX {
                std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                return DC_STOP;
            }
            let t: [u8; 4] = slice[i + 4..i + 8].try_into().unwrap();
            if t == *b"mdat" {
                calc += atom_size;
            } else if port::is_known_atom(&t) {
                calc += atom_size;
            } else {
                if t != [0, 0, 0, 0] {
                    log_redirect(
                        LOG_LEVEL_WARNING,
                        b"file_mov.c: unknown atom 0x%02x%02x%02x%02x at %llu\n\0".as_ptr()
                            as *const c_char,
                        u32::from(t[0]),
                        u32::from(t[1]),
                        u32::from(t[2]),
                        u32::from(t[3]),
                        calc,
                    );
                }
                std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                return DC_STOP;
            }
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
    }
    DC_CONTINUE
}

/// `header_check_mov_aux` (`src/file_mov.c:246`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 16 bytes legibles, `file_recovery`
/// valido (su blocksize/file_stat/file_check se leen) y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_mov_aux_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza (salvo header_ignored).
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let old_blocksize = if file_recovery.is_null() {
        0
    } else {
        // SAFETY: contrato C.
        unsafe {
            ((file_recovery as *const u8).add(REC_BLOCKSIZE) as *const c_uint).read_unaligned()
        }
    };
    let mut i: u64 = 0;
    let bufsz = u64::from(buffer_size);
    while i + 16 <= bufsz {
        let io = i as usize;
        let Some(atom_size) = atom_size_at(slice, io) else {
            return 0;
        };
        if atom_size >= port::MOV_ATOM_MAX {
            return 0;
        }
        let calculated = atom_size + i;
        let t: [u8; 4] = slice[io + 4..io + 8].try_into().unwrap();
        let new_bs = if file_recovery_new.is_null() {
            0
        } else {
            // SAFETY: contrato C.
            unsafe {
                ((file_recovery_new as *const u8).add(REC_BLOCKSIZE) as *const c_uint)
                    .read_unaligned()
            }
        };
        if &t == b"pnot" {
            if atom_size != 20 {
                return 0;
            }
            // SAFETY: contrato C.
            unsafe {
                reset_file_recovery(file_recovery_new);
                set_ext_rename(file_recovery_new, "mov", true);
                if new_bs < 16 {
                    std::ptr::write_unaligned(
                        (file_recovery_new as *mut u8).add(REC_MINFS) as *mut u64,
                        calculated,
                    );
                    return 1;
                }
                std::ptr::write_unaligned(
                    (file_recovery_new as *mut u8).add(REC_DATA_CHECK) as *mut DataCheckFn,
                    data_check_mov_impl,
                );
                std::ptr::write_unaligned(
                    (file_recovery_new as *mut u8).add(REC_FILE_CHECK) as *mut FileCheckFn,
                    file_check_size,
                );
                std::ptr::write_unaligned(
                    (file_recovery_new as *mut u8).add(REC_CALC) as *mut u64,
                    calculated,
                );
            }
            return 1;
        }
        if &t == b"wide" {
            if atom_size != 8 {
                return 0;
            }
            // SAFETY: contrato C.
            unsafe {
                reset_file_recovery(file_recovery_new);
                set_ext_rename(file_recovery_new, "mov", true);
                if new_bs < 16 {
                    std::ptr::write_unaligned(
                        (file_recovery_new as *mut u8).add(REC_MINFS) as *mut u64,
                        calculated,
                    );
                    return 1;
                }
                std::ptr::write_unaligned(
                    (file_recovery_new as *mut u8).add(REC_DATA_CHECK) as *mut DataCheckFn,
                    data_check_mov_impl,
                );
                std::ptr::write_unaligned(
                    (file_recovery_new as *mut u8).add(REC_FILE_CHECK) as *mut FileCheckFn,
                    file_check_size,
                );
                std::ptr::write_unaligned(
                    (file_recovery_new as *mut u8).add(REC_CALC) as *mut u64,
                    calculated,
                );
            }
            return 1;
        }
        if &t == b"moov" {
            if atom_size > 256 * 256 * 256 {
                return 0;
            }
            // SAFETY: contrato C.
            unsafe {
                reset_file_recovery(file_recovery_new);
                set_ext_rename(file_recovery_new, "mov", true);
                if new_bs < 16 {
                    std::ptr::write_unaligned(
                        (file_recovery_new as *mut u8).add(REC_MINFS) as *mut u64,
                        calculated,
                    );
                    return 1;
                }
                std::ptr::write_unaligned(
                    (file_recovery_new as *mut u8).add(REC_DATA_CHECK) as *mut DataCheckFn,
                    data_check_mov_impl,
                );
                std::ptr::write_unaligned(
                    (file_recovery_new as *mut u8).add(REC_FILE_CHECK) as *mut FileCheckFn,
                    file_check_size,
                );
                std::ptr::write_unaligned(
                    (file_recovery_new as *mut u8).add(REC_CALC) as *mut u64,
                    calculated,
                );
            }
            return 1;
        }
        if &t == b"ftyp" {
            if atom_size < 20 || (atom_size & 3) != 0 || atom_size > 256 {
                return 0;
            }
            let brand = &slice[io + 8..io + 12];
            let ext_dyn = port::mov_ftyp_extension(brand);
            if ext_dyn == Some("jp2") {
                // SAFETY: contrato C (jp2: minfs directo, sin data/file check).
                unsafe {
                    reset_file_recovery(file_recovery_new);
                    set_ext_rename(file_recovery_new, "jp2", false);
                    std::ptr::write_unaligned(
                        (file_recovery_new as *mut u8).add(REC_MINFS) as *mut u64,
                        calculated,
                    );
                }
                return 1;
            }
            let accepted: Option<&str> = ext_dyn;
            if let Some(ext) = accepted {
                let is_mov_ext = ext == "mov";
                // SAFETY: contrato C.
                unsafe {
                    reset_file_recovery(file_recovery_new);
                    set_ext_rename(file_recovery_new, ext, is_mov_ext);
                    if old_blocksize < 16 {
                        std::ptr::write_unaligned(
                            (file_recovery_new as *mut u8).add(REC_MINFS) as *mut u64,
                            calculated,
                        );
                        return 1;
                    }
                    std::ptr::write_unaligned(
                        (file_recovery_new as *mut u8).add(REC_DATA_CHECK) as *mut DataCheckFn,
                        data_check_mov_impl,
                    );
                    std::ptr::write_unaligned(
                        (file_recovery_new as *mut u8).add(REC_FILE_CHECK) as *mut FileCheckFn,
                        file_check_size,
                    );
                    std::ptr::write_unaligned(
                        (file_recovery_new as *mut u8).add(REC_CALC) as *mut u64,
                        calculated,
                    );
                }
                return 1;
            }
            // Marca desconocida: el C cae al chequeo de tamano y salta.
        }
        if &t == b"mdat" {
            // SAFETY: contrato C.
            unsafe {
                if slice.get(io..io + 16) == Some(&b"der.mdat\" anim=\""[..]) {
                    return 0;
                }
                if !file_recovery.is_null() {
                    let base_old = file_recovery as *const u8;
                    let fstat = (base_old.add(REC_FILE_STAT) as *const *const u8).read_unaligned();
                    let fc = (base_old.add(REC_FILE_CHECK) as *const usize).read_unaligned();
                    if !fstat.is_null()
                        && fc != 0
                        && slice.get(8) == Some(&b'a')
                        && slice[0].is_ascii_graphic()
                        && slice[1].is_ascii_graphic()
                        && slice[2].is_ascii_graphic()
                        && slice[3].is_ascii_graphic()
                    {
                        header_ignored(file_recovery_new);
                        return 0;
                    }
                }
                reset_file_recovery(file_recovery_new);
                set_ext_rename(file_recovery_new, "mov", true);
                if new_bs < 16 {
                    std::ptr::write_unaligned(
                        (file_recovery_new as *mut u8).add(REC_MINFS) as *mut u64,
                        calculated,
                    );
                    return 1;
                }
                std::ptr::write_unaligned(
                    (file_recovery_new as *mut u8).add(REC_DATA_CHECK) as *mut DataCheckFn,
                    data_check_mov_impl,
                );
                std::ptr::write_unaligned(
                    (file_recovery_new as *mut u8).add(REC_FILE_CHECK) as *mut FileCheckFn,
                    file_check_size,
                );
                std::ptr::write_unaligned(
                    (file_recovery_new as *mut u8).add(REC_CALC) as *mut u64,
                    calculated,
                );
            }
            return 1;
        }
        if atom_size > bufsz {
            return 0;
        }
        i += atom_size;
    }
    0
}

/// `header_check_mov` (`src/file_mov.c:537`): guarda + aux.
///
/// # Safety (C ABI) como header_check_mov_aux.
pub unsafe extern "C" fn header_check_mov_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    safe_header_only: c_uint,
    file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        if !file_recovery.is_null() {
            let base_old = file_recovery as *const u8;
            let fstat = (base_old.add(REC_FILE_STAT) as *const *const u8).read_unaligned();
            let fc = (base_old.add(REC_FILE_CHECK) as *const usize).read_unaligned();
            let fs = (base_old.add(REC_FILE_SIZE) as *const u64).read_unaligned();
            let calc = (base_old.add(REC_CALC) as *const u64).read_unaligned();
            if !fstat.is_null() && fc != 0 && calc == fs {
                let hint = (fstat.add(FSTAT_HINT) as *const *const u8).read_unaligned();
                if hint == mov_hint_addr() {
                    header_ignored(file_recovery_new);
                    return 0;
                }
            }
        }
    }
    // SAFETY: contrato C.
    unsafe { header_check_mov_aux_impl(buffer, buffer_size, safe_header_only, file_recovery, file_recovery_new) }
}

/// `register_header_check_mov` (`src/file_mov.c:561`): 17 firmas.
pub unsafe extern "C" fn register_header_check_mov_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(4, b"cmov".as_ptr().cast::<c_void>(), 4, header_check_mov_impl, file_stat);
        register_header_check(4, b"cmvd".as_ptr().cast::<c_void>(), 4, header_check_mov_impl, file_stat);
        register_header_check(4, b"dcom".as_ptr().cast::<c_void>(), 4, header_check_mov_impl, file_stat);
        register_header_check(4, b"free".as_ptr().cast::<c_void>(), 4, header_check_mov_impl, file_stat);
        register_header_check(4, b"ftyp".as_ptr().cast::<c_void>(), 4, header_check_mov_aux_impl, file_stat);
        register_header_check(4, b"jp2h".as_ptr().cast::<c_void>(), 4, header_check_mov_impl, file_stat);
        register_header_check(4, b"mdat".as_ptr().cast::<c_void>(), 4, header_check_mov_impl, file_stat);
        register_header_check(4, b"mdia".as_ptr().cast::<c_void>(), 4, header_check_mov_impl, file_stat);
        register_header_check(4, b"moov".as_ptr().cast::<c_void>(), 4, header_check_mov_impl, file_stat);
        register_header_check(4, b"PICT".as_ptr().cast::<c_void>(), 4, header_check_mov_impl, file_stat);
        register_header_check(4, b"pnot".as_ptr().cast::<c_void>(), 4, header_check_mov_impl, file_stat);
        register_header_check(4, b"skip".as_ptr().cast::<c_void>(), 4, header_check_mov_impl, file_stat);
        register_header_check(4, b"stbl".as_ptr().cast::<c_void>(), 4, header_check_mov_impl, file_stat);
        register_header_check(4, b"trak".as_ptr().cast::<c_void>(), 4, header_check_mov_impl, file_stat);
        register_header_check(4, b"wide".as_ptr().cast::<c_void>(), 4, header_check_mov_impl, file_stat);
        register_header_check(4, b"jP  ".as_ptr().cast::<c_void>(), 4, header_check_mov_impl, file_stat);
    }
}

/// `register_header_check_mov_mdat` (`src/file_mov.c:553`): 1 firma.
pub unsafe extern "C" fn register_header_check_mov_mdat_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(4, b"mdat".as_ptr().cast::<c_void>(), 4, header_check_mov_aux_impl, file_stat);
    }
}

// SAFETY: ver nota de Sync. `FileHint` es const en C.
#[cfg(not(feature = "shadow"))]
#[unsafe(no_mangle)]
pub static file_hint_mov: FileHint = FileHint {
    extension: c"mov".as_ptr(),
    description: c"mov/mp4/3gp/3g2/jp2".as_ptr(),
    max_filesize: port::HINT_MOV.max_filesize,
    recover: port::HINT_MOV.recover,
    enable_by_default: port::HINT_MOV.enable_by_default,
    register_header_check: Some(register_header_check_mov_impl),
};

#[cfg(feature = "shadow")]
#[unsafe(no_mangle)]
pub static rust_anything_file_hint_mov_obj: FileHint = FileHint {
    extension: c"mov".as_ptr(),
    description: c"mov/mp4/3gp/3g2/jp2".as_ptr(),
    max_filesize: port::HINT_MOV.max_filesize,
    recover: port::HINT_MOV.recover,
    enable_by_default: port::HINT_MOV.enable_by_default,
    register_header_check: Some(register_header_check_mov_impl),
};

#[cfg(not(feature = "shadow"))]
#[unsafe(no_mangle)]
pub static file_hint_mov_mdat: FileHint = FileHint {
    extension: c"mov/mdat".as_ptr(),
    description: c"Recover mdat atom as a separate file".as_ptr(),
    max_filesize: port::HINT_MOV_MDAT.max_filesize,
    recover: port::HINT_MOV_MDAT.recover,
    enable_by_default: port::HINT_MOV_MDAT.enable_by_default,
    register_header_check: Some(register_header_check_mov_mdat_impl),
};

#[cfg(feature = "shadow")]
#[unsafe(no_mangle)]
pub static rust_anything_file_hint_mov_mdat_obj: FileHint = FileHint {
    extension: c"mov/mdat".as_ptr(),
    description: c"Recover mdat atom as a separate file".as_ptr(),
    max_filesize: port::HINT_MOV_MDAT.max_filesize,
    recover: port::HINT_MOV_MDAT.recover,
    enable_by_default: port::HINT_MOV_MDAT.enable_by_default,
    register_header_check: Some(register_header_check_mov_mdat_impl),
};

/// Getter harness de `header_check_mov` (con guarda).
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_mov() -> HeaderCheckFn {
    header_check_mov_impl
}

/// Getter harness de `header_check_mov_aux`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_mov_aux() -> HeaderCheckFn {
    header_check_mov_aux_impl
}

/// Getter harness de `data_check_mov`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_mov() -> DataCheckFn {
    data_check_mov_impl
}

/// Getter harness de `file_rename_mov`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_rename_mov() -> FileRenameFn {
    file_rename_mov_impl
}

/// Getter harness del registro mov.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_register_header_check_mov(f: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe { register_header_check_mov_impl(f) };
}

/// Getter harness del registro mov_mdat.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_register_header_check_mov_mdat(f: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe { register_header_check_mov_mdat_impl(f) };
}
