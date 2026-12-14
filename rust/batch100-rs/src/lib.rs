//! C ABI del bloque hpa_dco/sessionp/json_log, escrita a
//! mano (mismo patron que `batch99-rs`). Todo el `unsafe`
//! vive en este fichero; `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_ulong, c_void};
use std::sync::Mutex;

pub type Disk = c_void;
pub type Partition = c_void;
pub type AllocData = c_void;

const DISK_DEVICE: usize = 288;
const DISK_SECTOR_SIZE: usize = 472;
const DISK_REAL_SIZE: usize = 392;
const DISK_SIZE: usize = 280;
const DISK_USER_MAX: usize = 400;
const DISK_NATIVE_MAX: usize = 408;
const DISK_DCO: usize = 416;
const DISK_ACCESS_MODE: usize = 464;
const PARAM_DISK: usize = 16;
const PARAM_PARTITION: usize = 24;
const PARAM_BLOCKSIZE: usize = 36;
const PARAM_CARVE_FREE: usize = 32;
const PARAM_STATUS: usize = 44;
const PARAM_OFFSET: usize = 80;
const PARAM_FILE_NBR: usize = 68;
const PARAM_FILE_STATS: usize = 72;
const PARAM_REAL_START: usize = 48;
const OPTS_PARANOID: usize = 0;
const OPTS_KEEP: usize = 4;
const OPTS_MODE_EXT2: usize = 8;
const OPTS_EXPERT: usize = 12;
const OPTS_LOWMEM: usize = 16;
const OPTS_VERBOSE: usize = 20;
const OPTS_LIST_FORMAT: usize = 24;
const HINT_EXTENSION: usize = 0;
const HINT_ENABLE_BY_DEFAULT: usize = 28;
const ENABLE_HINT: usize = 0;
const ENABLE_FLAG: usize = 8;
const ALLOC_START: usize = 16;
const ALLOC_END: usize = 24;
const ALLOC_LIST: usize = 0;
const ALLOC_FILE_STAT: usize = 32;
const ALLOC_DATA: usize = 40;
const PART_ORDER: usize = 484;
const PART_OFFSET: usize = 384;
const PART_SIZE: usize = 392;
const ARCH_PART_NAME: usize = 0;
const ARCH_PART_NAME_OPTION: usize = 8;

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_info(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_error(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_warning(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_critical(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_trace(level: c_uint, fmt: *const c_char, ...);
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    #[link_name = "ioctl"]
    fn libc_ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
    #[link_name = "fopen"]
    fn libc_fopen(path: *const c_char, mode: *const c_char) -> *mut c_void;
    #[link_name = "fclose"]
    fn libc_fclose(stream: *mut c_void) -> c_int;
    #[link_name = "fwrite"]
    fn libc_fwrite(ptr: *const c_void, size: usize, nmemb: usize, stream: *mut c_void) -> usize;
    #[link_name = "fread"]
    fn libc_fread(ptr: *mut c_void, size: usize, nmemb: usize, stream: *mut c_void) -> usize;
    #[link_name = "fprintf"]
    fn libc_fprintf(stream: *mut c_void, fmt: *const c_char, ...) -> c_int;
    #[link_name = "fputs"]
    fn libc_fputs(s: *const c_char, stream: *mut c_void) -> c_int;
    #[link_name = "fputc"]
    fn libc_fputc(c: c_int, stream: *mut c_void) -> c_int;
    #[link_name = "fflush"]
    fn libc_fflush(stream: *mut c_void) -> c_int;
    #[link_name = "time"]
    fn libc_time(timer: *mut i64) -> i64;
    #[link_name = "localtime"]
    fn libc_localtime(timer: *const i64) -> *mut c_void;
    #[link_name = "strftime"]
    fn libc_strftime(
        s: *mut c_char,
        max: usize,
        fmt: *const c_char,
        tm: *const c_void,
    ) -> usize;
    #[link_name = "vsnprintf"]
    fn libc_vsnprintf(s: *mut c_char, n: usize, fmt: *const c_char, ap: *const c_void) -> c_int;
    #[link_name = "strerror"]
    fn libc_strerror(errnum: c_int) -> *const c_char;
    #[link_name = "__errno_location"]
    fn libc_errno() -> *mut c_int;
    #[link_name = "fstat"]
    fn libc_fstat(fd: c_int, buf: *mut c_void) -> c_int;
    #[link_name = "fileno"]
    fn libc_fileno(stream: *mut c_void) -> c_int;
    #[link_name = "strdup"]
    fn libc_strdup(s: *const c_char) -> *mut c_char;
}

unsafe fn errstr() -> *const c_char {
    // SAFETY: contrato C.
    unsafe { libc_strerror(*libc_errno()) }
}
unsafe fn w64(p: *mut u8, off: usize, v: u64) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut u64, v) }
}
unsafe fn r64(p: *const u8, off: usize) -> u64 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const u64).read_unaligned() }
}
unsafe fn device_str(disk: *const u8) -> *const c_char {
    // SAFETY: disk->device es puntero @288.
    unsafe { (disk.add(DISK_DEVICE) as *const *const c_char).read_unaligned() }
}

