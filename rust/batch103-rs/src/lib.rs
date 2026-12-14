//! C ABI de `dfxml.c`, escrita a mano (mismo patron que
//! `batch102-rs`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};
use std::sync::Mutex;

pub type Disk = c_void;
pub type Partition = c_void;
pub type FileRecovery = c_void;

const DISK_DEVICE: usize = 288;
const DISK_MODEL: usize = 296;
const DISK_SECTOR_SIZE: usize = 472;
const DISK_REAL_SIZE: usize = 392;
const PART_OFFSET: usize = 384;
const PART_SIZE: usize = 392;
const PART_BLOCKSIZE: usize = 420;
const REC_FILENAME: usize = 0;
const REC_FILE_SIZE: usize = 2112;
const REC_LOCATION_LIST: usize = 2048; // medido: file_recovery.location@2048

struct XmlState {
    handle: usize,
    stack_depth: i32,
    command_line: usize,
    dir: [u8; 2048],
    fname: [u8; 2048],
}
static STATE: Mutex<XmlState> = Mutex::new(XmlState {
    handle: 0,
    stack_depth: 0,
    command_line: 0,
    dir: [0u8; 2048],
    fname: [0u8; 2048],
});

unsafe extern "C" {
    #[link_name = "fopen"]
    fn libc_fopen(path: *const c_char, mode: *const c_char) -> *mut c_void;
    #[link_name = "fclose"]
    fn libc_fclose(stream: *mut c_void) -> c_int;
    #[link_name = "fputs"]
    fn libc_fputs(s: *const c_char, stream: *mut c_void) -> c_int;
    #[link_name = "fputc"]
    fn libc_fputc(c: c_int, stream: *mut c_void) -> c_int;
    #[link_name = "fprintf"]
    fn libc_fprintf(stream: *mut c_void, fmt: *const c_char, ...) -> c_int;
    #[link_name = "fflush"]
    fn libc_fflush(stream: *mut c_void) -> c_int;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    #[link_name = "snprintf"]
    fn libc_snprintf(s: *mut c_char, n: usize, fmt: *const c_char, ...) -> c_int;
    #[link_name = "vfprintf"]
    fn libc_vfprintf(stream: *mut c_void, fmt: *const c_char, ap: *const c_void) -> c_int;
    #[link_name = "uname"]
    fn libc_uname(buf: *mut c_void) -> c_int;
    #[link_name = "geteuid"]
    fn libc_geteuid() -> c_uint;
    #[link_name = "time"]
    fn libc_time(timer: *mut i64) -> i64;
    #[link_name = "localtime_r"]
    fn libc_localtime_r(timer: *const i64, result: *mut c_void) -> *mut c_void;
    #[link_name = "strftime"]
    fn libc_strftime(s: *mut c_char, max: usize, fmt: *const c_char, tm: *const c_void) -> usize;
    fn get_compiler() -> *const c_char;
    fn td_ext2fs_version() -> *const c_char;
    fn td_ewf_version() -> *const c_char;
    fn td_jpeg_version() -> *const c_char;
    fn td_ntfs_version() -> *const c_char;
    fn td_zlib_version() -> *const c_char;
}

fn with_state<R>(f: impl FnOnce(&mut XmlState) -> R) -> R {
    let mut g = STATE.lock().unwrap_or_else(|e| e.into_inner());
    f(&mut g)
}
unsafe fn xml_handle() -> *mut c_void {
    with_state(|s| s.handle as *mut c_void)
}
unsafe fn xml_spaces() {
    // SAFETY: contrato C (xml_spaces).
    unsafe {
        let (h, depth) = with_state(|s| (s.handle, s.stack_depth));
        if h == 0 {
            return;
        }
        for _ in 0..depth * 2 {
            libc_fputc(b' ' as c_int, h as *mut c_void);
        }
    }
}
unsafe fn xml_printf_raw(fmt: *const c_char, ap: *const c_void) {
    // SAFETY: contrato C (xml_printf con va_list).
    unsafe {
        let h = xml_handle();
        if h.is_null() {
            return;
        }
        xml_spaces();
        libc_vfprintf(h, fmt, ap);
    }
}
unsafe fn xml_tagout(tag: *const c_char, attribute: *const c_char) {
    // SAFETY: contrato C (xml_tagout pasa por xml_printf -> xml_spaces).
    unsafe {
        xml_spaces();
        if *attribute == 0 {
            libc_fprintf(xml_handle(), c"<%s>".as_ptr(), tag);
        } else {
            libc_fprintf(xml_handle(), c"<%s %s>".as_ptr(), tag, attribute);
        }
    }
}

