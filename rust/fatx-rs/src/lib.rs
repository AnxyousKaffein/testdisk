//! C ABI de `src/fatx.c` + `src/partgptro.c`, escrita a mano (el
//! bridge de rust-anything dejo ambas unidades keep-in-C por
//! ownership: `disk_t*` con callback `pread`, `partition_t*`, structs
//! packed). Todo el `unsafe` vive en este fichero; `port.rs` es safe
//! Rust sobre bytes/escalares.
//!
//! La frontera reproduce fielmente el C:
//! - `check_FATX`: lee `8*512` bytes via el callback `pread` de
//!   `disk_t` (offset medido: ver abajo) en `partition->part_offset`;
//!   si la lectura no devuelve exactamente ese tamano -> 1. Si el
//!   magic no es "FATX" -> 1. Si ok, `set_FATX_info` y 0.
//! - `recover_FATX`: valida el bloque en memoria; si ok fija
//!   `set_FATX_info` + `part_type_xbox` + `part_size`, 0 (si no, 1).
//! - `write_part_gpt` (read-only): `ro==0 -> -1`, si no 0. No toca
//!   `disk` ni `list_part` (como el C). OJO: esta variante solo se
//!   enlaza donde el build usa la read-only; en el build con escritura
//!   GPT (`partgptw.c`) la funcion real es otra — esta crate asume el
//!   enlace read-only, igual que `partgptro.c` asume el suyo.
//!
//! Offsets (Linux x86_64 LP64, medidos con `offsetof` sobre
//! `common.h`/`fatx.h` del repo):
//! `partition_t`: `fsname=0`, `info=256`, `part_size=392`,
//! `part_type_xbox=472`, `upart_type=476`, `sizeof=504`;
//! `disk_t.pread=...` (ver `DISK_PREAD`); `part_offset` en
//! `partition_t` (392 es `part_size`; `part_offset` va justo antes).
//! `set_FATX_info` usa `strncpy(info,"FATX",128)`: copia y cero-rellena
//! los 128 bytes exactos (quirk reproducido con `write_bytes`+copy).

pub mod port;

use std::ffi::{c_int, c_uint, c_ulong};

/// `disk_t.pread`: `int (*)(disk_t*, void*, unsigned int, uint64_t)`.
type PreadFn = unsafe extern "C" fn(*mut u8, *mut u8, c_uint, u64) -> c_int;

const DISK_PREAD: usize = 336;
const PART_FSNAME: usize = 0;
const PART_INFO: usize = 256;
const PART_SIZE: usize = 392;
const PART_TYPE_XBOX: usize = 472;
const PART_UPART_TYPE: usize = 476;
const PART_PART_OFFSET: usize = 384;

const FSNAME_LEN: usize = 128;
const INFO_LEN: usize = 128;

/// `set_FATX_info` (`src/fatx.c:60`) sobre un `partition_t*` crudo.
///
/// # Safety (C ABI)
/// `partition` debe apuntar a un `partition_t` valido de 504 bytes.
unsafe fn set_fatx_info(partition: *mut u8) {
    // SAFETY: ver el contrato; campos dentro de `partition_t`.
    unsafe {
        std::ptr::write_unaligned(
            partition.add(PART_UPART_TYPE) as *mut u32,
            port::UP_FATX,
        );
        // fsname[0] = '\0' (solo el primer byte).
        *partition.add(PART_FSNAME) = 0;
        // strncpy(info, "FATX", 128): copia + cero-rellena hasta 128.
        let info = partition.add(PART_INFO);
        std::ptr::write_bytes(info, 0, INFO_LEN);
        std::ptr::copy_nonoverlapping(b"FATX".as_ptr(), info, 4);
    }
}

/// Escribe los campos de `recover_FATX` tras `set_FATX_info`.
///
/// # Safety (C ABI)
/// Ver `set_fatx_info`.
unsafe fn apply_recover(partition: *mut u8, info: &port::FatxInfo) {
    // SAFETY: ver el contrato.
    unsafe {
        std::ptr::write_unaligned(
            partition.add(PART_TYPE_XBOX) as *mut u32,
            info.part_type_xbox,
        );
        std::ptr::write_unaligned(
            partition.add(PART_SIZE) as *mut u64,
            info.part_size,
        );
    }
}

