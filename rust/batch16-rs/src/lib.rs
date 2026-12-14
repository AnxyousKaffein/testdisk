//! C ABI de `src/file_ecryptfs.c`, `src/file_edb.c`,
//! `src/file_elf.c` y `src/file_emf.c`, escrita a mano (mismo patron
//! que `batch15-rs`: el bridge dejo las unidades keep-in-C por
//! ownership del callback `header_check` y de `file_recovery_t`).
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma(s)
//! exacta(s), y checks fieles:
//! - `ecryptfs`: XOR+size antes del reset; fija min=calc y su
//!   file_check con clamp transliterado.
//! - `edb`: guarda por hint+file_size==4096 (return 0 seco).
//! - `elf`: cuatro checks ELF32/64 LSB/MSB transliterados.
//! - `emf`: valida header; fija calc y su data_check (bucle de
//!   registros transliterado) si blocksize>=8.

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

unsafe extern "C" {
    fn register_header_check(
        offset: c_uint,
        value: *const c_void,
        length: c_uint,
        header_check: HeaderCheckFn,
        file_stat: *mut FileStat,
    );
    fn reset_file_recovery(file_recovery: *mut FileRecovery);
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

const REC_FILE_SIZE: usize = 2112;
const REC_EXTENSION: usize = 2120;
const REC_MIN_FILESIZE: usize = 2128;
const REC_CALC: usize = 2160;
const REC_DATA_CHECK: usize = 2168;
const REC_FILE_CHECK: usize = 2176;
const REC_BLOCKSIZE: usize = 2204;
const REC_FILE_STAT: usize = 2088;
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

/// Direccion del propio hint `edb` segun la feature (para la guarda).
#[cfg(feature = "shadow")]
fn edb_hint_addr() -> *const u8 {
    std::ptr::addr_of!(rust_anything_file_hint_edb_obj) as *const u8
}
#[cfg(not(feature = "shadow"))]
fn edb_hint_addr() -> *const u8 {
    std::ptr::addr_of!(file_hint_edb) as *const u8
}

// ---------------------------------------------------------------------------
// ecryptfs (+ file_check_ecryptfs transliterado)
// ---------------------------------------------------------------------------

/// `file_check_ecryptfs` (`src/file_ecryptfs.c:65`): clamp de tamano.
///
/// # Safety (C ABI)
/// `rec` valido (2216 bytes), como en C.
pub unsafe extern "C" fn file_check_ecryptfs_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let base = rec as *mut u8;
        let fs = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let calc = (base.add(REC_CALC) as *const u64).read_unaligned();
        let out = port::ecryptfs_file_size(fs, calc);
        std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, out);
    }
}

/// `header_check_ecryptfs` (`src/file_ecryptfs.c:80`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 23 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_ecryptfs_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= sizeof(ecrypfs_header)=23).
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(23))
    };
    let Some(size) = port::ecryptfs_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C. extension "eCryptfs" (sin DJGPP aqui);
    // data_check se anula explicitamente como en el C.
    unsafe {
        reset_and_ext(file_recovery_new, c"eCryptfs".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, size);
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, size);
        std::ptr::write_unaligned(
            base.add(REC_DATA_CHECK) as *mut usize,
            std::ptr::null::<u8>() as usize,
        );
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_ecryptfs_impl,
        );
    }
    1
}

/// `register_header_check_ecryptfs` (`src/file_ecryptfs.c:103`).
pub unsafe extern "C" fn register_header_check_ecryptfs_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::HINT_ECRYPTFS.signature.as_ptr().cast::<c_void>(),
            2,
            header_check_ecryptfs_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_ecryptfs_impl, register_header_check_ecryptfs_impl,
    file_hint_ecryptfs, rust_anything_file_hint_ecryptfs_obj,
    rust_anything_header_check_ecryptfs, rust_anything_register_header_check_ecryptfs,
    c"eCryptfs", c"Encrypted file by eCryptfs", port::HINT_ECRYPTFS
);

/// Getter harness de `file_check_ecryptfs`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_ecryptfs() -> FileCheckFn {
    file_check_ecryptfs_impl
}

// ---------------------------------------------------------------------------
// edb
// ---------------------------------------------------------------------------

/// `header_check_edb` (`src/file_edb.c:53`).
///
/// # Safety (C ABI)
/// `file_recovery` valido (su file_stat/file_size se leen) y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_edb_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C. Guarda: mismo hint + file_size==4096 -> 0 seco.
    unsafe {
        let base = file_recovery as *const u8;
        let fstat = (base.add(REC_FILE_STAT) as *const *const u8).read_unaligned();
        if !fstat.is_null() {
            let hint = (fstat.add(FSTAT_HINT) as *const *const u8).read_unaligned();
            let fsize = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
            if hint == edb_hint_addr() && fsize == 4096 {
                return 0;
            }
        }
        reset_and_ext(file_recovery_new, c"edb".as_ptr());
    }
    1
}

/// `register_header_check_edb` (`src/file_edb.c:70`): firma en 4.
pub unsafe extern "C" fn register_header_check_edb_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            4,
            port::EDB_MAGIC.as_ptr().cast::<c_void>(),
            port::EDB_MAGIC.len() as c_uint,
            header_check_edb_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_edb_impl, register_header_check_edb_impl,
    file_hint_edb, rust_anything_file_hint_edb_obj,
    rust_anything_header_check_edb, rust_anything_register_header_check_edb,
    c"edb", c"Exchange Database", port::HINT_EDB
);

// ---------------------------------------------------------------------------
// elf (cuatro checks)
// ---------------------------------------------------------------------------

