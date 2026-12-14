//! C ABI del lote apple/ari/arj/asl/asm/au/axp/axx, escrita
//! a mano (mismo patron que `batch86-rs`). Todo el `unsafe`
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
    fn data_check_size(buffer: *const u8, buffer_size: c_uint, rec: *mut FileRecovery) -> c_int;
    fn file_check_size(rec: *mut FileRecovery);
    fn file_search_footer(
        rec: *mut FileRecovery,
        footer: *const c_void,
        footer_length: c_uint,
        extra_length: c_uint,
    );
    fn my_fseek(stream: *mut c_void, offset: i64, whence: c_int) -> c_int;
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

const REC_HANDLE: usize = 2096;
const REC_TIME: usize = 2104;
const REC_FILE_SIZE: usize = 2112;
const REC_EXTENSION: usize = 2120;
const REC_MINFS: usize = 2128;
const REC_CALC: usize = 2160;
const REC_DATA_CHECK: usize = 2168;
const REC_FILE_CHECK: usize = 2176;
const REC_BLOCKSIZE: usize = 2204;

// SAFETY: `FileHint` solo se usa en estaticos const en C.
unsafe impl Sync for FileHint {}

fn g32(b: &[u8], off: usize) -> u32 {
    b.get(off..off + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
        .unwrap_or(0)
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

/// `file_check_arj` (`src/file_arj.c`): footer 60EA0000.
/// # Safety (C ABI): rec valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_check_arj_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        file_search_footer(rec, port::ARJ_FOOTER.as_ptr().cast::<c_void>(), 4, 0);
    }
}

/// `file_check_asm` (`src/file_asm.c`): footer #END_OF_UGC +1.
/// # Safety (C ABI): rec valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_check_asm_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        file_search_footer(rec, port::ASM_FOOTER.as_ptr().cast::<c_void>(), 11, 1);
    }
}

/// `file_check_axp` (`src/file_axp.c`): footer UTF16.
/// # Safety (C ABI): rec valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_check_axp_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        file_search_footer(rec, port::AXP_FOOTER.as_ptr().cast::<c_void>(), 34, 0);
    }
}

/// `data_check_axp` (`src/file_axp.c`).
/// # Safety (C ABI): buffer legible con buffer_size bytes y rec valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn data_check_axp_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        let calc_ptr = base.add(REC_CALC) as *mut u64;
        let file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let slice = std::slice::from_raw_parts(buffer, buffer_size as usize);
        let half = slice.len() / 2;
        let mut j = half.saturating_sub(port::AXP_FOOTER.len());
        while j + port::AXP_FOOTER.len() <= slice.len() {
            if slice[j] == b'<' && &slice[j..j + port::AXP_FOOTER.len()] == &port::AXP_FOOTER[..] {
                calc_ptr.write_unaligned(calc_ptr.read_unaligned() + (j + port::AXP_FOOTER.len() - half) as u64);
                return DC_STOP;
            }
            j += 1;
        }
        calc_ptr.write_unaligned(file_size + half as u64);
    }
    DC_CONTINUE
}

/// `file_check_axx` (`src/file_axx.c`): cadena de bloques SHeader.
/// # Safety (C ABI): rec valido con handle posicionable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_check_axx_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        let handle = (base.add(REC_HANDLE) as *const *mut c_void).read_unaligned();
        let fs_ptr = base.add(REC_FILE_SIZE) as *mut u64;
        if handle.is_null() {
            return;
        }
        let mut offset: u64 = 0x10;
        while offset < 0x8000_0000_0000_0000 {
            let mut buffer = [0u8; 5];
            if my_fseek(handle, offset as i64, 0) < 0 {
                return;
            }
            if libc_fread(buffer.as_mut_ptr().cast::<c_void>(), 5, 1, handle) != 1 {
                return;
            }
            let len = g32(&buffer, 0);
            if len < 5 {
                return;
            }
            offset += u64::from(len);
            if offset >= 0x8000_0000_0000_0000 {
                break;
            }
            if buffer[4] == 63 {
                // eData: le64 fsize tras la cabecera de 5B
                if len != 13 {
                    return;
                }
                let mut buf = [0u8; 8];
                if libc_fread(buf.as_mut_ptr().cast::<c_void>(), 8, 1, handle) != 1 {
                    return;
                }
                let fsize = u64::from_le_bytes(buf);
                if fsize >= 0x8000_0000_0000_0000 {
                    break;
                }
                offset += fsize;
                let fs = fs_ptr.read_unaligned();
                fs_ptr.write_unaligned(if fs < offset { 0 } else { offset });
                return;
            }
        }
        fs_ptr.write_unaligned(0);
    }
}

