//! C ABI de `src/file_par2.c`, `src/file_pcap.c`, `src/file_pcb.c`
//! y `src/file_pct.c`, escrita a mano (mismo patron que
//! `batch42-rs`: el bridge dejo las unidades keep-in-C por
//! ownership del callback `header_check` y de `file_recovery_t`).
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma
//! exacta, y checks fieles:
//! - `par2`: guarda adv si ya es par2; bifurca por blocksize<16;
//!   data_check y rename propios transliterados.
//! - `pcap`: simple; dos firmas LE.
//! - `pcb`: simple con min=8.
//! - `pct`: guarda adv solo si el recovery viejo es INDD;
//!   file_check propio (recorte a multiplo de 64KiB).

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

const SEEK_SET: c_int = 0;
/// `DC_CONTINUE`/`DC_STOP` (`src/filegen.h`).
const DC_CONTINUE: c_int = 0;
const DC_STOP: c_int = 1;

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
    fn fopen(path: *const c_char, mode: *const c_char) -> *mut c_void;
    fn fread(ptr: *mut c_void, size: usize, nmemb: usize, stream: *mut c_void) -> usize;
    fn fclose(stream: *mut c_void) -> c_int;
    fn fseeko(stream: *mut c_void, offset: i64, whence: c_int) -> c_int;
    /// `file_hint_indd` real (cruce entre unidades, como el C).
    #[link_name = "file_hint_indd"]
    static FILE_HINT_INDD_EXT: FileHint;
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
const REC_MIN_FILESIZE: usize = 2128;
const REC_CALC: usize = 2160;
const REC_DATA_CHECK: usize = 2168;
const REC_FILE_CHECK: usize = 2176;
const REC_FILE_RENAME: usize = 2184;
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

/// Direccion del propio hint par2 segun la feature (para la guarda).
#[cfg(feature = "shadow")]
fn par2_hint_addr() -> *const u8 {
    std::ptr::addr_of!(rust_anything_file_hint_par2_obj) as *const u8
}
#[cfg(not(feature = "shadow"))]
fn par2_hint_addr() -> *const u8 {
    std::ptr::addr_of!(file_hint_par2) as *const u8
}

// ---------------------------------------------------------------------------
// par2 (+ data_check_par2 / file_rename_par2 transliterados)
// ---------------------------------------------------------------------------

/// `data_check_par2` (`src/file_par2.c:58`).
///
/// # Safety (C ABI)
/// `buffer` legible con `buffer_size` bytes y `rec` valido.
pub unsafe extern "C" fn data_check_par2_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    rec: *mut FileRecovery,
) -> c_int {
    let base = rec as *mut u8;
    // SAFETY: contrato C.
    unsafe {
        let mut calc = (base.add(REC_CALC) as *const u64).read_unaligned();
        let file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let half = u64::from(buffer_size / 2);
        while calc + half >= file_size && calc + 16 < file_size + half {
            let i = (calc + half - file_size) as usize;
            let slice = std::slice::from_raw_parts(buffer.add(i), 16);
            if slice[..8] != port::PAR2_HEADER {
                std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                return DC_STOP;
            }
            let length = u64::from_le_bytes([
                slice[8], slice[9], slice[10], slice[11], slice[12], slice[13], slice[14],
                slice[15],
            ]);
            if !port::par2_length_ok(length, false) {
                std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
                return DC_STOP;
            }
            calc += length;
        }
        std::ptr::write_unaligned(base.add(REC_CALC) as *mut u64, calc);
    }
    DC_CONTINUE
}

