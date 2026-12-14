//! C ABI de `filegen.c`, escrita a mano (mismo patron que
//! `batch119-rs`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.
//!
//! Variante Linux del arbol (sin DISABLED_FOR_FRAMAC,
//! con HAVE_FTELLO/HAVE_FSEEKO). filename_convert es la
//! copia directa de la rama #else (no DJGPP/CYGWIN/APPLE).

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};
use std::sync::Mutex;

pub type FileRecovery = c_void;
pub type FileStat = c_void;

const FR_FILENAME: usize = 0;
const FR_FILENAME_LEN: usize = 2048;
const FR_LOCATION: usize = 2048;
const FR_FILE_STAT: usize = 2088;
const FR_HANDLE: usize = 2096;
const FR_TIME: usize = 2104;
const FR_FILE_SIZE: usize = 2112;
const FR_EXTENSION: usize = 2120;
const FR_MIN_FILESIZE: usize = 2128;
const FR_OFFSET_OK: usize = 2136;
const FR_OFFSET_ERROR: usize = 2144;
const FR_EXTRA: usize = 2152;
const FR_CALCULATED: usize = 2160;
const FR_DATA_CHECK: usize = 2168;
const FR_FILE_CHECK: usize = 2176;
const FR_FILE_RENAME: usize = 2184;
const FR_CHECKPOINT_OFFSET: usize = 2192;
const FR_CHECKPOINT_STATUS: usize = 2200;
const FR_BLOCKSIZE: usize = 2204;
const FR_FLAGS: usize = 2208;
const FR_DATA_CHECK_TMP: usize = 2212;
const LOC_LIST_NEXT: usize = 0;
const LOC_LIST_PREV: usize = 8;
const LOC_END: usize = 32;
const LOC_DATA: usize = 40;
const FC_VALUE: usize = 16;
const FC_LENGTH: usize = 24;
const FC_OFFSET: usize = 28;
const FC_HEADER_CHECK: usize = 32;
const FC_FILE_STAT: usize = 40;
const FC_SIZE: usize = 48;
const FCL_FILE_CHECKS: usize = 0;
const FCL_LIST: usize = 12288;
const FCL_OFFSET: usize = 12304;
const FCL_SIZE: usize = 12312;
const FS_HINT: usize = 8;
const FH_REGISTER: usize = 32;
const AD_LIST_NEXT: usize = 0;
const AD_LIST_PREV: usize = 8;
const AD_START: usize = 16;
const AD_END: usize = 24;
const NL_BARENL: u32 = 1;
const NL_CRLF: u32 = 2;
const NL_BARECR: u32 = 4;

static GPLS_NBR: Mutex<u64> = Mutex::new(0);
static OFFSET_SKIPPED_HEADER: Mutex<u64> = Mutex::new(0);

