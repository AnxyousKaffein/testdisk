//! C ABI de los lotes `src/file_1cd.c`, `file_3dm.c`,
//! `file_3ds.c`, `file_7z.c`, `file_DB.c`, `file_ab.c`,
//! `file_abr.c` y `file_acb.c`, escrita a mano (mismo patron
//! que `batch84-rs`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.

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

// SAFETY: `FileHint` solo se usa en estaticos const en C.
unsafe impl Sync for FileHint {}

/// Escribe extension+calc+checks tras reset (patron comun).
/// # Safety (C ABI): `rec` valido (2216 bytes).
unsafe fn set_result(
    rec: *mut FileRecovery,
    ext: *const c_char,
    calc: Option<u64>,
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
        if let Some(dc) = data_check {
            std::ptr::write_unaligned(base.add(REC_DATA_CHECK) as *mut DataCheckFn, dc);
        }
        if let Some(fc) = file_check {
            std::ptr::write_unaligned(base.add(REC_FILE_CHECK) as *mut FileCheckFn, fc);
        }
    }
}

/// `data_check_addressbook` (`src/file_ab.c`).
/// # Safety (C ABI): buffer legible con buffer_size bytes y rec valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn data_check_addressbook_impl(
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
        while calc + half >= file_size && calc + 8 < file_size + half {
            let i = (calc + half - file_size) as usize;
            match port::ab_block_ok(slice, i) {
                Some(length) => calc += u64::from(length),
                None => {
                    std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                    return DC_STOP;
                }
            }
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
    }
    DC_CONTINUE
}

/// `data_check_abr` (`src/file_abr.c`). # Safety como addressbook.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn data_check_abr_impl(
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
        while calc + half >= file_size && calc + 12 < file_size + half {
            let i = (calc + half - file_size) as usize;
            match port::abr_block_ok(slice, i) {
                Some(step) => calc += step,
                None => {
                    std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                    return DC_STOP;
                }
            }
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
    }
    DC_CONTINUE
}

/// `header_check_1cd` (`src/file_1cd.c`). # Safety: buffer>=16, rec valido.
pub unsafe extern "C" fn header_check_1cd_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let Some(calc) = port::accept_1cd(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_result(new_rec, c"1cd".as_ptr(), Some(calc), Some(data_check_size), Some(file_check_size));
    }
    1
}

/// `header_check_3dm` (`src/file_3dm.c`). # Safety: buffer, rec validos.
pub unsafe extern "C" fn header_check_3dm_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    if !port::accept_3dm(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_result(new_rec, c"3dm".as_ptr(), None, None, None);
    }
    1
}

/// `header_check_3ds` (`src/file_3ds.c`). # Safety: buffer>=18, rec valido.
pub unsafe extern "C" fn header_check_3ds_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let Some(calc) = port::accept_3ds(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_result(new_rec, c"3ds".as_ptr(), Some(calc), Some(data_check_size), Some(file_check_size));
    }
    1
}

/// `header_check_7z` (`src/file_7z.c`). # Safety: buffer>=32, rec valido.
pub unsafe extern "C" fn header_check_7z_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let Some(calc) = port::accept_7z(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_result(new_rec, c"7z".as_ptr(), Some(calc), Some(data_check_size), Some(file_check_size));
        let base = new_rec as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MINFS) as *mut u64, 31);
    }
    1
}

/// `header_check_DB` (`src/file_DB.c`). # Safety: rec valido.
pub unsafe extern "C" fn header_check_db_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_result(new_rec, c"DB".as_ptr(), None, None, None);
    }
    1
}

/// `header_check_addressbook` (`src/file_ab.c`). # Safety: buffer>=8, rec valido.
pub unsafe extern "C" fn header_check_addressbook_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let Some(length) = port::ab_valid(slice) else {
        return 0;
    };
    if slice.get(2) != Some(&0x1a) && slice.get(2) != Some(&0x0a) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        let bs = ((new_rec as *const u8).add(REC_BLOCKSIZE) as *const c_uint).read_unaligned();
        std::ptr::write_unaligned(
            (new_rec as *mut u8).add(REC_EXTENSION) as *mut *const c_char,
            c"ab".as_ptr(),
        );
        if bs >= 8 {
            set_result(
                new_rec,
                c"ab".as_ptr(),
                Some(u64::from(length)),
                Some(data_check_addressbook_impl),
                Some(file_check_size),
            );
        }
    }
    1
}

/// `header_check_abr` (`src/file_abr.c`). # Safety: buffer>=16, rec valido.
pub unsafe extern "C" fn header_check_abr_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let mut i: u64 = 4;
    let bufsz = u64::from(buffer_size);
    while i + 12 < bufsz && i < 512 - 12 {
        let io = i as usize;
        if slice.get(io..io + 4) != Some(&b"8BIM"[..]) {
            return 0;
        }
        let step = port::abr_block_ok(slice, io).unwrap_or(0);
        i += step;
    }
    let first_size = if slice.len() >= 16 {
        u64::from(u32::from_be_bytes([slice[12], slice[13], slice[14], slice[15]]))
    } else {
        0
    };
    let total = 4 + 12 + first_size;
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_result(new_rec, c"abr".as_ptr(), Some(total), None, None);
        let base = new_rec as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MINFS) as *mut u64, total);
        let bs = (base.add(REC_BLOCKSIZE) as *const c_uint).read_unaligned();
        if bs >= 12 {
            std::ptr::write_unaligned(
                base.add(REC_DATA_CHECK) as *mut DataCheckFn,
                data_check_abr_impl,
            );
            std::ptr::write_unaligned(
                base.add(REC_FILE_CHECK) as *mut FileCheckFn,
                file_check_size,
            );
        }
    }
    1
}

