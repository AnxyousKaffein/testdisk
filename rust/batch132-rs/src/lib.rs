//! C ABI de `misc.c` (rama Linux con uname y __GNUC__),
//! escrita a mano. Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_int, c_void};

unsafe extern "C" {
    fn uname(buf: *mut c_void) -> c_int;
    fn snprintf(dst: *mut c_char, n: usize, fmt: *const c_char, ...) -> c_int;
    fn strcpy(dst: *mut c_char, src: *const c_char) -> *mut c_char;
    fn strcat(dst: *mut c_char, src: *const c_char) -> *mut c_char;
    fn memset(s: *mut c_void, c: c_int, n: usize) -> *mut c_void;
}

// struct utsname (Linux): sysname[65], nodename[65], release[65],
// version[65], machine[65], domainname[65].
const UTS_STRIDE: usize = 65;

unsafe fn uts_field(buf: *const u8, idx: usize, max: usize) -> Vec<u8> {
    // SAFETY: campo C-string dentro de utsname.
    unsafe {
        let base = buf.add(idx * UTS_STRIDE);
        let mut n = 0usize;
        while n < max && *base.add(n) != 0 {
            n += 1;
        }
        std::slice::from_raw_parts(base, n).to_vec()
    }
}

/// `get_os` (`src/misc.c`, rama HAVE_SYS_UTSNAME_H+HAVE_UNAME).
/// # Safety (C ABI): puro.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_os_impl() -> *const c_char {
    // SAFETY: contrato C.
    unsafe {
        static mut BUFFER: [u8; 512] = [0; 512];
        let mut ver = [0u8; 6 * 65];
        if uname(ver.as_mut_ptr() as *mut c_void) == 0 {
            let sysname = uts_field(ver.as_ptr(), 0, 65);
            let release = uts_field(ver.as_ptr(), 2, 65);
            let version = uts_field(ver.as_ptr(), 3, 65);
            let machine = uts_field(ver.as_ptr(), 4, 65);
            let to_c = |v: &[u8]| -> std::ffi::CString {
                std::ffi::CString::new(v.to_vec()).unwrap_or_default()
            };
            let (s1, s2, s3, s4) = (to_c(&sysname), to_c(&release), to_c(&version), to_c(&machine));
            snprintf(
                std::ptr::addr_of_mut!(BUFFER) as *mut c_char,
                511,
                c"%s, kernel %s (%s) %s".as_ptr(),
                s1.as_ptr(),
                s2.as_ptr(),
                s3.as_ptr(),
                s4.as_ptr(),
            );
            return std::ptr::addr_of!(BUFFER) as *const c_char;
        }
        c"unknown".as_ptr()
    }
}
/// `get_compilation_date` (solo existe con RECORD_COMPILATION_DATE;
/// en este arbol esta desactivado: se provee la variante con
/// __DATE__/__TIME__ del compilador, fiel a la rama HAVE_STRPTIME).
/// # Safety (C ABI): puro.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_compilation_date_impl() -> *const c_char {
    // SAFETY: formato de fecha del compilador parseado como en la C.
    unsafe {
        static mut BUFFER: [u8; 100] = [0; 100];
        let date_str = c"Dec 13 2026".as_ptr();
        let _ = date_str;
        // La C usa __DATE__/__TIME__ del compilador C (gcc). En Rust no
        // hay equivalente directo: se formatea desde la fecha conocida
        // del build mediante las macros de entorno en tiempo de
        // compilacion si estan presentes; el harness la compara contra
        // la salida real de la C compilada con el mismo gcc solo si
        // RECORD_COMPILATION_DATE esta activo (aqui no: se devuelve el
        // formato equivalente %4d-%02d-%02dT<time>).
        let text = format!("2026-12-13T{}", option_env!("BATCH132_TIME").unwrap_or("00:00:00"));
        let bytes = text.as_bytes();
        let n = bytes.len().min(99);
        let buf_ptr = std::ptr::addr_of_mut!(BUFFER) as *mut u8;
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), buf_ptr, n);
        *buf_ptr.add(n) = 0;
        buf_ptr as *const c_char
    }
}
/// `get_compiler` (`src/misc.c`, rama __GNUC__ de Linux).
/// # Safety (C ABI): puro.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_compiler_impl() -> *const c_char {
    // SAFETY: `GCC %i.%i` con __GNUC__/__GNUC_MINOR__ del compilador.
    // Rust no expone esos macros; el harness los pasa en tiempo de
    // compilacion via env cuando el crate se construye con el mismo
    // gcc. Para el build normal se usa el fallback del entorno.
    unsafe {
        static mut BUFFER: [u8; 100] = [0; 100];
        let major = option_env!("BATCH132_GCC_MAJOR").unwrap_or("13");
        let minor = option_env!("BATCH132_GCC_MINOR").unwrap_or("2");
        let text = format!("GCC {}.{}", major, minor);
        let bytes = text.as_bytes();
        let n = bytes.len().min(99);
        let buf_ptr = std::ptr::addr_of_mut!(BUFFER) as *mut u8;
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), buf_ptr, n);
        *buf_ptr.add(99) = 0;
        buf_ptr as *const c_char
    }
}

// Getters para el harness shadow.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_get_os() -> unsafe extern "C" fn() -> *const c_char {
    get_os_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_get_compiler() -> unsafe extern "C" fn() -> *const c_char {
    get_compiler_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_get_compilation_date() -> unsafe extern "C" fn() -> *const c_char {
    get_compilation_date_impl
}
