//! C ABI del lote fp5/fp7/frm/fs/fxp/gpg, escrita a mano
//! (mismo patron que `batch88-rs`). Todo el `unsafe` vive en
//! este fichero; `port.rs` es safe Rust.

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
const REC_FILE_SIZE: usize = 2112;
const REC_EXTENSION: usize = 2120;
const REC_MINFS: usize = 2128;
const REC_CALC: usize = 2160;
const REC_DATA_CHECK: usize = 2168;
const REC_FILE_CHECK: usize = 2176;
const REC_BLOCKSIZE: usize = 2204;

// SAFETY: `FileHint` solo se usa en estaticos const en C.
unsafe impl Sync for FileHint {}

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

/// `file_check_fp7` (`src/file_fp7.c`): redondea a 4096.
/// # Safety (C ABI): rec valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_check_fp7_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        let fs_ptr = (rec as *mut u8).add(REC_FILE_SIZE) as *mut u64;
        let fs = fs_ptr.read_unaligned();
        fs_ptr.write_unaligned(fs / 4096 * 4096);
    }
}

/// `file_check_frm` (`src/file_frm.c`): footer #END_OF_UGC.
/// # Safety (C ABI): rec valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_check_frm_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C.
    unsafe {
        file_search_footer(rec, port::FRM_FOOTER.as_ptr().cast::<c_void>(), 11, 1);
    }
}