/// `xml_open` (`src/dfxml.c`).
/// # Safety (C ABI): recup_dir valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xml_open_impl(recup_dir: *const c_char, dir_num: c_uint) -> *mut c_void {
    // SAFETY: contrato C.
    unsafe {
        with_state(|s| {
            libc_snprintf(
                s.dir.as_mut_ptr() as *mut c_char,
                2048,
                c"%s.%u/".as_ptr(),
                recup_dir,
                dir_num,
            );
            libc_snprintf(
                s.fname.as_mut_ptr() as *mut c_char,
                2048,
                c"%s.%u/report.xml".as_ptr(),
                recup_dir,
                dir_num,
            );
            let fname = s.fname.as_ptr() as *const c_char;
            s.handle = libc_fopen(fname, c"w".as_ptr()) as usize;
            s.stack_depth = 0;
            s.handle as *mut c_void
        })
    }
}
/// `xml_set_command_line` (`src/dfxml.c`).
/// # Safety (C ABI): argv valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xml_set_command_line_impl(argc: c_int, argv: *const *const c_char) {
    // SAFETY: contrato C.
    unsafe {
        with_state(|s| {
            if s.command_line != 0 {
                return;
            }
            let mut len = argc as usize;
            for i in 0..argc {
                let a = *argv.add(i as usize);
                let mut l = 0usize;
                while *a.add(l) != 0 {
                    l += 1;
                }
                len += l;
            }
            let buf = crate::alloc_bytes(len + 1);
            s.command_line = buf as usize;
            let mut pos = 0usize;
            for i in 0..argc {
                if i > 0 {
                    *(buf.add(pos)) = b' ';
                    pos += 1;
                }
                let a = *argv.add(i as usize);
                let mut l = 0usize;
                while *a.add(l) != 0 {
                    *(buf.add(pos + l)) = *a.add(l) as u8;
                    l += 1;
                }
                pos += l;
            }
            *buf.add(pos) = 0;
        });
    }
}
unsafe extern "C" {
    #[link_name = "malloc"]
    fn libc_malloc_ext(size: usize) -> *mut c_void;
}
pub(crate) unsafe fn alloc_bytes(n: usize) -> *mut u8 {
    // SAFETY: malloc del contrato C.
    unsafe { libc_malloc_ext(n) as *mut u8 }
}
/// `xml_clear_command_line` (`src/dfxml.c`).
/// # Safety (C ABI): puro.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xml_clear_command_line_impl() {
    with_state(|s| {
        if s.command_line != 0 {
            // SAFETY: free del buffer propio.
            unsafe { libc_free(s.command_line as *mut c_void) };
            s.command_line = 0;
        }
    });
}
/// `xml_close` (`src/dfxml.c`).
/// # Safety (C ABI): puro.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xml_close_impl() {
    with_state(|s| {
        if s.handle == 0 {
            return;
        }
        // SAFETY: fclose del handle propio.
        unsafe { libc_fclose(s.handle as *mut c_void) };
        s.handle = 0;
    });
}
/// `xml_push` (`src/dfxml.c`).
/// # Safety (C ABI): tag/attribute validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xml_push_impl(tag: *const c_char, attribute: *const c_char) {
    // SAFETY: contrato C.
    unsafe {
        let h = xml_handle();
        if h.is_null() {
            return;
        }
        xml_tagout(tag, attribute);
        libc_fputc(b'\n' as c_int, h);
        with_state(|s| s.stack_depth += 1);
    }
}
/// `xml_pop` (`src/dfxml.c`).
/// # Safety (C ABI): tag valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xml_pop_impl(tag: *const c_char) {
    // SAFETY: contrato C.
    unsafe {
        let h = xml_handle();
        if h.is_null() {
            return;
        }
        with_state(|s| s.stack_depth -= 1);
        xml_spaces();
        libc_fprintf(h, c"</%s>".as_ptr(), tag);
        libc_fputc(b'\n' as c_int, h);
    }
}
/// `xml_printf` (`src/dfxml.c`).
/// # Safety (C ABI): fmt/ap validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xml_printf_impl(fmt: *const c_char, ap: *const c_void) {
    // SAFETY: contrato C.
    unsafe { xml_printf_raw(fmt, ap) }
}
/// `xml_out2s` (`src/dfxml.c`).
/// # Safety (C ABI): tag/value validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xml_out2s_impl(tag: *const c_char, value: *const c_char) {
    // SAFETY: contrato C.
    unsafe {
        let h = xml_handle();
        if h.is_null() {
            return;
        }
        xml_spaces();
        libc_fprintf(h, c"<%s>".as_ptr(), tag);
        let mut p = value;
        while *p != 0 {
            if *p == b'&' as c_char {
                libc_fputs(c"&amp;".as_ptr(), h);
            } else {
                libc_fputc(*p as c_int, h);
            }
            p = p.add(1);
        }
        libc_fprintf(h, c"</%s>\n".as_ptr(), tag);
    }
}
/// `xml_out2i` (`src/dfxml.c`).
/// # Safety (C ABI): tag valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xml_out2i_impl(tag: *const c_char, value: u64) {
    // SAFETY: contrato C (via xml_printf con va_list real del llamante:
    // aqui se emite el formato ya expandido con los mismos espacios).
    unsafe {
        let h = xml_handle();
        if h.is_null() {
            return;
        }
        xml_spaces();
        libc_fprintf(h, c"<%s>%llu</%s>\n".as_ptr(), tag, value, tag);
    }
}
unsafe fn xml_out2s_str(tag: &str, value: &str) {
    // SAFETY: contrato C (uso interno con CString temporales).
    unsafe {
        let t = std::ffi::CString::new(tag).unwrap_or_default();
        let v = std::ffi::CString::new(value).unwrap_or_default();
        xml_out2s_impl(t.as_ptr(), v.as_ptr());
    }
}
/// `xml_add_DFXML_creator` (`src/dfxml.c`, rama Linux/HAVE_SYS_UTSNAME_H).
/// # Safety (C ABI): package/version validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xml_add_DFXML_creator_impl(
    package: *const c_char,
    version: *const c_char,
) {
    // SAFETY: contrato C.
    unsafe {
        xml_push_impl(c"creator".as_ptr(), c"".as_ptr());
        xml_out2s_impl(c"package".as_ptr(), package);
        xml_out2s_impl(c"version".as_ptr(), version);
        xml_push_impl(c"build_environment".as_ptr(), c"".as_ptr());
        xml_spaces();
        libc_fprintf(xml_handle(), c"<compiler>%s</compiler>\n".as_ptr(), get_compiler());
        xml_printf_str(&format!(
            "<library name='libext2fs' version='{}'/>\n",
            cstr_to_string(td_ext2fs_version())
        ));
        xml_printf_str(&format!(
            "<library name='libewf' version='{}'/>\n",
            cstr_to_string(td_ewf_version())
        ));
        xml_printf_str(&format!(
            "<library name='libjpeg' version='{}'/>\n",
            cstr_to_string(td_jpeg_version())
        ));
        xml_printf_str(&format!(
            "<library name='libntfs' version='{}'/>\n",
            cstr_to_string(td_ntfs_version())
        ));
        xml_printf_str(&format!(
            "<library name='zlib' version='{}'/>\n",
            cstr_to_string(td_zlib_version())
        ));
        xml_pop_impl(c"build_environment".as_ptr());
        xml_push_impl(c"execution_environment".as_ptr(), c"".as_ptr());
        // uname
        let mut uts = [0u8; 6 * 65];
        if libc_uname(uts.as_mut_ptr() as *mut c_void) == 0 {
            let field = |idx: usize| -> String {
                let base = idx * 65;
                cstr_to_string(uts.as_ptr().add(base) as *const c_char)
            };
            xml_out2s_str("os_sysname", &field(0));
            xml_out2s_str("os_release", &field(2));
            xml_out2s_str("os_version", &field(3));
            xml_out2s_str("host", &field(1));
            xml_out2s_str("arch", &field(4));
        }
        xml_out2i_impl(c"uid".as_ptr(), u64::from(libc_geteuid()));
        {
            let t = libc_time(std::ptr::null_mut());
            let mut tmbuf = [0u8; 64];
            let tm = libc_localtime_r(&t, tmbuf.as_mut_ptr() as *mut c_void);
            if !tm.is_null() {
                let mut outstr = [0u8; 200];
                if libc_strftime(outstr.as_mut_ptr() as *mut c_char, 200, c"%Y-%m-%dT%H:%M:%S%z".as_ptr(), tm) != 0 {
                    let s = cstr_to_string(outstr.as_ptr() as *const c_char);
                    xml_out2s_str("start_time", &s);
                }
            }
        }
        xml_pop_impl(c"execution_environment".as_ptr());
        xml_pop_impl(c"creator".as_ptr());
    }
}
unsafe fn xml_printf_str(text: &str) {
    // SAFETY: contrato C (xml_printf con texto ya formateado).
    unsafe {
        let h = xml_handle();
        if h.is_null() {
            return;
        }
        xml_spaces();
        let cs = std::ffi::CString::new(text).unwrap_or_default();
        libc_fputs(cs.as_ptr(), h);
    }
}
unsafe fn cstr_to_string(p: *const c_char) -> String {
    // SAFETY: cadena C valida.
    unsafe {
        if p.is_null() {
            return String::new();
        }
        let mut n = 0usize;
        while *p.add(n) != 0 {
            n += 1;
        }
        String::from_utf8_lossy(std::slice::from_raw_parts(p as *const u8, n)).into_owned()
    }
}
/// `xml_setup` (`src/dfxml.c`).
/// # Safety (C ABI): disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xml_setup_impl(disk: *const Disk, partition: *const Partition) {
    // SAFETY: contrato C.
    unsafe {
        let h = xml_handle();
        if h.is_null() {
            return;
        }
        libc_fputs(c"<?xml version='1.0' encoding='UTF-8'?>\n".as_ptr(), h);
        xml_push_impl(c"dfxml".as_ptr(), c"xmloutputversion='1.0'".as_ptr());
        xml_push_impl(
            c"metadata".as_ptr(),
            c"\n  xmlns='http://www.forensicswiki.org/wiki/Category:Digital_Forensics_XML' \n  xmlns:xsi='http://www.w3.org/2001/XMLSchema-instance' \n  xmlns:dc='http://purl.org/dc/elements/1.1/'".as_ptr(),
        );
        xml_out2s_impl(c"dc:type".as_ptr(), c"Carve Report".as_ptr());
        xml_pop_impl(c"metadata".as_ptr());
        xml_add_DFXML_creator_impl(c"PhotoRec".as_ptr(), c"7.3-WIP".as_ptr());
        xml_push_impl(c"source".as_ptr(), c"".as_ptr());
        let dbase = disk as *const u8;
        let device = (dbase.add(DISK_DEVICE) as *const *const c_char).read_unaligned();
        xml_out2s_impl(c"image_filename".as_ptr(), device);
        xml_out2i_impl(
            c"sectorsize".as_ptr(),
            r64(dbase, DISK_SECTOR_SIZE),
        );
        let model = (dbase.add(DISK_MODEL) as *const *const c_char).read_unaligned();
        if !model.is_null() {
            xml_out2s_impl(c"device_model".as_ptr(), model);
        }
        xml_out2i_impl(c"image_size".as_ptr(), r64(dbase, DISK_REAL_SIZE));
        xml_push_impl(c"volume".as_ptr(), c"".as_ptr());
        xml_push_impl(c"byte_runs".as_ptr(), c"".as_ptr());
        xml_spaces();
        libc_fprintf(
            h,
            c"<byte_run offset='0' img_offset='%llu' len='%llu'/>\n".as_ptr(),
            r64(partition as *const u8, PART_OFFSET),
            r64(partition as *const u8, PART_SIZE),
        );
        xml_pop_impl(c"byte_runs".as_ptr());
        let blocksize = (partition as *const u8).add(PART_BLOCKSIZE).cast::<u32>().read_unaligned();
        if blocksize > 0 {
            xml_out2i_impl(c"block_size".as_ptr(), u64::from(blocksize));
        }
        xml_pop_impl(c"volume".as_ptr());
        xml_pop_impl(c"source".as_ptr());
        xml_push_impl(c"configuration".as_ptr(), c"".as_ptr());
        xml_pop_impl(c"configuration".as_ptr());
    }
}
unsafe fn r64(p: *const u8, off: usize) -> u64 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const u64).read_unaligned() }
}
/// `xml_shutdown` (`src/dfxml.c`).
/// # Safety (C ABI): puro.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xml_shutdown_impl() {
    // SAFETY: contrato C.
    unsafe {
        if xml_handle().is_null() {
            return;
        }
        xml_pop_impl(c"dfxml".as_ptr());
        xml_close_impl();
    }
}
/// `xml_log_file_recovered` (`src/dfxml.c`).
/// # Safety (C ABI): file_recovery valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xml_log_file_recovered_impl(file_recovery: *const FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let h = xml_handle();
        if h.is_null() || file_recovery.is_null() {
            return;
        }
        let base = file_recovery as *const u8;
        if *base == 0 {
            return;
        }
        let filename = base as *const c_char;
        let rel = {
            let fname_bytes = {
                let mut n = 0usize;
                while *base.add(n) != 0 {
                    n += 1;
                }
                std::slice::from_raw_parts(base, n)
            };
            let dir_len = {
                let g = STATE.lock().unwrap_or_else(|e| e.into_inner());
                let mut n = 0usize;
                while n < 2048 && g.dir[n] != 0 {
                    n += 1;
                }
                n
            };
            let dir_snapshot = {
                let g = STATE.lock().unwrap_or_else(|e| e.into_inner());
                g.dir[..dir_len.min(2048)].to_vec()
            };
            let rel_slice = port::relative_name(fname_bytes, &dir_snapshot);
            std::ffi::CString::new(rel_slice.to_vec()).unwrap_or_default()
        };
        xml_push_impl(c"fileobject".as_ptr(), c"".as_ptr());
        xml_out2s_impl(c"filename".as_ptr(), rel.as_ptr());
        xml_out2i_impl(c"filesize".as_ptr(), r64(base, REC_FILE_SIZE));
        xml_push_impl(c"byte_runs".as_ptr(), c"".as_ptr());
        let mut file_size: u64 = 0;
        // location.list: alloc_list_t {list@0, start@16, end@24, data@40...} — offsets de alloc_list_t
        let head = base.add(REC_LOCATION_LIST);
        let mut cur = (head as *const usize).read_unaligned() as *const u8;
        while cur != head {
            let data = (cur.add(32) as *const u32).read_unaligned();
            if data > 0 {
                let start = r64(cur, 16);
                let end = r64(cur, 24);
                let len = end.wrapping_sub(start).wrapping_add(1);
                xml_spaces();
                libc_fprintf(
                    h,
                    c"<byte_run offset='%llu' img_offset='%llu' len='%llu'/>\n".as_ptr(),
                    file_size,
                    start,
                    len,
                );
                file_size = file_size.wrapping_add(len);
            }
            cur = (cur as *const usize).read_unaligned() as *const u8;
        }
        let _ = filename;
        xml_pop_impl(c"byte_runs".as_ptr());
        xml_pop_impl(c"fileobject".as_ptr());
        libc_fflush(h);
    }
}

