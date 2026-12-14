//! C ABI de `src/file_ext.c`, `src/file_ext2.c`, `src/file_fat.c` y
//! `src/file_fbf.c`, escrita a mano (mismo patron que `batch17-rs`:
//! el bridge dejo las unidades keep-in-C por ownership del callback
//! `header_check` y de `file_recovery_t`). Todo el `unsafe` vive en
//! este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma(s)
//! exacta(s), y checks fieles:
//! - `ext`: dos checks (sb con test_EXT2 transliterado, dir con
//!   memcmp) + dos renames transliterados (sb_/inode_).
//! - `ext2`: sb en buffer+0x400, exige bgnr==0, guarda con
//!   header_ignored_adv externa (solo si calc coincide).
//! - `fat`: validacion completa transliterada en port.rs.
//! - `fbf`: reset+extension+1, sin chequeo.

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
/// Firma de `file_rename` (`void (*)(file_recovery_t*)` en C).
pub type FileRenameFn = unsafe extern "C" fn(*mut FileRecovery);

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
    fn header_ignored_adv(old: *const FileRecovery, new: *mut FileRecovery) -> c_int;
    fn file_rename(
        rec: *mut FileRecovery,
        buffer: *const c_void,
        buffer_size: c_int,
        offset: c_int,
        new_ext: *const c_char,
        force_ext: c_int,
    ) -> c_int;
    fn fopen(pathname: *const c_char, mode: *const c_char) -> *mut c_void;
    fn fread(ptr: *mut c_void, size: usize, nmemb: usize, stream: *mut c_void) -> usize;
    fn fclose(stream: *mut c_void) -> c_int;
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

const REC_FILENAME: usize = 0;
const REC_FILE_STAT: usize = 2088;
const REC_FILE_SIZE: usize = 2112;
const REC_EXTENSION: usize = 2120;
const REC_CALC: usize = 2160;
const REC_DATA_CHECK: usize = 2168;
const REC_FILE_CHECK: usize = 2176;
const REC_FILE_RENAME: usize = 2184;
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

/// Genera check simple (reset+extension+1) + registro de una firma.
macro_rules! define_simple {
    ($check_impl:ident, $reg_impl:ident,
     $hint_name:ident, $shadow_name:ident,
     $getter_check:ident, $getter_reg:ident,
     $ext_c:expr, $desc_c:expr, $hint:expr, $sig_expr:expr) => {
        /// `header_check_*` simple (sin chequeo previo).
        ///
        /// # Safety (C ABI)
        /// `file_recovery_new` valido (2216 bytes); buffer ignorado.
        pub unsafe extern "C" fn $check_impl(
            _buffer: *const u8,
            _buffer_size: c_uint,
            _safe_header_only: c_uint,
            _file_recovery: *const FileRecovery,
            file_recovery_new: *mut FileRecovery,
        ) -> c_int {
            // SAFETY: contrato C.
            unsafe { reset_and_ext(file_recovery_new, $ext_c.as_ptr()) };
            1
        }

        /// `register_header_check_*`.
        pub unsafe extern "C" fn $reg_impl(file_stat: *mut FileStat) {
            // SAFETY: contrato C.
            unsafe {
                register_header_check(
                    $hint.sig_offset,
                    $sig_expr.as_ptr().cast::<c_void>(),
                    $sig_expr.len() as c_uint,
                    $check_impl,
                    file_stat,
                );
            }
        }

        define_hint!(
            $check_impl, $reg_impl,
            $hint_name, $shadow_name,
            $getter_check, $getter_reg,
            $ext_c, $desc_c, $hint
        );
    };
}

define_simple!(
    header_check_fbf_impl, register_header_check_fbf_impl,
    file_hint_fbf, rust_anything_file_hint_fbf_obj,
    rust_anything_header_check_fbf, rust_anything_register_header_check_fbf,
    c"fbf", c"SymBackup", port::HINT_FBF, port::FBF_HEADER.as_slice()
);

// ---------------------------------------------------------------------------
// ext (sb + dir, dos renames transliterados)
// ---------------------------------------------------------------------------

/// Lee exactamente `n` bytes de `filename` (aux de rename del C).
///
/// # Safety (C ABI)
/// `filename` C-string valido; devuelve false si no lee `n` exactos.
unsafe fn read_exact(filename: *const c_char, buf: *mut u8, n: usize) -> bool {
    // SAFETY: contrato C.
    unsafe {
        let file = fopen(filename, c"rb".as_ptr());
        if file.is_null() {
            return false;
        }
        let got = fread(buf.cast::<c_void>(), 1, n, file);
        fclose(file);
        got == n
    }
}