/// `file_rename_par2` (`src/file_par2.c:86`).
///
/// # Safety (C ABI)
/// `rec` valido con `filename` C-string en offset 0, como en C.
pub unsafe extern "C" fn file_rename_par2_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let filename = (rec as *const u8).add(REC_FILENAME) as *const c_char;
        let file = fopen(filename, c"rb".as_ptr());
        if file.is_null() {
            return;
        }
        let mut offset: u64 = 0;
        while offset <= port::PHOTOREC_MAX_FILE_SIZE {
            if fseeko(file, offset as i64, SEEK_SET) < 0 {
                fclose(file);
                return;
            }
            let mut buffer = [0u8; 4096];
            let n = fread(buffer.as_mut_ptr().cast::<c_void>(), 1, buffer.len(), file);
            if n < port::PAR2_NAME_OFF {
                fclose(file);
                return;
            }
            let length = u64::from_le_bytes([
                buffer[8], buffer[9], buffer[10], buffer[11], buffer[12], buffer[13],
                buffer[14], buffer[15],
            ]);
            if !port::par2_length_ok(length, true) || buffer[..8] != port::PAR2_HEADER {
                fclose(file);
                return;
            }
            if buffer[0x30..0x30 + 16] == port::PAR2_FILEDESC {
                fclose(file);
                let take = length.min(n as u64) as c_int;
                file_rename(
                    rec,
                    buffer.as_ptr().cast::<c_void>(),
                    take,
                    port::PAR2_NAME_OFF as c_int,
                    std::ptr::null(),
                    1,
                );
                return;
            }
            offset += length;
        }
        fclose(file);
    }
}

/// `header_check_par2` (`src/file_par2.c:141`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 16 bytes legibles, `file_recovery`
/// valido (su file_stat se lee) y `file_recovery_new` valido.
pub unsafe extern "C" fn header_check_par2_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza por longitud.
    let slice = unsafe { std::slice::from_raw_parts(buffer, (buffer_size as usize).min(16)) };
    let Some(min_filesize) = port::par2_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        if !file_recovery.is_null() {
            let base_old = file_recovery as *const u8;
            let fstat = (base_old.add(REC_FILE_STAT) as *const *const u8).read_unaligned();
            if !fstat.is_null() {
                let hint = (fstat.add(FSTAT_HINT) as *const *const u8).read_unaligned();
                if hint == par2_hint_addr()
                    && header_ignored_adv(file_recovery, file_recovery_new) == 0
                {
                    return 0;
                }
            }
        }
        reset_and_ext(file_recovery_new, c"par2".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, min_filesize);
        std::ptr::write_unaligned(
            base.add(REC_FILE_RENAME) as *mut FileRenameFn,
            file_rename_par2_impl,
        );
        let blocksize = (base.add(REC_BLOCKSIZE) as *const c_uint).read_unaligned();
        if blocksize < 16 {
            return 1;
        }
        std::ptr::write_unaligned(
            base.add(REC_DATA_CHECK) as *mut DataCheckFn,
            data_check_par2_impl,
        );
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_size,
        );
    }
    1
}

/// `register_header_check_par2` (`src/file_par2.c:167`).
pub unsafe extern "C" fn register_header_check_par2_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::PAR2_HEADER.as_ptr().cast::<c_void>(),
            port::PAR2_HEADER.len() as c_uint,
            header_check_par2_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_par2_impl, register_header_check_par2_impl,
    file_hint_par2, rust_anything_file_hint_par2_obj,
    rust_anything_header_check_par2, rust_anything_register_header_check_par2,
    c"par2", c"parchive", port::HINT_PAR2
);

/// Getter harness de `data_check_par2`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_par2() -> DataCheckFn {
    data_check_par2_impl
}

/// Getter harness de `file_rename_par2`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_rename_par2() -> FileRenameFn {
    file_rename_par2_impl
}

/// `header_check_pcap` (`src/file_pcap.c:52`): simple.
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_pcap_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (en DJGPP la extension seria "pcp").
    unsafe { reset_and_ext(file_recovery_new, c"pcap".as_ptr()) };
    1
}