// ---------------------------------------------------------------------------
// hpa_dco.c (ioctl HDIO_DRIVE_CMD=0x031e, SG_IO sobre /dev/sg)
// ---------------------------------------------------------------------------
/// SG_IO request code en Linux (0x2285). HDIO_DRIVE_CMD=0x031e.
/// # Safety (C ABI): fd de disco valido (o -1 -> todo falla como en C).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn disk_get_hpa_dco_impl(fd: c_int, disk: *mut Disk) {
    // SAFETY: contrato C (disk_get_hpa_dco con HDIO_DRIVE_CMD).
    unsafe {
        let base = disk as *mut u8;
        let mut id_args = [0u8; 4 + 512];
        id_args[0] = 0xEC; // WIN_IDENTIFY
        id_args[3] = 1;
        if libc_ioctl(fd, 0x031e, id_args.as_mut_ptr()) != 0 {
            id_args[0] = 0xA1; // WIN_PIDENTIFY
            if libc_ioctl(fd, 0x031e, id_args.as_mut_ptr()) != 0 {
                return;
            }
        }
        let id_val = |i: usize| -> u16 {
            u16::from_le_bytes([id_args[4 + i * 2], id_args[4 + i * 2 + 1]])
        };
        let device = device_str(base);
        if id_val(0) & 0x8000 != 0 {
            log_warning(64, c"%s is not an ATA disk\n".as_ptr(), device);
            return;
        }
        if id_val(49) & 0x0200 == 0 {
            log_error(128, c"%s: LBA mode not supported.\n".as_ptr(), device);
            return;
        }
        log_info(8, c"%s: LBA".as_ptr(), device);
        let mut flags: u32 = 0;
        if id_val(82) & 0x0004 != 0 {
            flags |= 0x04;
            log_info(8, c", Removable".as_ptr());
        }
        if id_val(82) & 0x0400 != 0 {
            flags |= 0x02;
            log_info(8, c", HPA".as_ptr());
        }
        if id_val(83) & 0xc000 == 0x4000 {
            if id_val(83) & 0x0400 != 0 && id_val(86) & 0x0400 != 0 {
                flags |= 0x01;
                log_info(8, c", LBA48".as_ptr());
            }
            if id_val(83) & 0x0800 != 0 {
                log_info(8, c", DCO".as_ptr());
            }
        }
        log_info(8, c" support\n".as_ptr());
        w64(base, DISK_USER_MAX, 0);
        if flags & 0x01 != 0 {
            let um = (u64::from(id_val(103)) << 48)
                | (u64::from(id_val(102)) << 32)
                | (u64::from(id_val(101)) << 16)
                | u64::from(id_val(100));
            w64(base, DISK_USER_MAX, um);
        }
        if r64(base, DISK_USER_MAX) == 0 {
            w64(
                base,
                DISK_USER_MAX,
                (u64::from(id_val(61)) << 16) | u64::from(id_val(60)),
            );
        }
        // sg_device_configuration_identify / native max vía SG_IO (falla -> 0)
        w64(base, DISK_DCO, sg_dco_identify(fd));
        if flags & 0x02 != 0 {
            let nm = if flags & 0x01 != 0 {
                sg_native_max_ext(fd)
            } else {
                read_native_max(fd)
            };
            w64(base, DISK_NATIVE_MAX, nm);
        }
        let sector = r64(base, DISK_SECTOR_SIZE);
        if sector != 0 {
            log_info(
                8,
                c"%s: size       %llu sectors\n".as_ptr(),
                device,
                r64(base, DISK_REAL_SIZE) / sector,
            );
        }
        let um = r64(base, DISK_USER_MAX);
        if um != 0 {
            log_info(8, c"%s: user_max   %llu sectors\n".as_ptr(), device, um);
        }
        let nm = r64(base, DISK_NATIVE_MAX);
        if nm != 0 {
            log_info(8, c"%s: native_max %llu sectors\n".as_ptr(), device, nm + 1);
        }
        let dco = r64(base, DISK_DCO);
        if dco != 0 {
            log_info(8, c"%s: dco        %llu sectors\n".as_ptr(), device, dco + 1);
        }
    }
}

unsafe fn read_native_max(fd: c_int) -> u64 {
    // SAFETY: contrato C (HDIO_DRIVE_TASK constante 0x031f).
    unsafe {
        let mut t = [0u8; 7];
        t[0] = 0xF8;
        t[5] = 0x40;
        if libc_ioctl(fd, 0x031f, t.as_mut_ptr()) != 0 {
            return 0;
        }
        port::native_max_from_task(&t)
    }
}
unsafe fn sg_native_max_ext(fd: c_int) -> u64 {
    // SAFETY: contrato C (SG_IO 0x2285, sg_io_hdr_t de <scsi/sg.h>).
    unsafe {
        #[repr(C)]
        struct SgIoHdr {
            interface_id: c_int,
            dxfer_direction: c_int,
            cmd_len: u8,
            mx_sb_len: u8,
            iovec_count: u16,
            dxfer_len: u32,
            dxferp: *const c_void,
            cmdp: *const u8,
            sbp: *mut u8,
            timeout: u32,
            flags: u32,
            pack_id: u32,
            usr_ptr: *const c_void,
            status: u8,
            masked_status: u8,
            msg_status: u8,
            sb_len_wr: u8,
            host_status: u16,
            driver_status: u16,
            resid: i32,
            duration: u32,
            info: u32,
        }
        let mut cdb = [0u8; 16];
        let mut sb = [0u8; 32];
        cdb[0] = 0x85;
        cdb[1] = 3 << 1; // SG_ATA_PROTO_NON_DATA
        cdb[2] = 1 << 5; // SG_CDB2_CHECK_COND
        cdb[13] = 0x40;
        cdb[14] = 0x27; // WIN_READ_NATIVE_MAX_EXT
        cdb[1] |= 1; // SG_ATA_LBA48
        let mut hdr = SgIoHdr {
            interface_id: b'S' as c_int,
            dxfer_direction: 0,
            cmd_len: 16,
            mx_sb_len: 32,
            iovec_count: 0,
            dxfer_len: 0,
            dxferp: std::ptr::null(),
            cmdp: cdb.as_ptr(),
            sbp: sb.as_mut_ptr(),
            timeout: 1000,
            flags: 0,
            pack_id: 0,
            usr_ptr: std::ptr::null(),
            status: 0,
            masked_status: 0,
            msg_status: 0,
            sb_len_wr: 0,
            host_status: 0,
            driver_status: 0,
            resid: 0,
            duration: 0,
            info: 0,
        };
        if libc_ioctl(fd, 0x2285, &mut hdr as *mut _ as *mut c_void) == -1 {
            return 0;
        }
        if hdr.host_status != 0
            || hdr.driver_status != 0x08
            || (hdr.status != 0 && hdr.status != 0x02)
        {
            return 0;
        }
        if sb[0] != 0x72 || sb[7] < 14 || sb[8] != 9 || sb[9] < 12 {
            return 0;
        }
        port::native_max_ext_from_sense(&sb)
    }
}
unsafe fn sg_dco_identify(fd: c_int) -> u64 {
    // SAFETY: contrato C (SG_IO, comando 0xB1). Devuelve 0 ante cualquier error/ausencia.
    unsafe {
        #[repr(C)]
        struct SgIoHdr {
            interface_id: c_int,
            dxfer_direction: c_int,
            cmd_len: u8,
            mx_sb_len: u8,
            iovec_count: u16,
            dxfer_len: u32,
            dxferp: *const c_void,
            cmdp: *const u8,
            sbp: *mut u8,
            timeout: u32,
            flags: u32,
            pack_id: u32,
            usr_ptr: *const c_void,
            status: u8,
            masked_status: u8,
            msg_status: u8,
            sb_len_wr: u8,
            host_status: u16,
            driver_status: u16,
            resid: i32,
            duration: u32,
            info: u32,
        }
        let mut data = [0u8; 512];
        let mut sb = [0u8; 32];
        let mut cdb = [0u8; 16];
        cdb[0] = 0x85;
        cdb[1] = 4 << 1; // SG_ATA_PROTO_PIO_IN
        cdb[2] = (1 << 5) | (2 << 0) | (1 << 2) | (1 << 3);
        cdb[4] = 0xC2;
        cdb[13] = 0x40;
        cdb[14] = 0xB1;
        let mut hdr = SgIoHdr {
            interface_id: b'S' as c_int,
            dxfer_direction: 1,
            cmd_len: 16,
            mx_sb_len: 32,
            iovec_count: 0,
            dxfer_len: 512,
            dxferp: data.as_ptr() as *const c_void,
            cmdp: cdb.as_ptr(),
            sbp: sb.as_mut_ptr(),
            timeout: 1000,
            flags: 0,
            pack_id: 0,
            usr_ptr: std::ptr::null(),
            status: 0,
            masked_status: 0,
            msg_status: 0,
            sb_len_wr: 0,
            host_status: 0,
            driver_status: 0,
            resid: 0,
            duration: 0,
            info: 0,
        };
        if libc_ioctl(fd, 0x2285, &mut hdr as *mut _ as *mut c_void) == -1 {
            return 0;
        }
        if hdr.host_status != 0
            || hdr.driver_status != 0x08
            || (hdr.status != 0 && hdr.status != 0x02)
        {
            return 0;
        }
        if sb[0] != 0x72 || sb[7] < 14 {
            return 0;
        }
        if sb[8 + 3] & 1 != 0 {
            return 0;
        }
        port::dco_from_identify(&data).unwrap_or(0)
    }
}

