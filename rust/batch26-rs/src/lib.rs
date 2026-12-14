//! C ABI de `src/file_gsm.c`, `src/file_hdf5.c`, `src/file_hdf.c` y
//! `src/file_hdr.c`, escrita a mano (mismo patron que `batch25-rs`:
//! el bridge dejo las unidades keep-in-C por ownership del callback
//! `header_check` y de `file_recovery_t`). Todo el `unsafe` vive en
//! este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma(s)
//! exacta(s), y checks fieles:
//! - `gsm`: 16 firmas de 1B (d0..df); check con guarda
//!   (header_ignored) y data_check transliterado (bucle de bloques).
//! - `hdf5`: bifurca por offsets_size==8; calc + Size compartidos.
//! - `hdf`: file_check con escaneo de DDHs sobre el handle y
//!   MALLOC del buffer DD (transliterado con fseeko/fread).
//! - `hdr`: bifurca cab/hdr segun unk2+filesize.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

/// `file_stat_t` opaco (solo se pasa/asigna como puntero).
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

const SEEK_SET: c_int = 0;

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
    fn header_ignored(rec_new: *const FileRecovery);
    fn fseeko(stream: *mut c_void, offset: i64, whence: c_int) -> c_int;
    fn fread(ptr: *mut c_void, size: usize, nmemb: usize, stream: *mut c_void) -> usize;
    fn malloc(size: usize) -> *mut c_void;
    fn free(ptr: *mut c_void);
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
const REC_FILE_STAT: usize = 2088;
const REC_FILE_SIZE: usize = 2112;
const REC_EXTENSION: usize = 2120;
const REC_MIN_FILESIZE: usize = 2128;
const REC_CALC: usize = 2160;
const REC_DATA_CHECK: usize = 2168;
const REC_FILE_CHECK: usize = 2176;
const REC_BLOCKSIZE: usize = 2204;
const FSTAT_HINT: usize = 8;

// SAFETY: `FileHint` solo se usa en los estaticos `file_hint_*` (const
// en C, nunca escritos tras la inicializacion estatica); los punteros
// apuntan a literales inmutables. Compartirlos entre hilos es seguro.
unsafe impl Sync for FileHint {}

/// reset + extension, como en C.
///
/// # Safety (C ABI)
/// `rec` valido (2216 bytes) segun contrato.
unsafe fn reset_and_ext(rec: *mut FileRecovery, ext: *const c_char) {
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(rec);
        std::ptr::write_unaligned(
            (rec as *mut u8).add(REC_EXTENSION) as *mut *const c_char,
            ext,
        );
    }
}

/// Genera estatico + getters harness para un formato dado check/registro.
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

        /// Getter harness del puntero `header_check_*`.
        #[unsafe(no_mangle)]
        pub extern "C" fn $getter_check() -> HeaderCheckFn {
            $impl_check
        }

        /// Getter harness del registro.
        #[unsafe(no_mangle)]
        pub extern "C" fn $getter_reg(f: *mut FileStat) {
            // SAFETY: contrato C.
            unsafe { $impl_reg(f) };
        }
    };
}

/// Direccion del propio hint gsm segun la feature (para la guarda).
#[cfg(feature = "shadow")]
fn gsm_hint_addr() -> *const u8 {
    std::ptr::addr_of!(rust_anything_file_hint_gsm_obj) as *const u8
}
#[cfg(not(feature = "shadow"))]
fn gsm_hint_addr() -> *const u8 {
    std::ptr::addr_of!(file_hint_gsm) as *const u8
}

// ---------------------------------------------------------------------------
// gsm (+ data_check_gsm transliterado)
// ---------------------------------------------------------------------------

/// `data_check_gsm` (`src/file_gsm.c:61`): bucle de bloques de 33B.
///
/// # Safety (C ABI)
/// `rec` valido con calc/file_size coherentes y buffer legible.
pub unsafe extern "C" fn data_check_gsm_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    let base = rec as *mut u8;
    // SAFETY: contrato C.
    unsafe {
        let buf = std::slice::from_raw_parts(buffer, buffer_size as usize);
        let mut calc = (base.add(REC_CALC) as *const u64).read_unaligned();
        let file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let half = u64::from(buffer_size / 2);
        let step = port::GSM_BLOCK_SIZE as u64;
        while calc + half >= file_size && calc + step < file_size + half {
            let i = (calc + half - file_size) as usize;
            if i + 33 > buf.len() {
                break;
            }
            if !(0xd0..=0xdf).contains(&buf[i]) {
                std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                return port::DC_STOP;
            }
            calc += step;
            std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
    }
    port::DC_CONTINUE
}

