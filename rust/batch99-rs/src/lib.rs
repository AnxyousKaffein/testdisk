//! C ABI del bloque ntfsp/ntfs_utl, escrita a mano (mismo
//! patron que `batch98-rs`). Todo el `unsafe` vive en este
//! fichero; `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};
use std::sync::Mutex;

pub type Disk = c_void;
pub type Partition = c_void;
pub type AllocData = c_void;

const PART_OFFSET: usize = 384;
const PART_SIZE: usize = 392;
const DISK_PREAD_FN: usize = 336;
const DIR_PRIVATE: usize = 1088; // medido: dir_data_t.private_dir_data@1088
const DIR_CLOSE: usize = 1072; // dir_data_t.close@1072

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_info(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_error(level: c_uint, fmt: *const c_char, ...);
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn del_search_space(list: *mut AllocData, start: u64, end: u64);
    fn dir_partition_ntfs_init(
        disk: *mut Disk,
        partition: *const Partition,
        dir_data: *mut c_void,
        verbose: c_int,
        arg: c_int,
    ) -> c_int;
    fn ntfs_sector_size(boot: *const c_void) -> c_uint;
    fn ntfs_attr_open(ni: *mut c_void, type_: c_uint, name: *const c_void, name_len: c_uint) -> *mut c_void;
    fn ntfs_attr_pread(attr: *mut c_void, pos: i64, count: i64, buf: *mut c_void) -> i64;
    fn ntfs_attr_close(attr: *mut c_void);
    fn ntfs_attr_lookup(
        type_: c_uint,
        name: *const c_void,
        name_len: c_uint,
        flags: c_int,
        lowest_vcn: i64,
        val: *const c_void,
        val_len: c_uint,
        ctx: *mut c_void,
    ) -> c_int;
    fn ntfs_attr_get_search_ctx(ni: *mut c_void, mft: *const c_void) -> *mut c_void;
    fn ntfs_attr_put_search_ctx(ctx: *mut c_void);
    fn log_partition(disk: *const Disk, partition: *const Partition);
}

type PreadFn = unsafe extern "C" fn(*mut Disk, *mut c_void, c_uint, u64) -> c_int;

// SAFETY: contrato C.
unsafe fn disk_pread(disk: *mut Disk, buf: *mut c_void, size: usize, off: u64) -> usize {
    // SAFETY: contrato C.
    unsafe {
        let base = disk as *const u8;
        let fp = (base.add(DISK_PREAD_FN) as *const PreadFn).read_unaligned();
        let r = fp(disk, buf, size as c_uint, off);
        if r < 0 { 0 } else { r as usize }
    }
}
unsafe fn r64(p: *const u8, off: usize) -> u64 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const u64).read_unaligned() }
}
unsafe fn dir_close(dir_data: *const c_void) {
    // SAFETY: contrato C (dir_data->close fn ptr @1072).
    unsafe {
        let fp = ((dir_data as *const u8).add(DIR_CLOSE) as *const usize).read_unaligned();
        if fp != 0 {
            let f: unsafe extern "C" fn(*const c_void) = std::mem::transmute(fp);
            f(dir_data);
        }
    }
}
unsafe fn get_private(dir_data: *const c_void) -> *mut c_void {
    // SAFETY: contrato C (private_dir_data @8 en dir_data_t medido abajo si aplica).
    unsafe { ((dir_data as *const u8).add(DIR_PRIVATE) as *const *mut c_void).read_unaligned() }
}
unsafe fn vol_of_ls(ls: *const c_void) -> *mut c_void {
    // SAFETY: ntfs_dir_struct.vol@8 (tras dir_list).
    unsafe { ((ls as *const u8).add(8) as *const *mut c_void).read_unaligned() }
}
unsafe fn lcnbmp_ni_of_vol(vol: *const c_void) -> *mut c_void {
    // SAFETY: ntfs_volume.lcnbmp_ni@120 (medido).
    unsafe { ((vol as *const u8).add(120) as *const *mut c_void).read_unaligned() }
}

