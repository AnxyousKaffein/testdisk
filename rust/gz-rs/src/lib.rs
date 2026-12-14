//! C ABI de `src/file_gz.c` (variante compilada sin zlib: este arbol
//! tiene `HAVE_ZLIB_H=1` pero `HAVE_LIBZ` off), escrita a mano (el
//! bridge dejo la unidad keep-in-C por ownership del callback y del
//! estado `file_recovery_t`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.
//!
//! La frontera reproduce la rama ACTIVA del C:
//! - `header_check_gz`: escaneo de cabecera (puro en port.rs) +
//!   guarda doc (`header_ignored_adv` externo; si devuelve 0,
//!   rechaza) + reset con min=22, time y rename propio.
//! - `file_rename_gz`: lee 512B, valida cabecera, salta FEXTRA y
//!   renombra por el FNAME si lo hay.
//! - La rama con inflado (bgzf/bai/bam/csi + 10 extensiones por
//!   contenido) NO compila aqui: queda tras la feature `zlib`
//!   como unidad separada (ver port.rs).

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

/// `file_stat_t` opaco (solo se leen punteros).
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
    fn header_ignored_adv(old: *const FileRecovery, new: *mut FileRecovery) -> c_int;
    fn file_rename(
        rec: *mut FileRecovery,
        buffer: *const c_void,
        buffer_size: c_int,
        offset: c_int,
        new_ext: *const c_char,
        force_ext: c_int,
    ) -> c_int;
    fn fopen(pathname: *const c_char, mode: *const c_char) -> *mut c_void;
    fn fread(ptr: *mut c_void, size: usize, nmemb: usize, stream: *mut c_void) -> usize;
    fn fclose(stream: *mut c_void) -> c_int;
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
const REC_FILE_STAT: usize = 2088;
const REC_TIME: usize = 2104;
const REC_EXTENSION: usize = 2120;
const REC_MIN_FILESIZE: usize = 2128;
const REC_FILE_RENAME: usize = 2184;
const FSTAT_HINT: usize = 8;

// SAFETY: `FileHint` solo se usa en el estatico `file_hint_gz` (const
// en C, nunca escrito tras la inicializacion estatica); los punteros
// apuntan a literales inmutables. Compartirlos entre hilos es seguro.
unsafe impl Sync for FileHint {}

/// Direccion del hint doc segun la feature (para la guarda).
#[cfg(feature = "shadow")]
fn doc_hint_addr() -> *const u8 {
    // En shadow el hint doc no existe en esta crate: los stubs del
    // harness lo suministran como simbolo externo `file_hint_doc`.
    unsafe extern "C" {
        static file_hint_doc: u8;
    }
    // SAFETY: simbolo externo del harness/binario enlazado.
    unsafe { &file_hint_doc as *const u8 }
}
#[cfg(not(feature = "shadow"))]
fn doc_hint_addr() -> *const u8 {
    unsafe extern "C" {
        static file_hint_doc: u8;
    }
    // SAFETY: simbolo externo del binario (src/file_doc.c).
    unsafe { &file_hint_doc as *const u8 }
}

/// `file_rename_gz` (`src/file_gz.c:92`): lee 512B y renombra por FNAME.
///
/// # Safety (C ABI)
/// `rec` valido con `filename` C-string, como en C.
pub unsafe extern "C" fn file_rename_gz_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C; filename es char[2048] en offset 0.
    unsafe {
        let filename = (rec as *const u8).add(REC_FILENAME) as *const c_char;
        let file = fopen(filename, c"rb".as_ptr());
        if file.is_null() {
            return;
        }
        let mut buffer = [0u8; 512];
        let n = fread(buffer.as_mut_ptr().cast::<c_void>(), 1, 512, file);
        fclose(file);
        if n < 10 {
            return;
        }
        let slice = &buffer[..n.min(512)];
        let scan = port::gz_scan(slice);
        // El C valida magia + flags reservados y exige FNAME para renombrar.
        if !scan.valid {
            return;
        }
        if let Some(off) = scan.fname_off {
            file_rename(
                rec,
                slice.as_ptr().cast::<c_void>(),
                n as c_int,
                off as c_int,
                std::ptr::null(),
                1,
            );
        }
    }
}

/// `header_check_gz` (variante sin zlib) (`src/file_gz.c:186,429`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 16 bytes legibles, `file_recovery` valido
/// (su file_stat se lee) y `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_gz_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= 16); sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(512))
    };
    let scan = port::gz_scan(slice);
    if !scan.valid {
        return 0;
    }
    // Guarda doc (como el C sin zlib): si el viejo ya es doc,
    // header_ignored_adv decide; si devuelve 0, rechazar.
    // SAFETY: contrato C.
    unsafe {
        let fstat =
            ((file_recovery as *const u8).add(REC_FILE_STAT) as *const *const u8).read_unaligned();
        if !fstat.is_null() {
            let hint = (fstat.add(FSTAT_HINT) as *const *const u8).read_unaligned();
            if hint == doc_hint_addr() && header_ignored_adv(file_recovery, file_recovery_new) == 0 {
                return 0;
            }
        }
        reset_file_recovery(file_recovery_new);
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, 22);
        std::ptr::write_unaligned(base.add(REC_TIME) as *mut i64, i64::from(scan.mtime));
        std::ptr::write_unaligned(
            base.add(REC_EXTENSION) as *mut *const c_char,
            c"gz".as_ptr(),
        );
        std::ptr::write_unaligned(
            base.add(REC_FILE_RENAME) as *mut FileRenameFn,
            file_rename_gz_impl,
        );
    }
    1
}

/// `register_header_check_gz` (`src/file_gz.c:449`).
pub unsafe extern "C" fn register_header_check_gz_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::GZ_HEADER.as_ptr().cast::<c_void>(),
            port::GZ_HEADER.len() as c_uint,
            header_check_gz_impl,
            file_stat,
        );
    }
}

/// `file_hint_gz` (`src/file_gz.c:52`).
#[cfg(not(feature = "shadow"))]
#[unsafe(no_mangle)]
pub static file_hint_gz: FileHint = FileHint {
    extension: c"gz".as_ptr(),
    description: c"gzip compressed data".as_ptr(),
    max_filesize: port::PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    register_header_check: Some(register_header_check_gz_impl),
};

/// `file_hint_gz` como `rust_anything_file_hint_gz_obj` (shadow).
#[cfg(feature = "shadow")]
#[unsafe(no_mangle)]
pub static rust_anything_file_hint_gz_obj: FileHint = FileHint {
    extension: c"gz".as_ptr(),
    description: c"gzip compressed data".as_ptr(),
    max_filesize: port::PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    register_header_check: Some(register_header_check_gz_impl),
};

/// Getter harness del puntero `header_check_gz`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_gz() -> HeaderCheckFn {
    header_check_gz_impl
}

/// Getter harness del registro.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_register_header_check_gz(f: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe { register_header_check_gz_impl(f) };
}

/// Getter harness de `file_rename_gz`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_rename_gz() -> FileRenameFn {
    file_rename_gz_impl
}
