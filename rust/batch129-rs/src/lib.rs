//! C ABI de `ntfs_io.c` y `ntfs_utl.c` (build
//! HAVE_LIBNTFS3G=1), escrita a mano contra libntfs-3g.
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};
use std::sync::Mutex;

pub type Disk = c_void;
pub type Partition = c_void;

const D_PREAD: usize = 336;
const D_PWRITE: usize = 344;
const D_SYNC: usize = 352;
const PART_SIZE: usize = 392;
const PART_OFFSET: usize = 384;
const DEV_D_OPS: usize = 0;
const DEV_D_STATE: usize = 8;
const DEV_D_PRIVATE: usize = 24;
const VOL_LCNBMP_NI: usize = 120;
const CTX_ATTR: usize = 8;
const AT_DATA: u32 = 0x80;
const CASE_SENSITIVE: i32 = 1;
const EINVAL_C: i32 = 22;
const EBUSY_C: i32 = 16;
const EBADF_C: i32 = 9;
const ENOTSUP_C: i32 = 95;
const O_RDWR_C: i32 = 2;

static BMP_BUFFER: Mutex<[u8; 512]> = Mutex::new([0; 512]);
static BMPLCN: Mutex<i64> = Mutex::new(-512 - 1);

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_error(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_warning(level: c_uint, fmt: *const c_char, ...);
    fn memset(s: *mut c_void, c: c_int, n: usize) -> *mut c_void;
    fn __errno_location() -> *mut c_int;
    fn ntfs_attr_lookup(attr_type: u32, name: *const u16, name_len: u32, flags: c_int, instance: u16, attr: *mut c_void, attr_len: u32, ctx: *mut c_void) -> c_int;
    fn ntfs_attr_get_search_ctx(ni: *mut c_void, mrec: *mut c_void) -> *mut c_void;
    fn ntfs_attr_put_search_ctx(ctx: *mut c_void);
    fn ntfs_attr_open(ni: *mut c_void, attr_type: u32, name: *const u16, name_len: u32) -> *mut c_void;
    fn ntfs_attr_close(attr: *mut c_void) -> c_int;
    fn ntfs_attr_pread(attr: *mut c_void, pos: i64, count: i64, buffer: *mut c_void) -> i64;
}

type PreadFn = unsafe extern "C" fn(*mut Disk, *mut c_void, c_uint, u64) -> c_int;
type PwriteFn = unsafe extern "C" fn(*mut Disk, *const c_void, c_uint, u64) -> c_int;
type SyncFn = unsafe extern "C" fn(*mut Disk) -> c_int;

unsafe fn errno_addr() -> *mut c_int {
    // SAFETY: errno TLS.
    unsafe { __errno_location() }
}
unsafe fn set_errno(v: i32) {
    // SAFETY: errno TLS.
    unsafe { *errno_addr() = v }
}
unsafe fn r64(p: *const u8, off: usize) -> u64 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const u64).read_unaligned() }
}
unsafe fn get_ptr(p: *const u8, off: usize) -> usize {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const usize).read_unaligned() }
}
unsafe fn my_data_of(dev: *const c_void) -> *mut u8 {
    // SAFETY: dev->d_private@24.
    unsafe { get_ptr(dev as *const u8, DEV_D_PRIVATE) as *mut u8 }
}
unsafe fn ndev_open(dev: *const c_void) -> bool {
    // SAFETY: d_state bit 0 (NDevOpen en ntfs-3g: state & 1).
    unsafe { (dev as *const u8).add(DEV_D_STATE).cast::<u8>().read() & 1 != 0 }
}
unsafe fn ndev_set_open(dev: *mut c_void) {
    // SAFETY: idem.
    unsafe {
        let p = (dev as *mut u8).add(DEV_D_STATE);
        *p |= 1;
    }
}
unsafe fn ndev_clear_open(dev: *mut c_void) {
    // SAFETY: idem.
    unsafe {
        let p = (dev as *mut u8).add(DEV_D_STATE);
        *p &= !1u8;
    }
}
unsafe fn ndev_set_readonly(dev: *mut c_void) {
    // SAFETY: NDevSetReadOnly: d_state |= 2.
    unsafe {
        let p = (dev as *mut u8).add(DEV_D_STATE);
        *p |= 2;
    }
}

