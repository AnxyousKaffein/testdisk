//! C ABI de `src/file_sig.c`, escrita a mano (mismo patron que
//! `batch76-rs`: el bridge dejo la unidad keep-in-C por
//! ownership del callback `header_check` y del estado global
//! de la lista de firmas). Todo el `unsafe` vive en este
//! fichero; `port.rs` es safe Rust.
//!
//! Incluye: hint `file_hint_sig`, lista global de firmas
//! (malloc + insercion ordenada con `signature_cmp`
//! transliterado), `header_check_sig`, parser completo
//! (`str_uint*`, `load_signature`, `parse_signature_line/file`)
//! y apertura del fichero de firmas (HOME/.photorec.sig o
//! photorec.sig local) con los mismos logs y orden.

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

const LOG_LEVEL_INFO: c_uint = 1 << 3;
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
    fn malloc(size: usize) -> *mut c_void;
    fn free(ptr: *mut c_void);
    fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> c_int;
    fn strcpy(dst: *mut c_char, src: *const c_char) -> *mut c_char;
    fn strcat(dst: *mut c_char, src: *const c_char) -> *mut c_char;
    fn strlen(s: *const c_char) -> usize;
    fn getenv(name: *const c_char) -> *const c_char;
    fn log_redirect(level: c_uint, format: *const c_char, ...) -> c_int;
    #[link_name = "fopen"]
    fn libc_fopen(path: *const c_char, mode: *const c_char) -> *mut c_void;
    #[link_name = "fclose"]
    fn libc_fclose(stream: *mut c_void) -> c_int;
    #[link_name = "fread"]
    fn libc_fread(ptr: *mut c_void, size: usize, nmemb: usize, stream: *mut c_void) -> usize;
    #[link_name = "fileno"]
    fn libc_fileno(stream: *mut c_void) -> c_int;
    #[link_name = "fstat"]
    fn libc_fstat(fd: c_int, buf: *mut c_void) -> c_int;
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

// SAFETY: `FileHint` solo se usa en el estatico `file_hint_sig`
// (const en C, nunca escrito tras la inicializacion estatica).
unsafe impl Sync for FileHint {}

/// Nodo de la lista global de firmas (40 bytes, ver port.rs).
struct SigNode {
    ptr: *mut u8,
    ext_cstr: *const c_char,
    sig_owned: Vec<u8>,
}

// SAFETY: los nodos solo se tocan bajo el Mutex de la lista.
unsafe impl Send for SigNode {}

static SIGNATURES: Mutex<Vec<SigNode>> = Mutex::new(Vec::new());
static SIG_BUFFER: Mutex<Option<Vec<u8>>> = Mutex::new(None);

/// `signature_cmp` sobre nodos crudos (punteros a signature_t).
/// # Safety (C ABI): punteros validos a signature_t de 40B.
unsafe fn signature_cmp_raw(a: *const u8, b: *const u8) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let a_size = (a.add(port::SIG_SIZE_OFF) as *const c_uint).read_unaligned();
        let b_size = (b.add(port::SIG_SIZE_OFF) as *const c_uint).read_unaligned();
        let a_off = (a.add(port::SIG_OFFSET_OFF) as *const c_uint).read_unaligned();
        let b_off = (b.add(port::SIG_OFFSET_OFF) as *const c_uint).read_unaligned();
        let a_sig = (a.add(port::SIG_SIG_OFF) as *const *const u8).read_unaligned();
        let b_sig = (b.add(port::SIG_SIG_OFF) as *const *const u8).read_unaligned();
        port::signature_cmp_pure(
            a_off,
            a_size,
            std::slice::from_raw_parts(a_sig, a_size as usize),
            b_off,
            b_size,
            std::slice::from_raw_parts(b_sig, b_size as usize),
        )
    }
}

/// Inserta `newsig` en la lista ordenada (como
/// `td_list_add_sorted`): recorre desde head buscando el primer
/// `pos` con cmp(newsig,pos)<0 y enlaza antes de pos (o al final).
/// # Safety (C ABI): `newe` valido (40B), head = centinela.
unsafe fn list_add_sorted_impl(newe: *mut u8, head: *mut u8) {
    // SAFETY: contrato C.
    unsafe {
        let mut pos = (head.add(port::LIST_NEXT_OFF) as *const *mut u8).read_unaligned();
        while pos != head {
            if signature_cmp_raw(newe, pos) < 0 {
                break;
            }
            pos = (pos.add(port::LIST_NEXT_OFF) as *const *mut u8).read_unaligned();
        }
        if pos != head {
            let prev = (pos.add(port::LIST_PREV_OFF) as *const *mut u8).read_unaligned();
            (newe.add(port::LIST_NEXT_OFF) as *mut *mut u8).write_unaligned(pos);
            (newe.add(port::LIST_PREV_OFF) as *mut *mut u8).write_unaligned(prev);
            (prev.add(port::LIST_NEXT_OFF) as *mut *mut u8).write_unaligned(newe);
            (pos.add(port::LIST_PREV_OFF) as *mut *mut u8).write_unaligned(newe);
        } else {
            let prev = (head.add(port::LIST_PREV_OFF) as *const *mut u8).read_unaligned();
            (newe.add(port::LIST_NEXT_OFF) as *mut *mut u8).write_unaligned(head);
            (newe.add(port::LIST_PREV_OFF) as *mut *mut u8).write_unaligned(prev);
            (prev.add(port::LIST_NEXT_OFF) as *mut *mut u8).write_unaligned(newe);
            (head.add(port::LIST_PREV_OFF) as *mut *mut u8).write_unaligned(newe);
        }
    }
}