/// `ntfs_remove_used_space` (`src/ntfsp.c`).
/// # Safety (C ABI): disk/partition/lista validos (libntfs-3g enlazada).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ntfs_remove_used_space_impl(
    disk: *mut Disk,
    partition: *const Partition,
    list: *mut AllocData,
) -> c_uint {
    // SAFETY: contrato C.
    unsafe {
        // dir_data_t real: 1096 bytes (close@1072, private@1088).
        let mut dir_data = [0u8; 1096];
        let dd = dir_data.as_mut_ptr() as *mut c_void;
        let init_rc = dir_partition_ntfs_init(disk, partition, dd, 0, 0);
        match init_rc {
            -2 | -3 => return 0, // ENOSYS=-2, ENOIMP=-3 (dir.h)
            -1 => { // EIO=-1
                log_partition(disk, partition);
                log_error(128, c"Can't open filesystem. Filesystem seems damaged.\n".as_ptr());
                return 0;
            }
            _ => {}
        }
        let ls = get_private(dd);
        log_info(2, c"ntfs_remove_used_space\n".as_ptr());
        let buffer = malloc(512);
        if buffer.is_null() {
            dir_close(dd);
            return 0;
        }
        let part_off = r64(partition as *const u8, PART_OFFSET);
        if disk_pread(disk, buffer, 512, part_off) != 512 {
            libc_free(buffer);
            dir_close(dd);
            return 0;
        }
        let boot = std::slice::from_raw_parts(buffer as *const u8, 512);
        let spc = boot.get(13).copied().unwrap_or(0);
        let sector = ntfs_sector_size(buffer);
        let cluster_size = u32::from(spc) * sector;
        if cluster_size == 0 {
            libc_free(buffer);
            dir_close(dd);
            return 0;
        }
        let part_size = r64(partition as *const u8, PART_SIZE);
        let (_cs, mut no_of_cluster) = port::ntfs_cluster_params(boot, part_size);
        if no_of_cluster == 0 {
            libc_free(buffer);
            dir_close(dd);
            return 0;
        }
        let vol = vol_of_ls(ls);
        let ni = lcnbmp_ni_of_vol(vol);
        let mut bmplcn: i64 = -(512i64 << 3);
        let mut start_free: u64 = 0;
        let mut end_free: u64 = 0;
        let mut lcn: u64 = 0;
        while lcn < no_of_cluster {
            if bmplcn < 0
                || (lcn as i64) < bmplcn
                || (lcn as i64) >= bmplcn + (512i64 << 3)
            {
                std::ptr::write_bytes(buffer as *mut u8, 0, 512);
                bmplcn = (lcn as i64) & !((512i64 << 3) - 1);
                let attr = ntfs_attr_open(ni, 0x80, std::ptr::null(), 0);
                if attr.is_null() {
                    log_error(128, c"Couldn't open $Bitmap\n".as_ptr());
                    libc_free(buffer);
                    dir_close(dd);
                    return 0;
                }
                if ntfs_attr_pread(attr, bmplcn >> 3, 512, buffer) < 0 {
                    log_error(128, c"Couldn't read $Bitmap\n".as_ptr());
                    ntfs_attr_close(attr);
                    libc_free(buffer);
                    dir_close(dd);
                    return 0;
                }
                ntfs_attr_close(attr);
            }
            let byte = ((lcn >> 3) & 511) as usize;
            let bit = 1u8 << (lcn & 7);
            if (*(buffer as *const u8).add(byte) & bit) != 0 {
                let coff = part_off + lcn * u64::from(cluster_size);
                if end_free + 1 == coff {
                    end_free += u64::from(cluster_size);
                } else {
                    if start_free < end_free {
                        del_search_space(list, start_free, end_free);
                    }
                    start_free = coff;
                    end_free = start_free + u64::from(cluster_size) - 1;
                }
            }
            lcn += 1;
        }
        libc_free(buffer);
        if start_free < end_free {
            del_search_space(list, start_free, end_free);
        }
        dir_close(dd);
        cluster_size
    }
}