// Getters para el harness shadow.
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_xml_open() -> unsafe extern "C" fn(*const c_char, c_uint) -> *mut c_void {
    xml_open_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_xml_set_command_line() -> unsafe extern "C" fn(c_int, *const *const c_char) {
    xml_set_command_line_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_xml_clear_command_line() -> unsafe extern "C" fn() {
    xml_clear_command_line_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_xml_close() -> unsafe extern "C" fn() {
    xml_close_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_xml_push() -> unsafe extern "C" fn(*const c_char, *const c_char) {
    xml_push_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_xml_pop() -> unsafe extern "C" fn(*const c_char) {
    xml_pop_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_xml_printf() -> unsafe extern "C" fn(*const c_char, *const c_void) {
    xml_printf_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_xml_out2s() -> unsafe extern "C" fn(*const c_char, *const c_char) {
    xml_out2s_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_xml_out2i() -> unsafe extern "C" fn(*const c_char, u64) {
    xml_out2i_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_xml_add_DFXML_creator() -> unsafe extern "C" fn(*const c_char, *const c_char) {
    xml_add_DFXML_creator_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_xml_setup() -> unsafe extern "C" fn(*const Disk, *const Partition) {
    xml_setup_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_xml_shutdown() -> unsafe extern "C" fn() {
    xml_shutdown_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_xml_log_file_recovered() -> unsafe extern "C" fn(*const FileRecovery) {
    xml_log_file_recovered_impl
}