/// `int check_FATX(disk_t *disk_car, partition_t *partition)` (`src/fatx.c:41`).
#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn check_FATX(disk: *mut u8, partition: *mut u8) -> c_int {
    check_fatx_impl(disk, partition)
}

/// `check_FATX` as `rust_anything_check_FATX`, for shadow builds beside the original.
// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_FATX(disk: *mut u8, partition: *mut u8) -> c_int {
    check_fatx_impl(disk, partition)
}

fn check_fatx_impl(disk: *mut u8, partition: *mut u8) -> c_int {
    // SAFETY: contrato C: `disk_car`/`partition` validos; el callback
    // `pread` es el del propio `disk_t` (o NULL => UB en C tambien).
    let pread: PreadFn = unsafe {
        (disk.add(DISK_PREAD) as *const Option<PreadFn>)
            .read_unaligned()
            .expect("disk.pread is NULL")
    };
    // SAFETY: idem; leemos `part_offset` del partition.
    let part_offset = unsafe {
        (partition.add(PART_PART_OFFSET) as *const u64).read_unaligned()
    };
    let mut buf = [0u8; port::CHECK_READ_LEN];
    // SAFETY: `pread` llena `buf` con `CHECK_READ_LEN` bytes o devuelve otro valor.
    let n = unsafe {
        pread(
            disk,
            buf.as_mut_ptr(),
            port::CHECK_READ_LEN as c_uint,
            part_offset,
        )
    };
    if n != port::CHECK_READ_LEN as c_int {
        return 1;
    }
    match port::fatx_info_from_block(&buf) {
        None => 1,
        Some(_) => {
            // SAFETY: `partition` valido segun contrato.
            unsafe { set_fatx_info(partition) };
            0
        }
    }
}

/// `int recover_FATX(const struct disk_fatx *fatx_block, partition_t *partition)` (`src/fatx.c:52`).
#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn recover_FATX(block: *const u8, partition: *mut u8) -> c_int {
    recover_fatx_impl(block, partition)
}

/// `recover_FATX` as `rust_anything_recover_FATX`, for shadow builds beside the original.
// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_recover_FATX(block: *const u8, partition: *mut u8) -> c_int {
    recover_fatx_impl(block, partition)
}

fn recover_fatx_impl(block: *const u8, partition: *mut u8) -> c_int {
    // SAFETY: el bloque tiene al menos `FATX_BLOCK_LEN` bytes legibles
    // (contrato C: `struct disk_fatx*` valido).
    let slice = unsafe { std::slice::from_raw_parts(block, port::FATX_BLOCK_LEN) };
    match port::fatx_recover_info(slice) {
        None => 1,
        Some(info) => {
            // SAFETY: `partition` valido segun contrato.
            unsafe {
                set_fatx_info(partition);
                apply_recover(partition, &info);
            }
            0
        }
    }
}

/// `int write_part_gpt(disk_t *disk_car, const list_part_t *list_part, const int ro, const int verbose)` (`src/partgptro.c:33`).
#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn write_part_gpt(
    _disk: *const u8,
    _list_part: *const u8,
    ro: c_int,
    _verbose: c_int,
) -> c_int {
    port::write_part_gpt_ro(ro)
}

/// `write_part_gpt` as `rust_anything_write_part_gpt`, for shadow builds beside the original.
// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_write_part_gpt(
    _disk: *const u8,
    _list_part: *const u8,
    ro: c_int,
    _verbose: c_int,
) -> c_int {
    port::write_part_gpt_ro(ro)
}

// `c_ulong` enlazado para lectores de la frontera (tipos `unsigned long`
// de `common.h`); sin uso directo hoy.
#[allow(dead_code)]
fn _marker(_: c_ulong) {}