// ---------------------------------------------------------------------------
// ntfs_utl.c
// ---------------------------------------------------------------------------
static BITMAP_CACHE: Mutex<Option<port::BitmapCache>> = Mutex::new(None);

unsafe fn cache_get() -> std::sync::MutexGuard<'static, Option<port::BitmapCache>> {
    BITMAP_CACHE.lock().unwrap_or_else(|e| e.into_inner())
}

/// `utils_cluster_in_use` (`src/ntfs_utl.c`).
/// # Safety (C ABI): vol valido (o nulo -> -1 con EINVAL).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_cluster_in_use_impl(vol: *mut c_void, lcn: i64) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        if vol.is_null() {
            return -1;
        }
        let mut guard = cache_get();
        let cache = guard.get_or_insert_with(port::BitmapCache::new);
        if !cache.contains(lcn) {
            let ni = lcnbmp_ni_of_vol(vol);
            let attr = ntfs_attr_open(ni, 0x80, std::ptr::null(), 0);
            if attr.is_null() {
                log_error(128, c"Couldn't open $Bitmap\n".as_ptr());
                return -1;
            }
            cache.buffer = [0xFFu8; 512];
            cache.bmplcn = port::BitmapCache::aligned(lcn);
            let buf_ptr = cache.buffer.as_mut_ptr();
            if ntfs_attr_pread(attr, cache.bmplcn >> 3, 512, buf_ptr.cast::<c_void>()) < 0 {
                log_error(128, c"Couldn't read $Bitmap\n".as_ptr());
                ntfs_attr_close(attr);
                return -1;
            }
            ntfs_attr_close(attr);
        }
        cache.bit(lcn)
    }
}

/// `find_attribute` (`src/ntfs_utl.c`).
/// # Safety (C ABI): ctx valido o nulo.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn find_attribute_impl(type_: c_uint, ctx: *mut c_void) -> *mut c_void {
    // SAFETY: contrato C.
    unsafe {
        if ctx.is_null() {
            return std::ptr::null_mut();
        }
        if ntfs_attr_lookup(type_, std::ptr::null(), 0, 0, 0, std::ptr::null(), 0, ctx) != 0 {
            return std::ptr::null_mut();
        }
        // ctx->attr@8 (tras mrec, medido en ntfs-3g/attrib.h)
        ((ctx as *const u8).add(8) as *const *mut c_void).read_unaligned()
    }
}
/// `find_first_attribute` (`src/ntfs_utl.c`).
/// # Safety (C ABI): mft valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn find_first_attribute_impl(type_: c_uint, mft: *mut c_void) -> *mut c_void {
    // SAFETY: contrato C.
    unsafe {
        if mft.is_null() {
            return std::ptr::null_mut();
        }
        let ctx = ntfs_attr_get_search_ctx(std::ptr::null_mut(), mft);
        if ctx.is_null() {
            log_error(128, c"Couldn't create a search context.\n".as_ptr());
            return std::ptr::null_mut();
        }
        let rec = find_attribute_impl(type_, ctx);
        ntfs_attr_put_search_ctx(ctx);
        rec
    }
}

// Getters para el harness shadow.
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_ntfs_remove_used_space() -> unsafe extern "C" fn(*mut Disk, *const Partition, *mut AllocData) -> c_uint {
    ntfs_remove_used_space_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_utils_cluster_in_use() -> unsafe extern "C" fn(*mut c_void, i64) -> c_int {
    utils_cluster_in_use_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_find_attribute() -> unsafe extern "C" fn(c_uint, *mut c_void) -> *mut c_void {
    find_attribute_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_find_first_attribute() -> unsafe extern "C" fn(c_uint, *mut c_void) -> *mut c_void {
    find_first_attribute_impl
}
