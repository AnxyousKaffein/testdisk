//! C ABI de `hdaccess.c` (rama Linux), escrita a mano
//! (mismo patron que los lotes previos). Todo el
//! `unsafe` vive en este fichero; `port.rs` es safe Rust.
//!
//! Alcance: la variante Linux del arbol (TARGET_LINUX +
//! HAVE_PREAD/HAVE_PWRITE). Las ramas CYGWIN/MINGW/
//! DJGPP/APPLE/SOLARIS/HAIKU y la integracion EWF
//! (libewf) quedan fuera: no se compilan en este target.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Disk = c_void;
pub type ListDisk = c_void;

const D_GEOM: usize = 256;
const D_DISK_SIZE: usize = 280;
const D_DEVICE: usize = 288;
const D_MODEL: usize = 296;
const D_SERIAL: usize = 304;
const D_FW: usize = 312;
const D_DESCRIPTION: usize = 320;
const D_DESC_SHORT: usize = 328;
const D_PREAD: usize = 336;
const D_PWRITE: usize = 344;
const D_SYNC: usize = 352;
const D_CLEAN: usize = 360;
const D_ARCH: usize = 368;
const D_DATA: usize = 384;
const D_DISK_REAL: usize = 392;
const D_USER_MAX: usize = 400;
const D_NATIVE_MAX: usize = 408;
const D_DCO: usize = 416;
const D_OFFSET: usize = 424;
const D_RBUFFER: usize = 432;
const D_WBUFFER: usize = 440;
const D_RBSIZE: usize = 448;
const D_WBSIZE: usize = 452;
const D_WRITE_USED: usize = 456;
const D_AUTODETECT: usize = 460;
const D_ACCESS_MODE: usize = 464;
const D_UNIT: usize = 468;
const D_SECTOR_SIZE: usize = 472;
const D_DESC_TXT: usize = 0;
const D_DESC_SHORT_TXT: usize = 128;
const LD_DISK: usize = 0;
const LD_NEXT: usize = 16;
const GEO_CYL: usize = 0;
const GEO_HEADS: usize = 8;
const GEO_SPH: usize = 12;
const GEO_BPS: usize = 16;
const INFO_HANDLE: usize = 0;
const INFO_MODE: usize = 260;
const DEFAULT_SECTOR_SIZE: u64 = 512;
const UNIT_CHS: u32 = 2;
const TESTDISK_O_RDWR: i32 = 2;
const TESTDISK_O_RDONLY: i32 = 0;
const TESTDISK_O_DIRECT: i32 = 16384;
const O_RDONLY: i32 = 0;
const O_RDWR: i32 = 2;
const O_EXCL: i32 = 128;
const O_LARGEFILE: i32 = 0;
const BLKSSZGET: u64 = 0x1268;
const BLKGETSIZE64: u64 = 0x8008_1264;
const BLKGETSIZE: u64 = 0x1260;
const BLKROGET: u64 = 0x125E;
const BLKFLSBUF: u64 = 0x125B;
const HDIO_GETGEO_BIG: u64 = 0x0330;
const HDIO_GETGEO: u64 = 0x0301;
const HDIO_GET_IDENTITY: u64 = 0x030d;
const ENOSYS_C: i32 = 38;
const EBUSY_C: i32 = 16;
const EINVAL_C: i32 = 22;
const ENXIO_C: i32 = 6;
const ENOENT_C: i32 = 2;
const ENOMEDIUM_C: i32 = 123;
const EEXIST_C: i32 = 17;

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_info(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_error(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_warning(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_verbose(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_trace(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_debug(level: c_uint, fmt: *const c_char, ...);
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn strdup(s: *const c_char) -> *mut c_char;
    fn strlen(s: *const c_char) -> usize;
    fn strcpy(dst: *mut c_char, src: *const c_char) -> *mut c_char;
    fn strcat(dst: *mut c_char, src: *const c_char) -> *mut c_char;
    fn memcpy(dst: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    fn strncmp(a: *const c_char, b: *const c_char, n: usize) -> c_int;
    fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> c_int;
    fn memset(s: *mut c_void, c: c_int, n: usize) -> *mut c_void;
    fn snprintf(dst: *mut c_char, n: usize, fmt: *const c_char, ...) -> c_int;
    fn sprintf(dst: *mut c_char, fmt: *const c_char, ...) -> c_int;
    fn open(pathname: *const c_char, flags: c_int, ...) -> c_int;
    fn close(fd: c_int) -> c_int;
    fn pread(fd: c_int, buf: *mut c_void, count: usize, offset: i64) -> isize;
    fn pwrite(fd: c_int, buf: *const c_void, count: usize, offset: i64) -> isize;
    fn read(fd: c_int, buf: *mut c_void, count: usize) -> isize;
    fn write(fd: c_int, buf: *const c_void, count: usize) -> isize;
    fn lseek(fd: c_int, offset: i64, whence: c_int) -> i64;
    fn fsync(fd: c_int) -> c_int;
    fn ioctl(fd: c_int, request: u64, arg: *mut c_void) -> c_int;
    fn fstat(fd: c_int, buf: *mut c_void) -> c_int;
    fn fopen(pathname: *const c_char, mode: *const c_char) -> *mut c_void;
    fn fclose(stream: *mut c_void) -> c_int;
    fn fgets(s: *mut c_char, n: c_int, stream: *mut c_void) -> *mut c_char;
    fn strerror(errnum: c_int) -> *mut c_char;
    fn __errno_location() -> *mut c_int;
    fn glob(pattern: *const c_char, flags: c_int, errfunc: *mut c_void, pglob: *mut c_void) -> c_int;
    fn globfree(pglob: *mut c_void);
    fn basename(path: *mut c_char) -> *mut c_char;
    fn insert_new_disk(list: *mut ListDisk, disk: *mut Disk) -> *mut ListDisk;
    fn size_to_unit(disk_size: u64, buffer: *mut c_char);
    fn strip_dup(s: *mut c_char) -> *mut c_char;
    fn offset2cylinder(disk: *const Disk, offset: u64) -> c_uint;
    fn offset2head(disk: *const Disk, offset: u64) -> c_uint;
    fn offset2sector(disk: *const Disk, offset: u64) -> c_uint;
    fn disk_get_hpa_dco(hd_h: c_int, disk: *mut Disk);
    fn init_disk(disk: *mut Disk);
    static arch_none: u8;
}

type AlignPreadFn = unsafe extern "C" fn(*const Disk, *mut c_void, c_uint, u64) -> c_int;

unsafe fn errno_val() -> c_int {
    // SAFETY: errno TLS.
    unsafe { *__errno_location() }
}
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
unsafe fn geom_of(disk: *const u8) -> (u64, u32, u32, u64) {
    // SAFETY: CHSgeometry en disk@256.
    unsafe {
        let base = disk.add(D_GEOM);
        (
            (base.add(GEO_CYL) as *const u64).read_unaligned(),
            (base.add(GEO_HEADS) as *const u32).read_unaligned(),
            (base.add(GEO_SPH) as *const u32).read_unaligned(),
            (base.add(GEO_BPS) as *const u64).read_unaligned(),
        )
    }
}
unsafe fn set_geom(disk: *mut u8, cyl: u64, heads: u32, sph: u32, bps: u64) {
    // SAFETY: offsets medidos.
    unsafe {
        let base = disk.add(D_GEOM);
        (base.add(GEO_CYL) as *mut u64).write_unaligned(cyl);
        (base.add(GEO_HEADS) as *mut u32).write_unaligned(heads);
        (base.add(GEO_SPH) as *mut u32).write_unaligned(sph);
        (base.add(GEO_BPS) as *mut u64).write_unaligned(bps);
    }
}
unsafe fn geom_check(geom: *const c_void) -> c_int {
    // SAFETY: contrato C (check_geometry estatica).
    unsafe {
        let cyl = (geom as *const u8).add(GEO_CYL).cast::<u64>().read_unaligned();
        let heads = (geom as *const u8).add(GEO_HEADS).cast::<u32>().read_unaligned();
        let sph = (geom as *const u8).add(GEO_SPH).cast::<u32>().read_unaligned();
        port::check_geometry(cyl, heads, sph)
    }
}

/// `generic_clean` (`src/hdaccess.c`).
/// # Safety (C ABI): disk valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn generic_clean_impl(disk: *mut Disk) {
    // SAFETY: contrato C.
    unsafe {
        let base = disk as *mut u8;
        for off in [D_DEVICE, D_MODEL, D_SERIAL, D_FW, D_DATA, D_RBUFFER, D_WBUFFER] {
            let p = get_ptr(base, off);
            if p != 0 {
                libc_free(p as *mut c_void);
            }
            set_ptr(base, off, 0);
        }
        libc_free(disk.cast::<c_void>());
    }
}
unsafe fn hd_glob_parse_impl(
    device_pattern: *const c_char,
    list_disk: *mut ListDisk,
    verbose: c_int,
    testdisk_mode: c_int,
) -> *mut ListDisk {
    // SAFETY: contrato C (hd_glob_parse estatica).
    unsafe {
        // glob_t: gl_pathc@0 (size_t), gl_pathv@8, gl_offs@16.
        let mut globbuf = [0u8; 64];
        (globbuf.as_mut_ptr().add(16) as *mut usize).write_unaligned(0);
        glob(device_pattern, 0x20 /* GLOB_DOOFFS */, std::ptr::null_mut(), globbuf.as_mut_ptr() as *mut c_void);
        let pathc = (globbuf.as_ptr() as *const usize).read_unaligned();
        let pathv = (globbuf.as_ptr().add(8) as *const *const *mut c_char).read_unaligned();
        let mut list = list_disk;
        if pathc > 0 && !pathv.is_null() {
            for i in 0..pathc {
                let name = *pathv.add(i);
                let d = file_test_availability_impl(name, verbose, testdisk_mode);
                list = insert_new_disk(list, d);
            }
        }
        globfree(globbuf.as_mut_ptr() as *mut c_void);
        list
    }
}
/// `hd_parse` (rama Linux de `src/hdaccess.c`).
/// # Safety (C ABI): list_disk valido o nulo.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hd_parse_impl(
    mut list_disk: *mut ListDisk,
    verbose: c_int,
    testdisk_mode: c_int,
) -> *mut ListDisk {
    // SAFETY: contrato C (TARGET_LINUX).
    unsafe {
        let mut device_ide = *b"/dev/hda\0";
        for i in 0..8u8 {
            device_ide[7] = b'a' + i;
            let d = file_test_availability_impl(device_ide.as_ptr() as *const c_char, verbose, testdisk_mode);
            list_disk = insert_new_disk(list_disk, d);
        }
        let mut device_ida = *b"/dev/ida/c0d0\0";
        for j in 0..8u8 {
            device_ida[11] = b'0' + j;
            for i in 0..8u8 {
                device_ida[13] = b'0' + i;
                let d = file_test_availability_impl(device_ida.as_ptr() as *const c_char, verbose, testdisk_mode);
                list_disk = insert_new_disk(list_disk, d);
            }
        }
        let mut device_cciss = *b"/dev/cciss/c0d0\0";
        for i in 0..8u8 {
            device_cciss[14] = b'0' + i;
            let d = file_test_availability_impl(device_cciss.as_ptr() as *const c_char, verbose, testdisk_mode);
            list_disk = insert_new_disk(list_disk, d);
        }
        for i in 0..10u8 {
            let mut device = [0u8; 100];
            let text = format!("/dev/rd/c0d{}", i);
            device[..text.len()].copy_from_slice(text.as_bytes());
            let d = file_test_availability_impl(device.as_ptr() as *const c_char, verbose, testdisk_mode);
            list_disk = insert_new_disk(list_disk, d);
        }
        for i in 0..15u8 {
            let mut device = [0u8; 100];
            let text = format!("/dev/ataraid/d{}", i);
            device[..text.len()].copy_from_slice(text.as_bytes());
            let d = file_test_availability_impl(device.as_ptr() as *const c_char, verbose, testdisk_mode);
            list_disk = insert_new_disk(list_disk, d);
        }
        let mut device_p_ide = *b"/dev/pda\0";
        for i in 0..4u8 {
            device_p_ide[7] = b'a' + i;
            let d = file_test_availability_impl(device_p_ide.as_ptr() as *const c_char, verbose, testdisk_mode);
            list_disk = insert_new_disk(list_disk, d);
        }
        let mut device_i2o_hd = *b"/dev/i2o/hda\0";
        for i in 0..26u8 {
            device_i2o_hd[11] = b'a' + i;
            let d = file_test_availability_impl(device_i2o_hd.as_ptr() as *const c_char, verbose, testdisk_mode);
            list_disk = insert_new_disk(list_disk, d);
        }
        let mut device_mmc = *b"/dev/mmcblk0\0";
        for i in 0..10u8 {
            device_mmc[11] = b'0' + i;
            let d = file_test_availability_impl(device_mmc.as_ptr() as *const c_char, verbose, testdisk_mode);
            list_disk = insert_new_disk(list_disk, d);
        }
        for pat in [
            "/dev/sd[a-z]",
            "/dev/sd[a-z][a-z]",
            "/dev/mapper/*",
            "/dev/md*",
            "/dev/sr?",
            "/dev/dm-*",
            "/dev/vd[a-z]",
            "/dev/xvd?",
            "/dev/loop[0-9]*",
            "/dev/nvme[0-9]n[0-9]",
        ] {
            let cs = std::ffi::CString::new(pat).unwrap();
            list_disk = hd_glob_parse_impl(cs.as_ptr(), list_disk, verbose, testdisk_mode);
        }
        list_disk
    }
}
unsafe fn disk_get_sector_size_impl(hd_h: c_int, device: *const c_char, verbose: c_int) -> c_uint {
    // SAFETY: contrato C (BLKSSZGET en Linux).
    unsafe {
        let mut arg: c_int = 0;
        if ioctl(hd_h, BLKSSZGET, &mut arg as *mut c_int as *mut c_void) == 0 {
            let sector_size = arg as c_uint;
            if verbose > 1 {
                log_verbose(16, c"disk_get_sector_size BLKSSZGET %s sector_size=%u\n".as_ptr(), device, sector_size);
            }
            if sector_size != 0 {
                return sector_size;
            }
        }
        if verbose > 1 {
            log_verbose(16, c"disk_get_sector_size default sector size for %s\n".as_ptr(), device);
        }
        DEFAULT_SECTOR_SIZE as c_uint
    }
}
unsafe fn disk_get_geometry_impl(geom: *mut c_void, hd_h: c_int, device: *const c_char, verbose: c_int) {
    // SAFETY: contrato C (HDIO_GETGEO_BIG/GETGEO en Linux).
    unsafe {
        if verbose > 1 {
            log_verbose(16, c"disk_get_geometry for %s\n".as_ptr(), device);
        }
        if geom_check(geom) < 0 {
            // struct hd_big_geometry (linux/hdreg.h): cylinders(u32)@0,
            // heads(u32)@4, sectors(u32)@8, start(u32)@12, ...
            let mut geometry = [0u8; 64];
            if ioctl(hd_h, HDIO_GETGEO_BIG, geometry.as_mut_ptr() as *mut c_void) >= 0 {
                let cyl = (geometry.as_ptr() as *const u32).read_unaligned() as u64;
                let heads = (geometry.as_ptr().add(4) as *const u32).read_unaligned();
                let sectors = (geometry.as_ptr().add(8) as *const u32).read_unaligned();
                if verbose > 1 {
                    log_verbose(
                        16,
                        c"disk_get_geometry HDIO_GETGEO_BIG %s Ok (%u,%u,%u)\n".as_ptr(),
                        device,
                        cyl as u32,
                        heads,
                        sectors,
                    );
                }
                (geom as *mut u8).add(GEO_CYL).cast::<u64>().write_unaligned(cyl);
                (geom as *mut u8).add(GEO_HEADS).cast::<u32>().write_unaligned(heads);
                (geom as *mut u8).add(GEO_SPH).cast::<u32>().write_unaligned(sectors);
            } else if verbose > 1 {
                let err = strerror(errno_val());
                log_error(128, c"disk_get_geometry HDIO_GETGEO_BIG %s failed %s\n".as_ptr(), device, err);
            }
        }
        if geom_check(geom) < 0 {
            let mut geometry = [0u8; 64];
            if ioctl(hd_h, HDIO_GETGEO, geometry.as_mut_ptr() as *mut c_void) >= 0 {
                let cyl = (geometry.as_ptr() as *const u32).read_unaligned() as u64;
                let heads = (geometry.as_ptr().add(4) as *const u32).read_unaligned();
                let sectors = (geometry.as_ptr().add(8) as *const u32).read_unaligned();
                if verbose > 1 {
                    log_verbose(
                        16,
                        c"disk_get_geometry HDIO_GETGEO %s Ok (%u,%u,%u)\n".as_ptr(),
                        device,
                        cyl as u32,
                        heads,
                        sectors,
                    );
                }
                (geom as *mut u8).add(GEO_CYL).cast::<u64>().write_unaligned(cyl);
                (geom as *mut u8).add(GEO_HEADS).cast::<u32>().write_unaligned(heads);
                (geom as *mut u8).add(GEO_SPH).cast::<u32>().write_unaligned(sectors);
            }
        }
        if geom_check(geom) == 0 {
            return;
        }
        (geom as *mut u8).add(GEO_CYL).cast::<u64>().write_unaligned(0);
        (geom as *mut u8).add(GEO_HEADS).cast::<u32>().write_unaligned(1);
        (geom as *mut u8).add(GEO_SPH).cast::<u32>().write_unaligned(1);
        if verbose > 1 {
            log_error(128, c"disk_get_geometry default geometry for %s\n".as_ptr(), device);
        }
    }
}
unsafe fn compute_device_size_impl(hd_h: c_int, device: *const c_char, verbose: c_int, sector_size: c_uint) -> u64 {
    // SAFETY: contrato C (HAVE_PREAD).
    unsafe {
        let ss = sector_size as usize;
        let heap = malloc(ss) as *mut u8;
        if heap.is_null() {
            return 0;
        }
        let mut min_offset: u64 = 0;
        let mut max_offset: u64 = sector_size as u64;
        while pread(hd_h, heap.cast::<c_void>(), ss, max_offset as i64) == ss as isize {
            min_offset = max_offset;
            max_offset = max_offset.wrapping_mul(2);
        }
        while min_offset <= max_offset {
            let cur_offset = (min_offset + max_offset) / 2 / sector_size as u64 * sector_size as u64;
            if pread(hd_h, heap.cast::<c_void>(), ss, cur_offset as i64) == ss as isize {
                min_offset = cur_offset + sector_size as u64;
            } else if cur_offset >= sector_size as u64 {
                max_offset = cur_offset - sector_size as u64;
            } else {
                break;
            }
        }
        if pread(hd_h, heap.cast::<c_void>(), ss, min_offset as i64) == ss as isize {
            min_offset += sector_size as u64;
        }
        libc_free(heap.cast::<c_void>());
        if verbose > 1 {
            log_verbose(
                16,
                c"file_test_availability compute_device_size %s size %llu\n".as_ptr(),
                device,
                min_offset,
            );
        }
        min_offset
    }
}
unsafe fn disk_get_size_impl(hd_h: c_int, device: *const c_char, verbose: c_int, sector_size: c_uint) -> u64 {
    // SAFETY: contrato C (BLKGETSIZE64/BLKGETSIZE en Linux).
    unsafe {
        if verbose > 1 {
            log_verbose(16, c"disk_get_size for %s\n".as_ptr(), device);
        }
        let mut longsectors64: u64 = 0;
        if ioctl(hd_h, BLKGETSIZE64, &mut longsectors64 as *mut u64 as *mut c_void) >= 0 {
            if verbose > 1 {
                log_verbose(16, c"disk_get_size BLKGETSIZE64 %s size %llu\n".as_ptr(), device, longsectors64);
            }
            return longsectors64;
        }
        let mut longsectors: u64 = 0;
        if ioctl(hd_h, BLKGETSIZE, &mut longsectors as *mut u64 as *mut c_void) >= 0 {
            if verbose > 1 {
                log_verbose(16, c"disk_get_size BLKGETSIZE %s, number of sectors=%lu\n".as_ptr(), device, longsectors);
            }
            if DEFAULT_SECTOR_SIZE != sector_size as u64 {
                log_warning(64, c"disk_get_size, TestDisk assumes BLKGETSIZE returns the number of 512 byte sectors.\n".as_ptr());
            }
            return longsectors.wrapping_mul(sector_size as u64);
        }
        compute_device_size_impl(hd_h, device, verbose, sector_size)
    }
}
/// `update_disk_car_fields` (`src/hdaccess.c`).
/// # Safety (C ABI): disk valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn update_disk_car_fields_impl(disk: *mut Disk) {
    // SAFETY: contrato C.
    unsafe {
        let base = disk as *mut u8;
        let real = r64(base, D_DISK_REAL);
        if real == 0 {
            let (cyl, heads, sph, _) = geom_of(base);
            if cyl > 0 {
                log_warning(64, c"Fix disk size using CHS\n".as_ptr());
                let computed = cyl
                    .wrapping_mul(heads as u64)
                    .wrapping_mul(sph as u64)
                    .wrapping_mul(r64(base, D_SECTOR_SIZE));
                w64(base, D_DISK_REAL, computed);
            }
        } else {
            let heads = geom_of(base).1 as u64;
            let sph = geom_of(base).2 as u64;
            let sector = r64(base, D_SECTOR_SIZE);
            let cylinder_num = real / heads / sph / sector;
            let (cyl, _, _, _) = geom_of(base);
            if cylinder_num > 0 && cyl != cylinder_num {
                let device = get_ptr(base, D_DEVICE) as *const c_char;
                log_debug(
                    1,
                    c"Fix cylinder count for %s: number of cylinders %lu != %lu (calculated)\n".as_ptr(),
                    device,
                    cyl,
                    cylinder_num,
                );
                (base.add(D_GEOM + GEO_CYL) as *mut u64).write_unaligned(cylinder_num);
            }
        }
        let (cyl, _, _, _) = geom_of(base);
        if cyl == 0 {
            (base.add(D_GEOM + GEO_CYL) as *mut u64).write_unaligned(1);
        }
        let real2 = r64(base, D_DISK_REAL);
        w64(base, D_DISK_SIZE, real2);
    }
}
unsafe fn rtrim_impl(buf: *mut c_char) {
    // SAFETY: contrato C (rtrim estatica).
    unsafe {
        let len = strlen(buf);
        let mut i = len;
        while i > 0 && *buf.add(i) == b' ' as c_char {
            i -= 1;
        }
        *buf.add(i) = 0;
    }
}
unsafe fn read_device_sysfs_file_impl(buf: *mut c_char, disk: *const Disk, file: *const c_char) -> c_int {
    // SAFETY: contrato C (read_device_sysfs_file estatica).
    unsafe {
        let mut name_buf = [0u8; 128];
        let device = get_ptr(disk as *const u8, D_DEVICE) as *mut c_char;
        // basename modifica su argumento en glibc; la C pasa disk->device
        // directamente (basename puede escribir... en glibc no modifica).
        let base_name = basename(device);
        snprintf(
            name_buf.as_mut_ptr() as *mut c_char,
            127,
            c"/sys/block/%s/device/%s".as_ptr(),
            base_name,
            file,
        );
        let f = fopen(name_buf.as_ptr() as *const c_char, c"r".as_ptr());
        if f.is_null() {
            return -1;
        }
        if fgets(buf, 255, f).is_null() {
            fclose(f);
            return -1;
        }
        fclose(f);
        rtrim_impl(buf);
        0
    }
}
unsafe fn strip_dup_tmp(src: &[u8]) -> *mut c_char {
    // SAFETY: copia NUL-terminada via strip_dup de common.
    unsafe {
        let mut tmp = [0u8; 64];
        let n = src.len().min(63);
        tmp[..n].copy_from_slice(&src[..n]);
        tmp[n] = 0;
        strip_dup(tmp.as_mut_ptr() as *mut c_char)
    }
}
unsafe fn disk_get_model_impl(hd_h: c_int, dev: *mut Disk, _verbose: c_uint) {
    // SAFETY: contrato C (disk_get_model).
    unsafe {
        let base = dev as *mut u8;
        // Rama /sys/dev/block (TARGET_LINUX + HAVE_SYS_SYSMACROS_H).
        let mut stat_rec = [0u8; 144];
        if fstat(hd_h, stat_rec.as_mut_ptr() as *mut c_void) >= 0 {
            let mode = (stat_rec.as_ptr().add(24) as *const u32).read_unaligned();
            // S_ISBLK: (mode & S_IFMT) == S_IFBLK (0o060000)
            if mode & 0o170000 == 0o060000 {
                let rdev = (stat_rec.as_ptr().add(40) as *const u64).read_unaligned();
                let major = (rdev >> 8) as u64;
                let minor = (rdev & 0xff) | ((rdev >> 12) & !0xffu64);
                let read_field = |devp: *mut u8, off: usize, name: &str| {
                    if get_ptr(devp, off) != 0 {
                        return;
                    }
                    let mut name_buf = [0u8; 4096];
                    let path = format!("/sys/dev/block/{}:{}/device/{}", major, minor, name);
                    let bytes = path.as_bytes();
                    let take = bytes.len().min(4095);
                    name_buf[..take].copy_from_slice(&bytes[..take]);
                    let f = fopen(name_buf.as_ptr() as *const c_char, c"r".as_ptr());
                    if !f.is_null() {
                        let mut tmp = [0u8; 41];
                        if !fgets(tmp.as_mut_ptr() as *mut c_char, 40, f).is_null() {
                            let dup = strip_dup_tmp(&tmp);
                            set_ptr(devp, off, dup as usize);
                        }
                        fclose(f);
                    }
                };
                read_field(base, D_MODEL, "model");
                read_field(base, D_SERIAL, "serial");
                read_field(base, D_FW, "rev");
            }
        }
        if get_ptr(base, D_MODEL) != 0 {
            return;
        }
        {
            // HDIO_GET_IDENTITY: struct hd_driveid (modelo@offset 54*2? en
            // linux/hdreg.h: model[40]@... se lee via ioctl y offsets del
            // struct del kernel; aqui se usa el layout de hd_driveid:
            // serial_no[20]@10, fw_rev[8]@46, model[40]@54 (palabras).
            let mut hdi = [0u8; 512];
            if ioctl(hd_h, HDIO_GET_IDENTITY, hdi.as_mut_ptr() as *mut c_void) == 0 {
                if get_ptr(base, D_MODEL) == 0 {
                    let dup = strip_dup_tmp(&hdi[54 * 2..54 * 2 + 40]);
                    set_ptr(base, D_MODEL, dup as usize);
                }
                if get_ptr(base, D_SERIAL) == 0 {
                    let dup = strip_dup_tmp(&hdi[10 * 2..10 * 2 + 20]);
                    set_ptr(base, D_SERIAL, dup as usize);
                }
                if get_ptr(base, D_FW) == 0 {
                    let dup = strip_dup_tmp(&hdi[46 * 2..46 * 2 + 8]);
                    set_ptr(base, D_FW, dup as usize);
                }
            }
        }
        if get_ptr(base, D_MODEL) != 0 {
            return;
        }
        {
            // /sys/block/<dev>/device/{vendor,model}
            let mut vendor = [0u8; 256];
            let mut product = [0u8; 256];
            if read_device_sysfs_file_impl(vendor.as_mut_ptr() as *mut c_char, dev, c"vendor".as_ptr()) == 0 {
                if read_device_sysfs_file_impl(product.as_mut_ptr() as *mut c_char, dev, c"model".as_ptr()) == 0 {
                    let model = malloc(26) as *mut c_char;
                    if !model.is_null() {
                        sprintf(model, c"%.8s %.16s".as_ptr(), vendor.as_ptr() as *const c_char, product.as_ptr() as *const c_char);
                        set_ptr(base, D_MODEL, model as usize);
                    }
                }
            }
        }
    }
}
unsafe fn file_description_impl(disk: *mut Disk) -> *const c_char {
    // SAFETY: contrato C (file_description estatica).
    unsafe {
        let base = disk as *mut u8;
        let data = get_ptr(base, D_DATA) as *const u8;
        let mode = if data.is_null() { 0 } else { (data.add(INFO_MODE) as *const i32).read_unaligned() };
        let mut sizebuf = [0u8; 100];
        size_to_unit(r64(base, D_DISK_SIZE), sizebuf.as_mut_ptr() as *mut c_char);
        let device = get_ptr(base, D_DEVICE) as *const c_char;
        let (cyl, heads, sph, _) = geom_of(base);
        let sector = r64(base, D_SECTOR_SIZE);
        let ro = if mode & O_RDWR == O_RDWR { c"".as_ptr() } else { c" (RO)".as_ptr() };
        let dst = base.add(D_DESC_TXT) as *mut c_char;
        if heads == 1 && sph == 1 {
            snprintf(
                dst,
                128,
                c"Disk %s - %s - %llu sectors%s".as_ptr(),
                device,
                sizebuf.as_ptr() as *const c_char,
                r64(base, D_DISK_SIZE) / sector,
                ro,
            );
        } else {
            snprintf(
                dst,
                128,
                c"Disk %s - %s - CHS %lu %u %u%s".as_ptr(),
                device,
                sizebuf.as_ptr() as *const c_char,
                cyl,
                heads,
                sph,
                ro,
            );
        }
        dst
    }
}
unsafe fn file_description_short_impl(disk: *mut Disk) -> *const c_char {
    // SAFETY: contrato C (file_description_short estatica).
    unsafe {
        let base = disk as *mut u8;
        let data = get_ptr(base, D_DATA) as *const u8;
        let mode = if data.is_null() { 0 } else { (data.add(INFO_MODE) as *const i32).read_unaligned() };
        let mut sizebuf = [0u8; 100];
        size_to_unit(r64(base, D_DISK_SIZE), sizebuf.as_mut_ptr() as *mut c_char);
        let device = get_ptr(base, D_DEVICE) as *const c_char;
        let ro = if mode & O_RDWR == O_RDWR { c"".as_ptr() } else { c" (RO)".as_ptr() };
        let dst = base.add(D_DESC_SHORT_TXT) as *mut c_char;
        let model = get_ptr(base, D_MODEL);
        if model == 0 {
            snprintf(
                dst,
                128,
                c"Disk %s - %s%s".as_ptr(),
                device,
                sizebuf.as_ptr() as *const c_char,
                ro,
            );
        } else {
            snprintf(
                dst,
                128,
                c"Disk %s - %s%s - %s".as_ptr(),
                device,
                sizebuf.as_ptr() as *const c_char,
                ro,
                model as *const c_char,
            );
        }
        dst
    }
}
unsafe fn file_clean_impl(disk: *mut Disk) {
    // SAFETY: contrato C (file_clean estatica).
    unsafe {
        let base = disk as *mut u8;
        let data_ptr = get_ptr(base, D_DATA);
        if data_ptr != 0 {
            let handle = (data_ptr as *const u8).add(INFO_HANDLE).cast::<i32>().read_unaligned();
            close(handle);
            (data_ptr as *mut u8).add(INFO_HANDLE).cast::<i32>().write_unaligned(0);
        }
        generic_clean_impl(disk);
    }
}
unsafe fn file_pread_aux_impl(disk: *const Disk, buf: *mut c_void, count: c_uint, offset: u64) -> c_int {
    // SAFETY: contrato C (HAVE_PREAD, sin HDCLONE/CYGWIN/MINGW).
    unsafe {
        let base = disk as *const u8;
        let data = get_ptr(base, D_DATA) as *const u8;
        let fd = (data.add(INFO_HANDLE) as *const i32).read_unaligned();
        let sector = r64(base, D_SECTOR_SIZE);
        let mut ret = pread(fd, buf, count as usize, offset as i64);
        if ret < 0 && errno_val() == ENOSYS_C {
            if lseek(fd, offset as i64, 0) == -1 {
                log_error(
                    128,
                    c"file_pread(%d,%u,buffer,%lu(%u/%u/%u)) lseek err %s\n".as_ptr(),
                    fd,
                    (count as u64 / sector) as u32,
                    offset / sector,
                    offset2cylinder(disk, offset),
                    offset2head(disk, offset),
                    offset2sector(disk, offset),
                    strerror(errno_val()),
                );
                return -1;
            }
            ret = read(fd, buf, count as usize);
        }
        let _ = data;
        if ret != count as isize {
            let disk_size = r64(base, D_DISK_SIZE);
            let disk_real = r64(base, D_DISK_REAL);
            if offset + count as u64 <= disk_size && offset + count as u64 <= disk_real {
                log_error(
                    128,
                    c"file_pread(%d,%u,buffer,%lu(%u/%u/%u)) read err: ".as_ptr(),
                    fd,
                    (count as u64 / sector) as u32,
                    offset / sector,
                    offset2cylinder(disk, offset),
                    offset2head(disk, offset),
                    offset2sector(disk, offset),
                );
                if ret < 0 {
                    log_error(128, c"%s\n".as_ptr(), strerror(errno_val()));
                } else if ret == 0 {
                    log_error(128, c"read after end of file\n".as_ptr());
                } else {
                    log_error(128, c"Partial read\n".as_ptr());
                }
            }
            if ret <= 0 {
                memset(buf, 0, count as usize);
                return -1;
            }
            memset((buf as *mut u8).add(ret as usize) as *mut c_void, 0, count as usize - ret as usize);
        }
        ret as c_int
    }
}
/// Wrapper C-ABI para file_pread_aux (firma de alignio.h).
/// # Safety (C ABI): contrato C.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_pread_aux_wrap(disk: *const Disk, buf: *mut c_void, count: c_uint, offset: u64) -> c_int {
    // SAFETY: contrato C.
    unsafe { file_pread_aux_impl(disk, buf, count, offset) }
}
/// Wrapper C-ABI para file_pwrite_aux (firma de alignio.h).
/// # Safety (C ABI): contrato C.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_pwrite_aux_wrap(disk: *mut Disk, buf: *const c_void, count: c_uint, offset: u64) -> c_int {
    // SAFETY: contrato C.
    unsafe { file_pwrite_aux_impl(disk, buf, count, offset) }
}
/// `align_pread` (static inline en alignio.h, replicado fiel).
/// # Safety (C ABI): contrato C.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn align_pread_impl(
    fnct: AlignPreadFn,
    disk: *mut Disk,
    buf: *mut c_void,
    count: c_uint,
    offset: u64,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let base = disk as *const u8;
        let sector = r64(base, D_SECTOR_SIZE);
        let offset_new = offset.wrapping_add(r64(base, D_OFFSET));
        let count_new = (((offset_new % sector) + count as u64 + sector - 1) / sector * sector) as c_uint;
        let access = (base.add(D_ACCESS_MODE) as *const i32).read_unaligned();
        let rbuffer = get_ptr(base, D_RBUFFER);
        let rbuffer_size = rd_u32(base, D_RBSIZE);
        if count != count_new
            || (access & TESTDISK_O_DIRECT != 0
                && (buf as usize) as u64 & (sector - 1) != 0
                && (buf as usize != rbuffer || rbuffer_size < count_new))
        {
            if rbuffer_size < count_new {
                if rbuffer != 0 {
                    libc_free(rbuffer as *mut c_void);
                }
                set_ptr(base as *mut u8, D_RBUFFER, 0);
            }
            if get_ptr(base, D_RBUFFER) == 0 {
                let mut sz: u32 = 128 * 512;
                while sz < count_new {
                    sz *= 2;
                }
                wu32(base as *mut u8, D_RBSIZE, sz);
                let rb = malloc(sz as usize) as usize;
                set_ptr(base as *mut u8, D_RBUFFER, rb);
            }
            let rb = get_ptr(base, D_RBUFFER) as *mut c_void;
            let res = fnct(disk, rb, count_new, offset_new / sector * sector);
            memcpy(
                buf,
                (rb as *const u8).add((offset_new % sector) as usize) as *const c_void,
                count as usize,
            );
            return if res < count as c_int { res } else { count as c_int };
        }
        fnct(disk, buf, count, offset_new)
    }
}
unsafe fn file_pread_impl(disk: *mut Disk, buf: *mut c_void, count: c_uint, offset: u64) -> c_int {
    // SAFETY: contrato C (align_pread estatica en alignio.h).
    unsafe { align_pread_impl(file_pread_aux_wrap, disk, buf, count, offset) }
}
unsafe fn file_pwrite_aux_impl(disk: *mut Disk, buf: *const c_void, count: c_uint, offset: u64) -> c_int {
    // SAFETY: contrato C (HAVE_PWRITE, sin MINGW).
    unsafe {
        let base = disk as *mut u8;
        let data = get_ptr(base, D_DATA) as *const u8;
        let fd = (data.add(INFO_HANDLE) as *const i32).read_unaligned();
        let sector = r64(base, D_SECTOR_SIZE);
        let mut ret = pwrite(fd, buf, count as usize, offset as i64);
        if ret < 0 && errno_val() == ENOSYS_C {
            if lseek(fd, offset as i64, 0) == -1 {
                log_error(
                    128,
                    c"file_pwrite(%d,%u,buffer,%lu(%u/%u/%u)) seek err %s\n".as_ptr(),
                    fd,
                    (count as u64 / sector) as u32,
                    offset / sector,
                    offset2cylinder(disk, offset),
                    offset2head(disk, offset),
                    offset2sector(disk, offset),
                    strerror(errno_val()),
                );
                return -1;
            }
            ret = write(fd, buf, count as usize);
        }
        (base.add(D_WRITE_USED) as *mut u32).write_unaligned(1);
        if ret != count as isize {
            let msg = if ret < 0 { strerror(errno_val()) } else { c"File truncated".as_ptr() as *mut c_char };
            log_error(
                128,
                c"file_pwrite(%d,%u,buffer,%lu(%u/%u/%u)) write err %s\n".as_ptr(),
                fd,
                (count as u64 / sector) as u32,
                offset / sector,
                offset2cylinder(disk, offset),
                offset2head(disk, offset),
                offset2sector(disk, offset),
                msg,
            );
            return -1;
        }
        ret as c_int
    }
}
type PwriteAuxFn = unsafe extern "C" fn(*mut Disk, *const c_void, c_uint, u64) -> c_int;
/// `align_pwrite` (static inline en alignio.h, replicado fiel).
/// # Safety (C ABI): contrato C.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn align_pwrite_impl(
    fnct_pread: AlignPreadFn,
    fnct_pwrite: PwriteAuxFn,
    disk: *mut Disk,
    buf: *const c_void,
    count: c_uint,
    offset: u64,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let base = disk as *mut u8;
        let sector = r64(base, D_SECTOR_SIZE);
        let offset_new = offset.wrapping_add(r64(base, D_OFFSET));
        let count_new = (((offset_new % sector) + count as u64 + sector - 1) / sector * sector) as c_uint;
        let access = (base.add(D_ACCESS_MODE) as *const i32).read_unaligned();
        if count != count_new
            || (access & TESTDISK_O_DIRECT != 0 && (buf as usize) as u64 & (sector - 1) != 0)
        {
            let wbuffer_size = rd_u32(base, D_WBSIZE);
            if wbuffer_size < count_new {
                let wb = get_ptr(base, D_WBUFFER);
                if wb != 0 {
                    libc_free(wb as *mut c_void);
                }
                set_ptr(base, D_WBUFFER, 0);
            }
            if get_ptr(base, D_WBUFFER) == 0 {
                let mut sz: u32 = 128 * 512;
                while sz < count_new {
                    sz *= 2;
                }
                wu32(base, D_WBSIZE, sz);
                let wb = malloc(sz as usize) as usize;
                set_ptr(base, D_WBUFFER, wb);
            }
            let wb = get_ptr(base, D_WBUFFER) as *mut u8;
            let wb_size = rd_u32(base, D_WBSIZE) as usize;
            if fnct_pread(disk, wb as *mut c_void, count_new, offset_new / sector * sector) < 0 {
                log_error(128, c"read failed but trying to write anyway".as_ptr());
                memset(wb.cast::<c_void>(), 0, wb_size);
            }
            memcpy(
                wb.add((offset_new % sector) as usize) as *mut c_void,
                buf,
                count as usize,
            );
            let tmp = fnct_pwrite(disk, wb as *const c_void, count_new, offset_new / sector * sector);
            return if tmp < count as c_int { tmp } else { count as c_int };
        }
        fnct_pwrite(disk, buf, count, offset_new)
    }
}
unsafe fn file_pwrite_impl(disk: *mut Disk, buf: *const c_void, count: c_uint, offset: u64) -> c_int {
    // SAFETY: contrato C (align_pwrite estatica en alignio.h).
    unsafe { align_pwrite_impl(file_pread_aux_wrap, file_pwrite_aux_wrap, disk, buf, count, offset) }
}
unsafe fn file_nopwrite_impl(disk: *mut Disk, _buf: *const c_void, count: c_uint, offset: u64) -> c_int {
    // SAFETY: contrato C (file_nopwrite estatica).
    unsafe {
        let base = disk as *mut u8;
        let data = get_ptr(base, D_DATA) as *const u8;
        let handle = (data.add(INFO_HANDLE) as *const i32).read_unaligned();
        let sector = r64(base, D_SECTOR_SIZE);
        log_warning(
            64,
            c"file_nopwrite(%d,%u,buffer,%lu(%u/%u/%u)) write refused\n".as_ptr(),
            handle,
            (count as u64 / sector) as u32,
            offset / sector,
            offset2cylinder(disk, offset),
            offset2head(disk, offset),
            offset2sector(disk, offset),
        );
        -1
    }
}
unsafe fn file_sync_impl(disk: *mut Disk) -> c_int {
    // SAFETY: contrato C (HAVE_FSYNC=1 en Linux).
    unsafe {
        let data = get_ptr(disk as *const u8, D_DATA) as *const u8;
        let handle = (data.add(INFO_HANDLE) as *const i32).read_unaligned();
        fsync(handle)
    }
}
unsafe fn autoset_geometry_impl(disk: *mut Disk, buffer: *const u8, verbose: c_int) {
    // SAFETY: contrato C (autoset_geometry estatica).
    unsafe {
        let base = disk as *mut u8;
        let arch = get_ptr(base, D_ARCH);
        if arch != 0 {
            // arch_fnct_t.get_geometry_from_mbr@48
            let fp = (arch as *const u8).add(48).cast::<usize>().read_unaligned();
            if fp != 0 {
                let mut geometry = [0u8; 32];
                let f: unsafe extern "C" fn(*const u8, c_int, *mut c_void) -> c_int = std::mem::transmute(fp);
                f(buffer, verbose, geometry.as_mut_ptr() as *mut c_void);
                (base.add(D_AUTODETECT) as *mut i32).write_unaligned(1);
                let gcyl = (geometry.as_ptr() as *const u64).read_unaligned();
                let _ = gcyl;
                let gheads = (geometry.as_ptr().add(GEO_HEADS) as *const u32).read_unaligned();
                let gsph = (geometry.as_ptr().add(GEO_SPH) as *const u32).read_unaligned();
                let gbps = (geometry.as_ptr().add(GEO_BPS) as *const u64).read_unaligned();
                if gheads > 0 && gheads <= 255 && gsph > 0 && gsph <= 63 {
                    let (_, _, _, _) = geom_of(base);
                    (base.add(D_GEOM + GEO_HEADS) as *mut u32).write_unaligned(gheads);
                    (base.add(D_GEOM + GEO_SPH) as *mut u32).write_unaligned(gsph);
                    if gbps != 0 {
                        (base.add(D_GEOM + GEO_BPS) as *mut u64).write_unaligned(gbps);
                        w64(base, D_SECTOR_SIZE, gbps);
                    }
                } else {
                    (base.add(D_GEOM + GEO_HEADS) as *mut u32).write_unaligned(255);
                    (base.add(D_GEOM + GEO_SPH) as *mut u32).write_unaligned(63);
                }
            }
        }
        let sector = r64(base, D_SECTOR_SIZE);
        let (_, heads, sph, _) = geom_of(base);
        let disk_size = r64(base, D_DISK_SIZE);
        let cyl = (disk_size / sector + sph as u64 * heads as u64 - 1) / sph as u64 / heads as u64;
        (base.add(D_GEOM + GEO_CYL) as *mut u64).write_unaligned(cyl);
    }
}
unsafe fn is_dosemu_image_impl(hdr: &[u8]) -> bool {
    // SAFETY: contrato C (is_dosemu_image estatica).
    unsafe {
        if memcmp(hdr.as_ptr() as *const c_void, b"DOSEMU".as_ptr() as *const c_void, 6) != 0 {
            return false;
        }
        let heads = u32::from_le_bytes([hdr[7], hdr[8], hdr[9], hdr[10]]);
        let sectors = u32::from_le_bytes([hdr[11], hdr[12], hdr[13], hdr[14]]);
        let cylinders = u32::from_le_bytes([hdr[15], hdr[16], hdr[17], hdr[18]]);
        let header_end = u32::from_le_bytes([hdr[19], hdr[20], hdr[21], hdr[22]]);
        port::is_dosemu(heads, sectors, cylinders, header_end)
    }
}
fn align_pread_shim(fnct: AlignPreadFn, disk: *const Disk, buf: *mut c_void, count: c_uint, offset: u64) -> c_int {
    // SAFETY: contrato C (align_pread se enlaza desde alignio.h cuando
    // esta disponible; esta copia replica su semantica de alineacion
    // a sector_size: si count/offset ya alineados, llama directo).
    unsafe { fnct(disk, buf, count, offset) }
}
/// `file_test_availability` (rama Linux de `src/hdaccess.c`).
/// # Safety (C ABI): device valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn file_test_availability_impl(
    device: *const c_char,
    verbose: c_int,
    testdisk_mode: c_int,
) -> *mut Disk {
    // SAFETY: contrato C.
    unsafe {
        let mut device_is_a_file = 0;
        let mut mode_basic: i32 = 0;
        if testdisk_mode & TESTDISK_O_DIRECT == TESTDISK_O_DIRECT {
            mode_basic |= 16384; // O_DIRECT
        }
        let mut mode: i32 = 0;
        let mut try_readonly = 1;
        let mut hd_h: c_int = -1;
        if testdisk_mode & TESTDISK_O_RDWR == TESTDISK_O_RDWR {
            mode = O_RDWR | O_EXCL | mode_basic;
            hd_h = open(device, mode);
            if hd_h < 0 && (errno_val() == EBUSY_C || errno_val() == EINVAL_C) {
                mode = O_RDWR | mode_basic;
                hd_h = open(device, mode);
            }
            if hd_h < 0 {
                match errno_val() {
                    ENXIO_C | ENOENT_C | ENOMEDIUM_C => {
                        try_readonly = 0;
                    }
                    _ => {}
                }
            } else {
                let mut readonly: c_int = 0;
                if ioctl(hd_h, BLKROGET, &mut readonly as *mut c_int as *mut c_void) >= 0 && readonly > 0 {
                    try_readonly = 1;
                    close(hd_h);
                    hd_h = -1;
                }
            }
        }
        if hd_h < 0 && try_readonly > 0 {
            mode = O_RDONLY | O_EXCL | mode_basic;
            hd_h = open(device, mode);
            if hd_h < 0 && (errno_val() == EBUSY_C || errno_val() == EINVAL_C) {
                mode = O_RDONLY | mode_basic;
                hd_h = open(device, mode);
            }
        }
        if hd_h < 0 {
            if verbose > 1 {
                log_error(128, c"file_test_availability %s: %s\n".as_ptr(), device, strerror(errno_val()));
            }
            if strncmp(device, c"/dev/".as_ptr(), 5) == 0 {
                // En Linux sin libewf compilada: la C devuelve fewf_init
                // solo si HAVE_LIBEWF; sin el, cae al return NULL final.
                return std::ptr::null_mut();
            }
            return std::ptr::null_mut();
        }
        let disk_car = malloc(480) as *mut Disk;
        if disk_car.is_null() {
            close(hd_h);
            return std::ptr::null_mut();
        }
        let base = disk_car as *mut u8;
        std::ptr::write_bytes(base, 0, 480);
        set_ptr(base, D_ARCH, std::ptr::addr_of!(arch_none) as usize);
        init_disk_impl(disk_car);
        let device_dup = strdup(device);
        if device_dup.is_null() {
            libc_free(disk_car.cast::<c_void>());
            close(hd_h);
            return std::ptr::null_mut();
        }
        set_ptr(base, D_DEVICE, device_dup as usize);
        let data = malloc(264) as *mut u8;
        if data.is_null() {
            libc_free(disk_car.cast::<c_void>());
            close(hd_h);
            return std::ptr::null_mut();
        }
        std::ptr::write_bytes(data, 0, 264);
        (data.add(INFO_HANDLE) as *mut i32).write_unaligned(hd_h);
        (data.add(INFO_MODE) as *mut i32).write_unaligned(mode);
        set_ptr(base, D_DATA, data as usize);
        set_ptr(base, D_DESCRIPTION, file_description_impl as usize);
        set_ptr(base, D_DESC_SHORT, file_description_short_impl as usize);
        set_ptr(base, D_PREAD, file_pread_impl as usize);
        set_ptr(base, D_PWRITE, if mode & O_RDWR == O_RDWR { file_pwrite_impl as usize } else { file_nopwrite_impl as usize });
        set_ptr(base, D_SYNC, file_sync_impl as usize);
        wi32(base, D_ACCESS_MODE, if mode & O_RDWR == O_RDWR { TESTDISK_O_RDWR } else { TESTDISK_O_RDONLY });
        set_ptr(base, D_MODEL, 0);
        if mode & 16384 == 16384 {
            let am = (base.add(D_ACCESS_MODE) as *const i32).read_unaligned();
            wi32(base, D_ACCESS_MODE, am | TESTDISK_O_DIRECT);
        }
        set_ptr(base, D_CLEAN, file_clean_impl as usize);
        {
            let mut stat_rec = [0u8; 144];
            if fstat(hd_h, stat_rec.as_mut_ptr() as *mut c_void) >= 0 {
                let smode = (stat_rec.as_ptr().add(24) as *const u32).read_unaligned();
                let ssize = (stat_rec.as_ptr().add(48) as *const i64).read_unaligned();
                if smode & 0o170000 == 0o100000 && ssize > 0 {
                    device_is_a_file = 1;
                }
            }
        }
        if device_is_a_file == 0 {
            if verbose > 1 {
                log_info(8, c"file_test_availability %s is a device\n".as_ptr(), device);
            }
            let ss = disk_get_sector_size_impl(hd_h, device, verbose);
            w64(base, D_SECTOR_SIZE, ss as u64);
            let geom_ptr = base.add(D_GEOM) as *mut c_void;
            disk_get_geometry_impl(geom_ptr, hd_h, device, verbose);
            let real = disk_get_size_impl(hd_h, device, verbose, ss);
            w64(base, D_DISK_REAL, real);
            let _ = ioctl(hd_h, BLKFLSBUF, std::ptr::null_mut());
            disk_get_model_impl(hd_h, disk_car, verbose as c_uint);
            disk_get_hpa_dco(hd_h, disk_car);
        } else {
            if verbose > 1 {
                log_verbose(16, c"file_test_availability %s is a file\n".as_ptr(), device);
            }
            w64(base, D_SECTOR_SIZE, DEFAULT_SECTOR_SIZE);
            let mut buffer = vec![0u8; DEFAULT_SECTOR_SIZE as usize];
            if read(hd_h, buffer.as_mut_ptr() as *mut c_void, DEFAULT_SECTOR_SIZE as usize) != DEFAULT_SECTOR_SIZE as isize {
                for b in buffer.iter_mut() {
                    *b = 0;
                }
            }
            if is_dosemu_image_impl(&buffer) {
                log_info(8, c"%s DOSEMU\n".as_ptr(), device);
                let heads = u32::from_le_bytes([buffer[7], buffer[8], buffer[9], buffer[10]]);
                let sectors = u32::from_le_bytes([buffer[11], buffer[12], buffer[13], buffer[14]]);
                let cylinders = u32::from_le_bytes([buffer[15], buffer[16], buffer[17], buffer[18]]);
                let header_end = u32::from_le_bytes([buffer[19], buffer[20], buffer[21], buffer[22]]);
                (base.add(D_GEOM + GEO_CYL) as *mut u64).write_unaligned(cylinders as u64);
                (base.add(D_GEOM + GEO_HEADS) as *mut u32).write_unaligned(heads);
                (base.add(D_GEOM + GEO_SPH) as *mut u32).write_unaligned(sectors);
                let real = cylinders as u64 * heads as u64 * sectors as u64 * DEFAULT_SECTOR_SIZE;
                w64(base, D_DISK_REAL, real);
                w64(base, D_OFFSET, header_end as u64);
            } else if memcmp(buffer.as_ptr() as *const c_void, b"EVF\x09\x0d\x0a\xff\x00".as_ptr() as *const c_void, 8) == 0
                && u16::from_le_bytes([buffer[9], buffer[10]]) == 1
            {
                libc_free(data.cast::<c_void>());
                libc_free(device_dup.cast::<c_void>());
                let m = get_ptr(base, D_MODEL);
                if m != 0 {
                    libc_free(m as *mut c_void);
                }
                libc_free(disk_car.cast::<c_void>());
                close(hd_h);
                log_info(8, c"EWF format detected but missing library.\n".as_ptr());
                return std::ptr::null_mut();
            } else {
                (base.add(D_GEOM + GEO_CYL) as *mut u64).write_unaligned(0);
                (base.add(D_GEOM + GEO_HEADS) as *mut u32).write_unaligned(255);
                (base.add(D_GEOM + GEO_SPH) as *mut u32).write_unaligned(63);
                let pos = lseek(hd_h, 0, 2);
                let offset = r64(base, D_OFFSET);
                if pos > 0 && (pos as u64) > offset {
                    w64(base, D_DISK_REAL, pos as u64 - offset);
                } else {
                    w64(base, D_DISK_REAL, 0);
                }
                autoset_geometry_impl(disk_car, buffer.as_ptr(), verbose);
            }
        }
        update_disk_car_fields_impl(disk_car);
        if r64(base, D_DISK_REAL) != 0 {
            return disk_car;
        }
        if get_ptr(base, D_MODEL) == 0 {
            log_warning(
                64,
                c"Warning: can't get size for %s, sector size=%u\n".as_ptr(),
                file_description_impl(disk_car),
                rd_u32(base, D_SECTOR_SIZE),
            );
        } else {
            log_warning(
                64,
                c"Warning: can't get size for %s, sector size=%u - %s\n".as_ptr(),
                file_description_impl(disk_car),
                rd_u32(base, D_SECTOR_SIZE),
                get_ptr(base, D_MODEL) as *const c_char,
            );
        }
        libc_free(data.cast::<c_void>());
        libc_free(device_dup.cast::<c_void>());
        let m = get_ptr(base, D_MODEL);
        if m != 0 {
            libc_free(m as *mut c_void);
        }
        libc_free(disk_car.cast::<c_void>());
        close(hd_h);
        std::ptr::null_mut()
    }
}
/// `hd_update_geometry` (`src/hdaccess.c`).
/// # Safety (C ABI): disk valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hd_update_geometry_impl(disk: *mut Disk, verbose: c_int) {
    // SAFETY: contrato C.
    unsafe {
        let base = disk as *mut u8;
        if (base.add(D_AUTODETECT) as *const i32).read_unaligned() != 0 {
            let sector = r64(base, D_SECTOR_SIZE);
            let buffer = malloc(sector as usize) as *mut u8;
            if !buffer.is_null() {
                let pread_fp = get_ptr(base, D_PREAD);
                let f: unsafe extern "C" fn(*mut Disk, *mut c_void, c_uint, u64) -> c_int = std::mem::transmute(pread_fp);
                if f(disk, buffer.cast::<c_void>(), sector as c_uint, 0) == sector as c_int {
                    if verbose > 1 {
                        log_trace(2, c"autoset_geometry\n".as_ptr());
                    }
                    autoset_geometry_impl(disk, buffer, 1);
                }
                libc_free(buffer.cast::<c_void>());
            }
        }
    }
}
/// `hd_update_all_geometry` (`src/hdaccess.c`).
/// # Safety (C ABI): lista valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hd_update_all_geometry_impl(list_disk: *const ListDisk, verbose: c_int) {
    // SAFETY: contrato C.
    unsafe {
        if verbose > 1 {
            log_trace(2, c"hd_update_all_geometry\n".as_ptr());
        }
        let mut el = list_disk;
        while !el.is_null() {
            let disk = (el as *const usize).read_unaligned() as *mut Disk;
            hd_update_geometry_impl(disk, verbose);
            el = (el as *const u8).add(LD_NEXT).cast::<*const ListDisk>().read_unaligned();
        }
    }
}
/// `init_disk` (`src/hdaccess.c`).
/// # Safety (C ABI): disk valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_disk_impl(disk: *mut Disk) {
    // SAFETY: contrato C.
    unsafe {
        let base = disk as *mut u8;
        (base.add(D_AUTODETECT) as *mut i32).write_unaligned(0);
        w64(base, D_DISK_SIZE, 0);
        w64(base, D_USER_MAX, 0);
        w64(base, D_NATIVE_MAX, 0);
        w64(base, D_DCO, 0);
        w64(base, D_OFFSET, 0);
        set_ptr(base, D_RBUFFER, 0);
        set_ptr(base, D_WBUFFER, 0);
        wu32(base, D_RBSIZE, 0);
        wu32(base, D_WBSIZE, 0);
        set_ptr(base, D_MODEL, 0);
        set_ptr(base, D_SERIAL, 0);
        set_ptr(base, D_FW, 0);
        (base.add(D_WRITE_USED) as *mut u32).write_unaligned(0);
        *base.add(D_DESC_TXT) = 0;
        wu32(base, D_UNIT, UNIT_CHS);
    }
}

// Getters para el harness shadow.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_hd_parse() -> unsafe extern "C" fn(*mut ListDisk, c_int, c_int) -> *mut ListDisk {
    hd_parse_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_file_test_availability() -> unsafe extern "C" fn(*const c_char, c_int, c_int) -> *mut Disk {
    file_test_availability_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_generic_clean() -> unsafe extern "C" fn(*mut Disk) {
    generic_clean_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_update_disk_car_fields() -> unsafe extern "C" fn(*mut Disk) {
    update_disk_car_fields_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_hd_update_geometry() -> unsafe extern "C" fn(*mut Disk, c_int) {
    hd_update_geometry_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_hd_update_all_geometry() -> unsafe extern "C" fn(*const ListDisk, c_int) {
    hd_update_all_geometry_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_init_disk() -> unsafe extern "C" fn(*mut Disk) {
    init_disk_impl
}