/// `data_check_extdir` (`src/file_ext.c:131`): calc=bs/2, STOP.
///
/// # Safety (C ABI)
/// `rec` valido; `buffer_size` es el del llamante, como en C.
pub unsafe extern "C" fn data_check_extdir_impl(
    _buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        std::ptr::write_unaligned(
            (rec as *mut u8).add(REC_CALC) as *mut u64,
            u64::from(buffer_size / 2),
        );
    }
    port::DC_STOP
}

/// `file_rename_ext` (`src/file_ext.c:82`): lee 1024B, `sb_{nr}`.
///
/// # Safety (C ABI)
/// `rec` valido con `filename` C-string, como en C.
pub unsafe extern "C" fn file_rename_ext_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let filename = (rec as *const u8).add(REC_FILENAME) as *const c_char;
        let mut buffer = [0u8; 1024];
        if !read_exact(filename, buffer.as_mut_ptr(), 1024) {
            return;
        }
        let name = port::ext_sb_name(&buffer);
        file_rename(
            rec,
            name.as_ptr().cast::<c_void>(),
            name.len() as c_int,
            0,
            std::ptr::null(),
            1,
        );
    }
}

/// `file_rename_extdir` (`src/file_ext.c:169`): lee 512B, `inode_{n}`.
///
/// # Safety (C ABI)
/// `rec` valido con `filename` C-string, como en C.
pub unsafe extern "C" fn file_rename_extdir_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let filename = (rec as *const u8).add(REC_FILENAME) as *const c_char;
        let mut buffer = [0u8; 512];
        if !read_exact(filename, buffer.as_mut_ptr(), 512) {
            return;
        }
        let inode = u32::from_le_bytes([buffer[0], buffer[1], buffer[2], buffer[3]]);
        let name = format!("inode_{inode}");
        file_rename(
            rec,
            name.as_ptr().cast::<c_void>(),
            name.len() as c_int,
            0,
            std::ptr::null(),
            1,
        );
    }
}

/// `header_check_ext2_sb` (`src/file_ext.c:106`).
///
/// # Safety (C ABI)
/// `buffer` con al menos el superblock (1024B por contrato) y
/// `file_recovery_new` valido (2216 bytes).
pub unsafe extern "C" fn header_check_ext2_sb_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si test_EXT2 falla.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(1024))
    };
    if port::test_ext2(slice) != 0 {
        return 0;
    }
    let log_bs = u32::from_le_bytes([
        slice[port::SB_LOG_BS],
        slice[port::SB_LOG_BS + 1],
        slice[port::SB_LOG_BS + 2],
        slice[port::SB_LOG_BS + 3],
    ]);
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"ext".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(
            base.add(REC_FILE_SIZE) as *mut u64,
            port::EXT2_MIN_BLOCK_SIZE << log_bs,
        );
        std::ptr::write_unaligned(
            base.add(REC_DATA_CHECK) as *mut DataCheckFn,
            data_check_size,
        );
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_size,
        );
        std::ptr::write_unaligned(
            base.add(REC_FILE_RENAME) as *mut FileRenameFn,
            file_rename_ext_impl,
        );
    }
    1
}

/// `header_check_ext2_dir` (`src/file_ext.c:193`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 0x18 bytes legibles y `rec` valido.
pub unsafe extern "C" fn header_check_ext2_dir_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(0x18))
    };
    if !port::ext_dir_ok(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"ext".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(
            base.add(REC_DATA_CHECK) as *mut DataCheckFn,
            data_check_extdir_impl,
        );
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_size,
        );
        std::ptr::write_unaligned(
            base.add(REC_FILE_RENAME) as *mut FileRenameFn,
            file_rename_extdir_impl,
        );
    }
    1
}

/// `register_header_check_ext2_sb` (`src/file_ext.c:208`): dos firmas.
pub unsafe extern "C" fn register_header_check_ext2_sb_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0x38,
            port::HINT_EXT.signature.as_ptr().cast::<c_void>(),
            2,
            header_check_ext2_sb_impl,
            file_stat,
        );
        register_header_check(
            0x4,
            port::EXT_DIR1.as_ptr().cast::<c_void>(),
            8,
            header_check_ext2_dir_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_ext2_sb_impl, register_header_check_ext2_sb_impl,
    file_hint_ext2_sb, rust_anything_file_hint_ext2_sb_obj,
    rust_anything_header_check_ext, rust_anything_register_header_check_ext,
    c"ext", c"ext2/ext3/ext4 Superblock", port::HINT_EXT
);

/// Getter harness de `header_check_ext2_dir`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_ext2_dir() -> HeaderCheckFn {
    header_check_ext2_dir_impl
}

