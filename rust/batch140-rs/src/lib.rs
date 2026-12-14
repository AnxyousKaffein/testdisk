//! C ABI de `dimage.c` (build sin ncurses, con
//! HAVE_PWRITE) y de `edit.c` (stub vacio sin ncurses).
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Disk = c_void;
pub type Partition = c_void;

const DISK_PREAD_FN: usize = 336;
const DISK_SECTOR_SIZE: usize = 472;
const PART_OFFSET: usize = 384;
const PART_SIZE: usize = 392;
const STAT_ST_SIZE: usize = 48;
const O_CREAT: c_int = 0o100;
const O_LARGEFILE: c_int = 0o100000;
const O_RDWR: c_int = 2;
const O_BINARY: c_int = 0;

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_error(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_critical(level: c_uint, fmt: *const c_char, ...);
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn display_message(msg: *const c_char);
    fn open(path: *const c_char, flags: c_int, ...) -> c_int;
    fn close(fd: c_int) -> c_int;
    fn fstat(fd: c_int, buf: *mut u8) -> c_int;
    fn pwrite(fd: c_int, buf: *const c_void, count: usize, off: u64) -> isize;
    fn lseek(fd: c_int, off: u64, whence: c_int) -> u64;
    fn write(fd: c_int, buf: *const c_void, count: usize) -> isize;
    fn strerror(errnum: c_int) -> *mut c_char;
    fn __errno_location() -> *mut c_int;
}

type PreadFn = unsafe extern "C" fn(*mut Disk, *mut c_void, c_uint, u64) -> c_int;

