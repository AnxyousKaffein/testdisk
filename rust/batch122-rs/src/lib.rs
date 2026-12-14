//! C ABI de `hdcache.c`, escrita a mano (mismo patron que
//! `batch121-rs`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.
//!
//! Variante sin DEBUG_CACHE (como el arbol por defecto).

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Disk = c_void;

const D_DATA: usize = 384;
const D_PREAD: usize = 336;
const D_PWRITE: usize = 344;
const D_SYNC: usize = 352;
const D_CLEAN: usize = 360;
const D_WRITE_USED: usize = 456;
const D_RBUFFER: usize = 432;
const D_WBUFFER: usize = 440;
const D_RBSIZE: usize = 448;
const D_WBSIZE: usize = 452;
const D_DESCRIPTION: usize = 320;
const D_DESC_SHORT: usize = 328;
const D_DISK_SIZE: usize = 280;
const D_DISK_REAL: usize = 392;
const D_SECTOR_SIZE: usize = 472;
const D_GEOM: usize = 256;
const GEO_CYL: usize = 0;
const GEO_HEADS: usize = 8;
const GEO_SPH: usize = 12;
const CS_DISK: usize = 0;
const CS_CACHE: usize = 8;
const CS_CACHE_NBR: usize = 520;
const CS_SIZE_MIN: usize = 524;
const CS_LAST_ERR: usize = 528;
const CB_BUFFER: usize = 0;
const CB_SIZE: usize = 8;
const CB_CSIZE: usize = 12;
const CB_COFFSET: usize = 16;
const CB_CSTATUS: usize = 24;
const CB_STRIDE: usize = 32;