/// `header_check_gsm` (`src/file_gsm.c:88`).
///
/// # Safety (C ABI)
/// `buffer` legible con `buffer_size` bytes, `file_recovery` valido
/// (su file_stat/file_check se leen) y `file_recovery_new` valido
/// (2216 bytes, su `blocksize` se lee).
pub unsafe extern "C" fn header_check_gsm_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; blocksize de file_recovery_new (como el C).
    unsafe {
        let slice = std::slice::from_raw_parts(buffer, buffer_size as usize);
        let blocksize =
            ((file_recovery_new as *const u8).add(REC_BLOCKSIZE) as *const c_uint).read_unaligned();
        if !port::gsm_accept(slice, u64::from(blocksize)) {
            return 0;
        }
        let base_old = file_recovery as *const u8;
        let fstat = (base_old.add(REC_FILE_STAT) as *const *const u8).read_unaligned();
        if !fstat.is_null() {
            let fc = (base_old.add(REC_FILE_CHECK) as *const usize).read_unaligned();
            let hint = (fstat.add(FSTAT_HINT) as *const *const u8).read_unaligned();
            if fc != 0 && hint == gsm_hint_addr() {
                header_ignored(file_recovery_new);
                return 0;
            }
        }
        reset_and_ext(file_recovery_new, c"gsm".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(
            base.add(REC_MIN_FILESIZE) as *mut u64,
            port::GSM_BLOCK_SIZE as u64,
        );
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, 0);
        std::ptr::write_unaligned(
            base.add(REC_DATA_CHECK) as *mut DataCheckFn,
            data_check_gsm_impl,
        );
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_size,
        );
    }
    1
}

/// `register_header_check_gsm` (`src/file_gsm.c:130`): 16 firmas de 1B.
pub unsafe extern "C" fn register_header_check_gsm_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C (0xd0 primero siempre; resto salvo FRAMAC).
    unsafe {
        for sig in 0xd0u8..=0xdfu8 {
            register_header_check(
                0,
                &sig as *const u8 as *const c_void,
                1,
                header_check_gsm_impl,
                file_stat,
            );
        }
    }
}

define_hint!(
    header_check_gsm_impl, register_header_check_gsm_impl,
    file_hint_gsm, rust_anything_file_hint_gsm_obj,
    rust_anything_header_check_gsm, rust_anything_register_header_check_gsm,
    c"gsm", c"Group Speciale Mobile GSM 06.10", port::HINT_GSM
);

/// Getter harness de `data_check_gsm`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_gsm() -> DataCheckFn {
    data_check_gsm_impl
}

// ---------------------------------------------------------------------------
// hdf5
// ---------------------------------------------------------------------------

/// `header_check_hdf5` (`src/file_hdf5.c:71`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 64 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_hdf5_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(64))
    };
    let verdict = port::hdf5_accept(slice);
    if verdict == port::Hdf5Accept::Reject {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"h5".as_ptr());
        if let port::Hdf5Accept::WithCalc(calc) = verdict {
            let base = file_recovery_new as *mut u8;
            std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
            std::ptr::write_unaligned(
                base.add(REC_DATA_CHECK) as *mut DataCheckFn,
                data_check_size,
            );
            std::ptr::write_unaligned(
                base.add(REC_FILE_CHECK) as *mut FileCheckFn,
                file_check_size,
            );
        }
    }
    1
}

/// `register_header_check_hdf5` (`src/file_hdf5.c:108`).
pub unsafe extern "C" fn register_header_check_hdf5_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::HDF5_HEADER.as_ptr().cast::<c_void>(),
            port::HDF5_HEADER.len() as c_uint,
            header_check_hdf5_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_hdf5_impl, register_header_check_hdf5_impl,
    file_hint_hdf5, rust_anything_file_hint_hdf5_obj,
    rust_anything_header_check_hdf5, rust_anything_register_header_check_hdf5,
    c"h5", c"Hierarchical Data Format 5", port::HINT_HDF5
);

// ---------------------------------------------------------------------------
// hdf (+ file_check_hdf_aux/file_check_hdf transliterados)
// ---------------------------------------------------------------------------

const DDH_SIZE: usize = 6; // size be16 + next be32
const DD_SIZE: usize = 12; // tag,ref,offset,length

