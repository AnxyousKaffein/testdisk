//! C ABI de `log.c`, escrita a mano (mismo patron que
//! `batch100-rs`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};
use std::sync::Mutex;

struct LogState {
    handle: usize,
    f_status: i32,
    levels: u32,
    json_cb: usize,
    json_verbose: i32,
}
static STATE: Mutex<LogState> = Mutex::new(LogState {
    handle: 0,
    f_status: 0,
    levels: port::LOG_LEVELS_DEFAULT,
    json_cb: 0,
    json_verbose: 0,
});

unsafe extern "C" {
    #[link_name = "fopen"]
    fn libc_fopen(path: *const c_char, mode: *const c_char) -> *mut c_void;
    #[link_name = "fclose"]
    fn libc_fclose(stream: *mut c_void) -> c_int;
    #[link_name = "fflush"]
    fn libc_fflush(stream: *mut c_void) -> c_int;
    #[link_name = "vfprintf"]
    fn libc_vfprintf(stream: *mut c_void, fmt: *const c_char, ap: *const c_void) -> c_int;
    #[link_name = "getenv"]
    fn libc_getenv(name: *const c_char) -> *const c_char;
    #[link_name = "dup2"]
    fn libc_dup2(oldfd: c_int, newfd: c_int) -> c_int;
    #[link_name = "fileno"]
    fn libc_fileno(stream: *mut c_void) -> c_int;
    #[link_name = "__errno_location"]
    fn libc_errno() -> *mut c_int;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
}

fn with_state<R>(f: impl FnOnce(&mut LogState) -> R) -> R {
    let mut g = STATE.lock().unwrap_or_else(|e| e.into_inner());
    f(&mut g)
}

/// `log_set_levels` (`src/log.c`).
/// # Safety (C ABI): puro.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn log_set_levels_impl(levels: c_uint) -> c_uint {
    with_state(|s| {
        let old = s.levels;
        s.levels = levels;
        old
    })
}
/// `log_set_json_handler` (`src/log.c`).
/// # Safety (C ABI): handler valido o nulo.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn log_set_json_handler_impl(handler: *const c_void, verbose: c_int) {
    with_state(|s| {
        s.json_cb = handler as usize;
        s.json_verbose = verbose;
    });
}
/// `log_open` (`src/log.c`).
/// # Safety (C ABI): filename/errsv validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn log_open_impl(
    default_filename: *const c_char,
    mode: c_int,
    errsv: *mut c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let mode_s = if mode == 1 {
            // TD_LOG_CREATE: revisar valor real en log.h (verificado en harness)
            c"w"
        } else {
            c"a"
        };
        let h = libc_fopen(default_filename, mode_s.as_ptr());
        *errsv = *libc_errno();
        if h.is_null() {
            with_state(|s| s.handle = 0);
            return 0;
        }
        with_state(|s| s.handle = h as usize);
        // dup2(fd, 2)
        libc_dup2(libc_fileno(h), 2);
        1
    }
}
/// `log_open_default` (`src/log.c`, rama no-Windows).
/// # Safety (C ABI): filename/errsv validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn log_open_default_impl(
    default_filename: *const c_char,
    mode: c_int,
    errsv: *mut c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let home = libc_getenv(c"HOME".as_ptr());
        if home.is_null() {
            return log_open_impl(default_filename, mode, errsv);
        }
        let mut path = Vec::new();
        let mut i = 0usize;
        while *home.add(i) != 0 {
            path.push(*home.add(i) as u8);
            i += 1;
        }
        path.push(b'/');
        let mut j = 0usize;
        while *default_filename.add(j) != 0 {
            path.push(*default_filename.add(j) as u8);
            j += 1;
        }
        path.push(0);
        let r = log_open_impl(path.as_ptr() as *const c_char, mode, errsv);
        r
    }
}
/// `log_flush` (`src/log.c`).
/// # Safety (C ABI): puro (fflush(NULL)==fflush(stdout) en C: con handle nulo es UB en el original;
/// aqui se replica con fflush(NULL) de libc).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn log_flush_impl() -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let h = with_state(|s| s.handle);
        libc_fflush(h as *mut c_void)
    }
}
/// `log_close` (`src/log.c`).
/// # Safety (C ABI): puro.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn log_close_impl() -> c_int {
    with_state(|s| {
        if s.handle != 0 {
            // SAFETY: fclose del handle abierto.
            unsafe {
                if libc_fclose(s.handle as *mut c_void) != 0 {
                    s.f_status = 1;
                }
            }
            s.handle = 0;
        }
        s.f_status
    })
}