struct PlistState {
    head_next: usize,
    head_prev: usize,
}
static FILE_CHECK_PLIST: Mutex<PlistState> = Mutex::new(PlistState { head_next: 0, head_prev: 0 });
static FILE_CHECK_LIST_HEAD: Mutex<[usize; 2]> = Mutex::new([0, 0]);

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_info(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_error(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_warning(level: c_uint, fmt: *const c_char, ...);
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> c_int;
    fn memcpy(dst: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    fn strcpy(dst: *mut c_char, src: *const c_char) -> *mut c_char;
    fn strlen(s: *const c_char) -> usize;
    fn strcmp(a: *const c_char, b: *const c_char) -> c_int;
    fn strchr(s: *const c_char, c: c_int) -> *mut c_char;
    fn strrchr(s: *const c_char, c: c_int) -> *mut c_char;
    fn strncpy(dst: *mut c_char, src: *const c_char, n: usize) -> *mut c_char;
    fn rename(oldpath: *const c_char, newpath: *const c_char) -> c_int;
    fn isprint(c: c_int) -> c_int;
    fn isspace(c: c_int) -> c_int;
    fn ispunct(c: c_int) -> c_int;
    fn iscntrl(c: c_int) -> c_int;
    fn fseek(stream: *mut c_void, offset: i64, whence: c_int) -> c_int;
    fn fseeko(stream: *mut c_void, offset: i64, whence: c_int) -> c_int;
    fn ftello(stream: *const c_void) -> i64;
    fn ftell(stream: *const c_void) -> i64;
    fn fread(ptr: *mut c_void, size: usize, nmemb: usize, stream: *mut c_void) -> usize;
    fn mktime(tm: *mut c_void) -> i64;
}

type FileCheckFn = unsafe extern "C" fn(*mut FileRecovery);

unsafe fn w64(p: *mut u8, off: usize, v: u64) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut u64, v) }
}
unsafe fn wu32(p: *mut u8, off: usize, v: u32) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut u32, v) }
}
unsafe fn wi32(p: *mut u8, off: usize, v: i32) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut i32, v) }
}
unsafe fn r64(p: *const u8, off: usize) -> u64 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const u64).read_unaligned() }
}
unsafe fn rd_u32(p: *const u8, off: usize) -> u32 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const u32).read_unaligned() }
}
unsafe fn set_ptr(p: *mut u8, off: usize, v: usize) {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *mut usize).write_unaligned(v) }
}
unsafe fn get_ptr(p: *const u8, off: usize) -> usize {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const usize).read_unaligned() }
}
unsafe fn cstr_bytes(p: *const c_char) -> Vec<u8> {
    // SAFETY: cadena C valida.
    unsafe {
        let mut n = 0usize;
        while *p.add(n) != 0 {
            n += 1;
        }
        std::slice::from_raw_parts(p as *const u8, n).to_vec()
    }
}
unsafe fn my_fseek_impl(stream: *mut c_void, offset: i64, whence: c_int) -> c_int {
    // SAFETY: contrato C (HAVE_FSEEKO en Linux).
    unsafe {
        let res = fseeko(stream, offset, whence);
        if res >= 0 {
            return res;
        }
        fseek(stream, offset, whence)
    }
}
unsafe fn fc_entry(node: *const u8) -> *const u8 {
    // SAFETY: file_check_t.list es el primer campo.
    node
}
unsafe fn fc_len(node: *const u8) -> u32 {
    // SAFETY: offsets medidos.
    unsafe { rd_u32(node, FC_LENGTH) }
}
unsafe fn fc_off(node: *const u8) -> u32 {
    // SAFETY: offsets medidos.
    unsafe { rd_u32(node, FC_OFFSET) }
}
unsafe fn fc_val_bytes(node: *const u8) -> Vec<u8> {
    // SAFETY: value es un puntero a bytes de length.
    unsafe {
        let p = get_ptr(node, FC_VALUE);
        let n = fc_len(node) as usize;
        if p == 0 || n == 0 {
            Vec::new()
        } else {
            std::slice::from_raw_parts(p as *const u8, n).to_vec()
        }
    }
}
unsafe fn file_check_cmp_impl(a: *const c_void, b: *const c_void) -> c_int {
    // SAFETY: contrato C (file_check_cmp estatica, sin FramaC).
    unsafe {
        let an = a as *const u8;
        let bn = b as *const u8;
        let av = fc_val_bytes(an);
        let bv = fc_val_bytes(bn);
        port::file_check_cmp(fc_len(an), fc_off(an), &av, fc_len(bn), fc_off(bn), &bv)
    }
}
/// Wrapper C-ABI para el comparador (td_list_add_sorted).
/// # Safety (C ABI): nodos file_check validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_check_cmp_wrap(a: *const c_void, b: *const c_void) -> c_int {
    // SAFETY: contrato C.
    unsafe { file_check_cmp_impl(a, b) }
}
unsafe fn td_list_add_sorted_impl(
    newe: *mut u8,
    head: *mut u8,
    compar: unsafe extern "C" fn(*const c_void, *const c_void) -> c_int,
) {
    // SAFETY: contrato C (td_list_add_sorted de list_add_sorted.h:
    // inserta antes del primer elemento con comparacion <0, si no al final).
    unsafe {
        let mut pos = (head.add(0) as *const usize).read_unaligned() as *mut u8;
        while pos != head {
            if compar(newe as *const c_void, pos as *const c_void) < 0 {
                break;
            }
            pos = (pos.add(0) as *const usize).read_unaligned() as *mut u8;
        }
        if pos != head {
            let prev = (pos.add(8) as *const usize).read_unaligned() as *mut u8;
            (newe.add(0) as *mut usize).write_unaligned(pos as usize);
            (newe.add(8) as *mut usize).write_unaligned(prev as usize);
            (pos.add(8) as *mut usize).write_unaligned(newe as usize);
            (prev.add(0) as *mut usize).write_unaligned(newe as usize);
        } else {
            // td_list_add_tail
            let prev = (head.add(8) as *const usize).read_unaligned() as *mut u8;
            (newe.add(0) as *mut usize).write_unaligned(head as usize);
            (newe.add(8) as *mut usize).write_unaligned(prev as usize);
            (head.add(8) as *mut usize).write_unaligned(newe as usize);
            (prev.add(0) as *mut usize).write_unaligned(newe as usize);
        }
    }
}
unsafe fn td_list_del_impl(node: *mut u8) {
    // SAFETY: contrato C (td_list_del).
    unsafe {
        let next = (node.add(0) as *const usize).read_unaligned() as *mut u8;
        let prev = (node.add(8) as *const usize).read_unaligned() as *mut u8;
        (prev.add(0) as *mut usize).write_unaligned(next as usize);
        (next.add(8) as *mut usize).write_unaligned(prev as usize);
    }
}
unsafe fn file_check_add_tail_impl(file_check_new: *mut u8, pos: *mut u8) {
    // SAFETY: contrato C (file_check_add_tail estatica).
    unsafe {
        let tmp = if fc_len(file_check_new) == 0 {
            0usize
        } else {
            let v = get_ptr(file_check_new, FC_VALUE);
            if v == 0 { 0 } else { *(v as *const u8) as usize }
        };
        let newe = malloc(FCL_SIZE) as *mut u8;
        if newe.is_null() {
            return;
        }
        std::ptr::write_bytes(newe, 0, FCL_SIZE);
        wu32(newe, FCL_OFFSET, fc_off(file_check_new));
        for i in 0..256 {
            let base = newe.add(FCL_FILE_CHECKS + i * FC_SIZE);
            (base.add(0) as *mut usize).write_unaligned(base as usize);
            (base.add(8) as *mut usize).write_unaligned(base as usize);
        }
        // td_list_add_tail(&file_check_new->list, &newe->file_checks[tmp].list)
        let head_tmp = newe.add(FCL_FILE_CHECKS + tmp * FC_SIZE);
        {
            let prev = (head_tmp.add(8) as *const usize).read_unaligned() as *mut u8;
            (file_check_new.add(0) as *mut usize).write_unaligned(head_tmp as usize);
            (file_check_new.add(8) as *mut usize).write_unaligned(prev as usize);
            (head_tmp.add(8) as *mut usize).write_unaligned(file_check_new as usize);
            (prev.add(0) as *mut usize).write_unaligned(file_check_new as usize);
        }
        // td_list_add_tail(&newe->list, &pos->list)
        {
            let prev = (pos.add(FCL_LIST + 8) as *const usize).read_unaligned() as *mut u8;
            let node = newe.add(FCL_LIST);
            (node.add(0) as *mut usize).write_unaligned(pos.add(FCL_LIST) as usize);
            (node.add(8) as *mut usize).write_unaligned(prev as usize);
            (pos.add(FCL_LIST + 8) as *mut usize).write_unaligned(node as usize);
            (prev.add(0) as *mut usize).write_unaligned(node as usize);
        }
    }
}
unsafe fn index_header_check_aux_impl(file_check_new: *mut u8) {
    // SAFETY: contrato C (index_header_check_aux estatica).
    unsafe {
        let _ = fcl_head_ptr();
        if fc_len(file_check_new) > 0 {
            let new_off = fc_off(file_check_new);
            let new_len = fc_len(file_check_new);
            let val_ptr = get_ptr(file_check_new, FC_VALUE);
            let mut guard = FILE_CHECK_LIST_HEAD.lock().unwrap();
            let head = guard[0] as *mut u8;
            if !head.is_null() {
                let mut tmp = (head.add(FCL_LIST) as *const usize).read_unaligned() as *mut u8;
                loop {
                    if tmp == head.add(FCL_LIST) {
                        break;
                    }
                    let pos = (tmp as usize - FCL_LIST) as *mut u8;
                    let pos_off = rd_u32(pos, FCL_OFFSET);
                    if pos_off >= new_off && pos_off < new_off + new_len {
                        let idx = if val_ptr == 0 {
                            0
                        } else {
                            *(val_ptr as *const u8).add((pos_off - new_off) as usize) as usize
                        };
                        let sub = pos.add(FCL_FILE_CHECKS + idx * FC_SIZE);
                        td_list_add_sorted_impl(file_check_new, sub, file_check_cmp_wrap);
                        return;
                    }
                    if pos_off > new_off {
                        file_check_add_tail_impl(file_check_new, pos);
                        return;
                    }
                    tmp = (tmp.add(0) as *const usize).read_unaligned() as *mut u8;
                }
            }
        }
        // file_check_add_tail(file_check_new, &file_check_list)
        let head = FILE_CHECK_LIST_HEAD.lock().unwrap()[0] as *mut u8;
        file_check_add_tail_impl(file_check_new, head);
    }
}
unsafe fn index_header_check_impl() -> c_uint {
    // SAFETY: contrato C (index_header_check estatica).
    unsafe {
        let mut nbr: c_uint = 0;
        let mut guard = FILE_CHECK_PLIST.lock().unwrap();
        let head = guard.head_next as *mut u8;
        if head.is_null() {
            return 0;
        }
        // Recorre en reversa con seguridad (prev-safe): desde prev hacia head.
        let mut tmp = (head.add(8) as *const usize).read_unaligned() as *mut u8;
        while tmp != head {
            let prev = (tmp.add(8) as *const usize).read_unaligned() as *mut u8;
            td_list_del_impl(tmp);
            // libera el Mutex antes de indexar (evita re-entrada)
            drop(guard);
            index_header_check_aux_impl(tmp);
            nbr += 1;
            guard = FILE_CHECK_PLIST.lock().unwrap();
            tmp = prev;
        }
        nbr
    }
}
unsafe fn plist_head_ptr() -> *mut u8 {
    // SAFETY: inicializacion perezosa de la cabeza estatica.
    unsafe {
        static mut HEAD: [u8; 16] = [0; 16];
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| {
            let h = std::ptr::addr_of_mut!(HEAD) as *mut u8;
            (h.add(0) as *mut usize).write_unaligned(h as usize);
            (h.add(8) as *mut usize).write_unaligned(h as usize);
            let mut g = FILE_CHECK_PLIST.lock().unwrap();
            g.head_next = h as usize;
            g.head_prev = h as usize;
        });
        std::ptr::addr_of_mut!(HEAD) as *mut u8
    }
}
unsafe fn fcl_head_ptr() -> *mut u8 {
    // SAFETY: inicializacion perezosa de file_check_list estatica.
    unsafe {
        static mut HEAD: [u8; 12312] = [0; 12312];
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| {
            let h = std::ptr::addr_of_mut!(HEAD) as *mut u8;
            (h.add(FCL_LIST) as *mut usize).write_unaligned(h.add(FCL_LIST) as usize);
            (h.add(FCL_LIST + 8) as *mut usize).write_unaligned(h.add(FCL_LIST) as usize);
            let mut g = FILE_CHECK_LIST_HEAD.lock().unwrap();
            g[0] = h as usize;
            g[1] = h.add(FCL_LIST) as usize;
        });
        std::ptr::addr_of_mut!(HEAD) as *mut u8
    }
}
/// `register_header_check` (`src/filegen.c`).
/// # Safety (C ABI): value/header_check/file_stat validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn register_header_check_impl(
    offset: c_uint,
    value: *const c_void,
    length: c_uint,
    header_check: *mut c_void,
    file_stat: *mut c_void,
) {
    // SAFETY: contrato C.
    unsafe {
        let fc = malloc(FC_SIZE) as *mut u8;
        if fc.is_null() {
            return;
        }
        set_ptr(fc, FC_VALUE, value as usize);
        wu32(fc, FC_LENGTH, length);
        wu32(fc, FC_OFFSET, offset);
        set_ptr(fc, FC_HEADER_CHECK, header_check as usize);
        set_ptr(fc, FC_FILE_STAT, file_stat as usize);
        let head = plist_head_ptr();
        td_list_add_sorted_impl(fc, head, file_check_cmp_wrap);
    }
}
/// `free_header_check` (`src/filegen.c`).
/// # Safety (C ABI): puro sobre el estado global.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn free_header_check_impl() {
    // SAFETY: contrato C.
    unsafe {
        let head = fcl_head_ptr();
        let mut tmpl = (head.add(FCL_LIST) as *const usize).read_unaligned() as *mut u8;
        while tmpl != head.add(FCL_LIST) {
            let next = (tmpl.add(0) as *const usize).read_unaligned() as *mut u8;
            let pos = (tmpl as usize - FCL_LIST) as *mut u8;
            for i in 0..256 {
                let sub_head = pos.add(FCL_FILE_CHECKS + i * FC_SIZE);
                let mut tmp = (sub_head.add(0) as *const usize).read_unaligned() as *mut u8;
                while tmp != sub_head {
                    let n2 = (tmp.add(0) as *const usize).read_unaligned() as *mut u8;
                    td_list_del_impl(tmp);
                    libc_free(tmp.cast::<c_void>());
                    tmp = n2;
                }
            }
            td_list_del_impl(tmpl);
            libc_free(pos.cast::<c_void>());
            tmpl = next;
        }
    }
}
/// `file_allow_nl` (`src/filegen.c`).
/// # Safety (C ABI): file_recovery valido con handle FILE*.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_allow_nl_impl(file_recovery: *mut FileRecovery, nl_mode: c_uint) {
    // SAFETY: contrato C.
    unsafe {
        let base = file_recovery as *mut u8;
        let file_size = r64(base, FR_FILE_SIZE);
        if file_size >= 0x8000_0000_0000_0000 - 2 {
            return;
        }
        let handle = get_ptr(base, FR_HANDLE) as *mut c_void;
        if handle.is_null() {
            return;
        }
        if my_fseek_impl(handle, file_size as i64, 0) < 0 {
            return;
        }
        let mut buffer = [0u8; 4096];
        let taille = fread(buffer.as_mut_ptr() as *mut c_void, 1, 4096, handle) as i64;
        if taille > 0 && buffer[0] == b'\n' && nl_mode & NL_BARENL == NL_BARENL {
            w64(base, FR_FILE_SIZE, file_size + 1);
        } else if taille > 1 && buffer[0] == b'\r' && buffer[1] == b'\n' && nl_mode & NL_CRLF == NL_CRLF {
            w64(base, FR_FILE_SIZE, file_size + 2);
        } else if taille > 0 && buffer[0] == b'\r' && nl_mode & NL_BARECR == NL_BARECR {
            w64(base, FR_FILE_SIZE, file_size + 1);
        }
    }
}
unsafe fn file_rsearch_impl(handle: *mut c_void, mut offset: u64, footer: *const c_void, footer_length: c_uint) -> u64 {
    // SAFETY: contrato C (file_rsearch estatica en este fichero... es no estatica).
    unsafe {
        let mut buffer = [0u8; 8192];
        let fl = footer_length as usize;
        if fl > 1 {
            // memset(&buffer[4096],0,footer_length-1)
            for i in 0..(fl - 1) {
                buffer[4096 + i] = 0;
            }
        }
        loop {
            if offset <= 4096 {
                offset = 0;
            } else if offset % 4096 == 0 {
                offset -= 4096;
            } else {
                offset -= offset % 4096;
            }
            if my_fseek_impl(handle, offset as i64, 0) < 0 {
                return 0;
            }
            let taille = fread(buffer.as_mut_ptr() as *mut c_void, 1, 4096, handle) as i64;
            if taille <= 0 {
                return 0;
            }
            let mut i = taille - 1;
            while i >= 0 {
                let iu = i as usize;
                if buffer[iu] == *(footer as *const u8)
                    && memcmp(buffer.as_ptr().add(iu) as *const c_void, footer, fl) == 0
                {
                    return offset + iu as u64;
                }
                i -= 1;
            }
            if fl > 1 {
                memcpy(buffer.as_mut_ptr().add(4096) as *mut c_void, buffer.as_ptr() as *const c_void, fl - 1);
            }
            if offset == 0 {
                break;
            }
        }
        0
    }
}
/// `file_rsearch` (`src/filegen.c`).
/// # Safety (C ABI): handle FILE* valido; footer legible.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_rsearch_impl_pub(handle: *mut c_void, offset: u64, footer: *const c_void, footer_length: c_uint) -> u64 {
    // SAFETY: contrato C.
    unsafe { file_rsearch_impl(handle, offset, footer, footer_length) }
}
/// `file_search_footer` (`src/filegen.c`).
/// # Safety (C ABI): file_recovery valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_search_footer_impl(
    file_recovery: *mut FileRecovery,
    footer: *const c_void,
    footer_length: c_uint,
    extra_length: c_uint,
) {
    // SAFETY: contrato C.
    unsafe {
        let base = file_recovery as *mut u8;
        if footer_length == 0 || r64(base, FR_FILE_SIZE) <= extra_length as u64 {
            return;
        }
        let handle = get_ptr(base, FR_HANDLE) as *mut c_void;
        let start = r64(base, FR_FILE_SIZE) - extra_length as u64;
        let found = file_rsearch_impl(handle, start, footer, footer_length);
        w64(base, FR_FILE_SIZE, found);
        if found > 0 {
            w64(base, FR_FILE_SIZE, found + footer_length as u64 + extra_length as u64);
        }
    }
}
/// `data_check_size` (`src/filegen.c`).
/// # Safety (C ABI): file_recovery valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn data_check_size_impl(
    _buffer: *const u8,
    buffer_size: c_uint,
    file_recovery: *const FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let base = file_recovery as *const u8;
        port::data_check_size(r64(base, FR_FILE_SIZE), buffer_size, r64(base, FR_CALCULATED))
    }
}
/// `file_check_size` (`src/filegen.c`).
/// # Safety (C ABI): file_recovery valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_check_size_impl(file_recovery: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let base = file_recovery as *mut u8;
        let fs = r64(base, FR_FILE_SIZE);
        let calc = r64(base, FR_CALCULATED);
        if fs < calc {
            w64(base, FR_FILE_SIZE, 0);
        } else {
            w64(base, FR_FILE_SIZE, calc);
        }
    }
}
/// `file_check_size_min` (`src/filegen.c`).
/// # Safety (C ABI): file_recovery valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_check_size_min_impl(file_recovery: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let base = file_recovery as *mut u8;
        if r64(base, FR_FILE_SIZE) < r64(base, FR_CALCULATED) {
            w64(base, FR_FILE_SIZE, 0);
        }
    }
}
/// `file_check_size_max` (`src/filegen.c`).
/// # Safety (C ABI): file_recovery valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_check_size_max_impl(file_recovery: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let base = file_recovery as *mut u8;
        let calc = r64(base, FR_CALCULATED);
        if r64(base, FR_FILE_SIZE) > calc {
            w64(base, FR_FILE_SIZE, calc);
        }
    }
}
/// `reset_file_recovery` (`src/filegen.c`).
/// # Safety (C ABI): file_recovery valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reset_file_recovery_impl(file_recovery: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let base = file_recovery as *mut u8;
        *base.add(FR_FILENAME) = 0;
        w64(base, FR_TIME, 0);
        set_ptr(base, FR_FILE_STAT, 0);
        set_ptr(base, FR_HANDLE, 0);
        w64(base, FR_FILE_SIZE, 0);
        let loc = base.add(FR_LOCATION);
        (loc.add(LOC_LIST_PREV) as *mut usize).write_unaligned(loc as usize);
        (loc.add(LOC_LIST_NEXT) as *mut usize).write_unaligned(loc as usize);
        w64(loc, LOC_END, 0);
        w64(loc, LOC_DATA, 0);
        set_ptr(base, FR_EXTENSION, 0);
        w64(base, FR_MIN_FILESIZE, 0);
        w64(base, FR_CALCULATED, 0);
        set_ptr(base, FR_DATA_CHECK, 0);
        set_ptr(base, FR_FILE_CHECK, 0);
        set_ptr(base, FR_FILE_RENAME, 0);
        w64(base, FR_OFFSET_ERROR, 0);
        w64(base, FR_OFFSET_OK, 0);
        wi32(base, FR_CHECKPOINT_STATUS, 0);
        w64(base, FR_CHECKPOINT_OFFSET, 0);
        wu32(base, FR_FLAGS, 0);
        w64(base, FR_EXTRA, 0);
        wi32(base, FR_DATA_CHECK_TMP, 0);
    }
}
unsafe fn init_file_stats_impl(files_enable: *mut c_void) -> *mut c_void {
    // SAFETY: contrato C (init_file_stats).
    unsafe {
        let mut enable_count: usize = 1;
        let mut fe = files_enable as *const u8;
        let mut hint = get_ptr(fe, 0);
        while hint != 0 {
            let enable = (fe.add(8) as *const u64).read_unaligned();
            let reg = get_ptr(hint as *const u8, FH_REGISTER);
            if enable > 0 && reg != 0 {
                enable_count += 1;
            }
            fe = fe.add(16);
            hint = get_ptr(fe, 0);
        }
        let file_stats = malloc(enable_count * 16) as *mut u8;
        if file_stats.is_null() {
            return std::ptr::null_mut();
        }
        std::ptr::write_bytes(file_stats, 0, enable_count * 16);
        let mut i = 0usize;
        let mut fe = files_enable as *const u8;
        let mut hint = get_ptr(fe, 0);
        while hint != 0 {
            let enable = (fe.add(8) as *const u64).read_unaligned();
            let reg = get_ptr(hint as *const u8, FH_REGISTER);
            if enable > 0 && reg != 0 {
                let slot = file_stats.add(i * 16);
                set_ptr(slot, FS_HINT, hint);
                let reg_fn: unsafe extern "C" fn(*mut c_void) = std::mem::transmute(reg);
                reg_fn(slot as *mut c_void);
                i += 1;
            }
            fe = fe.add(16);
            hint = get_ptr(fe, 0);
        }
        let sign_nbr = index_header_check_impl();
        set_ptr(file_stats.add((enable_count - 1) * 16), FS_HINT, 0);
        log_info(8, c"%u first-level signatures enabled\n".as_ptr(), sign_nbr);
        file_stats as *mut c_void
    }
}
/// `init_file_stats` (`src/filegen.c`).
/// # Safety (C ABI): files_enable valido (terminado en hint NULL).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_file_stats_impl_pub(files_enable: *mut c_void) -> *mut c_void {
    // SAFETY: contrato C.
    unsafe { init_file_stats_impl(files_enable) }
}
unsafe fn file_rename_aux_impl(file_recovery: *mut FileRecovery, new_ext: *const c_char) -> c_int {
    // SAFETY: contrato C (file_rename_aux estatica).
    unsafe {
        let base = file_recovery as *mut u8;
        let filename_ptr = base.add(FR_FILENAME) as *const c_char;
        let len = strlen(filename_ptr) + 1 + strlen(new_ext) + 1;
        if len > FR_FILENAME_LEN {
            return -1;
        }
        let mut new_filename = [0u8; 2048];
        memcpy(new_filename.as_mut_ptr() as *mut c_void, filename_ptr.cast::<c_void>(), FR_FILENAME_LEN);
        let mut dst_dir_sep = strrchr(new_filename.as_ptr() as *const c_char, b'/' as c_int);
        if dst_dir_sep.is_null() {
            dst_dir_sep = new_filename.as_mut_ptr().cast::<c_char>();
        }
        let mut dst = dst_dir_sep;
        while *dst != b'.' as c_char && *dst != 0 {
            dst = dst.add(1);
        }
        *dst = b'.' as c_char;
        dst = dst.add(1);
        strcpy(dst, new_ext);
        let new_len = strlen(new_filename.as_ptr() as *const c_char);
        if new_len >= FR_FILENAME_LEN {
            return -1;
        }
        if rename(filename_ptr, new_filename.as_ptr() as *const c_char) < 0 {
            return -1;
        }
        memcpy(filename_ptr.cast_mut().cast::<c_void>(), new_filename.as_ptr().cast::<c_void>(), FR_FILENAME_LEN);
        0
    }
}
unsafe fn file_rename_impl_inner(
    filename: *mut c_char,
    buffer: *const c_void,
    buffer_size: c_int,
    offset: c_int,
    new_ext: *const c_char,
    append_original_ext: c_int,
) -> c_int {
    // SAFETY: contrato C (_file_rename estatica, Linux).
    unsafe {
        if buffer_size < 0 || offset < 0 || offset >= buffer_size {
            return -1;
        }
        let src_len = strlen(filename);
        let mut len = src_len + 1 + (buffer_size - offset) as usize + 1;
        if !new_ext.is_null() {
            len += strlen(new_ext) + 1;
        }
        let new_filename = malloc(len) as *mut c_char;
        if new_filename.is_null() {
            return -1;
        }
        let mut dst = new_filename;
        let mut directory_sep = dst;
        let mut src = filename;
        let mut ext: *const c_char = std::ptr::null();
        while *src != 0 {
            if *src == b'/' as c_char {
                directory_sep = dst;
                ext = std::ptr::null();
            }
            if *src == b'.' as c_char {
                ext = src;
            }
            *dst = *src;
            dst = dst.add(1);
            src = src.add(1);
        }
        *dst = 0;
        let mut dst2 = directory_sep;
        while *dst2 != b'.' as c_char && *dst2 != 0 {
            dst2 = dst2.add(1);
        }
        {
            let dst_old = dst2;
            let mut ok: c_int = 0;
            let mut bad: c_int = 0;
            *dst2 = b'_' as c_char;
            dst2 = dst2.add(1);
            let buf = buffer as *const u8;
            let mut off = offset;
            while off < buffer_size {
                let c = buf.add(off as usize).read() as c_char;
                if c == 0 {
                    break;
                }
                match c as u8 {
                    b'/' | b'\\' | b':' | b'*' | b'<' | b'>' | b'|' | b'\'' => {
                        if *dst2.sub(1) != b'_' as c_char {
                            *dst2 = b'_' as c_char;
                            dst2 = dst2.add(1);
                        }
                        bad += 1;
                    }
                    _ => {
                        let ci = c as c_int;
                        if isprint(ci) != 0 && isspace(ci) == 0 && ispunct(ci) == 0 && iscntrl(ci) == 0 {
                            *dst2 = c;
                            dst2 = dst2.add(1);
                            ok += 1;
                        } else {
                            if *dst2.sub(1) != b'_' as c_char {
                                *dst2 = b'_' as c_char;
                                dst2 = dst2.add(1);
                            }
                            bad += 1;
                        }
                    }
                }
                off += 1;
            }
            if ok <= bad {
                dst2 = dst_old;
            } else {
                while dst2 > dst_old && *dst2.sub(1) == b'_' as c_char {
                    dst2 = dst2.sub(1);
                }
            }
        }
        if !new_ext.is_null() {
            *dst2 = b'.' as c_char;
            dst2 = dst2.add(1);
            strcpy(dst2, new_ext);
        } else if append_original_ext > 0 && !ext.is_null() {
            strcpy(dst2, ext);
        }
        let nlen = strlen(new_filename);
        if nlen < 2048 && rename(filename, new_filename) == 0 {
            strcpy(filename, new_filename);
            libc_free(new_filename.cast::<c_void>());
            return 0;
        }
        libc_free(new_filename.cast::<c_void>());
        -1
    }
}
/// `file_rename` (`src/filegen.c`).
/// # Safety (C ABI): file_recovery/buffer validos segun contrato C.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_rename_impl(
    file_recovery: *mut FileRecovery,
    buffer: *const c_void,
    buffer_size: c_int,
    offset: c_int,
    new_ext: *const c_char,
    append_original_ext: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let base = file_recovery as *mut u8;
        if *base.add(FR_FILENAME) == 0 {
            return 0;
        }
        let filename_ptr = base.add(FR_FILENAME) as *mut c_char;
        if !buffer.is_null()
            && offset >= 0
            && offset < buffer_size
            && file_rename_impl_inner(filename_ptr, buffer, buffer_size, offset, new_ext, append_original_ext) == 0
        {
            return 0;
        }
        if new_ext.is_null() {
            return 0;
        }
        file_rename_aux_impl(file_recovery, new_ext)
    }
}
unsafe fn file_rename_unicode_impl_inner(
    file_recovery: *mut FileRecovery,
    buffer: *const c_void,
    buffer_size: c_int,
    offset: c_int,
    new_ext: *const c_char,
    append_original_ext: c_int,
) -> c_int {
    // SAFETY: contrato C (_file_rename_unicode estatica, Linux).
    unsafe {
        if buffer_size < 0 || offset < 0 || offset >= buffer_size {
            return -1;
        }
        let base = file_recovery as *mut u8;
        let src = base.add(FR_FILENAME) as *const c_char;
        let mut src_ext = src;
        let mut len = strlen(src) + 1 + (buffer_size - offset) as usize;
        if !new_ext.is_null() {
            len += strlen(new_ext);
        }
        let new_filename = malloc(len + 1) as *mut c_char;
        if new_filename.is_null() {
            return -1;
        }
        let mut dst = new_filename;
        let mut dst_dir_sep = dst;
        let mut s = src;
        while *s != 0 {
            if *s == b'/' as c_char {
                dst_dir_sep = dst;
            }
            if *s == b'.' as c_char {
                src_ext = s;
            }
            *dst = *s;
            dst = dst.add(1);
            s = s.add(1);
        }
        *dst = 0;
        let mut d = dst_dir_sep;
        while *d != b'.' as c_char && *d != 0 {
            d = d.add(1);
        }
        {
            let dst_old = d;
            let mut ok: c_int = 0;
            let mut bad: c_int = 0;
            *d = b'_' as c_char;
            d = d.add(1);
            let buf = buffer as *const u8;
            let mut off = offset;
            let mut p = buf.add(off as usize);
            while off < buffer_size && *p != 0 {
                let ch = *p;
                match ch {
                    b'/' | b'\\' | b':' | b'*' | b'<' | b'>' | b'|' | b'\'' => {
                        if *d.sub(1) != b'_' as c_char {
                            *d = b'_' as c_char;
                            d = d.add(1);
                        }
                        bad += 1;
                    }
                    _ => {
                        let ci = ch as c_int;
                        if isprint(ci) != 0 && isspace(ci) == 0 && ispunct(ci) == 0 && iscntrl(ci) == 0 {
                            *d = ch as c_char;
                            d = d.add(1);
                            ok += 1;
                        } else {
                            if *d.sub(1) != b'_' as c_char {
                                *d = b'_' as c_char;
                                d = d.add(1);
                            }
                            bad += 1;
                        }
                    }
                }
                off += 2;
                p = p.add(2);
            }
            if ok <= bad {
                d = dst_old;
            } else {
                while d > dst_old && *d.sub(1) == b'_' as c_char {
                    d = d.sub(1);
                }
            }
        }
        if !new_ext.is_null() {
            *d = b'.' as c_char;
            d = d.add(1);
            let mut s2 = new_ext;
            while *s2 != 0 {
                *d = *s2;
                d = d.add(1);
                s2 = s2.add(1);
            }
        } else if append_original_ext > 0 {
            let mut s3 = src_ext;
            while *s3 != 0 {
                *d = *s3;
                d = d.add(1);
                s3 = s3.add(1);
            }
        }
        *d = 0;
        let filename_ptr = base.add(FR_FILENAME) as *mut c_char;
        if strlen(new_filename) < FR_FILENAME_LEN && rename(filename_ptr, new_filename) == 0 {
            strcpy(filename_ptr, new_filename);
            libc_free(new_filename.cast::<c_void>());
            return 0;
        }
        libc_free(new_filename.cast::<c_void>());
        -1
    }
}
/// `file_rename_unicode` (`src/filegen.c`).
/// # Safety (C ABI): segun contrato C.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_rename_unicode_impl(
    file_recovery: *mut FileRecovery,
    buffer: *const c_void,
    buffer_size: c_int,
    offset: c_int,
    new_ext: *const c_char,
    append_original_ext: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        if !buffer.is_null()
            && offset >= 0
            && offset < buffer_size
            && file_rename_unicode_impl_inner(file_recovery, buffer, buffer_size, offset, new_ext, append_original_ext) == 0
        {
            return 0;
        }
        if new_ext.is_null() {
            return 0;
        }
        file_rename_aux_impl(file_recovery, new_ext)
    }
}
/// `header_ignored_cond_reset` (`src/filegen.c`).
/// # Safety (C ABI): puro.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn header_ignored_cond_reset_impl(start: u64, end: u64) {
    let mut g = OFFSET_SKIPPED_HEADER.lock().unwrap();
    if start <= *g && *g <= end {
        *g = 0;
    }
}
/// `header_ignored_adv` (`src/filegen.c`).
/// # Safety (C ABI): file_recovery/file_recovery_new validos (assert no nulo).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn header_ignored_adv_impl(
    file_recovery: *const FileRecovery,
    file_recovery_new: *const FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let fc_ptr = get_ptr(file_recovery as *const u8, FR_FILE_CHECK);
        if fc_ptr == 0 {
            log_warning(64, c"header_ignored_adv: file_check==NULL\n".as_ptr());
            return 1;
        }
        let handle = get_ptr(file_recovery as *const u8, FR_HANDLE) as *mut c_void;
        let new_start = r64(file_recovery_new as *const u8, FR_LOCATION + 16);
        if handle.is_null() {
            let mut g = OFFSET_SKIPPED_HEADER.lock().unwrap();
            if new_start < *g || *g == 0 {
                *g = new_start;
            }
            return 0;
        }
        let mut fr_test = vec![0u8; 2216];
        memcpy(fr_test.as_mut_ptr() as *mut c_void, file_recovery as *const c_void, 2216);
        let mut offset = ftello(handle);
        if offset < 0 {
            offset = ftell(handle);
        }
        let f: FileCheckFn = std::mem::transmute(fc_ptr);
        f(fr_test.as_mut_ptr() as *mut FileRecovery);
        if my_fseek_impl(handle, offset, 0) < 0 {
            log_error(128, c"BUG in header_ignored_adv: my_fseek() failed\n".as_ptr());
            return 1;
        }
        if r64(fr_test.as_ptr(), FR_FILE_SIZE) > 0 {
            return 1;
        }
        let mut g = OFFSET_SKIPPED_HEADER.lock().unwrap();
        if new_start < *g || *g == 0 {
            *g = new_start;
        }
        0
    }
}
/// `header_ignored` (`src/filegen.c`).
/// # Safety (C ABI): file_recovery_new puede ser nulo.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn header_ignored_impl(file_recovery_new: *const FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        if file_recovery_new.is_null() {
            *OFFSET_SKIPPED_HEADER.lock().unwrap() = 0;
            return;
        }
        let new_start = r64(file_recovery_new as *const u8, FR_LOCATION + 16);
        let mut g = OFFSET_SKIPPED_HEADER.lock().unwrap();
        if new_start < *g || *g == 0 {
            *g = new_start;
        }
    }
}
/// `get_prev_location_smart` (`src/filegen.c`).
/// # Safety (C ABI): list_search_space/current_search_space/offset validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_prev_location_smart_impl(
    list_search_space: *const c_void,
    current_search_space: *mut *mut c_void,
    offset: *mut u64,
    prev_location: u64,
) {
    // SAFETY: contrato C.
    unsafe {
        let mut file_space = (*current_search_space) as *const u8;
        {
            let g = OFFSET_SKIPPED_HEADER.lock().unwrap();
            if *g == 0 {
                return;
            }
        }
        *GPLS_NBR.lock().unwrap() += 1;
        loop {
            // td_list_prev_entry: nodo = prev - offsetof(alloc_data_t,list)=prev
            file_space = (file_space.add(AD_LIST_PREV) as *const usize).read_unaligned() as *const u8;
            if file_space == list_search_space as *const u8 {
                break;
            }
            let skipped = *OFFSET_SKIPPED_HEADER.lock().unwrap();
            let start = r64(file_space, AD_START);
            let end = r64(file_space, AD_END);
            if start <= skipped && skipped < end {
                *current_search_space = file_space as *mut c_void;
                *offset = skipped;
                *OFFSET_SKIPPED_HEADER.lock().unwrap() = 0;
                return;
            }
            if start < prev_location {
                break;
            }
        }
        loop {
            file_space = (file_space.add(AD_LIST_PREV) as *const usize).read_unaligned() as *const u8;
            if file_space == list_search_space as *const u8 {
                *OFFSET_SKIPPED_HEADER.lock().unwrap() = 0;
                return;
            }
            *current_search_space = file_space as *mut c_void;
            let skipped = *OFFSET_SKIPPED_HEADER.lock().unwrap();
            let start = r64(file_space, AD_START);
            if start < skipped {
                *offset = skipped;
                *OFFSET_SKIPPED_HEADER.lock().unwrap() = 0;
                return;
            }
            *offset = start;
        }
    }
}
/// `my_fseek` (`src/filegen.c`).
/// # Safety (C ABI): stream FILE* valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn my_fseek_impl_pub(stream: *mut c_void, offset: i64, whence: c_int) -> c_int {
    // SAFETY: contrato C.
    unsafe { my_fseek_impl(stream, offset, whence) }
}
unsafe fn mktime_from_fields(
    sec: i32, min: i32, hour: i32, mday: i32, mon: i32, year: i32,
) -> i64 {
    // SAFETY: struct tm en Linux: int sec,min,hour,mday,mon,year,wday,yday,isdst + long gmtoff + ptr zone.
    unsafe {
        let mut tm = [0u8; 64];
        (tm.as_mut_ptr().add(0) as *mut i32).write_unaligned(sec);
        (tm.as_mut_ptr().add(4) as *mut i32).write_unaligned(min);
        (tm.as_mut_ptr().add(8) as *mut i32).write_unaligned(hour);
        (tm.as_mut_ptr().add(12) as *mut i32).write_unaligned(mday);
        (tm.as_mut_ptr().add(16) as *mut i32).write_unaligned(mon);
        (tm.as_mut_ptr().add(20) as *mut i32).write_unaligned(year);
        (tm.as_mut_ptr().add(36) as *mut i32).write_unaligned(-1);
        mktime(tm.as_mut_ptr() as *mut c_void)
    }
}
/// `get_time_from_YYMMDDHHMMSS` (`src/filegen.c`).
/// # Safety (C ABI): date_asc valido con >=12 caracteres.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_time_from_YYMMDDHHMMSS_impl(date_asc: *const c_char) -> i64 {
    // SAFETY: contrato C.
    unsafe {
        let d = |i: usize| -> i32 { (*date_asc.add(i) as u8 as i32) - ('0' as i32) };
        let sec = d(10) * 10 + d(11);
        let min = d(8) * 10 + d(9);
        let hour = d(6) * 10 + d(7);
        let mday = d(4) * 10 + d(5);
        let mon = d(2) * 10 + d(3) - 1;
        let mut year = d(0) * 10 + d(1);
        if year < 80 {
            year += 100;
        }
        mktime_from_fields(sec, min, hour, mday, mon, year)
    }
}
/// `get_time_from_YYYY_MM_DD_HH_MM_SS` (`src/filegen.c`).
/// # Safety (C ABI): date_asc valido con >=19 bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_time_from_YYYY_MM_DD_HH_MM_SS_impl(date_asc: *const u8) -> i64 {
    // SAFETY: contrato C.
    unsafe {
        if memcmp(date_asc as *const c_void, b"0000".as_ptr() as *const c_void, 4) == 0 {
            return 0;
        }
        let d = |i: usize| -> i32 { (*date_asc.add(i) as i32) - ('0' as i32) };
        let sec = d(17) * 10 + d(18);
        let min = d(14) * 10 + d(15);
        let hour = d(11) * 10 + d(12);
        let mday = d(8) * 10 + d(9);
        let mon = d(5) * 10 + d(6) - 1;
        let year = d(0) * 1000 + d(1) * 100 + d(2) * 10 + d(3) - 1900;
        mktime_from_fields(sec, min, hour, mday, mon, year)
    }
}
/// `get_time_from_YYYY_MM_DD_HHMMSS` (`src/filegen.c`).
/// # Safety (C ABI): date_asc valido con >=17 caracteres.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_time_from_YYYY_MM_DD_HHMMSS_impl(date_asc: *const c_char) -> i64 {
    // SAFETY: contrato C.
    unsafe {
        if memcmp(date_asc.cast::<c_void>(), b"0000".as_ptr() as *const c_void, 4) == 0 {
            return 0;
        }
        let d = |i: usize| -> i32 { (*date_asc.add(i) as u8 as i32) - ('0' as i32) };
        let sec = d(15) * 10 + d(16);
        let min = d(13) * 10 + d(14);
        let hour = d(11) * 10 + d(12);
        let mday = d(8) * 10 + d(9);
        let mon = d(5) * 10 + d(6) - 1;
        let year = d(0) * 1000 + d(1) * 100 + d(2) * 10 + d(3) - 1900;
        mktime_from_fields(sec, min, hour, mday, mon, year)
    }
}
/// `get_time_from_YYYYMMDD_HHMMSS` (`src/filegen.c`).
/// # Safety (C ABI): date_asc valido con >=15 caracteres.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_time_from_YYYYMMDD_HHMMSS_impl(date_asc: *const c_char) -> i64 {
    // SAFETY: contrato C.
    unsafe {
        let d = |i: usize| -> i32 { (*date_asc.add(i) as u8 as i32) - ('0' as i32) };
        let sec = d(13) * 10 + d(14);
        let min = d(11) * 10 + d(12);
        let hour = d(9) * 10 + d(10);
        let mday = d(6) * 10 + d(7);
        let mon = d(4) * 10 + d(5) - 1;
        let year = d(0) * 1000 + d(1) * 100 + d(2) * 10 + d(3) - 1900;
        mktime_from_fields(sec, min, hour, mday, mon, year)
    }
}

