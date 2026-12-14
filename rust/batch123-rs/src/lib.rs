//! C ABI de `hpa_dco.c` (rama Linux con HDIO_DRIVE_CMD y
//! SG_IO), escrita a mano (mismo patron que `batch122-rs`).
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Disk = c_void;

const D_DEVICE: usize = 288;
const D_USER_MAX: usize = 400;
const D_NATIVE_MAX: usize = 408;
const D_DCO: usize = 416;
const D_SECTOR_SIZE: usize = 472;
const D_DISK_REAL: usize = 392;
const HDIO_DRIVE_CMD: u64 = 0x031f;
const HDIO_DRIVE_TASK: u64 = 0x031e;
const SG_IO: u64 = 0x2285;
const WIN_IDENTIFY: u8 = 0xEC;
const WIN_PIDENTIFY: u8 = 0xA1;
const WIN_READ_NATIVE_MAX: u8 = 0xF8;
const WIN_READ_NATIVE_MAX_EXT: u8 = 0x27;
const SG_ATA_PROTO_NON_DATA: u8 = 3 << 1;
const SG_ATA_PROTO_PIO_IN: u8 = 4 << 1;
const SG_ATA_LBA48: u8 = 1;
const SG_CDB2_TLEN_NSECT: u8 = 2 << 0;
const SG_CDB2_TLEN_SECTORS: u8 = 1 << 2;
const SG_CDB2_TDIR_FROM_DEV: u8 = 1 << 3;
const SG_CDB2_CHECK_COND: u8 = 1 << 5;
const SG_DRIVER_SENSE: u8 = 0x08;
const SG_CHECK_CONDITION: u8 = 0x02;
const SG_DXFER_NONE: i32 = -1;
const SG_DXFER_FROM_DEV: i32 = -3;
// sg_io_hdr_t (medido): interface_id@0 (int), cmd_len@8 (u8),
// mx_sb_len@9, dxfer_direction@4 (int), dxfer_len@12 (u32),
// dxferp@16, cmdp@24, sbp@32, timeout@40 (u32),
// status@64 (u8), host_status@68 (u8), driver_status@70 (u8), info@80.
const SGHDR_CMD_LEN: usize = 8;
const SGHDR_MX_SB_LEN: usize = 9;
const SGHDR_DXFER_DIRECTION: usize = 4;
const SGHDR_DXFER_LEN: usize = 12;
const SGHDR_DXFERP: usize = 16;
const SGHDR_CMDP: usize = 24;
const SGHDR_SBP: usize = 32;
const SGHDR_TIMEOUT: usize = 40;
const SGHDR_STATUS: usize = 64;
const SGHDR_HOST_STATUS: usize = 68;
const SGHDR_DRIVER_STATUS: usize = 70;

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_info(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_error(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_warning(level: c_uint, fmt: *const c_char, ...);
    fn memset(s: *mut c_void, c: c_int, n: usize) -> *mut c_void;
    fn ioctl(fd: c_int, request: u64, arg: *mut c_void) -> c_int;
}

unsafe fn w64(p: *mut u8, off: usize, v: u64) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut u64, v) }
}
unsafe fn r64(p: *const u8, off: usize) -> u64 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const u64).read_unaligned() }
}
unsafe fn set_ptr(p: *mut u8, off: usize, v: usize) {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *mut usize).write_unaligned(v) }
}
unsafe fn get_ptr(p: *const u8, off: usize) -> usize {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const usize).read_unaligned() }
}
unsafe fn read_native_max_impl(fd: c_int) -> u64 {
    // SAFETY: contrato C (read_native_max estatica).
    unsafe {
        let mut task_args = [0u8; 7];
        task_args[0] = WIN_READ_NATIVE_MAX;
        task_args[6] = 0x40;
        if ioctl(fd, HDIO_DRIVE_TASK, task_args.as_mut_ptr() as *mut c_void) != 0 {
            return 0;
        }
        (((task_args[6] & 0xf) as u64) << 24)
            + ((task_args[5] as u64) << 16)
            + ((task_args[4] as u64) << 8)
            + task_args[3] as u64
    }
}
unsafe fn sg_hdr_new(cdb: *mut u8, sb: *mut u8, dxfer_direction: i32, dxfer_len: u32, dxferp: *mut c_void) -> [u8; 88] {
    // SAFETY: sg_io_hdr_t de 88 bytes (medido).
    unsafe {
        let mut io_hdr = [0u8; 88];
        (io_hdr.as_mut_ptr() as *mut i32).write_unaligned(b'S' as i32);
        *io_hdr.as_mut_ptr().add(SGHDR_CMD_LEN) = 16;
        *io_hdr.as_mut_ptr().add(SGHDR_MX_SB_LEN) = 32;
        (io_hdr.as_mut_ptr().add(SGHDR_DXFER_DIRECTION) as *mut i32).write_unaligned(dxfer_direction);
        (io_hdr.as_mut_ptr().add(SGHDR_DXFER_LEN) as *mut u32).write_unaligned(dxfer_len);
        set_ptr(io_hdr.as_mut_ptr(), SGHDR_DXFERP, dxferp as usize);
        set_ptr(io_hdr.as_mut_ptr(), SGHDR_CMDP, cdb as usize);
        set_ptr(io_hdr.as_mut_ptr(), SGHDR_SBP, sb as usize);
        (io_hdr.as_mut_ptr().add(SGHDR_TIMEOUT) as *mut u32).write_unaligned(1000);
        io_hdr
    }
}
unsafe fn sg_status_bad(io_hdr: &[u8; 88]) -> bool {
    // SAFETY: campos medidos de sg_io_hdr_t.
    unsafe {
        let status = *io_hdr.as_ptr().add(SGHDR_STATUS);
        let host_status = *io_hdr.as_ptr().add(SGHDR_HOST_STATUS);
        let driver_status = *io_hdr.as_ptr().add(SGHDR_DRIVER_STATUS);
        host_status != 0 || driver_status != SG_DRIVER_SENSE || (status != 0 && status != SG_CHECK_CONDITION)
    }
}
unsafe fn sg_read_native_max_ext_impl(fd: c_int) -> u64 {
    // SAFETY: contrato C (sg_read_native_max_ext estatica).
    unsafe {
        let mut cdb = [0u8; 16];
        let mut sb = [0u8; 32];
        cdb[0] = 0x85;
        cdb[1] = SG_ATA_PROTO_NON_DATA | SG_ATA_LBA48;
        cdb[2] = SG_CDB2_CHECK_COND;
        cdb[13] = 0x40;
        cdb[14] = WIN_READ_NATIVE_MAX_EXT;
        let mut io_hdr = sg_hdr_new(cdb.as_mut_ptr(), sb.as_mut_ptr(), SG_DXFER_NONE, 0, std::ptr::null_mut());
        if ioctl(fd, SG_IO, io_hdr.as_mut_ptr() as *mut c_void) == -1 {
            return 0;
        }
        if sg_status_bad(&io_hdr) {
            return 0;
        }
        if sb[0] != 0x72 || sb[7] < 14 {
            return 0;
        }
        let desc = &sb[8..];
        if desc[0] != 9 || desc[1] < 12 {
            return 0;
        }
        let word_base = &sb[10..];
        let w2 = u16::from_le_bytes([word_base[0], word_base[1]]);
        let w3 = u16::from_le_bytes([word_base[2], word_base[3]]);
        let w4 = u16::from_le_bytes([word_base[4], word_base[5]]);
        port::decode_native_max_ext(w2, w3, w4)
    }
}
unsafe fn sg_device_configuration_identify_impl(fd: c_int) -> u64 {
    // SAFETY: contrato C (sg_device_configuration_identify estatica).
    unsafe {
        let mut data = [0u8; 512];
        let mut sb = [0u8; 32];
        let mut cdb = [0u8; 16];
        cdb[0] = 0x85;
        cdb[1] = SG_ATA_PROTO_PIO_IN;
        cdb[2] = SG_CDB2_CHECK_COND | SG_CDB2_TLEN_NSECT | SG_CDB2_TLEN_SECTORS | SG_CDB2_TDIR_FROM_DEV;
        cdb[4] = 0xC2;
        cdb[13] = 0x40;
        cdb[14] = 0xB1;
        let mut io_hdr = sg_hdr_new(cdb.as_mut_ptr(), sb.as_mut_ptr(), SG_DXFER_FROM_DEV, 512, data.as_mut_ptr() as *mut c_void);
        if ioctl(fd, SG_IO, io_hdr.as_mut_ptr() as *mut c_void) == -1 {
            return 0;
        }
        if sg_status_bad(&io_hdr) {
            return 0;
        }
        if sb[0] != 0x72 || sb[7] < 14 {
            return 0;
        }
        if sb[11] & 1 != 0 {
            return 0;
        }
        let mut words = [0u16; 256];
        for i in 0..256 {
            words[i] = u16::from_le_bytes([data[2 * i], data[2 * i + 1]]).swap_bytes();
        }
        if words[255] & 0xff != 0xa5 {
            return 0;
        }
        let mut sum: u32 = 0;
        for b in data.iter() {
            sum += *b as u32;
        }
        if sum & 0xff != 0 {
            return 0;
        }
        port::dco_hdsize(&words)
    }
}
/// `disk_get_hpa_dco` (`src/hpa_dco.c`, rama HDIO_DRIVE_CMD).
/// # Safety (C ABI): disk valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn disk_get_hpa_dco_impl(fd: c_int, disk: *mut Disk) {
    // SAFETY: contrato C.
    unsafe {
        let base = disk as *mut u8;
        let device = get_ptr(base, D_DEVICE) as *const c_char;
        let mut id_args = [0u8; 4 + 512];
        id_args[0] = WIN_IDENTIFY;
        id_args[3] = 1;
        if ioctl(fd, HDIO_DRIVE_CMD, id_args.as_mut_ptr() as *mut c_void) != 0 {
            id_args[0] = WIN_PIDENTIFY;
            if ioctl(fd, HDIO_DRIVE_CMD, id_args.as_mut_ptr() as *mut c_void) != 0 {
                return;
            }
        }
        let id_val = &id_args[4..];
        let word = |idx: usize| -> u16 { u16::from_le_bytes([id_val[2 * idx], id_val[2 * idx + 1]]) };
        if word(0) & 0x8000 != 0 {
            log_warning(64, c"%s is not an ATA disk\n".as_ptr(), device);
            return;
        }
        if word(49) & 0x0200 == 0 {
            log_error(128, c"%s: LBA mode not supported.\n".as_ptr(), device);
            return;
        }
        log_info(8, c"%s: LBA".as_ptr(), device);
        let mut flags: u32 = 0;
        if word(82) & 0x0004 != 0 {
            flags |= port::DISK_HAS_REMOVABLE_SUPPORT;
            log_info(8, c", Removable".as_ptr());
        }
        if word(82) & 0x0400 != 0 {
            flags |= port::DISK_HAS_HPA_SUPPORT;
            log_info(8, c", HPA".as_ptr());
        }
        if word(83) & 0xc000 == 0x4000 {
            if word(83) & 0x0400 == 0x0400 && word(86) & 0x0400 == 0x0400 {
                flags |= port::DISK_HAS_48_SUPPORT;
                log_info(8, c", LBA48".as_ptr());
            }
            if word(83) & 0x0800 != 0 {
                log_info(8, c", DCO".as_ptr());
            }
        }
        log_info(8, c" support\n".as_ptr());
        w64(base, D_USER_MAX, 0);
        if flags & port::DISK_HAS_48_SUPPORT != 0 {
            let mut w = [0u16; 104];
            for i in 0..104 {
                w[i] = word(i);
            }
            w64(base, D_USER_MAX, port::user_max_48(&w));
        }
        if r64(base, D_USER_MAX) == 0 {
            let w60 = word(60) as u64;
            let w61 = word(61) as u64;
            w64(base, D_USER_MAX, (w61 << 16) | w60);
        }
        w64(base, D_DCO, sg_device_configuration_identify_impl(fd));
        if flags & port::DISK_HAS_HPA_SUPPORT != 0 {
            if flags & port::DISK_HAS_48_SUPPORT != 0 {
                w64(base, D_NATIVE_MAX, sg_read_native_max_ext_impl(fd));
            } else {
                w64(base, D_NATIVE_MAX, read_native_max_impl(fd));
            }
        }
        let sector = r64(base, D_SECTOR_SIZE);
        if sector != 0 {
            log_info(
                8,
                c"%s: size       %llu sectors\n".as_ptr(),
                device,
                r64(base, D_DISK_REAL) / sector,
            );
        }
        if r64(base, D_USER_MAX) != 0 {
            log_info(8, c"%s: user_max   %llu sectors\n".as_ptr(), device, r64(base, D_USER_MAX));
        }
        if r64(base, D_NATIVE_MAX) != 0 {
            log_info(
                8,
                c"%s: native_max %llu sectors\n".as_ptr(),
                device,
                r64(base, D_NATIVE_MAX).wrapping_add(1),
            );
        }
        if r64(base, D_DCO) != 0 {
            log_info(
                8,
                c"%s: dco        %llu sectors\n".as_ptr(),
                device,
                r64(base, D_DCO).wrapping_add(1),
            );
        }
    }
}

// Getter para el harness shadow.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_disk_get_hpa_dco() -> unsafe extern "C" fn(c_int, *mut Disk) {
    disk_get_hpa_dco_impl
}