/// `header_check_apple` (`src/file_apple.c`). # Safety: rec valido.
pub unsafe extern "C" fn header_check_apple_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_result(new_rec, c"apple".as_ptr(), None, None, None, None);
    }
    1
}

/// `header_check_ari` (`src/file_ari.c`). # Safety: buffer>=32, rec valido.
pub unsafe extern "C" fn header_check_ari_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    if !port::accept_ari(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_result(new_rec, c"ari".as_ptr(), None, Some(4096), None, None);
    }
    1
}

/// `header_check_arj` (`src/file_arj.c`). # Safety: buffer>=36, rec valido.
pub unsafe extern "C" fn header_check_arj_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let Some((calc, time, secured)) = port::accept_arj(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        let base = new_rec as *mut u8;
        std::ptr::write_unaligned(base.add(REC_TIME) as *mut u32, time);
        if secured {
            set_result(
                new_rec,
                c"arj".as_ptr(),
                calc,
                None,
                Some(data_check_size),
                Some(file_check_size),
            );
        } else {
            set_result(new_rec, c"arj".as_ptr(), None, None, None, Some(file_check_arj_impl));
        }
    }
    1
}

/// `header_check_asl` (`src/file_asl.c`). # Safety: rec valido.
pub unsafe extern "C" fn header_check_asl_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_result(new_rec, c"asl".as_ptr(), None, None, None, None);
    }
    1
}

/// `header_check_asm` (`src/file_asm.c`). # Safety: buffer>20, rec valido.
pub unsafe extern "C" fn header_check_asm_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    if !port::accept_asm(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_result(new_rec, c"asm".as_ptr(), None, None, None, Some(file_check_asm_impl));
    }
    1
}

/// `header_check_au` (`src/file_au.c`). # Safety: buffer>24, rec valido.
pub unsafe extern "C" fn header_check_au_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let Some(calc) = port::accept_au(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        match calc {
            Some(c) => set_result(
                new_rec,
                c"au".as_ptr(),
                Some(c),
                Some(111),
                Some(data_check_size),
                Some(file_check_size),
            ),
            None => set_result(new_rec, c"au".as_ptr(), None, Some(111), None, None),
        }
    }
    1
}

/// `header_check_axp` (`src/file_axp.c`). # Safety: rec valido.
pub unsafe extern "C" fn header_check_axp_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_result(new_rec, c"axp".as_ptr(), None, Some(0x70 + 34), None, Some(file_check_axp_impl));
        let bs = ((new_rec as *const u8).add(REC_BLOCKSIZE) as *const c_uint).read_unaligned();
        if bs >= 0x34 {
            let base = new_rec as *mut u8;
            std::ptr::write_unaligned(
                base.add(REC_DATA_CHECK) as *mut DataCheckFn,
                data_check_axp_impl,
            );
        }
    }
    1
}

/// `header_check_axx` (`src/file_axx.c`). # Safety: buffer>0x25+5, rec valido.
pub unsafe extern "C" fn header_check_axx_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let len = match slice.get(0x10 + 0x15..0x10 + 0x15 + 4) {
        Some(s) => u32::from_le_bytes([s[0], s[1], s[2], s[3]]),
        None => return 0,
    };
    if len < 5 {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_result(
            new_rec,
            c"axx".as_ptr(),
            None,
            Some(0x25u64 + u64::from(len)),
            None,
            Some(file_check_axx_impl),
        );
    }
    1
}