macro_rules! define_elf_check {
    ($name:ident, $min_fn:path, $limit:expr) => {
        /// `header_check_elf*` (`src/file_elf.c`).
        ///
        /// # Safety (C ABI)
        /// `buffer` con al menos el header de su clase y `rec` valido.
        pub unsafe extern "C" fn $name(
            buffer: *const u8,
            buffer_size: c_uint,
            _safe_header_only: c_uint,
            _file_recovery: *const FileRecovery,
            file_recovery_new: *mut FileRecovery,
        ) -> c_int {
            // SAFETY: contrato C; sin tocar si rechaza.
            let slice = unsafe {
                std::slice::from_raw_parts(buffer, (buffer_size as usize).min($limit))
            };
            let Some(min_fs) = $min_fn(slice) else {
                return 0;
            };
            // SAFETY: contrato C.
            unsafe {
                reset_and_ext(file_recovery_new, c"elf".as_ptr());
                std::ptr::write_unaligned(
                    (file_recovery_new as *mut u8).add(REC_MIN_FILESIZE) as *mut u64,
                    min_fs,
                );
            }
            1
        }
    };
}

define_elf_check!(header_check_elf32_lsb_impl, port::elf32_lsb_min, 52);
define_elf_check!(header_check_elf32_msb_impl, port::elf32_msb_min, 52);
define_elf_check!(header_check_elf64_lsb_impl, port::elf64_lsb_min, 64);
define_elf_check!(header_check_elf64_msb_impl, port::elf64_msb_min, 64);

/// `register_header_check_elf` (`src/file_elf.c:226`): cuatro firmas.
pub unsafe extern "C" fn register_header_check_elf_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        for (sig, check) in [
            (&port::ELF_SIGS[0] as &[u8; 6], header_check_elf32_lsb_impl as HeaderCheckFn),
            (&port::ELF_SIGS[1] as &[u8; 6], header_check_elf32_msb_impl as HeaderCheckFn),
            (&port::ELF_SIGS[2] as &[u8; 6], header_check_elf64_lsb_impl as HeaderCheckFn),
            (&port::ELF_SIGS[3] as &[u8; 6], header_check_elf64_msb_impl as HeaderCheckFn),
        ] {
            register_header_check(
                0,
                sig.as_ptr().cast::<c_void>(),
                6,
                check,
                file_stat,
            );
        }
    }
}

define_hint!(
    header_check_elf32_lsb_impl, register_header_check_elf_impl,
    file_hint_elf, rust_anything_file_hint_elf_obj,
    rust_anything_header_check_elf, rust_anything_register_header_check_elf,
    c"elf", c"Executable and Linking Format", port::HINT_ELF
);

/// Getter harness de `header_check_elf32_msb`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_elf32_msb() -> HeaderCheckFn {
    header_check_elf32_msb_impl
}

/// Getter harness de `header_check_elf64_lsb`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_elf64_lsb() -> HeaderCheckFn {
    header_check_elf64_lsb_impl
}

/// Getter harness de `header_check_elf64_msb`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_elf64_msb() -> HeaderCheckFn {
    header_check_elf64_msb_impl
}

// ---------------------------------------------------------------------------
// emf (+ data_check_emf transliterado)
// ---------------------------------------------------------------------------

/// `data_check_emf` (`src/file_emf.c:215`): bucle de registros EMR.
///
/// # Safety (C ABI)
/// `rec` valido con calc/file_size coherentes y buffer legible.
pub unsafe extern "C" fn data_check_emf_impl(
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
        while calc + half >= file_size && calc + 8 < file_size + half {
            let i = (calc + half - file_size) as usize;
            if i + 8 > buf.len() {
                break;
            }
            let itype = u32::from_le_bytes([buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]);
            let atom_size = u32::from_le_bytes([
                buf[i + 4], buf[i + 5], buf[i + 6], buf[i + 7],
            ]);
            if atom_size < 8 || atom_size % 4 != 0 || atom_size > 1024 * 1024 {
                std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                return port::DC_ERROR;
            }
            calc += u64::from(atom_size);
            // Como en caf/dad: el C escribe calc en memoria cada vuelta.
            std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
            if itype == port::EMR_EOF {
                return port::DC_STOP;
            }
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
    }
    port::DC_CONTINUE
}

/// `header_check_emf` (`src/file_emf.c:380`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 88 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_emf_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(88))
    };
    let Some(atom) = port::emf_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"emf".as_ptr());
        let base = file_recovery_new as *mut u8;
        let blocksize = (base.add(REC_BLOCKSIZE) as *const c_uint).read_unaligned();
        if blocksize >= 8 {
            std::ptr::write_unaligned(
                base.add(REC_DATA_CHECK) as *mut DataCheckFn,
                data_check_emf_impl,
            );
            // file_check_size compartido: declarado via extern abajo.
            unsafe extern "C" {
                fn file_check_size(rec: *mut FileRecovery);
            }
            std::ptr::write_unaligned(
                base.add(REC_FILE_CHECK) as *mut FileCheckFn,
                file_check_size,
            );
            std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, atom);
        }
    }
    1
}

/// `register_header_check_emf` (`src/file_emf.c:407`): firma en 0x28.
pub unsafe extern "C" fn register_header_check_emf_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0x28,
            port::EMF_SIGN.as_ptr().cast::<c_void>(),
            4,
            header_check_emf_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_emf_impl, register_header_check_emf_impl,
    file_hint_emf, rust_anything_file_hint_emf_obj,
    rust_anything_header_check_emf, rust_anything_register_header_check_emf,
    c"emf", c"Windows Enhanced MetaFile", port::HINT_EMF
);

/// Getter harness de `data_check_emf`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_emf() -> DataCheckFn {
    data_check_emf_impl
}