/// `data_check_fs` (`src/file_fs.c`).
/// # Safety (C ABI): buffer legible con buffer_size bytes y rec valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn data_check_fs_impl(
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
        while calc + half >= file_size && calc + 0x11 < file_size + half {
            let i = (calc + half - file_size) as usize;
            match port::fs_tx_valid(slice, i) {
                Some(len) => calc += 8 + len,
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

/// `file_check_gpg` (`src/file_gpg.c`): parseo de paquetes sobre el handle.
/// # Safety (C ABI): rec valido con handle posicionable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_check_gpg_impl(rec: *mut FileRecovery) {
    // SAFETY: contrato C (transliteracion del bucle de paquetes).
    unsafe {
        let base = rec as *mut u8;
        let handle = (base.add(REC_HANDLE) as *const *mut c_void).read_unaligned();
        let fs_ptr = base.add(REC_FILE_SIZE) as *mut u64;
        let org = fs_ptr.read_unaligned();
        fs_ptr.write_unaligned(0);
        if handle.is_null() {
            return;
        }
        let mut tag: u32 = 0;
        let mut nbr: u32 = 0;
        let mut partial = false;
        let mut stop = false;
        let mut offset: u64 = 0;
        let mut tags = [0u32; 16];
        while !stop {
            if nbr >= 0xFFFF_FFFF || offset >= 0x7000_0000_0000_0000 {
                return;
            }
            let mut sbuffer = [0u8; 32];
            if my_fseek(handle, offset as i64, 0) < 0
                || libc_fread(sbuffer.as_mut_ptr().cast::<c_void>(), 32, 1, handle) != 1
            {
                if nbr >= 2 && offset <= org {
                    fs_ptr.write_unaligned(org);
                }
                return;
            }
            let old_partial = partial;
            let (length, length_type) = if !old_partial {
                if sbuffer[0] & 0x80 == 0 {
                    break;
                }
                tag = port::openpgp_packet_tag(sbuffer[0]);
                if sbuffer[0] & 0x40 == 0 {
                    let (l, lt, ind) = port::old_format_packet_length(&sbuffer);
                    stop = ind;
                    (l, lt)
                } else {
                    let (l, lt, pb) = port::new_format_packet_length(&sbuffer[1..]);
                    partial = pb;
                    (l, lt + 1)
                }
            } else {
                let (l, lt, pb) = port::new_format_packet_length(&sbuffer);
                partial = pb;
                (l, lt)
            };
            if length_type == 0 {
                break;
            }
            let i = length_type as usize;
            offset += u64::from(length_type);
            if offset >= 0x7000_0000_0000_0000 || offset + u64::from(length) >= 0x7000_0000_0000_0000 {
                return;
            }
            if !old_partial {
                let ok = gpg_check_tag_file(
                    handle, &sbuffer, i, tag, length, &mut tags, nbr as usize, offset,
                );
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
        fs_ptr.write_unaligned(if stop { offset } else { org });
    }
}

/// Validacion por tag en el modo file_check (lee MPI extra del handle).
/// # Safety (C ABI): handle valido posicionable.
unsafe fn gpg_check_tag_file(
    handle: *mut c_void,
    sbuffer: &[u8; 32],
    i: usize,
    tag: u32,
    length: u32,
    tags: &mut [u32; 16],
    nbr: usize,
    hdr_end_off: u64,
) -> bool {
    let at = |idx: usize| sbuffer.get(idx).copied().unwrap_or(0);
    let be16 = |off: usize| -> u16 {
        sbuffer
            .get(off..off + 2)
            .map(|s| u16::from_be_bytes([s[0], s[1]]))
            .unwrap_or(0)
    };
    match tag {
        1 => {
            // PUBKEY_ENC_SESSION_KEY
            let mpi = be16(i + 1 + 8 + 1);
            let len = port::is_valid_mpi(mpi);
            let algo = at(i + 1 + 8);
            if at(i) != 3 || !port::is_valid_pubkey_algo(algo) || len <= 0 {
                return false;
            }
            let tmp2 = 1 + 8 + 1 + 2 + len as u32;
            if tmp2 > length {
                return false;
            }
            if algo == 16 || algo == 20 {
                // segundo MPI desde el handle
                let mut b2 = [0u8; 2];
                if my_fseek(handle, (hdr_end_off + u64::from(tmp2)) as i64, 0) < 0
                    || libc_fread(b2.as_mut_ptr().cast::<c_void>(), 2, 1, handle) != 1
                {
                    return false;
                }
                let len2 = port::is_valid_mpi(u16::from_be_bytes(b2));
                if len2 <= 0 {
                    return false;
                }
                if 1 + 8 + 1 + 2 + len as u32 + 2 + len2 as u32 > length {
                    return false;
                }
            }
            true
        }
        2 => {
            if at(i) == 3 && at(i + 1) == 5 {
                port::is_valid_pubkey_algo(at(i + 1 + 1 + 5 + 8))
            } else if at(i) == 4 {
                port::is_valid_pubkey_algo(at(i + 2))
            } else {
                false
            }
        }
        3 => at(i) == 4 && port::is_valid_sym_algo(at(i + 1)) && port::is_valid_s2k(at(i + 2)),
        4 => at(i) == 3 && port::is_valid_sym_algo(at(i + 1)),
        10 => nbr == 0,
        18 => at(i) == 1 && tags[..nbr].iter().any(|t| *t == 1 || *t == 3),
        5 | 6 | 7 | 14 => {
            (matches!(at(i), 2 | 3) && port::is_valid_pubkey_algo(at(i + 1 + 4 + 2)))
                || (at(i) == 4 && port::is_valid_pubkey_algo(at(i + 1 + 4)))
        }
        _ => true,
    }
}

/// `header_check_fp5` (`src/file_fp5.c`). # Safety: rec valido.
pub unsafe extern "C" fn header_check_fp5_impl(
    _buffer: *const u8,
    _buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_result(new_rec, c"fp5".as_ptr(), None, None, None, None);
    }
    1
}

/// `header_check_fp7` (`src/file_fp7.c`). # Safety: buffer>=0x230, rec valido.
pub unsafe extern "C" fn header_check_fp7_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let Some(ext) = port::accept_fp7(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_result(
            new_rec,
            if ext == "fmp12" { c"fmp12".as_ptr() } else { c"fp7".as_ptr() },
            None,
            Some(4096),
            None,
            Some(file_check_fp7_impl),
        );
    }
    1
}

/// `header_check_frm` (`src/file_frm.c`). # Safety: buffer>=18, rec valido.
pub unsafe extern "C" fn header_check_frm_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    if !port::accept_frm(slice) {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_result(new_rec, c"frm".as_ptr(), None, None, None, Some(file_check_frm_impl));
    }
    1
}

