//! C ABI del lote ace/aseprite/asf, escrita a mano (mismo
//! patron que `batch90-rs`). Todo el `unsafe` vive en este
//! fichero; `port.rs` es safe Rust.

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
/// Firma de `file_check` (`void (*)(file_recovery_t*)` en C).
pub type FileCheckFn = unsafe extern "C" fn(*mut FileRecovery);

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
    fn get_crc32(buf: *const c_void, len: c_uint, seed: u32) -> c_uint;
    fn td_ntfs2utc(ntfstime: i64) -> i64;
    fn my_fseek(stream: *mut c_void, offset: i64, whence: c_int) -> c_int;
    #[link_name = "fread"]
    fn libc_fread(ptr: *mut c_void, size: usize, nmemb: usize, stream: *mut c_void) -> usize;
    #[link_name = "feof"]
    fn libc_feof(stream: *mut c_void) -> c_int;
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
const REC_OFFSET_OK: usize = 2136;
const REC_OFFSET_ERROR: usize = 2144;
const REC_CALC: usize = 2160;
const REC_DATA_CHECK: usize = 2168;
const REC_FILE_CHECK: usize = 2176;

// SAFETY: `FileHint` solo se usa en estaticos const en C.
unsafe impl Sync for FileHint {}

type DataCheckFn = unsafe extern "C" fn(*const u8, c_uint, *mut FileRecovery) -> c_int;

fn g16(b: &[u8], off: usize) -> u16 {
    b.get(off..off + 2)
        .map(|s| u16::from_le_bytes([s[0], s[1]]))
        .unwrap_or(0)
}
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

/// `check_ace_crc` (`src/file_ace.c`): CRC16 (bajos del CRC32) sobre len bytes.
/// # Safety (C ABI): handle valido posicionado en el primer byte a crcer.
unsafe fn check_ace_crc_impl(handle: *mut c_void, mut len: u32, crc_low: u16) -> bool {
    // SAFETY: contrato C.
    unsafe {
        let mut crc32: u32 = 0xFFFF_FFFF;
        let mut buffer = [0u8; 4096];
        while len > 0 {
            let count = len.min(4096);
            if libc_fread(buffer.as_mut_ptr().cast::<c_void>(), 1, count as usize, handle) != count as usize {
                return false;
            }
            crc32 = get_crc32(buffer.as_ptr().cast::<c_void>(), count, crc32);
            len -= count;
        }
        u32::from(crc_low) == (crc32 & 0xFFFF)
    }
}

/// `file_check_ace` (`src/file_ace.c`): cadena de bloques con CRC.
/// # Safety (C ABI): rec valido con handle posicionable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_check_ace_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        let handle = (base.add(REC_HANDLE) as *const *mut c_void).read_unaligned();
        let fs_ptr = base.add(REC_FILE_SIZE) as *mut u64;
        let oe_ptr = base.add(REC_OFFSET_ERROR) as *mut u64;
        let ok_ptr = base.add(REC_OFFSET_OK) as *mut u64;
        oe_ptr.write_unaligned(0);
        ok_ptr.write_unaligned(0);
        fs_ptr.write_unaligned(0);
        if handle.is_null() || my_fseek(handle, 0, 0) < 0 {
            return;
        }
        loop {
            if libc_feof(handle) != 0 {
                return;
            }
            let mut buffer = [0u8; port::ACE_HDR_SIZE];
            if libc_fread(buffer.as_mut_ptr().cast::<c_void>(), port::ACE_HDR_SIZE, 1, handle) != 1 {
                return;
            }
            let htype = buffer[4];
            let hsize = g16(&buffer, 2);
            if htype == 0 && hsize == 0 {
                return;
            }
            if !matches!(htype, 0 | 1 | 2 | 5) {
                return;
            }
            if hsize < 3 {
                return;
            }
            // retroceder hasta despues del campo size (offset 4 del bloque)
            if my_fseek(handle, -(port::ACE_HDR_SIZE as i64) + 4, 1) < 0
                || !check_ace_crc_impl(handle, u32::from(hsize), g16(&buffer, 0))
            {
                oe_ptr.write_unaligned(fs_ptr.read_unaligned());
                fs_ptr.write_unaligned(0);
                return;
            }
            let mut new_size = fs_ptr.read_unaligned() + 4 + u64::from(hsize);
            if new_size >= 0x8000_0000_0000_0000 - 0x1_0000_0000 {
                fs_ptr.write_unaligned(0);
                return;
            }
            if g16(&buffer, 5) & 1 != 0 {
                new_size += u64::from(g32(&buffer, 7));
                fs_ptr.write_unaligned(new_size);
                if my_fseek(handle, new_size as i64, 0) < 0 {
                    oe_ptr.write_unaligned(new_size);
                    fs_ptr.write_unaligned(0);
                    return;
                }
            } else {
                fs_ptr.write_unaligned(new_size);
            }
        }
    }
}

