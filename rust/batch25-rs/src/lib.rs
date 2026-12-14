//! C ABI de `src/file_gm6.c`, `src/file_gp2.c`, `src/file_gp5.c` y
//! `src/file_gpg.c`, escrita a mano (mismo patron que `batch24-rs`:
//! el bridge dejo las unidades keep-in-C por ownership del callback
//! `header_check` y de `file_recovery_t`). Todo el `unsafe` vive en
//! este fichero; `port.rs` es safe Rust.
//!
//! Por formato: hint `#[repr(C)]` (40 bytes), registro con firma(s)
//! exacta(s), y checks fieles:
//! - `gm6`: ONCE registros con CUATRO extensiones distintas.
//! - `gp2`: footer `\0\0\0\x01END!`+0 via file_search_footer.
//! - `gp5`: version '4'->gp4 sin file_check; '5'->gp5 con footer.
//! - `gpg`: parser OpenPGP completo (`header_check_gpg_aux` +
//!   `file_check_gpg` con relectura) transliterado sobre buffer y
//!   handle respectivamente.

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
/// Firma de `file_rename` (para referencias; no usado por estos hints).
pub type FileRenameFn = unsafe extern "C" fn(*mut FileRecovery);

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
    fn file_search_footer(
        rec: *mut FileRecovery,
        footer: *const c_void,
        footer_length: c_uint,
        extra_length: c_uint,
    );
    fn fseeko(stream: *mut c_void, offset: i64, whence: c_int) -> c_int;
    fn fread(ptr: *mut c_void, size: usize, nmemb: usize, stream: *mut c_void) -> usize;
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
const REC_FILE_SIZE: usize = 2112;
const REC_EXTENSION: usize = 2120;
const REC_FILE_CHECK: usize = 2176;

// SAFETY: `FileHint` solo se usa en los estaticos `file_hint_*` (const
// en C, nunca escritos tras la inicializacion estatica); los punteros
// apuntan a literales inmutables. Compartirlos entre hilos es seguro.
unsafe impl Sync for FileHint {}

/// reset + extension (literal C), como en C.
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

// ---------------------------------------------------------------------------
// gm6 (once firmas, cuatro extensiones)
// ---------------------------------------------------------------------------

macro_rules! gm6_check {
    ($name:ident, $ext:expr) => {
        /// `header_check_gm*` (`src/file_gm6.c`): extension de version.
        ///
        /// # Safety (C ABI)
        /// `file_recovery_new` valido (2216 bytes); buffer ignorado.
        pub unsafe extern "C" fn $name(
            _buffer: *const u8,
            _buffer_size: c_uint,
            _safe_header_only: c_uint,
            _file_recovery: *const FileRecovery,
            file_recovery_new: *mut FileRecovery,
        ) -> c_int {
            // SAFETY: contrato C.
            unsafe { reset_and_ext(file_recovery_new, $ext.as_ptr()) };
            1
        }
    };
}

gm6_check!(header_check_gm81_impl, c"gm81");
gm6_check!(header_check_gmk_impl, c"gmk");
gm6_check!(header_check_gm6_impl, c"gm6");
gm6_check!(header_check_gmd_impl, c"gmd");

/// `register_header_check_gm6` (`src/file_gm6.c:110`): once firmas.
pub unsafe extern "C" fn register_header_check_gm6_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        for (sig, ext) in port::GM6_SIGS.iter() {
            let check: HeaderCheckFn = match *ext {
                "gm81" => header_check_gm81_impl,
                "gmk" => header_check_gmk_impl,
                "gm6" => header_check_gm6_impl,
                _ => header_check_gmd_impl,
            };
            register_header_check(
                0,
                sig.as_ptr().cast::<c_void>(),
                8,
                check,
                file_stat,
            );
        }
    }
}

define_hint!(
    header_check_gm81_impl, register_header_check_gm6_impl,
    file_hint_gm6, rust_anything_file_hint_gm6_obj,
    rust_anything_header_check_gm6, rust_anything_register_header_check_gm6,
    c"gm*", c"Game Maker (4.3 - 8.1)", port::HINT_GM6
);

/// Getter harness de `header_check_gmk`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_gmk() -> HeaderCheckFn {
    header_check_gmk_impl
}
/// Getter harness de `header_check_gmd`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_header_check_gmd() -> HeaderCheckFn {
    header_check_gmd_impl
}