/// `header_check_fs` (`src/file_fs.c`). # Safety: buffer>=27, rec valido.
pub unsafe extern "C" fn header_check_fs_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    if port::fs_tx_valid(slice, 4).is_none() {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        let bs = ((new_rec as *const u8).add(REC_BLOCKSIZE) as *const c_uint).read_unaligned();
        if bs < 0x11 {
            set_result(new_rec, c"fs".as_ptr(), None, None, None, None);
            return 1;
        }
        set_result(
            new_rec,
            c"fs".as_ptr(),
            Some(4),
            None,
            Some(data_check_fs_impl),
            Some(file_check_size),
        );
    }
    1
}

/// `header_check_fxp` (`src/file_fxp.c`). # Safety: buffer>=56, rec valido.
pub unsafe extern "C" fn header_check_fxp_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let Some(calc) = port::accept_fxp(slice) else {
        return 0;
    };
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_result(new_rec, c"fxp".as_ptr(), Some(calc), None, Some(data_check_size), Some(file_check_size));
    }
    1
}

/// `header_check_gpg` (`src/file_gpg.c`). # Safety: buffer>=23, rec valido.
pub unsafe extern "C" fn header_check_gpg_impl(
    buffer: *const u8,
    buffer_size: c_uint,
    _safe: c_uint,
    _old: *const FileRecovery,
    new_rec: *mut FileRecovery,
) -> c_int {
    // SAFETY: contrato C; sin tocar si rechaza.
    let slice = unsafe { std::slice::from_raw_parts(buffer, buffer_size as usize) };
    let (nbr, tags) = port::gpg_aux(slice);
    if nbr < 2 {
        return 0;
    }
    let is_pgp = slice.get(..port::SIG_PGP.len()) == Some(&port::SIG_PGP[..]);
    let enc_pat = (tags[0] == 1 || tags[0] == 3) && (tags[1] == 9 || tags[1] == 18);
    let pubring_pat = tags[0] == 6
        && tags[1] == 13
        && tags[2] == 2
        && (tags[3] == 12 || tags[3] == 14);
    let secring_pat = tags[0] == 5
        && tags[1] == 13
        && tags[2] == 2
        && tags[3] == 12;
    let secring61_pat = tags[0] == 5 && tags[1] == 61 && tags[2] == 61 && tags[3] == 61;
    if !is_pgp && !enc_pat && !pubring_pat && !secring_pat && !secring61_pat {
        return 0;
    }
    // SAFETY: contrato C.
    unsafe {
        reset_file_recovery(new_rec);
        set_result(
            new_rec,
            if is_pgp { c"pgp".as_ptr() } else { c"gpg".as_ptr() },
            None,
            None,
            None,
            Some(file_check_gpg_impl),
        );
    }
    1
}