unsafe fn log_handler(format: *const c_char, ap: *const c_void) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let h = with_state(|s| s.handle);
        if h == 0 {
            return 0;
        }
        let res = libc_vfprintf(h as *mut c_void, format, ap);
        if res < 0 {
            with_state(|s| s.f_status = 1);
        }
        res
    }
}
type JsonCb = unsafe extern "C" fn(c_uint, *const c_char, *const c_void);

/// `log_redirect` (`src/log.c`).
/// # Safety (C ABI): format/ap validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn log_redirect_impl(
    level: c_uint,
    format: *const c_char,
    ap: *const c_void,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let (enabled, handle, cb) = with_state(|s| ((s.levels & level) != 0, s.handle, s.json_cb));
        if !enabled || handle == 0 {
            return 0;
        }
        if cb != 0 {
            // va_copy: en SysV x86-64 va_list es una struct de 24 bytes
            // pasada por referencia; hay que copiarla antes del callback.
            let mut copy = [0u8; 24];
            std::ptr::copy_nonoverlapping(ap as *const u8, copy.as_mut_ptr(), 24);
            let f: JsonCb = std::mem::transmute(cb);
            f(level, format, copy.as_ptr() as *const c_void);
        }
        log_handler(format, ap)
    }
}
/// `log_redirect_nojson` (`src/log.c`).
/// # Safety (C ABI): format/ap validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn log_redirect_nojson_impl(
    level: c_uint,
    format: *const c_char,
    ap: *const c_void,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let (enabled, handle, cb, jverb) =
            with_state(|s| ((s.levels & level) != 0, s.handle, s.json_cb, s.json_verbose));
        if !enabled || handle == 0 {
            return 0;
        }
        if cb != 0 && jverb != 0 {
            let mut copy = [0u8; 24];
            std::ptr::copy_nonoverlapping(ap as *const u8, copy.as_mut_ptr(), 24);
            let f: JsonCb = std::mem::transmute(cb);
            f(level, format, copy.as_ptr() as *const c_void);
        }
        log_handler(format, ap)
    }
}
/// Emite un fragmento como el C: log_info(fragmento) por fragmento
/// (con callback JSON y nivel INFO). Para el callback se fabrica un
/// va_list SysV con un unico argumento puntero y formato "%s".
unsafe fn emit_fragment(text: &str) {
    // SAFETY: contrato C (log_info por fragmento en dump_log).
    unsafe {
        let (enabled, handle, cb) = with_state(|s| ((s.levels & 8) != 0, s.handle, s.json_cb));
        if !enabled || handle == 0 {
            return;
        }
        let cs = std::ffi::CString::new(text).unwrap_or_default();
        if cb != 0 {
            // va_list SysV minimo: {gp_offset, fp_offset, overflow, reg_save_area}
            // reg_save_area@16 = base del buffer; el arg GP0 vive en +24.
            let mut v = vec![0u8; 32];
            v[0..4].copy_from_slice(&24u32.to_le_bytes());
            v[4..8].copy_from_slice(&48u32.to_le_bytes());
            let regs = v.as_ptr() as usize;
            v[16..24].copy_from_slice(&regs.to_le_bytes());
            v[24..32].copy_from_slice(&(cs.as_ptr() as usize).to_le_bytes());
            let f: JsonCb = std::mem::transmute(cb);
            f(8, c"%s".as_ptr(), v.as_ptr() as *const c_void);
        }
        libc_fputs_raw(cs.as_ptr(), handle as *mut c_void);
    }
}
unsafe extern "C" {
    #[link_name = "fputs"]
    fn libc_fputs_raw(s: *const c_char, stream: *mut c_void) -> c_int;
}
unsafe extern "C" {
    #[link_name = "fprintf"]
    fn libc_fprintf_raw(stream: *mut c_void, fmt: *const c_char, ...) -> c_int;
}
/// `dump_log` (`src/log.c`).
/// # Safety (C ABI): nom_dump legible con lng bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dump_log_impl(nom_dump: *const c_void, lng: c_uint) {
    // SAFETY: contrato C.
    unsafe {
        if nom_dump.is_null() || lng == 0 {
            return;
        }
        let data = std::slice::from_raw_parts(nom_dump as *const u8, lng as usize);
        let nbr_line = (lng as usize + 0x10 - 1) / 0x10;
        for i in 0..nbr_line {
            emit_fragment(&format!("{:04X} ", i * 0x10));
            for j in 0..0x10usize {
                let o = i * 0x10 + j;
                if o < data.len() {
                    emit_fragment(&format!("{:02x}", data[o] as i8 as i32));
                } else {
                    emit_fragment("  ");
                }
                if j % 4 == 3 {
                    emit_fragment(" ");
                }
            }
            emit_fragment("  ");
            for j in 0..0x10usize {
                let o = i * 0x10 + j;
                if o < data.len() {
                    let c = data[o];
                    if c < 32 || c >= 127 {
                        emit_fragment(".");
                    } else {
                        emit_fragment(&(c as char).to_string());
                    }
                } else {
                    emit_fragment("  ");
                }
            }
            emit_fragment("\n");
        }
    }
}
/// `dump2_log` (`src/log.c`).
/// # Safety (C ABI): dump_1/dump_2 legibles con lng bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dump2_log_impl(
    dump_1: *const c_void,
    dump_2: *const c_void,
    lng: c_uint,
) {
    // SAFETY: contrato C.
    unsafe {
        if dump_1.is_null() || dump_2.is_null() || lng == 0 {
            return;
        }
        let d1 = std::slice::from_raw_parts(dump_1 as *const u8, lng as usize);
        let d2 = std::slice::from_raw_parts(dump_2 as *const u8, lng as usize);
        let nbr_line = (lng as usize + 0x08 - 1) / 0x08;
        for i in 0..nbr_line {
            emit_fragment(&format!("{:04X} ", i * 0x08));
            for (idx, data) in [d1, d2].iter().enumerate() {
                for j in 0..0x08usize {
                    let o = i * 0x08 + j;
                    if o < data.len() {
                        emit_fragment(&format!("{:02x}", data[o] as i8 as i32));
                    } else {
                        emit_fragment("  ");
                    }
                    if j % 4 == 3 {
                        emit_fragment(" ");
                    }
                }
                emit_fragment("  ");
                for j in 0..0x08usize {
                    let o = i * 0x08 + j;
                    if o < data.len() {
                        let c = data[o];
                        if c < 32 || c >= 127 {
                            emit_fragment(".");
                        } else {
                            emit_fragment(&(c as char).to_string());
                        }
                    } else {
                        emit_fragment(" ");
                    }
                }
                if idx == 0 {
                    emit_fragment("  ");
                }
            }
            emit_fragment("\n");
        }
    }
}

// Getters para el harness shadow.
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_log_set_levels() -> unsafe extern "C" fn(c_uint) -> c_uint {
    log_set_levels_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_log_set_json_handler() -> unsafe extern "C" fn(*const c_void, c_int) {
    log_set_json_handler_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_log_open() -> unsafe extern "C" fn(*const c_char, c_int, *mut c_int) -> c_int {
    log_open_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_log_open_default() -> unsafe extern "C" fn(*const c_char, c_int, *mut c_int) -> c_int {
    log_open_default_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_log_flush() -> unsafe extern "C" fn() -> c_int {
    log_flush_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_log_close() -> unsafe extern "C" fn() -> c_int {
    log_close_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_log_redirect() -> unsafe extern "C" fn(c_uint, *const c_char, *const c_void) -> c_int {
    log_redirect_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_log_redirect_nojson() -> unsafe extern "C" fn(c_uint, *const c_char, *const c_void) -> c_int {
    log_redirect_nojson_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_dump_log() -> unsafe extern "C" fn(*const c_void, c_uint) {
    dump_log_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_dump2_log() -> unsafe extern "C" fn(*const c_void, *const c_void, c_uint) {
    dump2_log_impl
}