// ---------------------------------------------------------------------------
// gp2 (+ file_check_gp2 via file_search_footer)
// ---------------------------------------------------------------------------

/// `file_check_gp2` (`src/file_gp2.c:53`).
///
/// # Safety (C ABI)
/// `rec` valido con `handle` abierto, como en C.
pub unsafe extern "C" fn file_check_gp2_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        file_search_footer(
            rec,
            port::GP2_FOOTER.as_ptr().cast::<c_void>(),
            port::GP2_FOOTER.len() as c_uint,
            0,
        );
    }
}

/// `header_check_gp2` (`src/file_gp2.c:67`).
///
/// # Safety (C ABI)
/// `file_recovery_new` valido (2216 bytes); buffer ignorado.
pub unsafe extern "C" fn header_check_gp2_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_and_ext(file_recovery_new, c"gp2".as_ptr());
        std::ptr::write_unaligned(
            (file_recovery_new as *mut u8).add(2176) as *mut FileCheckFn,
            file_check_gp2_impl,
        );
    }
    1
}

/// `register_header_check_gp2` (`src/file_gp2.c:77`).
pub unsafe extern "C" fn register_header_check_gp2_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::GP2_HEADER.as_ptr().cast::<c_void>(),
            port::GP2_HEADER.len() as c_uint,
            header_check_gp2_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_gp2_impl, register_header_check_gp2_impl,
    file_hint_gp2, rust_anything_file_hint_gp2_obj,
    rust_anything_header_check_gp2, rust_anything_register_header_check_gp2,
    c"gp2", c"Gobe Productive Document", port::HINT_GP2
);

/// Getter harness de `file_check_gp2`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_gp2() -> FileCheckFn {
    file_check_gp2_impl
}

// ---------------------------------------------------------------------------
// gp5 (+ file_check_gp5 via file_search_footer)
// ---------------------------------------------------------------------------

/// `file_check_gp5` (`src/file_gp5.c:53`).
///
/// # Safety (C ABI)
/// `rec` valido con `handle` abierto, como en C.
pub unsafe extern "C" fn file_check_gp5_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        file_search_footer(
            rec,
            port::GP5_FOOTER.as_ptr().cast::<c_void>(),
            port::GP5_FOOTER.len() as c_uint,
            0,
        );
    }
}

/// `header_check_gp5` (`src/file_gp5.c:69`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 23 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_gp5_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C (buffer_size >= 23); sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(23))
    };
    let Some(ext) = port::gp5_extension(slice) else {
        return 0;
    };
    // SAFETY: contrato C. La rama gp4 NO fija file_check.
    unsafe {
        let ext_ptr = if ext == "gp4" {
            c"gp4".as_ptr()
        } else {
            c"gp5".as_ptr()
        };
        reset_and_ext(file_recovery_new, ext_ptr);
        if ext == "gp5" {
            std::ptr::write_unaligned(
                (file_recovery_new as *mut u8).add(2176) as *mut FileCheckFn,
                file_check_gp5_impl,
            );
        }
    }
    1
}

/// `register_header_check_gp5` (`src/file_gp5.c:91`).
pub unsafe extern "C" fn register_header_check_gp5_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(
            0,
            port::GP5_HEADER.as_ptr().cast::<c_void>(),
            port::GP5_HEADER.len() as c_uint,
            header_check_gp5_impl,
            file_stat,
        );
    }
}

define_hint!(
    header_check_gp5_impl, register_header_check_gp5_impl,
    file_hint_gp5, rust_anything_file_hint_gp5_obj,
    rust_anything_header_check_gp5, rust_anything_register_header_check_gp5,
    c"gp5", c"Guitar Pro 4 & 5", port::HINT_GP5
);

/// Getter harness de `file_check_gp5`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_gp5() -> FileCheckFn {
    file_check_gp5_impl
}

// ---------------------------------------------------------------------------
// gpg (+ file_check_gpg_pubkey/file_check_gpg transliterados)
// ---------------------------------------------------------------------------

/// `file_check_gpg_pubkey` (`src/file_gpg.c:305`): MPI en handle.
///
/// # Safety (C ABI)
/// `handle` FILE* abierto; lee 2 bytes en offset+tmp2.
pub unsafe extern "C" fn file_check_gpg_pubkey_impl(
    handle: *mut c_void,
    offset: u64,
    tmp2: u64,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let mut buffer = [0u8; 2];
        if fseeko(handle, (offset + tmp2) as i64, SEEK_SET) < 0
            || fread(buffer.as_mut_ptr().cast::<c_void>(), 2, 1, handle) != 1
        {
            return 0;
        }
        let v = u16::from_be_bytes(buffer);
        port::valid_mpi(v)
    }
}