/// `ntfs_device_testdisk_io_open` (estatica en C; expuesta).
/// # Safety (C ABI): dev valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn io_open_impl(dev: *mut c_void, flags: c_int) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        if ndev_open(dev) {
            set_errno(EBUSY_C);
            return -1;
        }
        if flags & O_RDWR_C != O_RDWR_C {
            ndev_set_readonly(dev);
        }
        ndev_set_open(dev);
        0
    }
}
/// `ntfs_device_testdisk_io_close`.
/// # Safety (C ABI): dev valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn io_close_impl(dev: *mut c_void) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        if !ndev_open(dev) {
            set_errno(EBADF_C);
            return -1;
        }
        ndev_clear_open(dev);
        0
    }
}
/// `ntfs_device_testdisk_io_seek`.
/// # Safety (C ABI): dev valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn io_seek_impl(dev: *mut c_void, offset: i64, whence: c_int) -> i64 {
    // SAFETY: contrato C.
    unsafe {
        let my = my_data_of(dev);
        let cur = ((my.add(16) as *const i64).read_unaligned());
        let nv = match whence {
            port::SEEK_SET => offset,
            port::SEEK_CUR => cur + offset,
            port::SEEK_END => {
                let part = get_ptr(my, 8) as *const u8;
                r64(part, PART_SIZE) as i64 + offset
            }
            _ => cur,
        };
        (my.add(16) as *mut i64).write_unaligned(nv);
        nv
    }
}
/// `ntfs_device_testdisk_io_read`.
/// # Safety (C ABI): dev/buf validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn io_read_impl(dev: *mut c_void, buf: *mut c_void, count: i64) -> i64 {
    // SAFETY: contrato C.
    unsafe {
        let my = my_data_of(dev);
        let disk = get_ptr(my, 0) as *mut Disk;
        let part = get_ptr(my, 8) as *const u8;
        let cur = (my.add(16) as *const i64).read_unaligned();
        let fp = get_ptr(disk as *const u8, D_PREAD);
        let f: PreadFn = std::mem::transmute(fp);
        if f(disk, buf, count as c_uint, r64(part, PART_OFFSET) + cur as u64) != count as c_int {
            return 0;
        }
        (my.add(16) as *mut i64).write_unaligned(cur + count);
        count
    }
}
/// `ntfs_device_testdisk_io_write`.
/// # Safety (C ABI): dev/buf validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn io_write_impl(dev: *mut c_void, buf: *const c_void, count: i64) -> i64 {
    // SAFETY: contrato C.
    unsafe {
        let my = my_data_of(dev);
        let disk = get_ptr(my, 0) as *mut Disk;
        let part = get_ptr(my, 8) as *const u8;
        let cur = (my.add(16) as *const i64).read_unaligned();
        let fp = get_ptr(disk as *const u8, D_PWRITE);
        let f: PwriteFn = std::mem::transmute(fp);
        if f(disk, buf, count as c_uint, r64(part, PART_OFFSET) + cur as u64) != count as c_int {
            return 0;
        }
        (my.add(16) as *mut i64).write_unaligned(cur + count);
        count
    }
}
/// `ntfs_device_testdisk_io_pread`.
/// # Safety (C ABI): dev/buf validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn io_pread_impl(dev: *mut c_void, buf: *mut c_void, count: i64, offset: i64) -> i64 {
    // SAFETY: contrato C.
    unsafe {
        let my = my_data_of(dev);
        let disk = get_ptr(my, 0) as *mut Disk;
        let part = get_ptr(my, 8) as *const u8;
        let fp = get_ptr(disk as *const u8, D_PREAD);
        let f: PreadFn = std::mem::transmute(fp);
        f(disk, buf, count as c_uint, r64(part, PART_OFFSET) + offset as u64) as i64
    }
}
/// `ntfs_device_testdisk_io_pwrite`.
/// # Safety (C ABI): dev/buf validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn io_pwrite_impl(dev: *mut c_void, buf: *const c_void, count: i64, offset: i64) -> i64 {
    // SAFETY: contrato C.
    unsafe {
        let my = my_data_of(dev);
        let disk = get_ptr(my, 0) as *mut Disk;
        let part = get_ptr(my, 8) as *const u8;
        let fp = get_ptr(disk as *const u8, D_PWRITE);
        let f: PwriteFn = std::mem::transmute(fp);
        f(disk, buf, count as c_uint, r64(part, PART_OFFSET) + offset as u64) as i64
    }
}
/// `ntfs_device_testdisk_io_sync`.
/// # Safety (C ABI): dev valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn io_sync_impl(dev: *mut c_void) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let my = my_data_of(dev);
        let disk = get_ptr(my, 0) as *mut Disk;
        let fp = get_ptr(disk as *const u8, D_SYNC);
        let f: SyncFn = std::mem::transmute(fp);
        f(disk)
    }
}
/// `ntfs_device_testdisk_io_stat` (no implementada en la C).
/// # Safety (C ABI): puro.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn io_stat_impl(_dev: *mut c_void, _buf: *mut c_void) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        log_warning(64, c"ntfs_device_testdisk_io_stat() unimplemented\n".as_ptr());
        set_errno(ENOTSUP_C);
        -1
    }
}
/// `ntfs_device_testdisk_io_ioctl` (no implementada; firma UL de la C).
/// # Safety (C ABI): puro.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn io_ioctl_impl(_dev: *mut c_void, _request: u64, _argp: *mut c_void) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        log_warning(64, c"ntfs_device_testdisk_io_ioctl() unimplemented\n".as_ptr());
        set_errno(ENOTSUP_C);
        -1
    }
}