/// `signature_insert` (`src/file_sig.c:196`).
/// # Safety (C ABI): `ext` y `sig` validos con `sig_size` bytes.
unsafe fn signature_insert_impl(
    ext: *const c_char,
    offset: c_uint,
    sig: *const u8,
    sig_size: c_uint,
) {
    // SAFETY: contrato C.
    unsafe {
        let newsig = malloc(port::SIG_STRUCT_SIZE) as *mut u8;
        if newsig.is_null() {
            return;
        }
        // Lista global: se mantiene ademas el orden Vec para
        // iterar header_check en el mismo orden que la lista C.
        let owned = std::slice::from_raw_parts(sig, sig_size as usize).to_vec();
        (newsig.add(port::SIG_EXT_OFF) as *mut *const c_char).write_unaligned(ext);
        (newsig.add(port::SIG_SIG_OFF) as *mut *const u8).write_unaligned(sig);
        (newsig.add(port::SIG_SIZE_OFF) as *mut c_uint).write_unaligned(sig_size);
        (newsig.add(port::SIG_OFFSET_OFF) as *mut c_uint).write_unaligned(offset);
        // Insertar en la lista cruda (mismo orden que el C):
        if let Ok(mut list) = SIGNATURES.lock() {
            let mut head_mem = [0u8; 16];
            let head = head_mem.as_mut_ptr();
            (head.add(port::LIST_NEXT_OFF) as *mut *mut u8).write_unaligned(head);
            (head.add(port::LIST_PREV_OFF) as *mut *mut u8).write_unaligned(head);
            for node in list.iter() {
                // Enlazar nodo.ptr tras prev de head (add_tail).
                let node_ptr = node.ptr;
                let prev = (head.add(port::LIST_PREV_OFF) as *const *mut u8).read_unaligned();
                (node_ptr.add(port::LIST_NEXT_OFF) as *mut *mut u8).write_unaligned(head);
                (node_ptr.add(port::LIST_PREV_OFF) as *mut *mut u8).write_unaligned(prev);
                (prev.add(port::LIST_NEXT_OFF) as *mut *mut u8).write_unaligned(node_ptr);
                (head.add(port::LIST_PREV_OFF) as *mut *mut u8).write_unaligned(node_ptr);
            }
            list_add_sorted_impl(newsig, head);
            list.push(SigNode {
                ptr: newsig,
                ext_cstr: ext,
                sig_owned: owned,
            });
        }
    }
}

/// `header_check_sig` (`src/file_sig.c:237`): primer match en
/// orden de lista -> reset + extension de la firma.
///
/// # Safety (C ABI)
/// `buffer` legible con `buffer_size` bytes y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_sig_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let slice = std::slice::from_raw_parts(buffer, buffer_size as usize);
        if let Ok(list) = SIGNATURES.lock() {
            // Reconstruir el orden de lista C (sorted) una vez:
            // los nodos se insertan siempre ordenados, asi que
            // recorrer Vec en orden de insercion NO basta; se
            // ordena por signature_cmp_pure (estable, cmp<0
            // estricto como el C al insertar).
            let mut nodes: Vec<&SigNode> = list.iter().collect();
            nodes.sort_by(|a, b| {
                let ao = (a.ptr.add(port::SIG_OFFSET_OFF) as *const c_uint).read_unaligned();
                let bo = (b.ptr.add(port::SIG_OFFSET_OFF) as *const c_uint).read_unaligned();
                let asz = (a.ptr.add(port::SIG_SIZE_OFF) as *const c_uint).read_unaligned();
                let bsz = (b.ptr.add(port::SIG_SIZE_OFF) as *const c_uint).read_unaligned();
                port::signature_cmp_pure(ao, asz, &a.sig_owned, bo, bsz, &b.sig_owned)
                    .cmp(&0)
            });
            for node in nodes {
                let off = (node.ptr.add(port::SIG_OFFSET_OFF) as *const c_uint).read_unaligned()
                    as usize;
                let sz = (node.ptr.add(port::SIG_SIZE_OFF) as *const c_uint).read_unaligned()
                    as usize;
                if off + sz <= slice.len() && &slice[off..off + sz] == &node.sig_owned[..] {
                    reset_file_recovery(file_recovery_new);
                    std::ptr::write_unaligned(
                        (file_recovery_new as *mut u8).add(REC_EXTENSION) as *mut *const c_char,
                        node.ext_cstr,
                    );
                    return 1;
                }
            }
        }
    }
    0
}