/// Registros (orden de cada register_* C).
pub unsafe extern "C" fn register_header_check_apple_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0, port::SIG_APPLE.as_ptr().cast::<c_void>(), 8, header_check_apple_impl, file_stat);
    }
}
/// Registro ari.
pub unsafe extern "C" fn register_header_check_ari_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0, port::SIG_ARI.as_ptr().cast::<c_void>(), 12, header_check_ari_impl, file_stat);
    }
}
/// Registro arj.
pub unsafe extern "C" fn register_header_check_arj_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0, port::SIG_ARJ.as_ptr().cast::<c_void>(), 2, header_check_arj_impl, file_stat);
    }
}
/// Registro asl.
pub unsafe extern "C" fn register_header_check_asl_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0, port::SIG_ASL.as_ptr().cast::<c_void>(), 9, header_check_asl_impl, file_stat);
    }
}
/// Registro asm.
pub unsafe extern "C" fn register_header_check_asm_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0, port::SIG_ASM.as_ptr().cast::<c_void>(), 16, header_check_asm_impl, file_stat);
    }
}
/// Registro au.
pub unsafe extern "C" fn register_header_check_au_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0, port::SIG_AU.as_ptr().cast::<c_void>(), 4, header_check_au_impl, file_stat);
    }
}
/// Registro axp.
pub unsafe extern "C" fn register_header_check_axp_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0, port::SIG_AXP.as_ptr().cast::<c_void>(), port::SIG_AXP.len() as c_uint, header_check_axp_impl, file_stat);
    }
}
/// Registro axx.
pub unsafe extern "C" fn register_header_check_axx_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0, port::SIG_AXX.as_ptr().cast::<c_void>(), 21, header_check_axx_impl, file_stat);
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

define_hint!(header_check_apple_impl, register_header_check_apple_impl,
    file_hint_apple, rust_anything_file_hint_apple_obj,
    rust_anything_header_check_apple, rust_anything_register_header_check_apple,
    c"apple", c"AppleSingle/AppleDouble", port::HINT_APPLE);
define_hint!(header_check_ari_impl, register_header_check_ari_impl,
    file_hint_ari, rust_anything_file_hint_ari_obj,
    rust_anything_header_check_ari, rust_anything_register_header_check_ari,
    c"ari", c"ARRI Raw Video", port::HINT_ARI);
define_hint!(header_check_arj_impl, register_header_check_arj_impl,
    file_hint_arj, rust_anything_file_hint_arj_obj,
    rust_anything_header_check_arj, rust_anything_register_header_check_arj,
    c"arj", c"ARJ archive", port::HINT_ARJ);
define_hint!(header_check_asl_impl, register_header_check_asl_impl,
    file_hint_asl, rust_anything_file_hint_asl_obj,
    rust_anything_header_check_asl, rust_anything_register_header_check_asl,
    c"asl", c"Adobe Layer Style", port::HINT_ASL);
define_hint!(header_check_asm_impl, register_header_check_asm_impl,
    file_hint_asm, rust_anything_file_hint_asm_obj,
    rust_anything_header_check_asm, rust_anything_register_header_check_asm,
    c"asm", c"Pro/ENGINEER Assembly", port::HINT_ASM);
define_hint!(header_check_au_impl, register_header_check_au_impl,
    file_hint_au, rust_anything_file_hint_au_obj,
    rust_anything_header_check_au, rust_anything_register_header_check_au,
    c"au", c"Sun/NeXT audio data", port::HINT_AU);
define_hint!(header_check_axp_impl, register_header_check_axp_impl,
    file_hint_axp, rust_anything_file_hint_axp_obj,
    rust_anything_header_check_axp, rust_anything_register_header_check_axp,
    c"axp", c"Pinnacle Studio", port::HINT_AXP);
define_hint!(header_check_axx_impl, register_header_check_axx_impl,
    file_hint_axx, rust_anything_file_hint_axx_obj,
    rust_anything_header_check_axx, rust_anything_register_header_check_axx,
    c"axx", c"AxCrypt", port::HINT_AXX);

/// Getter harness de `data_check_axp`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_axp() -> DataCheckFn {
    data_check_axp_impl
}
/// Getter harness de `file_check_arj`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_arj() -> FileCheckFn {
    file_check_arj_impl
}
/// Getter harness de `file_check_asm`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_asm() -> FileCheckFn {
    file_check_asm_impl
}
/// Getter harness de `file_check_axp`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_axp() -> FileCheckFn {
    file_check_axp_impl
}
/// Getter harness de `file_check_axx`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_axx() -> FileCheckFn {
    file_check_axx_impl
}