/// Getter harness de `data_check_extdir`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_extdir() -> DataCheckFn {
    data_check_extdir_impl
}

/// Getter harness de `file_rename_ext`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_rename_ext() -> FileRenameFn {
    file_rename_ext_impl
}

/// Getter harness de `file_rename_extdir`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_rename_extdir() -> FileRenameFn {
    file_rename_extdir_impl
}

// ---------------------------------------------------------------------------
// ext2 (fs completo)
// ---------------------------------------------------------------------------

/// Direccion del propio hint `ext2_fs` segun la feature (para la guarda).
#[cfg(feature = "shadow")]
fn ext2_hint_addr() -> *const u8 {
    std::ptr::addr_of!(rust_anything_file_hint_ext2_fs_obj) as *const u8
}
#[cfg(not(feature = "shadow"))]
fn ext2_hint_addr() -> *const u8 {
    std::ptr::addr_of!(file_hint_ext2_fs) as *const u8
}

/// `header_check_ext2_fs` (`src/file_ext2.c:54`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 0x400+1024 bytes legibles, `file_recovery`
/// valido (su file_stat/calc se leen) y `file_recovery_new` valido.
pub unsafe extern "C" fn header_check_ext2_fs_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C: sb = buffer+0x400.
    let sb_ptr = unsafe { buffer.add(0x400) };
    let avail = (buffer_size as usize).saturating_sub(0x400).min(1024);
    let slice = unsafe { std::slice::from_raw_parts(sb_ptr, avail) };
    if port::test_ext2(slice) != 0 {
        return 0;
    }
    let bgnr = u16::from_le_bytes([slice[port::SB_BG_NR], slice[port::SB_BG_NR + 1]]);
    if bgnr != 0 {
        return 0;
    }
    let log_bs = u32::from_le_bytes([
        slice[port::SB_LOG_BS],
        slice[port::SB_LOG_BS + 1],
        slice[port::SB_LOG_BS + 2],
        slice[port::SB_LOG_BS + 3],
    ]);
    let calc = u64::from(u32::from_le_bytes([
        slice[port::SB_BLOCKS],
        slice[port::SB_BLOCKS + 1],
        slice[port::SB_BLOCKS + 2],
        slice[port::SB_BLOCKS + 3],
    ])) * (port::EXT2_MIN_BLOCK_SIZE << log_bs);
    // SAFETY: contrato C. Guarda: mismo hint + calc igual ->
    // header_ignored_adv; si devuelve 0, rechazar.
    unsafe {
        let base_old = file_recovery as *const u8;
        let fstat = (base_old.add(REC_FILE_STAT) as *const *const u8).read_unaligned();
        if !fstat.is_null() {
            let hint = (fstat.add(FSTAT_HINT) as *const *const u8).read_unaligned();
            let calc_old = (base_old.add(REC_CALC) as *const u64).read_unaligned();
            if hint == ext2_hint_addr() && calc_old == calc {
                if header_ignored_adv(file_recovery, file_recovery_new) == 0 {
                    return 0;
                }
            }
        }
        reset_and_ext(file_recovery_new, c"ext2".as_ptr());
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
    1
}

/// `register_header_check_ext2_fs` (`src/file_ext2.c:79`).
pub unsafe extern "C" fn register_header_check_ext2_fs_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0x438,
            port::HINT_EXT2.signature.as_ptr().cast::<c_void>(),
            2,
            header_check_ext2_fs_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_ext2_fs_impl, register_header_check_ext2_fs_impl,
    file_hint_ext2_fs, rust_anything_file_hint_ext2_fs_obj,
    rust_anything_header_check_ext2, rust_anything_register_header_check_ext2,
    c"ext2", c"ext2/ext3/ext4 Filesystem", port::HINT_EXT2
);

// ---------------------------------------------------------------------------
// fat
// ---------------------------------------------------------------------------

/// `header_check_fat` (`src/file_fat.c:79`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 512 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_fat_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= sizeof(fat_boot_sector)=512).
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(512))
    };
    let Some(calc) = port::fat_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"fat".as_ptr());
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
    1
}

/// `register_header_check_fat` (`src/file_fat.c:156`).
pub unsafe extern "C" fn register_header_check_fat_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0x1fe,
            port::HINT_FAT.signature.as_ptr().cast::<c_void>(),
            2,
            header_check_fat_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_fat_impl, register_header_check_fat_impl,
    file_hint_fat, rust_anything_file_hint_fat_obj,
    rust_anything_header_check_fat, rust_anything_register_header_check_fat,
    c"fat", c"FAT", port::HINT_FAT
);