/// `open_signature_file` (`src/file_sig.c:262`), rama no-Windows:
/// `~/.photorec.sig` si existe, si no `photorec.sig` local.
/// Devuelve FILE* crudo (o nulo).
/// # Safety (C ABI): solo usa libc, sin precondiciones extra.
unsafe fn open_signature_file_impl() -> *mut c_void {
    // SAFETY: contrato C (getenv/malloc/strcpy/fopen de libc).
    unsafe {
        let home = getenv(c"HOME".as_ptr());
        if !home.is_null() {
            let len_home = strlen(home);
            let len_sig = 14usize; // strlen("/.photorec.sig")
            let mut filename = malloc(len_home + len_sig + 1) as *mut c_char;
            if !filename.is_null() {
                strcpy(filename, home);
                strcat(filename, c"/.photorec.sig".as_ptr());
                let handle = libc_fopen(filename, c"rb".as_ptr());
                if !handle.is_null() {
                    // log_info como el macro C
                    let _ = log_redirect(
                        LOG_LEVEL_INFO,
                        b"Open signature file %s\n\0".as_ptr() as *const c_char,
                        filename,
                    );
                    free(filename.cast::<c_void>());
                    return handle;
                }
                free(filename.cast::<c_void>());
                filename = std::ptr::null_mut();
            }
        }
        let handle = libc_fopen(c"photorec.sig".as_ptr(), c"rb".as_ptr());
        if !handle.is_null() {
            let _ = log_redirect(
                LOG_LEVEL_INFO,
                b"Open signature file %s\n\0".as_ptr() as *const c_char,
                c"photorec.sig".as_ptr(),
            );
            return handle;
        }
    }
    std::ptr::null_mut()
}

/// `parse_signature_line` (`src/file_sig.c:595`): parsea una
/// linea en `buf[i..]` (buffer mutable NUL-terminado).
/// Devuelve el nuevo indice. Registra via callback y guarda
/// la extension (copia en el Vec global via malloc del C:
/// la extension apunta dentro del buffer estatico, como el C).
/// # Safety (C ABI): `buf` valido y NUL-terminado, `file_stat`
/// valido.
unsafe fn parse_signature_line_impl(
    file_stat: *mut FileStat,
    buf: &mut [u8],
    mut i: usize,
) -> usize {
    // Extension = hasta ' ' o '\t'; si '\0'/'\n'/'\r' -> return.
    let ext_start = i;
    while i < buf.len() && buf[i] != b' ' && buf[i] != b'\t' {
        if buf[i] == 0 || buf[i] == b'\n' || buf[i] == b'\r' {
            return i;
        }
        i += 1;
    }
    if i >= buf.len() {
        return i;
    }
    buf[i] = 0;
    i += 1;
    // SAFETY: contrato C (ext dentro del buffer estatico).
    unsafe {
        let ext_ptr = buf.as_ptr().add(ext_start) as *const c_char;
        let _ = log_redirect(
            LOG_LEVEL_INFO,
            b"register a signature for %s\n\0".as_ptr() as *const c_char,
            ext_ptr,
        );
    }
    while i < buf.len() && (buf[i] == b'\t' || buf[i] == b' ') {
        i += 1;
    }
    let (sig_offset, ni) = port::str_uint(buf, i);
    i = ni;
    if sig_offset > port::PHOTOREC_MAX_SIG_OFFSET {
        return i;
    }
    let (sig_size, ni2, tmp) = port::load_signature(buf, i);
    i = ni2;
    if sig_size == 0 {
        return i;
    }
    if i < buf.len() && buf[i] == b'\n' {
        i += 1;
    }
    if sig_size > 0 && (sig_offset as usize) + sig_size <= port::PHOTOREC_MAX_SIG_OFFSET as usize {
        // SAFETY: contrato C (malloc de libc).
        unsafe {
            let sig_ptr = malloc(sig_size) as *mut u8;
            if !sig_ptr.is_null() {
                std::ptr::copy_nonoverlapping(tmp.as_ptr(), sig_ptr, sig_size);
                let ext_ptr = buf.as_ptr().add(ext_start) as *const c_char;
                signature_insert_impl(ext_ptr, sig_offset, sig_ptr, sig_size as c_uint);
                register_header_check(
                    sig_offset,
                    sig_ptr.cast::<c_void>(),
                    sig_size as c_uint,
                    header_check_sig_impl,
                    file_stat,
                );
            }
        }
    }
    i
}