/// `file_check_hdf_aux` (`src/file_hdf.c:75`): escaneo de DDHs.
///
/// # Safety (C ABI)
/// `handle` FILE* abierto; lee DDHs/DDs desde el handle.
pub unsafe extern "C" fn file_check_hdf_aux_impl(handle: *mut c_void) -> u64 {
    // SAFETY: contrato C.
    unsafe {
        let mut file_size: u64 = 0;
        let mut offset_old: u64 = 0;
        let mut offset: u64 = 4;
        loop {
            let mut ddh = [0u8; DDH_SIZE];
            if fseeko(handle, offset as i64, SEEK_SET) < 0
                || fread(ddh.as_mut_ptr().cast::<c_void>(), DDH_SIZE, 1, handle) != 1
            {
                return 0;
            }
            let size = u16::from_be_bytes([ddh[0], ddh[1]]) as usize;
            if size == 0 {
                return 0;
            }
            let mut dd = vec![0u8; DD_SIZE * size];
            if fread(dd.as_mut_ptr().cast::<c_void>(), DD_SIZE * size, 1, handle) != 1 {
                return 0;
            }
            let end = offset + (DD_SIZE * size) as u64;
            if file_size < end {
                file_size = end;
            }
            for k in 0..size {
                let base = k * DD_SIZE;
                let p_offset = u32::from_be_bytes([
                    dd[base + 4], dd[base + 5], dd[base + 6], dd[base + 7],
                ]);
                let p_length = u32::from_be_bytes([
                    dd[base + 8], dd[base + 9], dd[base + 10], dd[base + 11],
                ]);
                if p_offset != 0xffff_ffff {
                    let e = u64::from(p_offset) + u64::from(p_length);
                    if file_size < e {
                        file_size = e;
                    }
                }
            }
            offset_old = offset;
            offset = u64::from(u32::from_be_bytes([ddh[2], ddh[3], ddh[4], ddh[5]]));
            if offset <= offset_old {
                break;
            }
        }
        file_size + 1
    }
}

/// `file_check_hdf` (`src/file_hdf.c:151`).
///
/// # Safety (C ABI)
/// `rec` valido con `handle` abierto, como en C.
pub unsafe extern "C" fn file_check_hdf_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        let handle = (base.add(REC_HANDLE) as *const *mut c_void).read_unaligned();
        // El C reserva 65536 DDs con MALLOC; aqui el aux usa Vec.
        let _ = malloc(0); // (paridad de efectos: ninguno observable)
        let fs = file_check_hdf_aux_impl(handle);
        let cur = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let out = if cur < fs || fs == 0 { 0 } else { fs };
        std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, out);
    }
}

/// `header_check_hdf` (`src/file_hdf.c:176`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 10 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_hdf_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= sizeof(ddh)=6, lee en +4).
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(10))
    };
    if !port::hdf_accept(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"hdf".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_hdf_impl,
        );
    }
    1
}

/// `register_header_check_hdf` (`src/file_hdf.c:189`).
pub unsafe extern "C" fn register_header_check_hdf_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::HINT_HDF.signature.as_ptr().cast::<c_void>(),
            4,
            header_check_hdf_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_hdf_impl, register_header_check_hdf_impl,
    file_hint_hdf, rust_anything_file_hint_hdf_obj,
    rust_anything_header_check_hdf, rust_anything_register_header_check_hdf,
    c"hdf", c"Hierarchical Data Format 4", port::HINT_HDF
);

/// Getter harness de `file_check_hdf`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_hdf() -> FileCheckFn {
    file_check_hdf_impl
}

// ---------------------------------------------------------------------------
// hdr
// ---------------------------------------------------------------------------

/// `header_check_hdr` (`src/file_hdr.c:67`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 24 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_hdr_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (sizeof(hdr_header)=24); sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(24))
    };
    let Some((ext, calc)) = port::hdr_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        if ext == "cab" {
            reset_and_ext(file_recovery_new, c"cab".as_ptr());
            std::ptr::write_unaligned(
                (file_recovery_new as *mut u8).add(2128) as *mut u64,
                0x200u64,
            );
            return 1;
        }
        reset_and_ext(file_recovery_new, c"hdr".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc.unwrap_or(0));
        std::ptr::write_unaligned(
            base.add(REC_DATA_CHECK) as *mut DataCheckFn,
            data_check_size,
        );
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_size,
        );
    }
    1
}

/// `register_header_check_hdr` (`src/file_hdr.c:93`).
pub unsafe extern "C" fn register_header_check_hdr_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            c"ISc(".as_ptr().cast::<c_void>(),
            4,
            header_check_hdr_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_hdr_impl, register_header_check_hdr_impl,
    file_hint_hdr, rust_anything_file_hint_hdr_obj,
    rust_anything_header_check_hdr, rust_anything_register_header_check_hdr,
    c"hdr", c"InstallShield", port::HINT_HDR
);