/// Registros (orden de cada register_* C).
pub unsafe extern "C" fn register_header_check_fp5_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0, port::SIG_FP5.as_ptr().cast::<c_void>(), 16, header_check_fp5_impl, file_stat);
    }
}
/// Registro fp7.
pub unsafe extern "C" fn register_header_check_fp7_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0, port::SIG_FP7.as_ptr().cast::<c_void>(), 20, header_check_fp7_impl, file_stat);
    }
}
/// Registro frm.
pub unsafe extern "C" fn register_header_check_frm_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0, port::SIG_FRM.as_ptr().cast::<c_void>(), 14, header_check_frm_impl, file_stat);
    }
}
/// Registro fs.
pub unsafe extern "C" fn register_header_check_fs_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0, port::SIG_FS.as_ptr().cast::<c_void>(), 4, header_check_fs_impl, file_stat);
    }
}
/// Registro fxp.
pub unsafe extern "C" fn register_header_check_fxp_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        register_header_check(0, port::SIG_FXP.as_ptr().cast::<c_void>(), 4, header_check_fxp_impl, file_stat);
    }
}
/// Registro gpg (5 firmas de 1 byte + PGP).
pub unsafe extern "C" fn register_header_check_gpg_impl(file_stat: *mut FileStat) {
    // SAFETY: contrato C.
    unsafe {
        const K1: [u8; 1] = [port::SIG_GPG_SECKEY];
        const K2: [u8; 1] = [port::SIG_GPG_SYMKEY];
        const K3: [u8; 1] = [port::SIG_GPG_PKEYENC];
        const K4: [u8; 1] = [port::SIG_GPG_PKEY];
        register_header_check(0, K1.as_ptr().cast::<c_void>(), 1, header_check_gpg_impl, file_stat);
        register_header_check(0, K2.as_ptr().cast::<c_void>(), 1, header_check_gpg_impl, file_stat);
        register_header_check(0, K3.as_ptr().cast::<c_void>(), 1, header_check_gpg_impl, file_stat);
        register_header_check(0, port::SIG_PGP.as_ptr().cast::<c_void>(), 5, header_check_gpg_impl, file_stat);
        register_header_check(0, K4.as_ptr().cast::<c_void>(), 1, header_check_gpg_impl, file_stat);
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

define_hint!(header_check_fp5_impl, register_header_check_fp5_impl,
    file_hint_fp5, rust_anything_file_hint_fp5_obj,
    rust_anything_header_check_fp5, rust_anything_register_header_check_fp5,
    c"fp5", c"File Maker Pro", port::HINT_FP5);
define_hint!(header_check_fp7_impl, register_header_check_fp7_impl,
    file_hint_fp7, rust_anything_file_hint_fp7_obj,
    rust_anything_header_check_fp7, rust_anything_register_header_check_fp7,
    c"fp7", c"File Maker Pro", port::HINT_FP7);
define_hint!(header_check_frm_impl, register_header_check_frm_impl,
    file_hint_frm, rust_anything_file_hint_frm_obj,
    rust_anything_header_check_frm, rust_anything_register_header_check_frm,
    c"frm", c"Pro/ENGINEER Drawing Form", port::HINT_FRM);
define_hint!(header_check_fs_impl, register_header_check_fs_impl,
    file_hint_fs, rust_anything_file_hint_fs_obj,
    rust_anything_header_check_fs, rust_anything_register_header_check_fs,
    c"fs", c"Zope", port::HINT_FS);
define_hint!(header_check_fxp_impl, register_header_check_fxp_impl,
    file_hint_fxp, rust_anything_file_hint_fxp_obj,
    rust_anything_header_check_fxp, rust_anything_register_header_check_fxp,
    c"fxp", c"FX Preset files", port::HINT_FXP);
define_hint!(header_check_gpg_impl, register_header_check_gpg_impl,
    file_hint_gpg, rust_anything_file_hint_gpg_obj,
    rust_anything_header_check_gpg, rust_anything_register_header_check_gpg,
    c"gpg", c"OpenPGP/GPG (Partial support)", port::HINT_GPG);

/// Getter harness de `data_check_fs`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_data_check_fs() -> DataCheckFn { data_check_fs_impl }
/// Getter harness de `file_check_fp7`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_fp7() -> FileCheckFn { file_check_fp7_impl }
/// Getter harness de `file_check_frm`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_frm() -> FileCheckFn { file_check_frm_impl }
/// Getter harness de `file_check_gpg`.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_check_gpg() -> FileCheckFn { file_check_gpg_impl }