/// `header_check_acb` (`src/file_acb.c`). # Safety: rec valido.
pub unsafe extern "C" fn header_check_acb_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_result(new_rec, c"acb".as_ptr(), None, None, None);
    }
    1
}

/// Registros de los 8 formatos (orden de cada register_* C).
pub unsafe extern "C" fn register_header_check_1cd_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0, port::SIG_1CD.as_ptr().cast::<c_void>(), 9, header_check_1cd_impl, file_stat);
    }
}
/// Registro 3dm.
pub unsafe extern "C" fn register_header_check_3dm_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0, b"3D Geometry File Format ".as_ptr().cast::<c_void>(), 24, header_check_3dm_impl, file_stat);
    }
}
/// Registro 3ds.
pub unsafe extern "C" fn register_header_check_3ds_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(6, port::SIG_3DS.as_ptr().cast::<c_void>(), 4, header_check_3ds_impl, file_stat);
    }
}
/// Registro 7z.
pub unsafe extern "C" fn register_header_check_7z_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0, port::SIG_7Z.as_ptr().cast::<c_void>(), 6, header_check_7z_impl, file_stat);
    }
}
/// Registro DB.
pub unsafe extern "C" fn register_header_check_db_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0, port::SIG_DB.as_ptr().cast::<c_void>(), 6, header_check_db_impl, file_stat);
    }
}
/// Registro ab.
pub unsafe extern "C" fn register_header_check_ab_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0, b"LJ".as_ptr().cast::<c_void>(), 2, header_check_addressbook_impl, file_stat);
    }
}
/// Registro abr.
pub unsafe extern "C" fn register_header_check_abr_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(2, port::SIG_ABR.as_ptr().cast::<c_void>(), 11, header_check_abr_impl, file_stat);
    }
}
/// Registro acb.
pub unsafe extern "C" fn register_header_check_acb_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0, port::SIG_ACB.as_ptr().cast::<c_void>(), 7, header_check_acb_impl, file_stat);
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

define_hint!(header_check_1cd_impl, register_header_check_1cd_impl,
    file_hint_1cd, rust_anything_file_hint_1cd_obj,
    rust_anything_header_check_1cd, rust_anything_register_header_check_1cd,
    c"1cd", c"Russian Finance 1C:Enterprise 8", port::HINT_1CD);
define_hint!(header_check_3dm_impl, register_header_check_3dm_impl,
    file_hint_3dm, rust_anything_file_hint_3dm_obj,
    rust_anything_header_check_3dm, rust_anything_register_header_check_3dm,
    c"3dm", c"Rhino / openNURBS", port::HINT_3DM);
define_hint!(header_check_3ds_impl, register_header_check_3ds_impl,
    file_hint_3ds, rust_anything_file_hint_3ds_obj,
    rust_anything_header_check_3ds, rust_anything_register_header_check_3ds,
    c"3ds", c"3d Studio", port::HINT_3DS);
define_hint!(header_check_7z_impl, register_header_check_7z_impl,
    file_hint_7z, rust_anything_file_hint_7z_obj,
    rust_anything_header_check_7z, rust_anything_register_header_check_7z,
    c"7z", c"7zip archive file", port::HINT_7Z);
define_hint!(header_check_db_impl, register_header_check_db_impl,
    file_hint_DB, rust_anything_file_hint_DB_obj,
    rust_anything_header_check_DB, rust_anything_register_header_check_DB,
    c"DB", c"", port::HINT_DB);
define_hint!(header_check_addressbook_impl, register_header_check_ab_impl,
    file_hint_addressbook, rust_anything_file_hint_ab_obj,
    rust_anything_header_check_ab, rust_anything_register_header_check_ab,
    c"ab", c"MAC Address Book", port::HINT_AB);
define_hint!(header_check_abr_impl, register_header_check_abr_impl,
    file_hint_abr, rust_anything_file_hint_abr_obj,
    rust_anything_header_check_abr, rust_anything_register_header_check_abr,
    c"abr", c"Adobe Brush", port::HINT_ABR);
define_hint!(header_check_acb_impl, register_header_check_acb_impl,
    file_hint_acb, rust_anything_file_hint_acb_obj,
    rust_anything_header_check_acb, rust_anything_register_header_check_acb,
    c"acb", c"Adobe Color Book", port::HINT_ACB);

/// Getter harness de `data_check_addressbook`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_addressbook() -> DataCheckFn {
    data_check_addressbook_impl
}
/// Getter harness de `data_check_abr`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_abr() -> DataCheckFn {
    data_check_abr_impl
}