/// `register_header_check_pcap` (`src/file_pcap.c:65`): DOS firmas
/// little-endian (version 1 y 2).
pub unsafe extern "C" fn register_header_check_pcap_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::PCAP_HEADER1.as_ptr().cast::<c_void>(),
            port::PCAP_HEADER1.len() as c_uint,
            header_check_pcap_impl,
            file_stat,
        );
        register_header_check(
            0,
            port::PCAP_HEADER2.as_ptr().cast::<c_void>(),
            port::PCAP_HEADER2.len() as c_uint,
            header_check_pcap_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_pcap_impl, register_header_check_pcap_impl,
    file_hint_pcap, rust_anything_file_hint_pcap_obj,
    rust_anything_header_check_pcap, rust_anything_register_header_check_pcap,
    c"pcap", c"tcpdump capture file", port::HINT_PCAP
);

// ---------------------------------------------------------------------------
// pcb (min=8)
// ---------------------------------------------------------------------------

/// `header_check_pcb` (`src/file_pcb.c:52`): min=8.
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_pcb_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"pcb".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(REC_MIN_FILESIZE) as *mut u64,
            port::PCB_MIN,
        );
    }
    1
}

/// `register_header_check_pcb` (`src/file_pcb.c:62`).
pub unsafe extern "C" fn register_header_check_pcb_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::PCB_HEADER.as_ptr().cast::<c_void>(),
            port::PCB_HEADER.len() as c_uint,
            header_check_pcb_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_pcb_impl, register_header_check_pcb_impl,
    file_hint_pcb, rust_anything_file_hint_pcb_obj,
    rust_anything_header_check_pcb, rust_anything_register_header_check_pcb,
    c"pcb", c"PCB Wizard", port::HINT_PCB
);

// ---------------------------------------------------------------------------
// pct (+ file_check_pct)
// ---------------------------------------------------------------------------

/// `file_check_pct` (`src/file_pct.c:91`).
///
/// # Safety (C ABI)
/// `rec` valido con file_size/min_filesize fijados, como en C.
pub unsafe extern "C" fn file_check_pct_impl(rec: *mut FileRecovery) {
    let base = rec as *mut u8;
    // SAFETY: contrato C.
    unsafe {
        let file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        let min_filesize = (base.add(REC_MIN_FILESIZE) as *const u64).read_unaligned();
        let out = port::pct_file_size(file_size, min_filesize);
        std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, out);
    }
}

/// `header_check_pct` (`src/file_pct.c:111`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 0x228 bytes legibles, `file_recovery`
/// valido (su file_stat se lee para la guarda INDD) y
/// `file_recovery_new` valido.
pub unsafe extern "C" fn header_check_pct_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(0x200 + port::PCT_ENTRY_SIZE))
    };
    let Some(min_filesize) = port::pct_accept(slice) else {
        return 0;
    };
    // SAFETY: contrato C. Guarda: solo si el recovery viejo es INDD.
    unsafe {
        if !file_recovery.is_null() {
            let base_old = file_recovery as *const u8;
            let fstat = (base_old.add(REC_FILE_STAT) as *const *const u8).read_unaligned();
            if !fstat.is_null() {
                let hint = (fstat.add(FSTAT_HINT) as *const *const u8).read_unaligned();
                let indd = std::ptr::addr_of!(FILE_HINT_INDD_EXT) as *const u8;
                if hint == indd && header_ignored_adv(file_recovery, file_recovery_new) == 0 {
                    return 0;
                }
            }
        }
        reset_and_ext(file_recovery_new, c"pct".as_ptr());
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(base.add(REC_MIN_FILESIZE) as *mut u64, min_filesize);
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_pct_impl,
        );
    }
    1
}

/// `register_header_check_pct` (`src/file_pct.c:155`).
pub unsafe extern "C" fn register_header_check_pct_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0x20a,
            port::PCT_HEADER.as_ptr().cast::<c_void>(),
            port::PCT_HEADER.len() as c_uint,
            header_check_pct_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_pct_impl, register_header_check_pct_impl,
    file_hint_pct, rust_anything_file_hint_pct_obj,
    rust_anything_header_check_pct, rust_anything_register_header_check_pct,
    c"pct", c"Macintosh Picture", port::HINT_PCT
);

/// Getter harness de `file_check_pct`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_pct() -> FileCheckFn {
    file_check_pct_impl
}