// ---------------------------------------------------------------------------
// sessionp.c
// ---------------------------------------------------------------------------
const SESSION_MAXSIZE: usize = 40960;
unsafe fn session_save_empty() -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let f = libc_fopen(c"photorec.ses".as_ptr(), c"wb".as_ptr());
        if f.is_null() {
            log_critical(512, c"Can't create photorec.ses file: %s\n".as_ptr(), errstr());
            return -1;
        }
        let buffer = malloc(SESSION_MAXSIZE);
        if buffer.is_null() {
            libc_fclose(f);
            return -1;
        }
        std::ptr::write_bytes(buffer as *mut u8, 0, SESSION_MAXSIZE);
        let res = libc_fwrite(buffer, 1, SESSION_MAXSIZE, f);
        libc_free(buffer);
        libc_fclose(f);
        if res < SESSION_MAXSIZE {
            return -1;
        }
    }
    0
}
/// `session_load` (`src/sessionp.c`).
/// # Safety (C ABI): cmd_device/current_cmd/list validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn session_load_impl(
    cmd_device: *mut *mut c_char,
    current_cmd: *mut *mut c_char,
    list_free_space: *mut AllocData,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        *cmd_device = std::ptr::null_mut();
        *current_cmd = std::ptr::null_mut();
        let f = libc_fopen(c"photorec.ses".as_ptr(), c"rb".as_ptr());
        if f.is_null() {
            log_info(8, c"Can't open photorec.ses file: %s\n".as_ptr(), errstr());
            session_save_empty();
            return -1;
        }
        // fstat para el tamano (stat buf: st_size en offset 48 en x86_64)
        let mut stat_buf = [0u8; 144];
        let mut buffer_size = SESSION_MAXSIZE;
        if libc_fstat(libc_fileno(f), stat_buf.as_mut_ptr() as *mut c_void) >= 0 {
            let sz = i64::from_le_bytes([
                stat_buf[48], stat_buf[49], stat_buf[50], stat_buf[51], stat_buf[52],
                stat_buf[53], stat_buf[54], stat_buf[55],
            ]);
            if sz >= 0 {
                buffer_size = sz as usize;
            }
        }
        let buffer = malloc(buffer_size + 1) as *mut u8;
        if buffer.is_null() {
            libc_fclose(f);
            return -1;
        }
        let taille = libc_fread(buffer.cast::<c_void>(), 1, buffer_size, f);
        *buffer.add(taille) = 0;
        libc_fclose(f);
        if *buffer != b'#' {
            libc_free(buffer.cast::<c_void>());
            return -1;
        }
        // strtol(pos,&pos,10)
        let mut pos = 1usize;
        while pos < taille && (*buffer.add(pos) == b' ' || *buffer.add(pos) == b'\t') {
            pos += 1;
        }
        let digits_start = pos;
        while pos < taille && (*buffer.add(pos)).is_ascii_digit() {
            pos += 1;
        }
        if digits_start == pos && pos < taille {
            // strtol sin digitos: endptr = original; el C sigue (solo NULL si pos==NULL, nunca)
        }
        // strstr(pos,"\n")
        let find_nl = |mut p: usize| -> Option<usize> {
            while p < taille {
                if *buffer.add(p) == b'\n' {
                    return Some(p);
                }
                p += 1;
            }
            None
        };
        let Some(nl) = find_nl(pos) else {
            libc_free(buffer.cast::<c_void>());
            return 0;
        };
        pos = nl + 1;
        // info=pos; pos=strrchr(info,' ')
        let line_start = pos;
        let mut last_space: Option<usize> = None;
        let mut p = line_start;
        while p < taille && *buffer.add(p) != b'\n' {
            if *buffer.add(p) == b' ' {
                last_space = Some(p);
            }
            p += 1;
        }
        let Some(sp) = last_space else {
            libc_free(buffer.cast::<c_void>());
            return 0;
        };
        *buffer.add(sp) = 0;
        *cmd_device = libc_strdup(buffer.add(line_start) as *const c_char);
        pos = sp + 1;
        let cmd_start = pos;
        let Some(nl2) = find_nl(pos) else {
            libc_free(buffer.cast::<c_void>());
            return 0;
        };
        *buffer.add(nl2) = 0;
        *current_cmd = libc_strdup(buffer.add(cmd_start) as *const c_char);
        pos = nl2 + 1;
        loop {
            let mut start: u64 = 0;
            let mut end: u64 = 0;
            let s0 = pos;
            while pos < taille && (*buffer.add(pos)).is_ascii_digit() {
                start = start * 10 + u64::from(*buffer.add(pos) - b'0');
                pos += 1;
            }
            if pos >= taille || *buffer.add(pos) != b'-' {
                let _ = s0;
                libc_free(buffer.cast::<c_void>());
                return 0;
            }
            pos += 1;
            while pos < taille && (*buffer.add(pos)).is_ascii_digit() {
                end = end * 10 + u64::from(*buffer.add(pos) - b'0');
                pos += 1;
            }
            if start <= end {
                let node = malloc(48) as *mut u8;
                if node.is_null() {
                    libc_free(buffer.cast::<c_void>());
                    return 0;
                }
                std::ptr::write_bytes(node, 0, 48);
                (node.add(ALLOC_START) as *mut u64).write_unaligned(start);
                (node.add(ALLOC_END) as *mut u64).write_unaligned(end);
                (node.add(ALLOC_FILE_STAT) as *mut usize).write_unaligned(0);
                (node.add(ALLOC_DATA) as *mut usize).write_unaligned(1);
                // td_list_add_tail(&node->list, &head->list)
                let head_list = (list_free_space as *const u8).add(ALLOC_LIST);
                let prev = (head_list.add(8) as *const usize).read_unaligned();
                (node.add(0) as *mut usize).write_unaligned(head_list as usize);
                (node.add(8) as *mut usize).write_unaligned(prev);
                (head_list.add(8) as *mut usize).write_unaligned(node as usize);
                ((prev) as *mut usize).write_unaligned(node as usize);
            }
            while pos < taille && (*buffer.add(pos) == b'\n' || *buffer.add(pos) == b'\r') {
                pos += 1;
            }
            if pos >= taille {
                break;
            }
        }
        libc_free(buffer.cast::<c_void>());
    }
    0
}
/// `session_save` (`src/sessionp.c`).
/// # Safety (C ABI): lista/params/options validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn session_save_impl(
    list_free_space: *const AllocData,
    params: *const c_void,
    options: *const c_void,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let pbase = params as *const u8;
        let status = (pbase.add(PARAM_STATUS) as *const i32).read_unaligned();
        if status == 8 {
            // STATUS_QUIT
            return 0;
        }
        let f = libc_fopen(c"photorec.ses".as_ptr(), c"wb".as_ptr());
        if f.is_null() {
            log_critical(512, c"Can't create photorec.ses file: %s\n".as_ptr(), errstr());
            return -1;
        }
        let obase = options as *const u8;
        let verbose = (obase.add(OPTS_VERBOSE) as *const i32).read_unaligned();
        if verbose > 1 {
            log_trace(2, c"session_save\n".as_ptr());
        }
        let disk = (pbase.add(PARAM_DISK) as *const *const u8).read_unaligned();
        let partition = (pbase.add(PARAM_PARTITION) as *const *const u8).read_unaligned();
        let device = device_str(disk);
        let arch = (disk.add(368) as *const *const u8).read_unaligned();
        let part_name_option = (arch.add(ARCH_PART_NAME_OPTION) as *const *const c_char).read_unaligned();
        let order = (partition.add(PART_ORDER) as *const u32).read_unaligned();
        let now = libc_time(std::ptr::null_mut());
        libc_fprintf(f, c"#%lu\n%s %s,%u,".as_ptr(), now as u64, device, part_name_option, order);
        let blocksize = (pbase.add(PARAM_BLOCKSIZE) as *const u32).read_unaligned();
        if blocksize > 0 {
            libc_fprintf(f, c"blocksize,%u,".as_ptr(), blocksize);
        }
        libc_fprintf(f, c"fileopt,".as_ptr());
        let files = (obase.add(OPTS_LIST_FORMAT) as *const *const u8).read_unaligned();
        let (mut disable, mut enable, mut enable_by_default) = (0u32, 0u32, 0u32);
        let mut i = 0usize;
        loop {
            let cur = files.add(i * 16);
            let hint = (cur.add(ENABLE_HINT) as *const *const u8).read_unaligned();
            if hint.is_null() {
                break;
            }
            let en = (cur.add(ENABLE_FLAG) as *const u32).read_unaligned();
            let def = (hint.add(HINT_ENABLE_BY_DEFAULT) as *const u32).read_unaligned();
            if en == 0 {
                disable += 1;
            } else {
                enable += 1;
            }
            if en == def {
                enable_by_default += 1;
            }
            i += 1;
        }
        let ext_of = |cur: *const u8| -> *const c_char {
            let hint = (cur.add(ENABLE_HINT) as *const *const u8).read_unaligned();
            if hint.is_null() {
                return std::ptr::null();
            }
            (hint.add(HINT_EXTENSION) as *const *const c_char).read_unaligned()
        };
        let non_empty = |e: *const c_char| !e.is_null() && *e != 0;
        if enable_by_default >= disable && enable_by_default >= enable {
            let mut j = 0usize;
            loop {
                let cur = files.add(j * 16);
                let hint = (cur.add(ENABLE_HINT) as *const *const u8).read_unaligned();
                if hint.is_null() {
                    break;
                }
                let en = (cur.add(ENABLE_FLAG) as *const u32).read_unaligned();
                let def = (hint.add(HINT_ENABLE_BY_DEFAULT) as *const u32).read_unaligned();
                let ext = ext_of(cur);
                if en != def && non_empty(ext) {
                    libc_fprintf(
                        f,
                        c"%s,%s,".as_ptr(),
                        ext,
                        if en != 0 { c"enable".as_ptr() } else { c"disable".as_ptr() },
                    );
                }
                j += 1;
            }
        } else if enable > disable {
            libc_fprintf(f, c"everything,enable,".as_ptr());
            let mut j = 0usize;
            loop {
                let cur = files.add(j * 16);
                let hint = (cur.add(ENABLE_HINT) as *const *const u8).read_unaligned();
                if hint.is_null() {
                    break;
                }
                let en = (cur.add(ENABLE_FLAG) as *const u32).read_unaligned();
                let ext = ext_of(cur);
                if en == 0 && non_empty(ext) {
                    libc_fprintf(f, c"%s,disable,".as_ptr(), ext);
                }
                j += 1;
            }
        } else {
            libc_fprintf(f, c"everything,disable,".as_ptr());
            let mut j = 0usize;
            loop {
                let cur = files.add(j * 16);
                let hint = (cur.add(ENABLE_HINT) as *const *const u8).read_unaligned();
                if hint.is_null() {
                    break;
                }
                let en = (cur.add(ENABLE_FLAG) as *const u32).read_unaligned();
                let ext = ext_of(cur);
                if en != 0 && non_empty(ext) {
                    libc_fprintf(f, c"%s,enable,".as_ptr(), ext);
                }
                j += 1;
            }
        }
        libc_fprintf(f, c"options,".as_ptr());
        let paranoid = (obase.add(OPTS_PARANOID) as *const i32).read_unaligned();
        if paranoid == 0 {
            libc_fprintf(f, c"paranoid_no,".as_ptr());
        } else if paranoid == 1 {
            libc_fprintf(f, c"paranoid,".as_ptr());
        } else {
            libc_fprintf(f, c"paranoid_bf,".as_ptr());
        }
        if (obase.add(OPTS_KEEP) as *const i32).read_unaligned() > 0 {
            libc_fprintf(f, c"keep_corrupted_file,".as_ptr());
        } else {
            libc_fprintf(f, c"keep_corrupted_file_no,".as_ptr());
        }
        if (obase.add(OPTS_MODE_EXT2) as *const i32).read_unaligned() > 0 {
            libc_fprintf(f, c"mode_ext2,".as_ptr());
        }
        if (obase.add(OPTS_EXPERT) as *const i32).read_unaligned() > 0 {
            libc_fprintf(f, c"expert,".as_ptr());
        }
        if (obase.add(OPTS_LOWMEM) as *const i32).read_unaligned() > 0 {
            libc_fprintf(f, c"lowmem,".as_ptr());
        }
        if (pbase.add(PARAM_CARVE_FREE) as *const i32).read_unaligned() > 0 {
            libc_fprintf(f, c"freespace,".as_ptr());
        } else {
            libc_fprintf(f, c"wholespace,".as_ptr());
        }
        libc_fprintf(f, c"search,".as_ptr());
        match status {
            1 => { libc_fprintf(f, c"status=unformat,".as_ptr()); }
            0 => { libc_fprintf(f, c"status=find_offset,".as_ptr()); }
            3 => { libc_fprintf(f, c"status=ext2_on_bf,".as_ptr()); }
            4 => { libc_fprintf(f, c"status=ext2_on_save_everything,".as_ptr()); }
            5 => { libc_fprintf(f, c"status=ext2_on,".as_ptr()); }
            6 => { libc_fprintf(f, c"status=ext2_off_save_everything,".as_ptr()); }
            7 => { libc_fprintf(f, c"status=ext2_off_bf,".as_ptr()); }
            2 => { libc_fprintf(f, c"status=ext2_off,".as_ptr()); }
            _ => {}
        };
        let offset = r64(pbase, PARAM_OFFSET);
        let sector = r64(disk, DISK_SECTOR_SIZE);
        if status != 0 && offset != u64::MAX {
            libc_fprintf(f, c"%llu,".as_ptr(), offset / sector);
        }
        libc_fprintf(f, c"inter\n".as_ptr());
        // td_list_for_each sobre list_free_space->list
        let head = (list_free_space as *const u8).add(ALLOC_LIST);
        let mut cur = (head as *const usize).read_unaligned() as *const u8;
        while cur != head {
            let start = r64(cur, ALLOC_START);
            let end = r64(cur, ALLOC_END);
            libc_fprintf(f, c"%llu-%llu\n".as_ptr(), start / sector, end / sector);
            cur = (cur as *const usize).read_unaligned() as *const u8;
        }
        // Reserve some space
        let buffer = malloc(SESSION_MAXSIZE);
        if buffer.is_null() {
            libc_fclose(f);
            return -1;
        }
        std::ptr::write_bytes(buffer as *mut u8, 0, SESSION_MAXSIZE);
        let res = libc_fwrite(buffer, 1, SESSION_MAXSIZE, f);
        libc_free(buffer);
        libc_fclose(f);
        if res < SESSION_MAXSIZE {
            return -1;
        }
    }
    0
}
/// `regular_session_save` (`src/sessionp.c`).
/// # Safety (C ABI): lista/params/options validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn regular_session_save_impl(
    list: *const AllocData,
    params: *mut c_void,
    options: *const c_void,
    current_time: i64,
) -> i64 {
    // SAFETY: contrato C.
    unsafe {
        session_save_impl(list, params, options);
        let new_time = libc_time(std::ptr::null_mut());
        new_time + if current_time + 30 < new_time { 15 } else { 5 } * 60
    }
}