unsafe extern "C" {
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn memcpy(dst: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    fn memset(s: *mut c_void, c: c_int, n: usize) -> *mut c_void;
}

type PreadFn = unsafe extern "C" fn(*mut Disk, *mut c_void, c_uint, u64) -> c_int;
type PwriteFn = unsafe extern "C" fn(*mut Disk, *const c_void, c_uint, u64) -> c_int;
type SyncFn = unsafe extern "C" fn(*mut Disk) -> c_int;
type CleanFn = unsafe extern "C" fn(*mut Disk);
type DescFn = unsafe extern "C" fn(*mut Disk) -> *const c_char;

unsafe fn w64(p: *mut u8, off: usize, v: u64) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut u64, v) }
}
unsafe fn wu32(p: *mut u8, off: usize, v: u32) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut u32, v) }
}
unsafe fn wi32(p: *mut u8, off: usize, v: i32) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut i32, v) }
}
unsafe fn r64(p: *const u8, off: usize) -> u64 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const u64).read_unaligned() }
}
unsafe fn rd_i32(p: *const u8, off: usize) -> i32 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const i32).read_unaligned() }
}
unsafe fn rd_u32(p: *const u8, off: usize) -> u32 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const u32).read_unaligned() }
}
unsafe fn set_ptr(p: *mut u8, off: usize, v: usize) {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *mut usize).write_unaligned(v) }
}
unsafe fn get_ptr(p: *const u8, off: usize) -> usize {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const usize).read_unaligned() }
}
unsafe fn cache_buf(data: *const u8, idx: usize) -> *mut u8 {
    // SAFETY: offsets medidos.
    unsafe { data.add(CS_CACHE + idx * CB_STRIDE) as *mut u8 }
}
unsafe fn underlying_disk(data: *const u8) -> *mut Disk {
    // SAFETY: data->disk_car@0.
    unsafe { get_ptr(data, CS_DISK) as *mut Disk }
}
unsafe fn cache_pread_aux_impl(
    disk: *mut Disk,
    buffer: *mut c_void,
    count: c_uint,
    offset: u64,
    read_ahead: c_uint,
) -> c_int {
    // SAFETY: contrato C (cache_pread_aux estatica, recursiva).
    unsafe {
        let arc = disk as *const u8;
        let data = get_ptr(arc, D_DATA) as *const u8;
        let sector_size = r64(arc, D_SECTOR_SIZE);
        {
            let mut cache_buffer_nbr = rd_u32(data, CS_CACHE_NBR) as usize;
            let mut i = 0usize;
            while i < port::CACHE_BUFFER_NBR {
                let cache = cache_buf(data, cache_buffer_nbr);
                let coff = r64(cache, CB_COFFSET);
                let csize = rd_u32(cache, CB_CSIZE) as u64;
                let cbuf = get_ptr(cache, CB_BUFFER);
                if coff <= offset && offset < coff + csize && cbuf != 0 && csize > 0 {
                    let data_available = (csize + coff - offset) as c_uint;
                    let res = rd_i32(cache, CB_CSTATUS) as i64 + coff as i64 - offset as i64;
                    if count <= data_available {
                        memcpy(
                            buffer,
                            (cbuf as *const u8).add((offset - coff) as usize) as *const c_void,
                            count as usize,
                        );
                        return if res < count as i64 { res as c_int } else { count as c_int };
                    } else {
                        memcpy(
                            buffer,
                            (cbuf as *const u8).add((offset - coff) as usize) as *const c_void,
                            data_available as usize,
                        );
                        let rest = cache_pread_aux_impl(
                            disk,
                            (buffer as *mut u8).add(data_available as usize) as *mut c_void,
                            count - data_available,
                            offset + data_available as u64,
                            read_ahead,
                        );
                        return (res + rest as i64) as c_int;
                    }
                }
                i += 1;
                cache_buffer_nbr = (cache_buffer_nbr + port::CACHE_BUFFER_NBR - 1) % port::CACHE_BUFFER_NBR;
            }
        }
        let inner = underlying_disk(data);
        let ibase = inner as *const u8;
        let cache_size_min = rd_u32(data, CS_SIZE_MIN);
        let count_new = if read_ahead != 0
            && count < cache_size_min
            && offset + cache_size_min as u64 <= r64(ibase, D_DISK_REAL)
        {
            cache_size_min
        } else {
            count
        };
        let new_nbr = ((rd_u32(data, CS_CACHE_NBR) as usize + 1) % port::CACHE_BUFFER_NBR) as u32;
        wu32(data as *mut u8, CS_CACHE_NBR, new_nbr);
        let cache = cache_buf(data, new_nbr as usize);
        let buf_size = rd_u32(cache, CB_SIZE);
        if buf_size < count_new {
            let old = get_ptr(cache, CB_BUFFER);
            if old != 0 {
                libc_free(old as *mut c_void);
            }
            set_ptr(cache, CB_BUFFER, 0);
        }
        if get_ptr(cache, CB_BUFFER) == 0 {
            let new_size = if count_new < port::CACHE_DEFAULT_SIZE as u32 {
                port::CACHE_DEFAULT_SIZE as u32
            } else {
                count_new
            };
            wu32(cache, CB_SIZE, new_size);
            let nb = malloc(new_size as usize) as usize;
            set_ptr(cache, CB_BUFFER, nb);
        }
        wu32(cache, CB_CSIZE, count_new);
        w64(cache, CB_COFFSET, offset);
        let pread_fp = get_ptr(ibase, D_PREAD);
        let pf: PreadFn = std::mem::transmute(pread_fp);
        let status = pf(inner, get_ptr(cache, CB_BUFFER) as *mut c_void, count_new, offset);
        wi32(cache, CB_CSTATUS, status);
        if status >= count as c_int {
            wu32(data as *mut u8, CS_LAST_ERR, 0);
            memcpy(buffer, get_ptr(cache, CB_BUFFER) as *const c_void, count as usize);
            return count as c_int;
        }
        let last_err = rd_u32(data, CS_LAST_ERR) + 1;
        wu32(data as *mut u8, CS_LAST_ERR, last_err);
        if count_new as u64 <= sector_size || sector_size == 0 || last_err > 1 {
            memcpy(buffer, get_ptr(cache, CB_BUFFER) as *const c_void, count as usize);
            return status;
        }
        wu32(cache, CB_CSIZE, 0);
        memset(buffer, 0, count as usize);
        let ss = sector_size as c_uint;
        let mut off: c_uint = 0;
        while off < count {
            let chunk = if ss < count - off { ss } else { count - off };
            if cache_pread_aux_impl(
                disk,
                (buffer as *mut u8).add(off as usize) as *mut c_void,
                chunk,
                offset + off as u64,
                0,
            ) <= 0
            {
                return off as c_int;
            }
            off += ss;
        }
        count as c_int
    }
}
/// Wrapper C-ABI para cache_pread_aux (expuesto al harness).
/// # Safety (C ABI): contrato C.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cache_pread_aux_wrap(
    disk: *mut Disk,
    buffer: *mut c_void,
    count: c_uint,
    offset: u64,
    read_ahead: c_uint,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { cache_pread_aux_impl(disk, buffer, count, offset, read_ahead) }
}
unsafe fn cache_pread_impl(disk: *mut Disk, buffer: *mut c_void, count: c_uint, offset: u64) -> c_int {
    // SAFETY: contrato C (cache_pread estatica).
    unsafe {
        let data = get_ptr(disk as *const u8, D_DATA) as *const u8;
        let last = rd_u32(data, CS_LAST_ERR);
        let read_ahead = if last == 0 { 1 } else { 0 };
        cache_pread_aux_impl(disk, buffer, count, offset, read_ahead)
    }
}
unsafe fn cache_pwrite_impl(disk: *mut Disk, buffer: *const c_void, count: c_uint, offset: u64) -> c_int {
    // SAFETY: contrato C (cache_pwrite estatica).
    unsafe {
        let data = get_ptr(disk as *const u8, D_DATA) as *const u8;
        for i in 0..port::CACHE_BUFFER_NBR {
            let cache = cache_buf(data, i);
            let coff = r64(cache, CB_COFFSET);
            let csize = rd_u32(cache, CB_CSIZE) as u64;
            let discard = !(coff + csize - 1 < offset || offset + count as u64 - 1 < coff);
            if discard {
                wu32(cache, CB_CSIZE, 0);
            }
        }
        (disk as *mut u8).add(D_WRITE_USED).cast::<u32>().write_unaligned(1);
        let inner = underlying_disk(data);
        let ibase = inner as *const u8;
        let pw_fp = get_ptr(ibase, D_PWRITE);
        let f: PwriteFn = std::mem::transmute(pw_fp);
        f(inner, buffer, count, offset)
    }
}
unsafe fn cache_clean_impl(disk: *mut Disk) {
    // SAFETY: contrato C (cache_clean estatica).
    unsafe {
        let base = disk as *mut u8;
        let data_ptr = get_ptr(base, D_DATA);
        if data_ptr != 0 {
            let data = data_ptr as *const u8;
            let inner = underlying_disk(data);
            let clean_fp = get_ptr(inner as *const u8, D_CLEAN);
            if clean_fp != 0 {
                let f: CleanFn = std::mem::transmute(clean_fp);
                f(inner);
            }
            for i in 0..port::CACHE_BUFFER_NBR {
                let cache = cache_buf(data, i);
                let buf = get_ptr(cache, CB_BUFFER);
                if buf != 0 {
                    libc_free(buf as *mut c_void);
                }
            }
            libc_free(data_ptr as *mut c_void);
            set_ptr(base, D_DATA, 0);
        }
        libc_free(disk.cast::<c_void>());
    }
}
unsafe fn cache_sync_impl(disk: *mut Disk) -> c_int {
    // SAFETY: contrato C (cache_sync estatica).
    unsafe {
        let data = get_ptr(disk as *const u8, D_DATA) as *const u8;
        let inner = underlying_disk(data);
        let sync_fp = get_ptr(inner as *const u8, D_SYNC);
        let f: SyncFn = std::mem::transmute(sync_fp);
        f(inner)
    }
}
unsafe fn dup_geometry_impl(dst: *mut u8, src: *const u8) {
    // SAFETY: contrato C (dup_geometry estatica): copia cyl/heads/sph.
    unsafe {
        (dst.add(GEO_CYL) as *mut u64).write_unaligned((src.add(GEO_CYL) as *const u64).read_unaligned());
        (dst.add(GEO_HEADS) as *mut u32).write_unaligned((src.add(GEO_HEADS) as *const u32).read_unaligned());
        (dst.add(GEO_SPH) as *mut u32).write_unaligned((src.add(GEO_SPH) as *const u32).read_unaligned());
    }
}
unsafe fn cache_description_impl(disk: *mut Disk) -> *const c_char {
    // SAFETY: contrato C (cache_description estatica).
    unsafe {
        let data = get_ptr(disk as *const u8, D_DATA) as *const u8;
        let inner = underlying_disk(data);
        dup_geometry_impl(
            (inner as *mut u8).add(D_GEOM),
            (disk as *const u8).add(D_GEOM),
        );
        w64(inner as *mut u8, D_DISK_SIZE, r64(disk as *const u8, D_DISK_SIZE));
        let desc_fp = get_ptr(inner as *const u8, D_DESCRIPTION);
        let f: DescFn = std::mem::transmute(desc_fp);
        f(inner)
    }
}
unsafe fn cache_description_short_impl(disk: *mut Disk) -> *const c_char {
    // SAFETY: contrato C (cache_description_short estatica).
    unsafe {
        let data = get_ptr(disk as *const u8, D_DATA) as *const u8;
        let inner = underlying_disk(data);
        dup_geometry_impl(
            (inner as *mut u8).add(D_GEOM),
            (disk as *const u8).add(D_GEOM),
        );
        w64(inner as *mut u8, D_DISK_SIZE, r64(disk as *const u8, D_DISK_SIZE));
        let desc_fp = get_ptr(inner as *const u8, D_DESC_SHORT);
        let f: DescFn = std::mem::transmute(desc_fp);
        f(inner)
    }
}
/// `new_diskcache` (`src/hdcache.c`).
/// # Safety (C ABI): disk_car valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn new_diskcache_impl(disk_car: *mut Disk, testdisk_mode: c_uint) -> *mut Disk {
    // SAFETY: contrato C.
    unsafe {
        let data = malloc(536) as *mut u8;
        let new_disk = malloc(480) as *mut u8;
        if data.is_null() || new_disk.is_null() {
            if !data.is_null() {
                libc_free(data.cast::<c_void>());
            }
            if !new_disk.is_null() {
                libc_free(new_disk.cast::<c_void>());
            }
            return std::ptr::null_mut();
        }
        std::ptr::write_bytes(data, 0, 536);
        memcpy(new_disk.cast::<c_void>(), disk_car.cast::<c_void>(), 480);
        set_ptr(data, CS_DISK, disk_car as usize);
        wu32(data, CS_CACHE_NBR, 0);
        wu32(data, CS_LAST_ERR, 0);
        wu32(data, CS_SIZE_MIN, port::cache_size_min(testdisk_mode));
        dup_geometry_impl(new_disk.add(D_GEOM), (disk_car as *const u8).add(D_GEOM));
        w64(new_disk, D_DISK_SIZE, r64(disk_car as *const u8, D_DISK_SIZE));
        w64(new_disk, D_DISK_REAL, r64(disk_car as *const u8, D_DISK_REAL));
        (new_disk.add(D_WRITE_USED) as *mut u32).write_unaligned(0);
        set_ptr(new_disk, D_DATA, data as usize);
        set_ptr(new_disk, D_PREAD, cache_pread_impl as usize);
        set_ptr(new_disk, D_PWRITE, cache_pwrite_impl as usize);
        set_ptr(new_disk, D_SYNC, cache_sync_impl as usize);
        set_ptr(new_disk, D_CLEAN, cache_clean_impl as usize);
        set_ptr(new_disk, D_DESCRIPTION, cache_description_impl as usize);
        set_ptr(new_disk, D_DESC_SHORT, cache_description_short_impl as usize);
        set_ptr(new_disk, D_RBUFFER, 0);
        set_ptr(new_disk, D_WBUFFER, 0);
        wu32(new_disk, D_RBSIZE, 0);
        wu32(new_disk, D_WBSIZE, 0);
        for i in 0..port::CACHE_BUFFER_NBR {
            let cache = cache_buf(data, i);
            set_ptr(cache, CB_BUFFER, 0);
            wu32(cache, CB_SIZE, 0);
        }
        new_disk as *mut Disk
    }
}

// Getters para el harness shadow.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_new_diskcache() -> unsafe extern "C" fn(*mut Disk, c_uint) -> *mut Disk {
    new_diskcache_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_cache_pread_aux() -> unsafe extern "C" fn(*mut Disk, *mut c_void, c_uint, u64, c_uint) -> c_int {
    cache_pread_aux_wrap
}