/// `header_check_ace` (`src/file_ace.c`). # Safety: buffer>=11, rec valido.
pub unsafe extern "C" fn header_check_ace_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    if !port::accept_ace(slice) {
        return 0;
    }
    // SAFETY: contrato C (min = 2+2+1+2+7+16 = 30).
    unsafe {
        reset_file_recovery(new_rec);
        set_result(new_rec, c"ace".as_ptr(), None, Some(30), None, Some(file_check_ace_impl));
    }
    1
}

/// `header_check_aseprite` (`src/file_aseprite.c`).
/// # Safety (C ABI): buffer>=128, rec valido.
pub unsafe extern "C" fn header_check_aseprite_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let Some(calc) = port::accept_aseprite(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_result(new_rec, c"aseprite".as_ptr(), Some(calc), None, Some(data_check_size), Some(file_check_size));
    }
    1
}

/// `header_check_asf` (`src/file_asf.c`). # Safety: buffer>30, rec valido.
pub unsafe extern "C" fn header_check_asf_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let Some((ext, offset_prop, fdate, size)) = port::accept_asf(slice) else {
        return 0;
    };
    let ext_ptr = match ext {
        "wma" => c"wma".as_ptr(),
        "wmv" => c"wmv".as_ptr(),
        _ => c"asf".as_ptr(),
    };
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        let base = new_rec as *mut u8;
        std::ptr::write_unaligned(
            base.add(REC_TIME) as *mut i64,
            td_ntfs2utc(fdate as i64),
        );
        if size > 0 {
            set_result(new_rec, ext_ptr, Some(size), Some(offset_prop), Some(data_check_size), Some(file_check_size));
        } else {
            set_result(new_rec, ext_ptr, None, Some(offset_prop), None, None);
        }
    }
    1
}

/// Registros (orden de cada register_* C).
pub unsafe extern "C" fn register_header_check_ace_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(7, port::SIG_ACE.as_ptr().cast::<c_void>(), 7, header_check_ace_impl, file_stat);
    }
}
/// Registro aseprite.
pub unsafe extern "C" fn register_header_check_aseprite_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(4, port::SIG_ASEPRITE.as_ptr().cast::<c_void>(), 2, header_check_aseprite_impl, file_stat);
    }
}
/// Registro asf.
pub unsafe extern "C" fn register_header_check_asf_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0, port::SIG_ASF.as_ptr().cast::<c_void>(), 16, header_check_asf_impl, file_stat);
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

define_hint!(header_check_ace_impl, register_header_check_ace_impl,
    file_hint_ace, rust_anything_file_hint_ace_obj,
    rust_anything_header_check_ace, rust_anything_register_header_check_ace,
    c"ace", c"ACE archive", port::HINT_ACE);
define_hint!(header_check_aseprite_impl, register_header_check_aseprite_impl,
    file_hint_aseprite, rust_anything_file_hint_aseprite_obj,
    rust_anything_header_check_aseprite, rust_anything_register_header_check_aseprite,
    c"aseprite", c"LibreSprite/Aseprite .ase/.aseprite Files.", port::HINT_ASEPRITE);
define_hint!(header_check_asf_impl, register_header_check_asf_impl,
    file_hint_asf, rust_anything_file_hint_asf_obj,
    rust_anything_header_check_asf, rust_anything_register_header_check_asf,
    c"asf", c"ASF, WMA, WMV: Advanced Streaming Format used for Audio/Video", port::HINT_ASF);

/// Getter harness de `file_check_ace`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_ace() -> FileCheckFn {
    file_check_ace_impl
}