/// `parse_signature_file` (`src/file_sig.c:675`).
/// # Safety (C ABI): como parse_signature_line_impl.
unsafe fn parse_signature_file_impl(
    file_stat: *mut FileStat,
    buf: &mut [u8],
    mut i: usize,
) -> usize {
    while i < buf.len() && buf[i] != 0 {
        while i < buf.len() && buf[i] == b'#' {
            while i < buf.len() && buf[i] != 0 && buf[i] != b'\n' {
                i += 1;
            }
            if i >= buf.len() || buf[i] == 0 {
                return i;
            }
            i += 1;
        }
        while i < buf.len() && (buf[i] == b'\n' || buf[i] == b'\r') {
            i += 1;
        }
        // SAFETY: contrato C.
        unsafe {
            i = parse_signature_line_impl(file_stat, buf, i);
        }
    }
    i
}

/// `register_header_check_sig` (`src/file_sig.c:714`): lee el
/// fichero una sola vez (buffer estatico), parsea y avisa si
/// queda texto sin parsear.
/// # Safety (C ABI): `file_stat` valido.
pub unsafe extern "C" fn register_header_check_sig_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        if SIG_BUFFER.lock().map(|g| g.is_some()).unwrap_or(false) {
            return;
        }
        let handle = open_signature_file_impl();
        if handle.is_null() {
            return;
        }
        // fstat para el tamano (como el C sin FRAMAC)
        let fd = libc_fileno(handle);
        let mut stat_buf = [0u8; 144];
        if fd < 0 || libc_fstat(fd, stat_buf.as_mut_ptr().cast::<c_void>()) < 0 {
            libc_fclose(handle);
            return;
        }
        // st_size en x86_64 Linux = offset 48 (i64)
        let st_size = i64::from_le_bytes([
            stat_buf[48],
            stat_buf[49],
            stat_buf[50],
            stat_buf[51],
            stat_buf[52],
            stat_buf[53],
            stat_buf[54],
            stat_buf[55],
        ]);
        if st_size > 100 * 1024 * 1024 {
            libc_fclose(handle);
            return;
        }
        let buffer_size = if st_size < 0 { 0 } else { st_size as usize };
        let buffer = malloc(buffer_size + 1) as *mut u8;
        if buffer.is_null() {
            libc_fclose(handle);
            return;
        }
        if libc_fread(buffer.cast::<c_void>(), 1, buffer_size, handle) != buffer_size {
            libc_fclose(handle);
            free(buffer.cast::<c_void>());
            return;
        }
        libc_fclose(handle);
        *buffer.add(buffer_size) = 0;
        let slice = std::slice::from_raw_parts_mut(buffer, buffer_size + 1);
        let pos = parse_signature_file_impl(file_stat, slice, 0);
        if pos < slice.len() && slice[pos] != 0 {
            let _ = log_redirect(
                LOG_LEVEL_WARNING,
                b"Can't parse signature: %s\n\0".as_ptr() as *const c_char,
                slice.as_ptr().add(pos) as *const c_char,
            );
        }
        if let Ok(mut g) = SIG_BUFFER.lock() {
            *g = Some(slice.to_vec());
        }
        // El buffer crudo queda vivo (leak) como el C (static,
        // nunca liberado): las extensiones apuntan dentro.
    }
}

// SAFETY: ver nota de Sync.
#[cfg(not(feature = "shadow"))]
#[unsafe(no_mangle)]
pub static file_hint_sig: FileHint = FileHint {
    extension: c"custom".as_ptr(),
    description: c"Own custom signatures".as_ptr(),
    max_filesize: port::HINT_SIG.max_filesize,
    recover: port::HINT_SIG.recover,
    enable_by_default: port::HINT_SIG.enable_by_default,
    register_header_check: Some(register_header_check_sig_impl),
};

#[cfg(feature = "shadow")]
#[unsafe(no_mangle)]
pub static rust_anything_file_hint_sig_obj: FileHint = FileHint {
    extension: c"custom".as_ptr(),
    description: c"Own custom signatures".as_ptr(),
    max_filesize: port::HINT_SIG.max_filesize,
    recover: port::HINT_SIG.recover,
    enable_by_default: port::HINT_SIG.enable_by_default,
    register_header_check: Some(register_header_check_sig_impl),
};

/// Getter harness de `header_check_sig`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_sig() -> HeaderCheckFn {
    header_check_sig_impl
}

/// Getter harness del registro sig.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_register_header_check_sig(f: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe { register_header_check_sig_impl(f) };
}