/// `struct ntfs_device_operations` (80 bytes, offsets medidos).
#[repr(C)]
pub struct NtfsDeviceOps {
    pub open: Option<unsafe extern "C" fn(*mut c_void, c_int) -> c_int>,
    pub close: Option<unsafe extern "C" fn(*mut c_void) -> c_int>,
    pub seek: Option<unsafe extern "C" fn(*mut c_void, i64, c_int) -> i64>,
    pub read: Option<unsafe extern "C" fn(*mut c_void, *mut c_void, i64) -> i64>,
    pub write: Option<unsafe extern "C" fn(*mut c_void, *const c_void, i64) -> i64>,
    pub pread: Option<unsafe extern "C" fn(*mut c_void, *mut c_void, i64, i64) -> i64>,
    pub pwrite: Option<unsafe extern "C" fn(*mut c_void, *const c_void, i64, i64) -> i64>,
    pub sync: Option<unsafe extern "C" fn(*mut c_void) -> c_int>,
    pub stat: Option<unsafe extern "C" fn(*mut c_void, *mut c_void) -> c_int>,
    pub ioctl: Option<unsafe extern "C" fn(*mut c_void, u64, *mut c_void) -> c_int>,
}

/// `ntfs_device_testdisk_io_ops` (`src/ntfs_io.c`).
#[cfg(not(feature = "shadow"))]
#[unsafe(no_mangle)]
pub static ntfs_device_testdisk_io_ops: NtfsDeviceOps = NtfsDeviceOps {
    open: Some(io_open_impl),
    close: Some(io_close_impl),
    seek: Some(io_seek_impl),
    read: Some(io_read_impl),
    write: Some(io_write_impl),
    pread: Some(io_pread_impl),
    pwrite: Some(io_pwrite_impl),
    sync: Some(io_sync_impl),
    stat: Some(io_stat_impl),
    ioctl: Some(io_ioctl_impl),
};
/// Shadow del objeto ops para el harness.
#[cfg(feature = "shadow")]
#[unsafe(no_mangle)]
pub static rust_anything_ntfs_io_ops_obj: NtfsDeviceOps = NtfsDeviceOps {
    open: Some(io_open_impl),
    close: Some(io_close_impl),
    seek: Some(io_seek_impl),
    read: Some(io_read_impl),
    write: Some(io_write_impl),
    pread: Some(io_pread_impl),
    pwrite: Some(io_pwrite_impl),
    sync: Some(io_sync_impl),
    stat: Some(io_stat_impl),
    ioctl: Some(io_ioctl_impl),
};