// ---------------------------------------------------------------------------
// json_log.c
// ---------------------------------------------------------------------------
static JSON_HANDLE: Mutex<usize> = Mutex::new(0);

unsafe fn json_handle() -> *mut c_void {
    *JSON_HANDLE.lock().unwrap_or_else(|e| e.into_inner()) as *mut c_void
}
unsafe fn json_write_timestamp(file: *mut c_void) {
    // SAFETY: contrato C (json_write_timestamp).
    unsafe {
        if file.is_null() {
            return;
        }
        let now = libc_time(std::ptr::null_mut());
        let tm = libc_localtime(&now);
        if tm.is_null() {
            libc_fputs(c"\"timestamp\":\"1970-01-01T00:00:00+0000\"".as_ptr(), file);
            return;
        }
        let mut buffer = [0u8; 64];
        if libc_strftime(
            buffer.as_mut_ptr() as *mut c_char,
            64,
            c"%Y-%m-%dT%H:%M:%S%z".as_ptr(),
            tm,
        ) == 0
        {
            libc_fputs(c"\"timestamp\":\"1970-01-01T00:00:00+0000\"".as_ptr(), file);
            return;
        }
        libc_fprintf(file, c"\"timestamp\":\"%s\"".as_ptr(), buffer.as_ptr() as *const c_char);
    }
}
unsafe fn json_escape_to(file: *mut c_void, s: *const c_char) {
    // SAFETY: contrato C (json_escape_string).
    unsafe {
        if s.is_null() {
            libc_fputs(c"null".as_ptr(), file);
            return;
        }
        let mut p = s;
        libc_fputc(b'"' as c_int, file);
        while *p != 0 {
            let b = *p as u8;
            match b {
                b'"' => { libc_fputs(c"\\\"".as_ptr(), file); }
                b'\\' => { libc_fputs(c"\\\\".as_ptr(), file); }
                0x08 => { libc_fputs(c"\\b".as_ptr(), file); }
                0x0c => { libc_fputs(c"\\f".as_ptr(), file); }
                b'\n' => { libc_fputs(c"\\n".as_ptr(), file); }
                b'\r' => { libc_fputs(c"\\r".as_ptr(), file); }
                b'\t' => { libc_fputs(c"\\t".as_ptr(), file); }
                0x00..=0x1f => {
                    let tmp = format!("\\u{b:04x}");
                    libc_fputs(std::ffi::CString::new(tmp).unwrap().as_ptr(), file);
                }
                _ => { libc_fputc(b as c_int, file); }
            }
            p = p.add(1);
        }
        libc_fputc(b'"' as c_int, file);
    }
}
/// `json_log_open` (`src/json_log.c`).
/// # Safety (C ABI): filename valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn json_log_open_impl(filename: *const c_char) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        if filename.is_null() {
            return -1;
        }
        let mut guard = JSON_HANDLE.lock().unwrap_or_else(|e| e.into_inner());
        if *guard != 0 {
            return -1;
        }
        let h = libc_fopen(filename, c"w".as_ptr());
        if h.is_null() {
            return -1;
        }
        *guard = h as usize;
    }
    0
}
/// `json_log_session_start` (`src/json_log.c`).
/// # Safety (C ABI): params/argv validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn json_log_session_start_impl(
    _params: *const c_void,
    _argv: *const *const c_char,
    _argc: c_int,
) {
    // SAFETY: contrato C.
    unsafe {
        let f = json_handle();
        if f.is_null() {
            return;
        }
        libc_fputs(c"{".as_ptr(), f);
        json_write_timestamp(f);
        libc_fputs(c",\"type\":\"session_start\"".as_ptr(), f);
        libc_fputs(c"}\n".as_ptr(), f);
        libc_fflush(f);
    }
}
/// `json_log_disk_info` (`src/json_log.c`).
/// # Safety (C ABI): params valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn json_log_disk_info_impl(params: *const c_void) {
    // SAFETY: contrato C.
    unsafe {
        let f = json_handle();
        if f.is_null() {
            return;
        }
        libc_fputs(c"{".as_ptr(), f);
        json_write_timestamp(f);
        libc_fputs(c",\"type\":\"disk_info\"".as_ptr(), f);
        let disk = (params as *const u8).add(PARAM_DISK).cast::<*const u8>().read_unaligned();
        if !disk.is_null() {
            let device = device_str(disk);
            if !device.is_null() {
                libc_fputs(c",\"path\":".as_ptr(), f);
                json_escape_to(f, device);
                libc_fprintf(f, c",\"size_bytes\":%llu".as_ptr(), r64(disk, DISK_SIZE));
                libc_fprintf(
                    f,
                    c",\"sector_size\":%u".as_ptr(),
                    r64(disk, DISK_SECTOR_SIZE) as u32,
                );
                let access = (disk.add(DISK_ACCESS_MODE) as *const i32).read_unaligned();
                libc_fputs(
                    if access & 2 != 0 { c",\"readonly\":false".as_ptr() } else { c",\"readonly\":true".as_ptr() },
                    f,
                );
            }
        }
        libc_fputs(c"}\n".as_ptr(), f);
        libc_fflush(f);
    }
}
/// `json_log_partition_info` (`src/json_log.c`).
/// # Safety (C ABI): params valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn json_log_partition_info_impl(params: *const c_void) {
    // SAFETY: contrato C.
    unsafe {
        let f = json_handle();
        if f.is_null() || params.is_null() {
            return;
        }
        let part = (params as *const u8).add(PARAM_PARTITION).cast::<*const u8>().read_unaligned();
        if part.is_null() {
            return;
        }
        libc_fputs(c"{".as_ptr(), f);
        json_write_timestamp(f);
        libc_fputs(c",\"type\":\"partition_info\"".as_ptr(), f);
        libc_fprintf(f, c",\"part_offset\":%llu".as_ptr(), r64(part, PART_OFFSET));
        libc_fprintf(f, c",\"part_size\":%llu".as_ptr(), r64(part, PART_SIZE));
        let disk = (params as *const u8).add(PARAM_DISK).cast::<*const u8>().read_unaligned();
        if !disk.is_null() {
            let sector = r64(disk, DISK_SECTOR_SIZE);
            if sector > 0 {
                libc_fprintf(f, c",\"sectors\":%llu".as_ptr(), r64(part, PART_SIZE) / sector);
            }
        }
        libc_fputs(c"}\n".as_ptr(), f);
        libc_fflush(f);
    }
}
/// `json_log_cli_params` (`src/json_log.c`).
/// # Safety (C ABI): params/argv validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn json_log_cli_params_impl(
    _params: *const c_void,
    argv: *const *const c_char,
    argc: c_int,
) {
    // SAFETY: contrato C.
    unsafe {
        let f = json_handle();
        if f.is_null() {
            return;
        }
        libc_fputs(c"{".as_ptr(), f);
        json_write_timestamp(f);
        libc_fputs(c",\"type\":\"cli_params\"".as_ptr(), f);
        libc_fputs(c",\"params\":[".as_ptr(), f);
        for i in 0..argc {
            if i > 0 {
                libc_fputs(c",".as_ptr(), f);
            }
            json_escape_to(f, *argv.add(i as usize));
        }
        libc_fputs(c"]".as_ptr(), f);
        libc_fputs(c"}\n".as_ptr(), f);
        libc_fflush(f);
    }
}
/// `json_log_session_resume` (`src/json_log.c`).
/// # Safety (C ABI): params/strings validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn json_log_session_resume_impl(
    params: *const c_void,
    saved_device: *const c_char,
    saved_cmd: *const c_char,
    search_space_regions: c_int,
) {
    // SAFETY: contrato C.
    unsafe {
        let f = json_handle();
        if f.is_null() {
            return;
        }
        libc_fputs(c"{".as_ptr(), f);
        json_write_timestamp(f);
        libc_fputs(c",\"type\":\"session_resume\"".as_ptr(), f);
        libc_fputs(c",\"loaded_params\":{".as_ptr(), f);
        libc_fputs(c"\"device\":".as_ptr(), f);
        json_escape_to(f, saved_device);
        libc_fputs(c",\"cmd\":".as_ptr(), f);
        json_escape_to(f, saved_cmd);
        libc_fprintf(f, c",\"search_space_regions\":%d".as_ptr(), search_space_regions);
        libc_fputs(c"}".as_ptr(), f);
        libc_fputs(c",\"resume_from\":{".as_ptr(), f);
        libc_fprintf(f, c"\"offset\":%llu".as_ptr(), r64(params as *const u8, PARAM_OFFSET));
        libc_fprintf(
            f,
            c",\"files_already_found\":%u".as_ptr(),
            (params as *const u8).add(PARAM_FILE_NBR).cast::<c_uint>().read_unaligned(),
        );
        libc_fputs(c"}".as_ptr(), f);
        libc_fputs(c"}\n".as_ptr(), f);
        libc_fflush(f);
    }
}
/// `json_log_progress` (`src/json_log.c`).
/// # Safety (C ABI): params valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn json_log_progress_impl(
    params: *const c_void,
    pass: c_uint,
    offset: u64,
) {
    // SAFETY: contrato C.
    unsafe {
        let f = json_handle();
        if f.is_null() || params.is_null() {
            return;
        }
        let pbase = params as *const u8;
        let part = (pbase.add(PARAM_PARTITION) as *const *const u8).read_unaligned();
        let disk = (pbase.add(PARAM_DISK) as *const *const u8).read_unaligned();
        if part.is_null() || disk.is_null() {
            return;
        }
        let sector = r64(disk, DISK_SECTOR_SIZE);
        if sector == 0 {
            return;
        }
        let part_off = r64(part, PART_OFFSET);
        let part_size = r64(part, PART_SIZE);
        libc_fputs(c"{".as_ptr(), f);
        json_write_timestamp(f);
        libc_fputs(c",\"type\":\"progress\"".as_ptr(), f);
        libc_fprintf(f, c",\"pass\":%u".as_ptr(), pass);
        if offset != u64::MAX && offset >= part_off {
            libc_fprintf(f, c",\"current_sector\":%llu".as_ptr(), (offset - part_off) / sector);
        }
        libc_fprintf(f, c",\"total_sectors\":%llu".as_ptr(), part_size / sector);
        libc_fprintf(
            f,
            c",\"files_found\":%u".as_ptr(),
            (pbase.add(PARAM_FILE_NBR) as *const u32).read_unaligned(),
        );
        let now = libc_time(std::ptr::null_mut());
        let start = (pbase.add(PARAM_REAL_START) as *const i64).read_unaligned();
        if now > start {
            let elapsed = now - start;
            libc_fprintf(
                f,
                c",\"elapsed_time\":\"%uh%02um%02us\"".as_ptr(),
                (elapsed / 3600) as u32,
                ((elapsed / 60) % 60) as u32,
                (elapsed % 60) as u32,
            );
            let status = (pbase.add(PARAM_STATUS) as *const i32).read_unaligned();
            if offset != u64::MAX
                && offset > part_off
                && part_off + part_size - 1 >= offset
                && status != 3
                && status != 7
            {
                let eta = (part_off + part_size - 1 - offset) as i64 * elapsed
                    / (offset - part_off) as i64;
                libc_fprintf(
                    f,
                    c",\"estimated_time\":\"%uh%02um%02us\"".as_ptr(),
                    (eta / 3600) as u32,
                    ((eta / 60) % 60) as u32,
                    (eta % 60) as u32,
                );
            }
        }
        let stats = (pbase.add(PARAM_FILE_STATS) as *const *const u8).read_unaligned();
        if !stats.is_null() {
            libc_fputs(c",\"file_stats\":{".as_ptr(), f);
            let mut first = true;
            let mut i = 0usize;
            loop {
                let cur = stats.add(i * 16);
                // file_stat_t: not_recovered@0, recovered@4, file_hint@8
                let hint = (cur.add(8) as *const *const u8).read_unaligned();
                if hint.is_null() {
                    break;
                }
                let recovered = (cur.add(4) as *const u32).read_unaligned();
                if recovered > 0 {
                    if !first {
                        libc_fputs(c",".as_ptr(), f);
                    }
                    first = false;
                    let ext = (hint.add(HINT_EXTENSION) as *const *const c_char).read_unaligned();
                    libc_fprintf(
                        f,
                        c"\"%s\":%u".as_ptr(),
                        if ext.is_null() { c"unknown".as_ptr() } else { ext },
                        recovered,
                    );
                }
                i += 1;
            }
            libc_fputs(c"}".as_ptr(), f);
        }
        libc_fputs(c"}\n".as_ptr(), f);
        libc_fflush(f);
    }
}
/// `json_log_completion` (`src/json_log.c`).
/// # Safety (C ABI): params valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn json_log_completion_impl(
    params: *const c_void,
    completion_message: *const c_char,
) {
    // SAFETY: contrato C.
    unsafe {
        let f = json_handle();
        if f.is_null() {
            return;
        }
        let pbase = params as *const u8;
        libc_fputs(c"{".as_ptr(), f);
        json_write_timestamp(f);
        libc_fputs(c",\"type\":\"completion\"".as_ptr(), f);
        let now = libc_time(std::ptr::null_mut());
        let start = (pbase.add(PARAM_REAL_START) as *const i64).read_unaligned();
        if now > start {
            let elapsed = now - start;
            libc_fprintf(
                f,
                c",\"elapsed_time\":\"%uh%02um%02us\"".as_ptr(),
                (elapsed / 3600) as u32,
                ((elapsed / 60) % 60) as u32,
                (elapsed % 60) as u32,
            );
        }
        libc_fprintf(
            f,
            c",\"total_files\":%u".as_ptr(),
            (pbase.add(PARAM_FILE_NBR) as *const u32).read_unaligned(),
        );
        let stats = (pbase.add(PARAM_FILE_STATS) as *const *const u8).read_unaligned();
        if !stats.is_null() {
            libc_fputs(c",\"final_stats\":{".as_ptr(), f);
            let mut first = true;
            let mut i = 0usize;
            loop {
                let cur = stats.add(i * 16);
                // file_stat_t: not_recovered@0, recovered@4, file_hint@8
                let hint = (cur.add(8) as *const *const u8).read_unaligned();
                if hint.is_null() {
                    break;
                }
                let recovered = (cur.add(4) as *const u32).read_unaligned();
                if recovered > 0 {
                    if !first {
                        libc_fputs(c",".as_ptr(), f);
                    }
                    first = false;
                    let ext = (hint.add(HINT_EXTENSION) as *const *const c_char).read_unaligned();
                    libc_fprintf(
                        f,
                        c"\"%s\":%u".as_ptr(),
                        if ext.is_null() { c"unknown".as_ptr() } else { ext },
                        recovered,
                    );
                }
                i += 1;
            }
            libc_fputs(c"}".as_ptr(), f);
        }
        libc_fputs(c",\"status\":".as_ptr(), f);
        json_escape_to(f, completion_message);
        libc_fputs(c"}\n".as_ptr(), f);
        libc_fflush(f);
    }
}
/// `json_log_handler` (`src/json_log.c`).
/// # Safety (C ABI): format/ap validos (ap es va_list de C).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn json_log_handler_impl(
    level: c_uint,
    format: *const c_char,
    ap: *const c_void,
) {
    // SAFETY: contrato C.
    unsafe {
        let f = json_handle();
        if f.is_null() || format.is_null() {
            return;
        }
        let mut message = [0u8; 2048];
        libc_vsnprintf(
            message.as_mut_ptr() as *mut c_char,
            2048,
            format,
            ap,
        );
        // clean_log_message in-place
        let raw = std::slice::from_raw_parts(message.as_ptr(), 2048);
        let nlen = raw.iter().position(|&b| b == 0).unwrap_or(2048);
        let cleaned = port::clean_log_message(&raw[..nlen]);
        if cleaned.is_empty() {
            return;
        }
        libc_fputs(c"{".as_ptr(), f);
        json_write_timestamp(f);
        libc_fputs(c",\"type\":\"log\"".as_ptr(), f);
        libc_fprintf(f, c",\"level\":\"%s\"".as_ptr(), port::log_level_cstr(level).as_ptr());
        libc_fputs(c",\"message\":".as_ptr(), f);
        json_escape_to(f, std::ffi::CString::new(cleaned).map(|c| c.into_raw()).unwrap_or(std::ptr::null_mut()));
        libc_fputs(c"}\n".as_ptr(), f);
        libc_fflush(f);
    }
}
/// `json_log_cleanup` (`src/json_log.c`).
/// # Safety (C ABI): sin argumentos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn json_log_cleanup_impl(_params: *const c_void) {
    // SAFETY: contrato C.
    unsafe {
        let mut guard = JSON_HANDLE.lock().unwrap_or_else(|e| e.into_inner());
        if *guard != 0 {
            libc_fclose(*guard as *mut c_void);
            *guard = 0;
        }
    }
}