// Getters para el harness shadow.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_register_header_check() -> unsafe extern "C" fn(c_uint, *const c_void, c_uint, *mut c_void, *mut c_void) {
    register_header_check_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_free_header_check() -> unsafe extern "C" fn() {
    free_header_check_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_allow_nl() -> unsafe extern "C" fn(*mut FileRecovery, c_uint) {
    file_allow_nl_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_rsearch() -> unsafe extern "C" fn(*mut c_void, u64, *const c_void, c_uint) -> u64 {
    file_rsearch_impl_pub
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_search_footer() -> unsafe extern "C" fn(*mut FileRecovery, *const c_void, c_uint, c_uint) {
    file_search_footer_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_size() -> unsafe extern "C" fn(*const u8, c_uint, *const FileRecovery) -> c_int {
    data_check_size_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_size() -> unsafe extern "C" fn(*mut FileRecovery) {
    file_check_size_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_size_min() -> unsafe extern "C" fn(*mut FileRecovery) {
    file_check_size_min_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_size_max() -> unsafe extern "C" fn(*mut FileRecovery) {
    file_check_size_max_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_reset_file_recovery() -> unsafe extern "C" fn(*mut FileRecovery) {
    reset_file_recovery_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_init_file_stats() -> unsafe extern "C" fn(*mut c_void) -> *mut c_void {
    init_file_stats_impl_pub
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_rename() -> unsafe extern "C" fn(*mut FileRecovery, *const c_void, c_int, c_int, *const c_char, c_int) -> c_int {
    file_rename_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_rename_unicode() -> unsafe extern "C" fn(*mut FileRecovery, *const c_void, c_int, c_int, *const c_char, c_int) -> c_int {
    file_rename_unicode_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_ignored_cond_reset() -> unsafe extern "C" fn(u64, u64) {
    header_ignored_cond_reset_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_ignored_adv() -> unsafe extern "C" fn(*const FileRecovery, *const FileRecovery) -> c_int {
    header_ignored_adv_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_ignored() -> unsafe extern "C" fn(*const FileRecovery) {
    header_ignored_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_get_prev_location_smart() -> unsafe extern "C" fn(*const c_void, *mut *mut c_void, *mut u64, u64) {
    get_prev_location_smart_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_my_fseek() -> unsafe extern "C" fn(*mut c_void, i64, c_int) -> c_int {
    my_fseek_impl_pub
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_get_time_from_YYMMDDHHMMSS() -> unsafe extern "C" fn(*const c_char) -> i64 {
    get_time_from_YYMMDDHHMMSS_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_get_time_from_YYYY_MM_DD_HH_MM_SS() -> unsafe extern "C" fn(*const u8) -> i64 {
    get_time_from_YYYY_MM_DD_HH_MM_SS_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_get_time_from_YYYY_MM_DD_HHMMSS() -> unsafe extern "C" fn(*const c_char) -> i64 {
    get_time_from_YYYY_MM_DD_HHMMSS_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_get_time_from_YYYYMMDD_HHMMSS() -> unsafe extern "C" fn(*const c_char) -> i64 {
    get_time_from_YYYYMMDD_HHMMSS_impl
}