/// `file_check_gpg` (`src/file_gpg.c:333`): bucle de paquetes.
///
/// # Safety (C ABI)
/// `rec` valido con `handle` FILE* abierto y `file_size` puesto.
pub unsafe extern "C" fn file_check_gpg_impl(rec: *mut FileRecovery) {
    let base = rec as *mut u8;
    // SAFETY: contrato C.
    unsafe {
        let handle = (base.add(REC_HANDLE) as *const *mut c_void).read_unaligned();
        let org_file_size = (base.add(REC_FILE_SIZE) as *const u64).read_unaligned();
        std::ptr::write_unaligned(base.add(REC_FILE_SIZE) as *mut u64, 0u64);
        let mut tag: u32 = 0;
        let mut nbr: u32 = 0;
        let mut partial = false;
        let mut stop = false;
        let mut offset: u64 = 0;
        while !stop {
            let mut sbuffer = [0u8; 32];
            if nbr >= 0xffff_ffff || offset >= 0x7000_0000_0000_0000 {
                return;
            }
            if fseeko(handle, offset as i64, SEEK_SET) < 0
                || fread(sbuffer.as_mut_ptr().cast::<c_void>(), 32, 1, handle) != 1
            {
                if nbr >= 2 && offset <= org_file_size {
                    std::ptr::write_unaligned(
                        base.add(REC_FILE_SIZE) as *mut u64,
                        org_file_size,
                    );
                }
                return;
            }
            let old_partial = partial;
            let (mut length, mut length_type): (u32, u32);
            if !old_partial {
                if (sbuffer[0] & 0x80) == 0 {
                    break;
                }
                tag = port::packet_tag(sbuffer[0]);
                if (sbuffer[0] & 0x40) == 0 {
                    let (l, lt, ind) = port::old_format_length(&sbuffer);
                    length = l;
                    length_type = lt;
                    stop = ind;
                } else {
                    let (l, lt, p) = port::new_format_length(&sbuffer[1..]);
                    length = l;
                    length_type = lt + 1;
                    partial = p;
                }
            } else {
                let (l, lt, p) = port::new_format_length(&sbuffer);
                length = l;
                length_type = lt;
                partial = p;
            }
            if length_type == 0 {
                break;
            }
            let mut i = length_type as usize;
            offset += u64::from(length_type);
            if offset >= 0x7000_0000_0000_0000 {
                return;
            }
            if offset + u64::from(length) >= 0x7000_0000_0000_0000 {
                return;
            }
            if !old_partial {
                // Validaciones por tag (como el C, con indices absolutos
                // en sbuffer desde el body en i). El bucle usa el
                // helper puro sobre un buffer sintetico: aqui se
                // replica inline porque el body vive en sbuffer.
                let body = i;
                let b = |k: usize| sbuffer.get(body + k).copied().unwrap_or(0);
                let ok = gpg_body_ok_file(&sbuffer, body, tag, handle, offset, length);
                let _ = (b, ok);
                if !ok {
                    return;
                }
            }
            if !partial {
                nbr += 1;
            }
            offset += u64::from(length);
        }
        if nbr < 2 {
            return;
        }
        std::ptr::write_unaligned(
            base.add(REC_FILE_SIZE) as *mut u64,
            if stop { offset } else { org_file_size },
        );
    }
}