// Getters para el harness shadow.
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_disk_get_hpa_dco() -> unsafe extern "C" fn(c_int, *mut Disk) {
    disk_get_hpa_dco_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_session_load() -> unsafe extern "C" fn(*mut *mut c_char, *mut *mut c_char, *mut AllocData) -> c_int {
    session_load_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_session_save() -> unsafe extern "C" fn(*const AllocData, *const c_void, *const c_void) -> c_int {
    session_save_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_regular_session_save() -> unsafe extern "C" fn(*const AllocData, *mut c_void, *const c_void, i64) -> i64 {
    regular_session_save_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_json_log_open() -> unsafe extern "C" fn(*const c_char) -> c_int {
    json_log_open_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_json_log_session_start() -> unsafe extern "C" fn(*const c_void, *const *const c_char, c_int) {
    json_log_session_start_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_json_log_disk_info() -> unsafe extern "C" fn(*const c_void) {
    json_log_disk_info_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_json_log_partition_info() -> unsafe extern "C" fn(*const c_void) {
    json_log_partition_info_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_json_log_cli_params() -> unsafe extern "C" fn(*const c_void, *const *const c_char, c_int) {
    json_log_cli_params_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_json_log_session_resume() -> unsafe extern "C" fn(*const c_void, *const c_char, *const c_char, c_int) {
    json_log_session_resume_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_json_log_progress() -> unsafe extern "C" fn(*const c_void, c_uint, u64) {
    json_log_progress_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_json_log_completion() -> unsafe extern "C" fn(*const c_void, *const c_char) {
    json_log_completion_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_json_log_handler() -> unsafe extern "C" fn(c_uint, *const c_char, *const c_void) {
    json_log_handler_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_json_log_cleanup() -> unsafe extern "C" fn(*const c_void) {
    json_log_cleanup_impl
}