unsafe fn errno_val() -> c_int {
    // SAFETY: errno TLS.
    unsafe { *__errno_location() }
}
unsafe fn disk_pread(disk: *mut Disk, buf: *mut c_void, size: usize, off: u64) -> i32 {
    // SAFETY: contrato C.
    unsafe {
        let base = disk as *const u8;
        let fp = (base.add(DISK_PREAD_FN) as *const PreadFn).read_unaligned();
        fp(disk, buf, size as c_uint, off)
    }
}
unsafe fn r64(p: *const u8, off: usize) -> u64 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const u64).read_unaligned() }
}
unsafe fn disk_image_backward_impl(
    disk_dst: c_int,
    disk: *mut Disk,
    src_offset_start: u64,
    src_offset_end: u64,
    mut _dst_offset: u64,
) {
    // SAFETY: contrato C (disk_image_backward estatica).
    unsafe {
        let sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
        let buffer = malloc(sector as usize) as *mut u8;
        let mut src_offset = src_offset_end - sector;
        let mut dst_off = _dst_offset;
        while src_offset > src_offset_start {
            let pread_res = disk_pread(disk, buffer.cast::<c_void>(), sector as usize, src_offset);
            if pread_res < 0 || pread_res as u64 != sector {
                libc_free(buffer.cast::<c_void>());
                return;
            }
            if pwrite(disk_dst, buffer.cast::<c_void>(), pread_res as usize, src_offset) < 0 {
                libc_free(buffer.cast::<c_void>());
                return;
            }
            let _ = dst_off;
            if src_offset < sector {
                break;
            }
            src_offset -= sector;
        }
        libc_free(buffer.cast::<c_void>());
    }
}
/// `disk_image` (`src/dimage.c`, sin ncurses, con HAVE_PWRITE).
/// # Safety (C ABI): disk/partition/image_dd validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn disk_image_impl(
    disk: *mut Disk,
    partition_: *const Partition,
    image_dd: *const c_char,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
        let part_off = r64(partition_ as *const u8, PART_OFFSET);
        let part_size = r64(partition_ as *const u8, PART_SIZE);
        let mut ind_stop: c_int = 0;
        let mut nbr_read_error: u64 = 0;
        let mut src_offset = part_off;
        let mut src_offset_old: u64;
        let mut dst_offset: u64 = 0;
        let src_offset_end = part_off + part_size;
        let offset_inc: u64 = if part_size == 0 { 0 } else { (src_offset_end - src_offset) / 10000 };
        let mut src_offset_next = src_offset;
        let buffer = malloc(port::READ_SIZE) as *mut u8;
        let mut readsize: u64 = port::READ_SIZE as u64;
        let disk_dst = open(
            image_dd,
            O_CREAT | O_LARGEFILE | O_RDWR | O_BINARY,
            0o644,
        );
        if disk_dst < 0 {
            log_error(128, c"Can't create file %s.\n".as_ptr(), image_dd);
            display_message(c"Can't create file!\n".as_ptr());
            libc_free(buffer.cast::<c_void>());
            return -1;
        }
        let mut stat_buf = [0u8; 144];
        if fstat(disk_dst, stat_buf.as_mut_ptr()) == 0 {
            let st_size = r64(stat_buf.as_ptr(), STAT_ST_SIZE);
            // Sin ncurses, res=1 siempre: append si hay datos.
            dst_offset = st_size;
            src_offset += dst_offset;
        }
        src_offset_old = src_offset;
        let mut use_pwrite: c_int = 1;
        while ind_stop == 0 && src_offset < src_offset_end {
            let mut update: c_int = 0;
            if src_offset_end - src_offset < readsize {
                readsize = src_offset_end - src_offset;
            }
            let pread_res = disk_pread(disk, buffer.cast::<c_void>(), readsize as usize, src_offset);
            if pread_res > 0 {
                let mut write_failed = false;
                if use_pwrite > 0 && pwrite(disk_dst, buffer.cast::<c_void>(), pread_res as usize, dst_offset) < 0 {
                    write_failed = true;
                }
                if write_failed {
                    use_pwrite = 0;
                    write_failed = false;
                    if lseek(disk_dst, dst_offset, 0) == u64::MAX && errno_val() != 0 {
                        ind_stop = 2;
                        log_critical(512, c"disk_image lseek() failed: %s\n".as_ptr(), strerror(errno_val()));
                    } else if write(disk_dst, buffer.cast::<c_void>(), pread_res as usize) != pread_res as isize {
                        log_critical(512, c"disk_image write() failed: %s\n".as_ptr(), strerror(errno_val()));
                        ind_stop = 2;
                    }
                }
                if src_offset_old + port::SKIP_SIZE == src_offset {
                    disk_image_backward_impl(disk_dst, disk, src_offset_old, src_offset, dst_offset);
                }
            }
            src_offset_old = src_offset;
            if pread_res >= 0 && (pread_res as u64) == readsize {
                src_offset += readsize;
                dst_offset += readsize;
                readsize = port::READ_SIZE as u64;
            } else {
                update = 1;
                nbr_read_error += 1;
                readsize = sector;
                src_offset += port::SKIP_SIZE;
                dst_offset += port::SKIP_SIZE;
            }
            if src_offset > src_offset_next {
                update = 1;
                src_offset_next = src_offset + offset_inc;
            }
            let _ = update; // sin ncurses no hay barra ni chequeo de tecla
            let _ = sector;
        }
        close(disk_dst);
        if ind_stop == 2 {
            display_message(c"No space left for the file image.\n".as_ptr());
            libc_free(buffer.cast::<c_void>());
            return -2;
        }
        if ind_stop != 0 {
            if nbr_read_error == 0 {
                display_message(c"Incomplete image created.\n".as_ptr());
            } else {
                display_message(c"Incomplete image created: read errors have occured.\n".as_ptr());
            }
            libc_free(buffer.cast::<c_void>());
            return 0;
        }
        if nbr_read_error == 0 {
            display_message(c"Image created successfully.\n".as_ptr());
        } else {
            display_message(c"Image created successfully but read errors have occured.\n".as_ptr());
        }
        libc_free(buffer.cast::<c_void>());
        0
    }
}
/// `interface_editor` (`src/edit.c`, sin ncurses: no-op).
/// # Safety (C ABI): puro.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn interface_editor_impl(_disk: *mut Disk) {
    // SAFETY: sin ncurses la C es no-op.
    port::interface_editor_noop()
}

/// Getters harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_disk_image(
) -> unsafe extern "C" fn(*mut Disk, *const Partition, *const c_char) -> c_int {
    disk_image_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_interface_editor() -> unsafe extern "C" fn(*mut Disk) {
    interface_editor_impl
}