/// `find_attribute` (`src/ntfs_utl.c`).
/// # Safety (C ABI): ctx valido o nulo.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn find_attribute_impl(attr_type: u32, ctx: *mut c_void) -> *mut c_void {
    // SAFETY: contrato C.
    unsafe {
        if ctx.is_null() {
            set_errno(EINVAL_C);
            return std::ptr::null_mut();
        }
        if ntfs_attr_lookup(attr_type, std::ptr::null(), 0, CASE_SENSITIVE, 0, std::ptr::null_mut(), 0, ctx) != 0 {
            return std::ptr::null_mut();
        }
        get_ptr(ctx as *const u8, CTX_ATTR) as *mut c_void
    }
}
/// `find_first_attribute` (`src/ntfs_utl.c`).
/// # Safety (C ABI): mrec valido o nulo.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn find_first_attribute_impl(attr_type: u32, mrec: *mut c_void) -> *mut c_void {
    // SAFETY: contrato C.
    unsafe {
        if mrec.is_null() {
            set_errno(EINVAL_C);
            return std::ptr::null_mut();
        }
        let ctx = ntfs_attr_get_search_ctx(std::ptr::null_mut(), mrec);
        if ctx.is_null() {
            log_error(128, c"Couldn't create a search context.\n".as_ptr());
            return std::ptr::null_mut();
        }
        let rec = find_attribute_impl(attr_type, ctx);
        ntfs_attr_put_search_ctx(ctx);
        rec
    }
}
/// `utils_cluster_in_use` (`src/ntfs_utl.c`).
/// # Safety (C ABI): vol valido o nulo.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_cluster_in_use_impl(vol: *mut c_void, lcn: i64) -> c_int {
    // SAFETY: contrato C (buffer estatico de 512 bytes).
    unsafe {
        if vol.is_null() {
            set_errno(EINVAL_C);
            return -1;
        }
        let mut bmplcn = BMPLCN.lock().unwrap();
        let needs_reload = *bmplcn < 0
            || lcn < *bmplcn
            || lcn >= *bmplcn + (512i64 << 3);
        if needs_reload {
            let ni = get_ptr(vol as *const u8, VOL_LCNBMP_NI) as *mut c_void;
            let attr = ntfs_attr_open(ni, AT_DATA, std::ptr::null(), 0);
            if attr.is_null() {
                log_error(128, c"Couldn't open $Bitmap\n".as_ptr());
                return -1;
            }
            let mut guard = BMP_BUFFER.lock().unwrap();
            for b in guard.iter_mut() {
                *b = 0xFF;
            }
            *bmplcn = lcn & !((512i64 << 3) - 1);
            let base = *bmplcn;
            drop(bmplcn);
            let r = ntfs_attr_pread(attr, base >> 3, 512, guard.as_mut_ptr() as *mut c_void);
            drop(guard);
            if r < 0 {
                log_error(128, c"Couldn't read $Bitmap\n".as_ptr());
                ntfs_attr_close(attr);
                return -1;
            }
            ntfs_attr_close(attr);
            bmplcn = BMPLCN.lock().unwrap();
        }
        drop(bmplcn);
        let (byte, bit) = port::bitmap_bit(lcn);
        let guard = BMP_BUFFER.lock().unwrap();
        (guard[byte] as i32 & bit) as c_int
    }
}

// Getters para el harness shadow.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_ntfs_device_testdisk_io_ops() -> *const NtfsDeviceOps {
    #[cfg(feature = "shadow")]
    {
        std::ptr::addr_of!(rust_anything_ntfs_io_ops_obj)
    }
    #[cfg(not(feature = "shadow"))]
    {
        std::ptr::addr_of!(ntfs_device_testdisk_io_ops)
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_find_attribute() -> unsafe extern "C" fn(u32, *mut c_void) -> *mut c_void {
    find_attribute_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_find_first_attribute() -> unsafe extern "C" fn(u32, *mut c_void) -> *mut c_void {
    find_first_attribute_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_utils_cluster_in_use() -> unsafe extern "C" fn(*mut c_void, i64) -> c_int {
    utils_cluster_in_use_impl
}