/// Validaciones por tag en la fase de fichero (sin el caso
/// PUBKEY_ENC con lecturas extra del handle, que se replica aqui).
///
/// # Safety (C ABI)
/// `sbuffer` de 32 bytes leidos; `body` en 1..=6.
unsafe fn gpg_body_ok_file(
    sbuffer: &[u8; 32],
    body: usize,
    tag: u32,
    handle: *mut c_void,
    offset: u64,
    length: u32,
) -> bool {
    // SAFETY: contrato de la llamada.
    unsafe {
        let b = |k: usize| sbuffer.get(body + k).copied().unwrap_or(0);
        let mpi = |off: usize| -> i32 {
            let v = u16::from_be_bytes([
                sbuffer.get(off).copied().unwrap_or(0),
                sbuffer.get(off + 1).copied().unwrap_or(0),
            ]);
            port::valid_mpi(v)
        };
        match tag {
            port::TAG_PUBKEY_ENC_SESSION_KEY => {
                let len = mpi(body + 10);
                if !(b(0) == 3 && port::valid_pubkey_algo(b(9)) && len > 0) {
                    return false;
                }
                let tmp2 = 1 + 8 + 1 + 2 + len as u32;
                if tmp2 > length {
                    return false;
                }
                if b(9) == 16 || b(9) == 20 {
                    let len2 = file_check_gpg_pubkey_impl(handle, offset, u64::from(tmp2));
                    if len2 <= 0 {
                        return false;
                    }
                    if 1 + 8 + 1 + 2 + len as u32 + 2 + len2 as u32 > length {
                        return false;
                    }
                }
                true
            }
            port::TAG_SIGNATURE => {
                (b(0) == 3 && b(1) == 5 && port::valid_pubkey_algo(b(15)))
                    || (b(0) == 4 && port::valid_pubkey_algo(b(2)))
            }
            port::TAG_SYMKEY_ENC_SESSION_KEY => {
                b(0) == 4 && port::valid_sym_algo(b(1)) && port::valid_s2k(b(2))
            }
            port::TAG_ONE_PASS_SIG => b(0) == 3 && port::valid_sym_algo(b(1)),
            port::TAG_SYM_ENC_INTEGRITY => b(0) == 1,
            // MARKER en file_check: el C no lo valida por posicion aqui
            // (solo en aux); SYM_ENC_DATA tampoco (sin lista previa).
            port::TAG_MARKER | port::TAG_SYM_ENC_DATA => true,
            port::TAG_PUB_KEY | port::TAG_PUB_SUBKEY | port::TAG_SEC_KEY | port::TAG_SEC_SUBKEY => {
                ((b(0) == 2 || b(0) == 3) && port::valid_pubkey_algo(b(7)))
                    || (b(0) == 4 && port::valid_pubkey_algo(b(5)))
            }
            _ => true,
        }
    }
}

/// `header_check_gpg` (`src/file_gpg.c:773`).
///
/// # Safety (C ABI)
/// `buffer` con al menos 23 bytes legibles y `file_recovery_new`
/// valido (2216 bytes), como exige el contrato del C.
pub unsafe extern "C" fn header_check_gpg_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe_header_only: c_uint,
    _file_recovery: *const FileRecovery,
    file_recovery_new: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe {
        std::slice::from_raw_parts(buffer, (buffer_size as usize).min(4096))
    };
    let Some(tags) = port::gpg_aux_tags(slice) else {
        return 0;
    };
    if tags.len() < 2 {
        return 0;
    }
    let Some(ext) = port::gpg_extension(slice, &tags) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(file_recovery_new);
        let base = file_recovery_new as *mut u8;
        std::ptr::write_unaligned(
            base.add(REC_FILE_CHECK) as *mut FileCheckFn,
            file_check_gpg_impl,
        );
        let ext_ptr = if ext == "pgp" {
            c"pgp".as_ptr()
        } else {
            c"gpg".as_ptr()
        };
        std::ptr::write_unaligned(
            base.add(REC_EXTENSION) as *mut *const c_char,
            ext_ptr,
        );
    }
    1
}

/// `register_header_check_gpg` (`src/file_gpg.c:839`): cinco firmas.
pub unsafe extern "C" fn register_header_check_gpg_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C (todas salvo FRAMAC; aqui siempre).
    unsafe {
        for sig in [&[0x95u8][..], &[0x8cu8][..], &[0x85u8][..], &port::PGP_HEADER[..], &[0x99u8][..]] {
            register_header_check(
                0,
                sig.as_ptr().cast::<c_void>(),
                sig.len() as c_uint,
                header_check_gpg_impl,
                file_stat,
            );
        }
    }
}

define_hint!(
    header_check_gpg_impl, register_header_check_gpg_impl,
    file_hint_gpg, rust_anything_file_hint_gpg_obj,
    rust_anything_header_check_gpg, rust_anything_register_header_check_gpg,
    c"gpg", c"OpenPGP/GPG (Partial support)", port::HINT_GPG
);

/// Getter harness de `file_check_gpg`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_gpg() -> FileCheckFn {
    file_check_gpg_impl
}

/// Getter harness de `file_check_gpg_pubkey`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_gpg_pubkey() -> unsafe extern "C" fn(*mut c_void, u64, u64) -> c_int {
    file_check_gpg_pubkey_impl
}
