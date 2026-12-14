//! C ABI de `parti386.c`, escrita a mano (mismo patron que
//! `batch108-rs`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Disk = c_void;
pub type Partition = c_void;
pub type ListPart = c_void;

const TAB_PART: usize = 0x1BE;
const PT_I386: usize = 460;
const PART_OFFSET: usize = 384;
const PART_SIZE: usize = 392;
const PART_ORDER: usize = 484;
const PART_STATUS: usize = 480;
const PART_UPART: usize = 476;
const PART_ERRCODE: usize = 488;
const PART_ARCH: usize = 496;
const DISK_SIZE: usize = 280;
const DISK_PREAD_FN: usize = 336;
const DISK_PWRITE_FN: usize = 344;
const DISK_SYNC_FN: usize = 352;
const DISK_ARCH: usize = 368;
const DISK_SECTOR_SIZE: usize = 472;
const DISK_GEOM: usize = 256;
const GEOM_CYL: usize = 0;
const GEOM_HEADS: usize = 8;
const GEOM_SPH: usize = 12;
const LP_PART: usize = 0;
const LP_PREV: usize = 8;
const LP_NEXT: usize = 16;
const LP_REMOVED: usize = 24;
const DEFAULT_SECTOR_SIZE: usize = 512;
const NO_ORDER: u32 = 255;

const P_NO_OS: u8 = 0x00;
const P_EXTENDED: u8 = 0x05;
const P_EXTENDX: u8 = 0x0f;
const P_LINUXEXTENDX: u8 = 0x85;
const P_12FAT: u8 = 0x01;
const P_16FAT: u8 = 0x04;
const P_16FATBD: u8 = 0x06;
const P_NTFS: u8 = 0x07;
const P_16FATBD_LBA: u8 = 0x0e;
const P_OS2MB: u8 = 0x0a;
const P_32FAT: u8 = 0x0b;
const P_32FAT_LBA: u8 = 0x0c;
const P_12FATH: u8 = 0x11;
const P_16FATH: u8 = 0x14;
const P_16FATBDH: u8 = 0x16;
const P_NTFSH: u8 = 0x17;
const P_32FATH: u8 = 0x1b;
const P_32FAT_LBAH: u8 = 0x1c;
const P_16FATBD_LBAH: u8 = 0x1e;
const P_SYSV: u8 = 0x63;
const P_NETWARE: u8 = 0x65;
const P_OLDLINUX: u8 = 0x81;
const P_LINSWAP: u8 = 0x82;
const P_LINUX: u8 = 0x83;
const P_LVM: u8 = 0x8e;
const P_FREEBSD: u8 = 0xa5;
const P_OPENBSD: u8 = 0xa6;
const P_NETBSD: u8 = 0xa9;
const P_HFS: u8 = 0xaf;
const P_SUN: u8 = 0xbf;
const P_BEOS: u8 = 0xeb;
const P_VMFS: u8 = 0xfb;
const P_RAID: u8 = 0xfd;

const STATUS_DELETED: i32 = 0;
const STATUS_PRIM: i32 = 1;
const STATUS_PRIM_BOOT: i32 = 2;
const STATUS_LOG: i32 = 3;
const STATUS_EXT: i32 = 4;
const STATUS_EXT_IN_EXT: i32 = 5;

const BAD_NOERR: i32 = 0;
const BAD_SS: i32 = 1;
const BAD_ES: i32 = 2;
const BAD_SH: i32 = 3;
const BAD_EH: i32 = 4;
const BAD_EBS: i32 = 5;
const BAD_RS: i32 = 6;
const BAD_SC: i32 = 7;
const BAD_EC: i32 = 8;
const BAD_SCOUNT: i32 = 9;

const UP_EXTENDED: i32 = 9;
const UP_LINSWAP: i32 = 23;
const UP_LVM: i32 = 29;
const UP_LVM2: i32 = 30;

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
    #[link_name = "log_redirect"]
    fn log_verbose(level: c_uint, fmt: *const c_char, ...);
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> c_int;
    fn memcpy(dst: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    fn partition_new(arch: *const c_void) -> *mut Partition;
    fn partition_reset(partition: *mut Partition, arch: *const c_void);
    fn insert_new_partition(
        list: *mut ListPart,
        part: *mut Partition,
        force: c_int,
        err: *mut c_int,
    ) -> *mut ListPart;
    fn gen_sorted_partition_list(list: *const ListPart) -> *mut ListPart;
    fn is_part_overlapping(list: *const ListPart) -> c_int;
    fn part_free_list_only(list: *mut ListPart);
    fn get_geometry_from_list_part(disk: *const Disk, list: *const ListPart, verbose: c_int) -> c_uint;
    fn screen_buffer_reset();
    fn screen_buffer_add(fmt: *const c_char, ...);
    fn aff_part_buffer(options: c_int, disk: *const Disk, partition: *const Partition);
    fn offset2cylinder(disk: *const Disk, offset: u64) -> c_uint;
    fn offset2head(disk: *const Disk, offset: u64) -> c_uint;
    fn offset2sector(disk: *const Disk, offset: u64) -> c_uint;
    fn offset2CHS(disk: *const Disk, offset: u64, chs: *mut c_void);
    fn C_H_S2LBA(disk: *const Disk, c: c_uint, h: c_uint, s: c_uint) -> u64;
    fn check_linux(disk: *mut Disk, partition: *mut Partition, verbose: c_int) -> c_int;
    fn check_FAT(disk: *mut Disk, partition: *mut Partition, verbose: c_int) -> c_int;
    fn check_BSD(disk: *mut Disk, partition: *mut Partition, verbose: c_int, max: c_int) -> c_int;
    fn check_HFS(disk: *mut Disk, partition: *mut Partition, verbose: c_int) -> c_int;
    fn check_HFSP(disk: *mut Disk, partition: *mut Partition, verbose: c_int) -> c_int;
    fn check_Linux_SWAP(disk: *mut Disk, partition: *mut Partition) -> c_int;
    fn check_LVM(disk: *mut Disk, partition: *mut Partition, verbose: c_int) -> c_int;
    fn check_LVM2(disk: *mut Disk, partition: *mut Partition, verbose: c_int) -> c_int;
    fn check_NTFS(disk: *mut Disk, partition: *mut Partition, verbose: c_int, b: c_int) -> c_int;
    fn check_exFAT(disk: *mut Disk, partition: *mut Partition) -> c_int;
    fn check_MD(disk: *mut Disk, partition: *mut Partition, verbose: c_int) -> c_int;
    fn check_sun_i386(disk: *mut Disk, partition: *mut Partition, verbose: c_int) -> c_int;
    fn check_BeFS(disk: *mut Disk, partition: *mut Partition) -> c_int;
    fn save_header(disk: *mut Disk, partition: *const Partition, verbose: c_int) -> c_int;
    fn ask_number_cli(cmd: *mut *mut c_char, def: u64, min: u64, max: u64, msg: *const c_char) -> u64;
    fn check_command(cmd: *mut *mut c_char, needle: *const c_char, len: usize) -> c_int;
    fn skip_comma_in_command(cmd: *mut *mut c_char);
    fn change_part_type_cli(disk: *const Disk, partition: *mut Partition, cmd: *mut *mut c_char);
}

type PreadFn = unsafe extern "C" fn(*mut Disk, *mut c_void, c_uint, u64) -> c_int;
type PwriteFn = unsafe extern "C" fn(*mut Disk, *const c_void, c_uint, u64) -> c_int;
type SyncFn = unsafe extern "C" fn(*mut Disk);
type Chs2offFn = unsafe extern "C" fn(*const Disk, *const c_void) -> u64;
type C_H_S2offsetFn = unsafe extern "C" fn(*const Disk, c_uint, c_uint, c_uint) -> u64;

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
// SAFETY: contrato C.
unsafe fn disk_pwrite(disk: *mut Disk, buf: *const c_void, size: usize, off: u64) -> usize {
    // SAFETY: contrato C.
    unsafe {
        let base = disk as *const u8;
        let fp = (base.add(DISK_PWRITE_FN) as *const PwriteFn).read_unaligned();
        let r = fp(disk, buf, size as c_uint, off);
        if r < 0 { 0 } else { r as usize }
    }
}
// SAFETY: contrato C.
unsafe fn disk_sync(disk: *mut Disk) {
    // SAFETY: contrato C.
    unsafe {
        let base = disk as *const u8;
        let fp = (base.add(DISK_SYNC_FN) as *const SyncFn).read_unaligned();
        fp(disk);
    }
}
unsafe fn w64(p: *mut u8, off: usize, v: u64) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut u64, v) }
}
unsafe fn wu32(p: *mut u8, off: usize, v: u32) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut u32, v) }
}
unsafe fn w32(p: *mut u8, off: usize, v: i32) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut i32, v) }
}
unsafe fn r64(p: *const u8, off: usize) -> u64 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const u64).read_unaligned() }
}
unsafe fn geom(disk: *const u8) -> (u64, u32, u32) {
    // SAFETY: offsets medidos (CHSgeometry en disk@256).
    unsafe {
        let cyl = (disk.add(DISK_GEOM + GEOM_CYL) as *const u64).read_unaligned();
        let heads = (disk.add(DISK_GEOM + GEOM_HEADS) as *const u32).read_unaligned();
        let sph = (disk.add(DISK_GEOM + GEOM_SPH) as *const u32).read_unaligned();
        (cyl, heads, sph)
    }
}
unsafe fn sector_size(disk: *const u8) -> u64 {
    // SAFETY: offsets medidos.
    unsafe { (disk.add(DISK_SECTOR_SIZE) as *const u64).read_unaligned() }
}
unsafe fn c_h_s2offset_local(disk: *const Disk, c: u32, h: u32, s: u32) -> u64 {
    // SAFETY: C_H_S2offset (estatica en C).
    unsafe {
        let (_, heads, sph) = geom(disk as *const u8);
        let ss = sector_size(disk as *const u8);
        (((c as u64) * u64::from(heads) + u64::from(h)) * u64::from(sph) + u64::from(s) - 1) * ss
    }
}
unsafe fn chs2offset_extern(disk: *const Disk, chs: *const c_void) -> u64 {
    // SAFETY: CHS2offset (fnctdsk, enlazado).
    unsafe {
        unsafe extern "C" {
            fn CHS2offset(disk: *const Disk, chs: *const c_void) -> u64;
        }
        CHS2offset(disk, chs)
    }
}

// Entrada MBR de 16 bytes en buffer+0x1BE+n*16.
unsafe fn pt_at(b: &[u8], n: usize) -> usize {
    TAB_PART + n * 16
}
unsafe fn p_sys(b: &[u8], n: usize) -> u8 {
    b.get(pt_at(b, n) + 4).copied().unwrap_or(0)
}
unsafe fn p_boot(b: &[u8], n: usize) -> u8 {
    b.get(pt_at(b, n)).copied().unwrap_or(0)
}
unsafe fn p_head(b: &[u8], n: usize) -> u32 {
    b.get(pt_at(b, n) + 1).copied().unwrap_or(0) as u32
}
unsafe fn p_end_head(b: &[u8], n: usize) -> u32 {
    b.get(pt_at(b, n) + 5).copied().unwrap_or(0) as u32
}
unsafe fn s_cyl(b: &[u8], n: usize) -> u32 {
    let sec = b.get(pt_at(b, n) + 2).copied().unwrap_or(0) as u32;
    let cyl = b.get(pt_at(b, n) + 3).copied().unwrap_or(0) as u32;
    (cyl & 0xff) | ((sec << 2) & 0x300)
}
unsafe fn e_cyl(b: &[u8], n: usize) -> u32 {
    let sec = b.get(pt_at(b, n) + 6).copied().unwrap_or(0) as u32;
    let cyl = b.get(pt_at(b, n) + 7).copied().unwrap_or(0) as u32;
    (cyl & 0xff) | ((sec << 2) & 0x300)
}
unsafe fn s_sect(b: &[u8], n: usize) -> u32 {
    (b.get(pt_at(b, n) + 2).copied().unwrap_or(0) as u32) & 0x3f
}
unsafe fn e_sect(b: &[u8], n: usize) -> u32 {
    (b.get(pt_at(b, n) + 6).copied().unwrap_or(0) as u32) & 0x3f
}
unsafe fn get_start_sect(b: &[u8], n: usize) -> u32 {
    let o = pt_at(b, n) + 8;
    u32::from_le_bytes([
        b.get(o).copied().unwrap_or(0),
        b.get(o + 1).copied().unwrap_or(0),
        b.get(o + 2).copied().unwrap_or(0),
        b.get(o + 3).copied().unwrap_or(0),
    ])
}
unsafe fn get_nr_sects(b: &[u8], n: usize) -> u32 {
    let o = pt_at(b, n) + 12;
    u32::from_le_bytes([
        b.get(o).copied().unwrap_or(0),
        b.get(o + 1).copied().unwrap_or(0),
        b.get(o + 2).copied().unwrap_or(0),
        b.get(o + 3).copied().unwrap_or(0),
    ])
}
unsafe fn set_start_sect_buf(b: &mut [u8], n: usize, v: u32) {
    let o = pt_at(b, n) + 8;
    b[o..o + 4].copy_from_slice(&v.to_le_bytes());
}
unsafe fn set_nr_sects_buf(b: &mut [u8], n: usize, v: u32) {
    let o = pt_at(b, n) + 12;
    b[o..o + 4].copy_from_slice(&v.to_le_bytes());
}
unsafe fn get_geometry_from_i386mbr_impl(
    buffer: &[u8],
    verbose: c_int,
    geometry: *mut c_void,
) -> c_int {
    // SAFETY: contrato C (get_geometry_from_i386mbr).
    unsafe {
        if verbose > 1 {
            log_trace(2, c"get_geometry_from_i386mbr\n".as_ptr());
        }
        if buffer.get(0x1FE).copied().unwrap_or(0) != 0x55
            || buffer.get(0x1FF).copied().unwrap_or(0) != 0xAA
        {
            return 1;
        }
        let gbase = geometry as *mut u8;
        let mut cylinders = (gbase.add(0) as *const u64).read_unaligned();
        let mut heads = (gbase.add(8) as *const u32).read_unaligned();
        let mut sph = (gbase.add(12) as *const u32).read_unaligned();
        for n in 0..4 {
            if p_sys(buffer, n) != 0 {
                let ec = e_cyl(buffer, n) as u64;
                if cylinders < ec + 1 {
                    cylinders = ec + 1;
                }
                let eh = p_end_head(buffer, n) + 1;
                if heads < eh {
                    heads = eh;
                }
                let es = e_sect(buffer, n);
                if sph < es {
                    sph = es;
                }
            }
        }
        if port::geom_is_trusted(heads, sph) {
            log_info(
                8,
                c"Geometry from i386 MBR: head=%u sector=%u\n".as_ptr(),
                heads,
                sph,
            );
        } else {
            if sph > 0 {
                log_warning(
                    64,
                    c"Geometry from i386 MBR: head=%u sector=%u\n".as_ptr(),
                    heads,
                    sph,
                );
            }
            cylinders = 0;
            heads = 0;
            sph = 0;
        }
        (gbase.add(0) as *mut u64).write_unaligned(cylinders);
        (gbase.add(8) as *mut u32).write_unaligned(heads);
        (gbase.add(12) as *mut u32).write_unaligned(sph);
        let _ = verbose;
    }
    0
}
unsafe fn log_dos_entry_impl(b: &[u8], n: usize) {
    // SAFETY: contrato C (log_dos_entry).
    unsafe {
        let sys = p_sys(b, n);
        match port::i386_typename(sys as u32) {
            Some(name) => {
                let cs = match name {
                    "FAT16 <32M" => c" %-20s ".as_ptr(),
                    _ => c" %-20s ".as_ptr(),
                };
                // nombre desde la tabla: se pasa como %s con CString temporal
                let cname = std::ffi::CString::new(name).unwrap();
                log_info(8, cs, cname.as_ptr());
            }
            None => {
                log_info(8, c" Sys=%02X               ".as_ptr(), sys as u32);
            }
        }
        log_info(
            8,
            c"%4u %3u %2u %4u %3u %2u %10lu %10lu\n".as_ptr(),
            s_cyl(b, n),
            p_head(b, n),
            s_sect(b, n),
            e_cyl(b, n),
            p_end_head(b, n),
            e_sect(b, n),
            u64::from(get_start_sect(b, n)),
            u64::from(get_nr_sects(b, n)),
        );
    }
}
unsafe fn errmsg_i386_entry2partition_impl(errcode: i32) -> *const c_char {
    // SAFETY: contrato C (mensajes de lang.h medidos).
    unsafe {
        match errcode {
            1 => c"\nWarning: Bad starting sector (CHS and LBA don't match)".as_ptr(),
            2 => c"\nWarning: Bad ending sector (CHS and LBA don't match)".as_ptr(),
            3 => c"\nWarning: Bad starting head (CHS and LBA don't match)".as_ptr(),
            4 => c"\nWarning: Bad ending head (CHS and LBA don't match)".as_ptr(),
            5 => c"\nPartition end < start !".as_ptr(),
            6 => c"\nBad relative sector.".as_ptr(),
            7 => c"\nWarning: Bad starting cylinder (CHS and LBA don't match)".as_ptr(),
            8 => c"\nWarning: Bad ending cylinder (CHS and LBA don't match)".as_ptr(),
            9 => c"\nBad sector count.".as_ptr(),
            0 => c"".as_ptr(),
            _ => {
                log_critical(512, c"errmsg_i386_entry2partition: unhandled error\n".as_ptr());
                c"".as_ptr()
            }
        }
    }
}
unsafe fn check_part_i386_impl(
    disk: *mut Disk,
    verbose: c_int,
    partition: *mut Partition,
    saveheader: c_int,
) -> c_int {
    // SAFETY: contrato C (check_part_i386).
    unsafe {
        let base = partition as *mut u8;
        let t = *base.add(PT_I386);
        let mut ret = 0;
        match t {
            P_BEOS => {
                ret = check_BeFS(disk, partition);
            }
            P_12FAT | P_16FAT | P_16FATBD | P_32FAT | P_32FAT_LBA | P_16FATBD_LBA
            | P_12FATH | P_16FATH | P_16FATBDH | P_32FATH | P_32FAT_LBAH | P_16FATBD_LBAH => {
                ret = check_FAT(disk, partition, verbose);
                if ret != 0 {
                    screen_buffer_add(c"Invalid FAT boot sector\n".as_ptr());
                }
            }
            P_FREEBSD => {
                ret = check_BSD(disk, partition, verbose, 8);
                if ret != 0 {
                    screen_buffer_add(c"Invalid BSD disklabel\n".as_ptr());
                }
            }
            P_HFS => {
                ret = check_HFS(disk, partition, verbose);
                if ret != 0 {
                    ret = check_HFSP(disk, partition, verbose);
                }
                if ret != 0 {
                    screen_buffer_add(c"No HFS or HFS+ structure\n".as_ptr());
                }
            }
            P_LINUX => {
                ret = check_linux(disk, partition, verbose);
                if ret != 0 {
                    screen_buffer_add(c"No ext2, JFS, Reiser, cramfs or XFS marker\n".as_ptr());
                }
            }
            P_LINSWAP => {
                ret = check_Linux_SWAP(disk, partition);
            }
            P_LVM => {
                ret = check_LVM(disk, partition, verbose);
                if ret != 0 {
                    ret = check_LVM2(disk, partition, verbose);
                }
                if ret != 0 {
                    screen_buffer_add(c"No LVM or LVM2 structure\n".as_ptr());
                }
            }
            P_NETBSD => {
                ret = check_BSD(disk, partition, verbose, 8);
            }
            P_NTFS | P_NTFSH => {
                ret = check_NTFS(disk, partition, verbose, 0);
                if ret != 0 {
                    ret = check_exFAT(disk, partition);
                }
                if ret != 0 {
                    screen_buffer_add(c"Invalid NTFS or exFAT boot\n".as_ptr());
                }
            }
            P_OPENBSD => {
                ret = check_BSD(disk, partition, verbose, 16);
            }
            P_RAID => {
                ret = check_MD(disk, partition, verbose);
                if ret != 0 {
                    screen_buffer_add(c"Invalid RAID superblock\n".as_ptr());
                }
            }
            P_SUN => {
                ret = check_sun_i386(disk, partition, verbose);
            }
            P_EXTENDED | P_EXTENDX | P_LINUXEXTENDX | P_NETWARE => {}
            _ => {
                if verbose > 0 {
                    log_warning(
                        64,
                        c"check_part_i386 %u type %02X: no test\n".as_ptr(),
                        (base.add(PART_ORDER) as *const u32).read_unaligned(),
                        t as u32,
                    );
                }
                if saveheader > 0 {
                    save_header(disk, partition, verbose);
                }
            }
        }
        if ret != 0 {
            log_error(
                128,
                c"check_part_i386 failed for partition type %02X\n".as_ptr(),
                t as u32,
            );
            aff_part_buffer(1 | 2, disk, partition);
            if saveheader > 0 {
                save_header(disk, partition, verbose);
            }
        }
        ret
    }
}
unsafe fn i386_entry2partition_impl(
    disk: *mut Disk,
    offset: u64,
    partition: *mut Partition,
    entry_buf: &[u8],
    entry_n: usize,
    status: i32,
    order: u32,
    verbose: c_int,
    saveheader: c_int,
) {
    // SAFETY: contrato C (i386_entry2partition).
    unsafe {
        let base = partition as *mut u8;
        partition_reset(partition, arch_i386_addr());
        *base.add(PT_I386) = p_sys(entry_buf, entry_n);
        let ss = sector_size(disk as *const u8);
        let part_off = offset + u64::from(get_start_sect(entry_buf, entry_n)) * ss;
        let part_size = u64::from(get_nr_sects(entry_buf, entry_n)) * ss;
        w64(base, PART_OFFSET, part_off);
        w64(base, PART_SIZE, part_size);
        wu32(base, PART_ORDER, order);
        let mut start_calc = [0u8; 16];
        let mut end_calc = [0u8; 16];
        offset2CHS(disk, part_off, start_calc.as_mut_ptr() as *mut c_void);
        let end_off = part_off.wrapping_add(part_size).wrapping_sub(ss);
        offset2CHS(disk, end_off, end_calc.as_mut_ptr() as *mut c_void);
        let sc_cyl = (start_calc.as_ptr().add(0) as *const u32).read_unaligned();
        let ec_cyl = (end_calc.as_ptr().add(0) as *const u32).read_unaligned();
        let s_cyl_v = s_cyl(entry_buf, entry_n);
        let s_head_v = p_head(entry_buf, entry_n);
        let s_sect_v = s_sect(entry_buf, entry_n);
        let e_cyl_v = e_cyl(entry_buf, entry_n);
        let e_head_v = p_end_head(entry_buf, entry_n);
        let e_sect_v = e_sect(entry_buf, entry_n);
        let ptype = *base.add(PT_I386);
        match status {
            STATUS_PRIM => {
                if port::is_extended(ptype as u32) {
                    w32(base, PART_STATUS, STATUS_EXT);
                    w32(base, PART_UPART, UP_EXTENDED);
                } else if p_boot(entry_buf, entry_n) != 0 {
                    w32(base, PART_STATUS, STATUS_PRIM_BOOT);
                } else {
                    w32(base, PART_STATUS, status);
                }
            }
            _ => {
                w32(base, PART_STATUS, status);
            }
        }
        let (_gcyl, gheads, gsph) = geom(disk as *const u8);
        let (dcyl, _, _) = geom(disk as *const u8);
        let set_err = |base: *mut u8, code: i32| {
            // SAFETY: errcode@488.
            unsafe {
                if (base.add(PART_ERRCODE) as *const i32).read_unaligned() == BAD_NOERR {
                    (base.add(PART_ERRCODE) as *mut i32).write_unaligned(code);
                }
            }
        };
        if s_sect_v == 0 || s_sect_v > gsph {
            set_err(base, BAD_SS);
        }
        if e_sect_v == 0 || e_sect_v > gsph {
            set_err(base, BAD_ES);
        }
        if s_head_v >= gheads {
            set_err(base, BAD_SH);
        }
        if u64::from(s_cyl_v) >= dcyl {
            set_err(base, BAD_SC);
        }
        if e_head_v >= gheads {
            set_err(base, BAD_EH);
        }
        if u64::from(e_cyl_v) >= dcyl {
            set_err(base, BAD_EC);
        }
        let bad_rs = (sc_cyl <= 1023
            && c_h_s2offset_local(disk, s_cyl_v, s_head_v, s_sect_v) != part_off)
            || (sc_cyl > 1023
                && s_cyl_v != 1023
                && s_cyl_v != (sc_cyl & 1023));
        if bad_rs {
            log_error(
                128,
                c"BAD_RS LBA=%lu %lu\n".as_ptr(),
                part_off / ss,
                C_H_S2LBA(disk, s_cyl_v, s_head_v, s_sect_v),
            );
            set_err(base, BAD_RS);
        }
        let bad_count = (ec_cyl <= 1023
            && c_h_s2offset_local(disk, e_cyl_v, e_head_v, e_sect_v) != end_off)
            || (ec_cyl > 1023
                && e_cyl_v != 1023
                && e_cyl_v != (ec_cyl & 1023));
        if bad_count {
            set_err(base, BAD_SCOUNT);
        }
        check_part_i386_impl(disk, verbose, partition, saveheader);
    }
}
unsafe fn partition2_i386_entry_impl(
    disk: *const Disk,
    pos: u64,
    partition: *const Partition,
    buf: &mut [u8],
    entry_n: usize,
) {
    // SAFETY: contrato C (partition2_i386_entry).
    unsafe {
        let base = partition as *const u8;
        let mut start = [0u8; 16];
        let mut end = [0u8; 16];
        let ss = sector_size(disk as *const u8);
        offset2CHS(disk, r64(base, PART_OFFSET), start.as_mut_ptr() as *mut c_void);
        offset2CHS(
            disk,
            r64(base, PART_OFFSET) + r64(base, PART_SIZE) - ss,
            end.as_mut_ptr() as *mut c_void,
        );
        let o = pt_at(buf, entry_n);
        let status = (base.add(PART_STATUS) as *const i32).read_unaligned();
        buf[o] = if status == STATUS_PRIM_BOOT { 0x80 } else { 0 };
        buf[o + 4] = *base.add(PT_I386);
        let rel = (r64(base, PART_OFFSET) - pos) / ss;
        set_start_sect_buf(buf, entry_n, if rel <= 0xFFFF_FFFF { rel as u32 } else { 0xFFFF_FFFF });
        let sc = (start.as_ptr().add(0) as *const u32).read_unaligned();
        let sh = (start.as_ptr().add(8) as *const u32).read_unaligned();
        let ssec = (start.as_ptr().add(12) as *const u32).read_unaligned();
        let ec = (end.as_ptr().add(0) as *const u32).read_unaligned();
        let eh = (end.as_ptr().add(8) as *const u32).read_unaligned();
        let esec = (end.as_ptr().add(12) as *const u32).read_unaligned();
        let (_gc, gheads, gsph) = geom(disk as *const u8);
        if sc > 1023 {
            buf[o + 1] = ((gheads - 1) & 0xff) as u8;
            buf[o + 2] = ((gsph | ((1023 >> 8) << 6)) & 0xff) as u8;
            buf[o + 3] = (1023 & 0xff) as u8;
        } else {
            buf[o + 1] = (sh & 0xff) as u8;
            buf[o + 2] = ((ssec | ((sc >> 8) << 6)) & 0xff) as u8;
            buf[o + 3] = (sc & 0xff) as u8;
        }
        if ec > 1023 {
            buf[o + 5] = ((gheads - 1) & 0xff) as u8;
            buf[o + 6] = ((gsph | ((1023 >> 8) << 6)) & 0xff) as u8;
            buf[o + 7] = (1023 & 0xff) as u8;
        } else {
            buf[o + 5] = (eh & 0xff) as u8;
            buf[o + 6] = ((esec | ((ec >> 8) << 6)) & 0xff) as u8;
            buf[o + 7] = (ec & 0xff) as u8;
        }
        let sz = r64(base, PART_SIZE) / ss;
        set_nr_sects_buf(buf, entry_n, if sz <= 0xFFFF_FFFF { sz as u32 } else { 0xFFFF_FFFF });
    }
}
unsafe fn parti386_can_be_ext_impl(disk: *const Disk, partition: *const Partition) -> c_int {
    // SAFETY: contrato C (parti386_can_be_ext).
    unsafe {
        let base = partition as *const u8;
        let off = r64(base, PART_OFFSET);
        if offset2head(disk, off) == 0 {
            return 0;
        }
        if offset2cylinder(disk, off) != 0
            || offset2head(disk, off) != 1
            || offset2sector(disk, off) != 1
        {
            return 1;
        }
        0
    }
}
unsafe fn test_structure_i386_impl(list_part: *const ListPart) -> c_int {
    // SAFETY: contrato C (test_structure_i386).
    unsafe {
        let mut nbr_prim: i32 = 0;
        let mut nbr_prim_boot: i32 = 0;
        let mut nbr_log_block: i32 = 0;
        let mut first_log: *const ListPart = std::ptr::null();
        let mut element = list_part;
        while !element.is_null() {
            let part = (*(element as *const *const u8).add(LP_PART)) as *const u8;
            let status = (part.add(PART_STATUS) as *const i32).read_unaligned();
            match status {
                STATUS_LOG => {
                    if first_log.is_null() {
                        first_log = element;
                        nbr_log_block += 1;
                    }
                    if port::is_extended(*part.add(PT_I386) as u32) {
                        return 1;
                    }
                }
                STATUS_PRIM_BOOT => {
                    if nbr_prim_boot > 0 {
                        return 1;
                    }
                    nbr_prim_boot += 1;
                    nbr_prim += 1;
                    first_log = std::ptr::null();
                }
                STATUS_PRIM => {
                    nbr_prim += 1;
                    first_log = std::ptr::null();
                }
                STATUS_DELETED => {}
                _ => {
                    log_critical(512, c"test_structure_i386: severe error\n".as_ptr());
                }
            }
            element = (element as *const u8).add(LP_NEXT).cast::<*const ListPart>().read_unaligned();
        }
        if nbr_log_block > 1 || nbr_log_block + nbr_prim > 4 {
            return 1;
        }
        let new_list = gen_sorted_partition_list(list_part);
        let res = is_part_overlapping(new_list);
        part_free_list_only(new_list);
        res
    }
}
unsafe fn init_structure_i386_impl(
    disk: *const Disk,
    list_part: *mut ListPart,
    verbose: c_int,
) {
    // SAFETY: contrato C (init_structure_i386).
    unsafe {
        let mut vista_partition: u32 = 0;
        let mut el = list_part;
        while !el.is_null() {
            ((el as *mut u8).add(LP_REMOVED) as *mut u32).write_unaligned(0);
            el = (el as *const u8).add(LP_NEXT).cast::<*mut ListPart>().read_unaligned();
        }
        let mut new_list: *mut ListPart = std::ptr::null_mut();
        let mut el = list_part;
        while !el.is_null() {
            let part = *(el as *const *const u8) as *const u8;
            let paligned = r64(part, PART_OFFSET) % (2048 * 512) == 0
                && r64(part, PART_SIZE) % (2048 * 512) == 0;
            let parch = (part.add(PART_ARCH) as *const usize).read_unaligned();
            if parch != 0 && parch != (disk as *const u8).add(DISK_ARCH).cast::<usize>().read_unaligned() {
                ((el as *mut u8).add(LP_REMOVED) as *mut u32).write_unaligned(1);
            } else {
                if paligned {
                    vista_partition = 1;
                }
                let mut e2 = (el as *const u8).add(LP_NEXT).cast::<*const ListPart>().read_unaligned();
                while !e2.is_null() {
                    let part2 = *(e2 as *const *const u8) as *const u8;
                    if r64(part, PART_OFFSET) + r64(part, PART_SIZE) - 1 >= r64(part2, PART_OFFSET) {
                        ((el as *mut u8).add(LP_REMOVED) as *mut u32).write_unaligned(1);
                        ((e2 as *mut u8).add(LP_REMOVED) as *mut u32).write_unaligned(1);
                    }
                    e2 = (e2 as *const u8).add(LP_NEXT).cast::<*const ListPart>().read_unaligned();
                }
            }
            if (el as *const u8).add(LP_REMOVED).cast::<u32>().read_unaligned() == 0 {
                let mut err: c_int = 0;
                new_list = insert_new_partition(
                    new_list,
                    *(el as *const *mut Partition),
                    0,
                    &mut err,
                );
            }
            el = (el as *const u8).add(LP_NEXT).cast::<*mut ListPart>().read_unaligned();
        }
        if vista_partition == 0 {
            let mut log_block_size: u32 = 0;
            let mut nbr_log_block: u32 = 0;
            let mut biggest_log_block_size: u32 = 0;
            let mut nbr_prim: u32 = 0;
            let mut end_log_block: *mut ListPart = std::ptr::null_mut();
            let mut end_biggest: *mut ListPart = std::ptr::null_mut();
            let mut el = new_list;
            while !el.is_null() {
                let part = lp_part(el as *const u8) as *const u8;
                if parti386_can_be_ext_impl(disk, part as *const Partition) == 0 {
                    nbr_prim += 1;
                    if !end_log_block.is_null() {
                        let next_of_end = (end_log_block as *const u8)
                            .add(LP_NEXT)
                            .cast::<*const ListPart>()
                            .read_unaligned();
                        if next_of_end == el {
                            if log_block_size > biggest_log_block_size {
                                biggest_log_block_size = log_block_size;
                                end_biggest = end_log_block;
                            }
                            nbr_log_block += 1;
                            end_log_block = std::ptr::null_mut();
                        }
                    }
                } else {
                    log_block_size += 1;
                    end_log_block = el;
                }
                el = lp_next(el as *const u8);
            }
            if !end_log_block.is_null() {
                let next_of_end = (end_log_block as *const u8)
                    .add(LP_NEXT)
                    .cast::<*const ListPart>()
                    .read_unaligned();
                if next_of_end.is_null() {
                    if log_block_size > biggest_log_block_size {
                        end_biggest = end_log_block;
                    }
                    nbr_log_block += 1;
                }
            }
            if verbose > 1 {
                log_info(
                    8,
                    c"\nRes: nbr_prim %u, nbr_log_block %u, vista_partition=%u\n".as_ptr(),
                    nbr_prim,
                    nbr_log_block,
                    vista_partition,
                );
            }
            if nbr_prim + nbr_log_block <= 4 {
                let mut set_boot_done = 0;
                let mut el = end_biggest;
                while !el.is_null() {
                    let part = lp_part(el as *const u8) as *const u8;
                    if parti386_can_be_ext_impl(disk, part as *const Partition) == 0 {
                        break;
                    }
                    w32(part as *mut u8, PART_STATUS, STATUS_LOG);
                    el = lp_prev(el as *const u8);
                }
                let mut el = new_list;
                while !el.is_null() {
                    let part = lp_part(el as *const u8) as *const u8;
                    let st = (part.add(PART_STATUS) as *const i32).read_unaligned();
                    if st != STATUS_LOG {
                        let up = (part.add(PART_UPART) as *const i32).read_unaligned();
                        if set_boot_done == 0 && up != UP_LINSWAP && up != UP_LVM && up != UP_LVM2 {
                            w32(part as *mut u8, PART_STATUS, STATUS_PRIM_BOOT);
                            set_boot_done = 1;
                        } else {
                            w32(part as *mut u8, PART_STATUS, STATUS_PRIM);
                        }
                    }
                    el = lp_next(el as *const u8);
                }
            }
        }
        if vista_partition > 0 || test_structure_i386_impl(new_list) != 0 {
            let mut set_boot_done = 0;
            let mut i: u32 = 0;
            let mut el = new_list;
            while !el.is_null() {
                let part = lp_part(el as *const u8) as *const u8;
                if i < 3 {
                    let up = (part.add(PART_UPART) as *const i32).read_unaligned();
                    if set_boot_done == 0 && up != UP_LINSWAP && up != UP_LVM && up != UP_LVM2 {
                        w32(part as *mut u8, PART_STATUS, STATUS_PRIM_BOOT);
                        set_boot_done = 1;
                    } else {
                        w32(part as *mut u8, PART_STATUS, STATUS_PRIM);
                    }
                } else {
                    w32(part as *mut u8, PART_STATUS, STATUS_LOG);
                }
                i += 1;
                el = lp_next(el as *const u8);
            }
        }
        if test_structure_i386_impl(new_list) != 0 {
            let mut el = new_list;
            while !el.is_null() {
                let part = lp_part(el as *const u8) as *const u8;
                w32(part as *mut u8, PART_STATUS, STATUS_DELETED);
                el = lp_next(el as *const u8);
            }
        }
        part_free_list_only(new_list);
    }
}
unsafe fn lp_part(node: *const u8) -> *mut Partition {
    // SAFETY: offsets medidos.
    unsafe { (node.add(LP_PART) as *const *mut Partition).read_unaligned() }
}
unsafe fn lp_next(node: *const u8) -> *mut ListPart {
    // SAFETY: offsets medidos.
    unsafe { (node.add(LP_NEXT) as *const *mut ListPart).read_unaligned() }
}
unsafe fn lp_prev(node: *const u8) -> *mut ListPart {
    // SAFETY: offsets medidos.
    unsafe { (node.add(LP_PREV) as *const *mut ListPart).read_unaligned() }
}
unsafe fn test_mbr_data_impl(list_part: *const ListPart) {
    // SAFETY: contrato C (test_MBR_data).
    unsafe {
        let mut nb_dos = 0u32;
        let mut nb_hidden = 0u32;
        let mut nb_mb = 0u32;
        let mut nb_ext = 0u32;
        let mut nb_boot = 0u32;
        let mut el = list_part;
        while !el.is_null() {
            let part = lp_part(el as *const u8) as *const u8;
            let status = (part.add(PART_STATUS) as *const i32).read_unaligned();
            match status {
                STATUS_PRIM | STATUS_PRIM_BOOT => {
                    if status == STATUS_PRIM_BOOT {
                        nb_boot += 1;
                    }
                    match *part.add(PT_I386) {
                        P_12FAT | P_16FAT | P_16FATBD => nb_dos += 1,
                        P_16FATBDH | P_16FATH | P_NTFSH => nb_hidden += 1,
                        P_OS2MB => nb_mb += 1,
                        _ => {}
                    }
                }
                STATUS_EXT => nb_ext += 1,
                _ => {
                    log_critical(512, c"test_MBR_data: severe error\n".as_ptr());
                }
            }
            el = lp_next(el as *const u8);
        }
        let _ = nb_hidden;
        let _ = nb_mb;
        if nb_dos > 1 {
            screen_buffer_add(c"Partition Table contains two or more Primary DOS FAT partitions\n".as_ptr());
        }
        if nb_ext > 1 {
            screen_buffer_add(c"Partition Table may contain only one Extended partition\n".as_ptr());
        }
        if nb_boot == 0 {
            screen_buffer_add(c"No partition is bootable\n".as_ptr());
        } else if nb_boot > 1 {
            screen_buffer_add(c"Only one partition must be bootable\n".as_ptr());
        }
    }
}
unsafe fn test_mbr_over_impl(disk: *const Disk, list_part: *const ListPart) -> c_int {
    // SAFETY: contrato C (test_MBR_over).
    unsafe {
        let mut res = 0;
        let mut el = list_part;
        while !el.is_null() {
            let next = lp_next(el as *const u8);
            if !next.is_null() {
                let part = lp_part(el as *const u8) as *const u8;
                let npart = lp_part(next as *const u8) as *const u8;
                if r64(part, PART_OFFSET) + r64(part, PART_SIZE) - 1 >= r64(npart, PART_OFFSET) {
                    res = 1;
                    screen_buffer_add(c"Space conflict between the following two partitions\n".as_ptr());
                    aff_part_buffer(1 | 2, disk, part as *const Partition);
                    aff_part_buffer(1 | 2, disk, npart as *const Partition);
                }
            }
            el = next;
        }
        res
    }
}
unsafe fn get_ext_partition_i386_impl(list_part: *const ListPart) -> *mut Partition {
    // SAFETY: contrato C.
    unsafe {
        let mut el = list_part;
        while !el.is_null() {
            let part = lp_part(el as *const u8);
            let st = (part as *const u8).add(PART_STATUS).cast::<i32>().read_unaligned();
            if st == STATUS_EXT {
                return part;
            }
            el = lp_next(el as *const u8);
        }
        std::ptr::null_mut()
    }
}
unsafe fn get_ext_data_i386_impl(
    disk: *mut Disk,
    list_part: *mut ListPart,
    verbose: c_int,
    saveheader: c_int,
) -> *mut ListPart {
    // SAFETY: contrato C (get_ext_data_i386).
    unsafe {
        let mut list_part = list_part;
        let main_ext = get_ext_partition_i386_impl(list_part);
        if main_ext.is_null() {
            return list_part;
        }
        let main_base = main_ext as *const u8;
        let main_off = r64(main_base, PART_OFFSET);
        let main_end = main_off + r64(main_base, PART_SIZE) - 1;
        let mut order: u32 = 5;
        let mut nbr_part: u32 = 0;
        let mut partition_ext: *mut Partition = main_ext;
        while !partition_ext.is_null() && nbr_part < 32 {
            let mut buffer = [0u8; 512];
            let mut partition_next_ext: *mut Partition = std::ptr::null_mut();
            let ext_off = r64(partition_ext as *const u8, PART_OFFSET);
            if ext_off == 0 {
                return list_part;
            }
            if disk_pread(disk, buffer.as_mut_ptr().cast::<c_void>(), 512, ext_off) != 512 {
                return list_part;
            }
            if buffer[0x1FE] != 0x55 || buffer[0x1FF] != 0xAA {
                screen_buffer_add(c"\ntest_logical: \nPartition sector doesn't have the endmark 0xAA55\n".as_ptr());
                return list_part;
            }
            let (mut nb_hidden, mut nb_mb, mut nb_part_c, mut nb_ext, mut nb_boot) =
                (0, 0, 0, 0, 0);
            for n in 0..4 {
                if p_boot(&buffer, n) == 0x80 {
                    nb_boot += 1;
                }
                match p_sys(&buffer, n) {
                    P_16FATBDH | P_16FATH | P_NTFSH => nb_hidden += 1,
                    P_OS2MB => nb_mb += 1,
                    P_EXTENDX | P_EXTENDED | P_LINUXEXTENDX => nb_ext += 1,
                    P_NO_OS => {}
                    _ => nb_part_c += 1,
                }
            }
            if nb_hidden > 0 {
                screen_buffer_add(c"Partition must not be hidden\n".as_ptr());
            }
            if nb_mb > 0 {
                screen_buffer_add(c"Multiboot must be a primary partition, not a logical\n".as_ptr());
            }
            if nb_ext > 1 {
                screen_buffer_add(c"A logical partition must not have more than one link to another logical partition\n".as_ptr());
            }
            if nb_part_c > 1 {
                screen_buffer_add(c"A logical partition must contain only one partition\n".as_ptr());
            }
            if nb_boot > 0 {
                screen_buffer_add(c"Logical partition must not be bootable\n".as_ptr());
            }
            for n in 0..4 {
                if p_sys(&buffer, n) != 0 {
                    let mut insert_error: c_int = 0;
                    let new_part = partition_new(arch_i386_addr());
                    wu32(new_part as *mut u8, PART_ORDER, order);
                    if verbose > 1 {
                        log_dos_entry_impl(&buffer, n);
                    }
                    if port::is_extended(p_sys(&buffer, n) as u32) {
                        i386_entry2partition_impl(
                            disk,
                            main_off,
                            new_part,
                            &buffer,
                            n,
                            STATUS_EXT_IN_EXT,
                            order,
                            verbose,
                            saveheader,
                        );
                        aff_part_buffer(1 | 2, disk, new_part);
                        let ecode = (new_part as *const u8).add(PART_ERRCODE).cast::<i32>().read_unaligned();
                        if ecode != BAD_NOERR {
                            screen_buffer_add(
                                c"%s\n".as_ptr(),
                                errmsg_i386_entry2partition_impl(ecode),
                            );
                        }
                        let nb = new_part as *const u8;
                        let noff = r64(nb, PART_OFFSET);
                        let nend = noff + r64(nb, PART_SIZE) - 1;
                        if noff <= main_off || nend > main_end {
                            screen_buffer_add(c"Must be in extended partition\n".as_ptr());
                            aff_part_buffer(1 | 2, disk, main_ext);
                            aff_part_buffer(1 | 2, disk, new_part);
                        } else {
                            let mut el = list_part;
                            while !el.is_null() {
                                let part = lp_part(el as *const u8) as *const u8;
                                let st = (part.add(PART_STATUS) as *const i32).read_unaligned();
                                if st == STATUS_EXT_IN_EXT {
                                    let poff = r64(part, PART_OFFSET);
                                    let pend = poff + r64(part, PART_SIZE) - 1;
                                    if (poff >= noff && poff <= nend)
                                        || (pend >= noff && pend <= nend)
                                    {
                                        screen_buffer_add(c"Logical partition must be in its own extended partition\n".as_ptr());
                                        aff_part_buffer(1 | 2, disk, part as *const Partition);
                                        aff_part_buffer(1 | 2, disk, new_part);
                                    }
                                }
                                el = lp_next(el as *const u8);
                            }
                        }
                    } else {
                        i386_entry2partition_impl(
                            disk,
                            ext_off,
                            new_part,
                            &buffer,
                            n,
                            STATUS_LOG,
                            order,
                            verbose,
                            saveheader,
                        );
                        order += 1;
                        if verbose > 1 {
                            log_dos_entry_impl(&buffer, n);
                        }
                        aff_part_buffer(1 | 2, disk, new_part);
                        let ecode = (new_part as *const u8).add(PART_ERRCODE).cast::<i32>().read_unaligned();
                        if ecode != BAD_NOERR {
                            screen_buffer_add(
                                c"%s\n".as_ptr(),
                                errmsg_i386_entry2partition_impl(ecode),
                            );
                        }
                        let nb = new_part as *const u8;
                        let noff = r64(nb, PART_OFFSET);
                        let nend = noff + r64(nb, PART_SIZE) - 1;
                        if noff <= main_off || nend > main_end {
                            screen_buffer_add(c"Space conflict between the following two partitions\n".as_ptr());
                            aff_part_buffer(1 | 2, disk, main_ext);
                            aff_part_buffer(1 | 2, disk, new_part);
                        }
                    }
                    list_part = insert_new_partition(list_part, new_part, 0, &mut insert_error);
                    if insert_error > 0 {
                        libc_free(new_part.cast::<c_void>());
                    } else {
                        nbr_part += 1;
                        if port::is_extended(p_sys(&buffer, n) as u32) {
                            partition_next_ext = new_part;
                        }
                    }
                }
            }
            partition_ext = partition_next_ext;
        }
        list_part
    }
}
unsafe fn diff_impl(buffer: &[u8], buffer_org: &[u8]) -> c_int {
    // SAFETY: contrato C (diff).
    unsafe {
        let mut differs = false;
        for j in 0..512 {
            if buffer[j] != buffer_org[j] {
                differs = true;
                break;
            }
        }
        if differs {
            log_info(8, c"\nSectors are different.\n".as_ptr());
            log_info(8, c"buffer_org\n".as_ptr());
            for n in 0..4 {
                if p_sys(buffer_org, n) != 0 {
                    log_dos_entry_impl(buffer_org, n);
                }
            }
            log_info(8, c"buffer\n".as_ptr());
            for n in 0..4 {
                if p_sys(buffer, n) != 0 {
                    log_dos_entry_impl(buffer, n);
                }
            }
            for j in 0..512usize {
                if buffer_org[j] != buffer[j] {
                    log_info(
                        8,
                        c"%02X %02X %02X\n".as_ptr(),
                        j as u32,
                        buffer_org[j] as u32,
                        buffer[j] as u32,
                    );
                }
            }
            log_info(8, c"\n".as_ptr());
        }
    }
    0
}
unsafe fn write_mbr_code_aux_impl(buffer: &mut [u8]) -> c_int {
    // SAFETY: contrato C (write_MBR_code_i386_aux): tabla de 512 bytes MBR TestDisk.
    unsafe {
        // Se copia la constante exacta de mbr_code_testdisk (C). Solo los
        // primeros 0x1b8 bytes y la firma 0x55AA se aplican.
        const MBR: [u8; 512] = [
            0xfc, 0x31, 0xc0, 0x8e, 0xd0, 0x31, 0xe4, 0x8e, 0xd8, 0x8e, 0xc0, 0xbe, 0x00, 0x7c, 0xbf, 0x00,
            0x06, 0xb9, 0x00, 0x01, 0xf3, 0xa5, 0xbe, 0xee, 0x07, 0xb0, 0x08, 0xea, 0x20, 0x06, 0x00, 0x00,
            0x80, 0x3e, 0xb3, 0x07, 0xff, 0x75, 0x04, 0x88, 0x16, 0xb3, 0x07, 0x80, 0x3c, 0x00, 0x74, 0x04,
            0x08, 0x06, 0xaf, 0x07, 0x83, 0xee, 0x10, 0xd0, 0xe8, 0x73, 0xf0, 0x90, 0x90, 0x90, 0x90, 0x90,
            0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90,
            0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90,
            0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90,
            0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0xbe, 0xbe,
            0x07, 0xb0, 0x00, 0xb9, 0x04, 0x00, 0x80, 0x3c, 0x00, 0x75, 0x6e, 0xfe, 0xc0, 0x83, 0xc6, 0x10,
            0xe2, 0xf4, 0x31, 0xdb, 0xb4, 0x0e, 0xbe, 0x9d, 0x07, 0x8a, 0x0e, 0xaf, 0x07, 0xac, 0xd0, 0xe9,
            0x73, 0x02, 0xcd, 0x10, 0x08, 0xc9, 0x75, 0xf5, 0xb0, 0x3a, 0xcd, 0x10, 0x31, 0xc0, 0xcd, 0x16,
            0x3c, 0x00, 0x74, 0xf8, 0xbe, 0x8b, 0x07, 0xb9, 0x02, 0x00, 0xe8, 0xba, 0x00, 0x3c, 0x0d, 0x74,
            0xb4, 0x3c, 0x61, 0x72, 0x06, 0x3c, 0x7a, 0x77, 0x02, 0x2c, 0x20, 0x88, 0xc3, 0xbe, 0x9d, 0x07,
            0x8a, 0x0e, 0xaf, 0x07, 0xac, 0xd0, 0xe9, 0x73, 0x04, 0x38, 0xc3, 0x74, 0x06, 0x08, 0xc9, 0x75,
            0xf3, 0xeb, 0xaf, 0xb8, 0x0d, 0x0e, 0x31, 0xdb, 0xcd, 0x10, 0x8d, 0x84, 0x62, 0x00, 0x3c, 0x07,
            0x75, 0x07, 0xb0, 0x1f, 0xa2, 0xaf, 0x07, 0xeb, 0x99, 0x31, 0xd2, 0xb9, 0x01, 0x00, 0x3c, 0x04,
            0x74, 0x11, 0x73, 0xf3, 0x30, 0xe4, 0xb1, 0x04, 0xd2, 0xe0, 0xbe, 0xbe, 0x07, 0x01, 0xc6, 0x8a,
            0x16, 0xb3, 0x07, 0xbf, 0x05, 0x00, 0x56, 0xf6, 0xc2, 0x80, 0x74, 0x31, 0xb4, 0x41, 0xbb, 0xaa,
            0x55, 0x52, 0xcd, 0x13, 0x5a, 0x5e, 0x56, 0x72, 0x1e, 0x81, 0xfb, 0x55, 0xaa, 0x75, 0x18, 0xf6,
            0xc1, 0x01, 0x74, 0x13, 0x8b, 0x44, 0x08, 0x8b, 0x5c, 0x0a, 0xbe, 0x8d, 0x07, 0x89, 0x44, 0x08,
            0x89, 0x5c, 0x0a, 0xb4, 0x42, 0xeb, 0x0c, 0x8a, 0x74, 0x01, 0x8b, 0x4c, 0x02, 0xb8, 0x01, 0x02,
            0xbb, 0x00, 0x7c, 0x50, 0xc6, 0x06, 0x8f, 0x07, 0x01, 0xcd, 0x13, 0x58, 0x5e, 0x73, 0x05, 0x4f,
            0x75, 0xb4, 0xeb, 0x93, 0x81, 0x3e, 0xfe, 0x7d, 0x55, 0xaa, 0x75, 0xf6, 0xea, 0x00, 0x7c, 0x00,
            0x00, 0xbe, 0x83, 0x07, 0xb9, 0x0a, 0x00, 0x50, 0xb4, 0x0e, 0x31, 0xdb, 0xac, 0xcd, 0x10, 0xe2,
            0xfb, 0x58, 0xc3, 0x54, 0x65, 0x73, 0x74, 0x44, 0x69, 0x73, 0x6b, 0x0d, 0x0a, 0x10, 0x00, 0x01,
            0x00, 0x00, 0x7c, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x31, 0x32, 0x33,
            0x34, 0x46, 0x00, 0x00, 0x41, 0x4e, 0x44, 0x54, 0x6d, 0x62, 0x72, 0x00, 0x02, 0x02, 0x02, 0x1f,
            0xc7, 0x00, 0x00, 0x80, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xa5, 0x01, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x55, 0xaa,
        ];
        buffer[..0x1b8].copy_from_slice(&MBR[..0x1b8]);
        if buffer.len() > 0x1FF {
            buffer[0x1FE] = 0x55;
            buffer[0x1FF] = 0xAA;
        }
    }
    0
}
unsafe fn write_mbr_i386_impl(
    disk: *mut Disk,
    list_part: *const ListPart,
    ro: c_int,
    verbose: c_int,
) -> c_int {
    // SAFETY: contrato C (write_mbr_i386).
    unsafe {
        let sector = sector_size(disk as *const u8);
        if sector < DEFAULT_SECTOR_SIZE as u64 {
            return 0;
        }
        let buffer = malloc(sector as usize) as *mut u8;
        let buffer_org = malloc(sector as usize) as *mut u8;
        if verbose > 0 {
            log_trace(2, c"\nwrite_mbr_i386: starting...\n".as_ptr());
        }
        if disk_pread(disk, buffer_org.cast::<c_void>(), DEFAULT_SECTOR_SIZE, 0) != DEFAULT_SECTOR_SIZE {
            log_error(128, c"\nPartition: Read error\n".as_ptr());
            std::ptr::write_bytes(buffer_org, 0, DEFAULT_SECTOR_SIZE);
        }
        std::ptr::write_bytes(buffer, 0, DEFAULT_SECTOR_SIZE);
        let org = std::slice::from_raw_parts(buffer_org, DEFAULT_SECTOR_SIZE);
        if org[0x1FE] == 0x55 && org[0x1FF] == 0xAA {
            std::ptr::copy_nonoverlapping(buffer_org, buffer, TAB_PART);
            *buffer.add(0x1FE) = 0x55;
            *buffer.add(0x1FF) = 0xAA;
        } else {
            if verbose > 0 {
                log_info(8, c"Store new MBR code\n".as_ptr());
            }
            let bslice = std::slice::from_raw_parts_mut(buffer, DEFAULT_SECTOR_SIZE);
            write_mbr_code_aux_impl(bslice);
        }
        if *buffer == 0x45 && *buffer.add(1) == 0x52 {
            *buffer = 0;
        }
        if *buffer.add(0x1fc) == 0xda && *buffer.add(0x1fd) == 0xbe {
            *buffer.add(0x1fc) = 0;
        }
        let mut el = list_part;
        while !el.is_null() {
            let part = lp_part(el as *const u8);
            let pbase = part as *const u8;
            let status = (pbase.add(PART_STATUS) as *const i32).read_unaligned();
            match status {
                STATUS_PRIM | STATUS_PRIM_BOOT | STATUS_EXT => {
                    let order = (pbase.add(PART_ORDER) as *const u32).read_unaligned();
                    if (1..=4).contains(&order) {
                        let bslice = std::slice::from_raw_parts_mut(buffer, DEFAULT_SECTOR_SIZE);
                        partition2_i386_entry_impl(disk, 0, part, bslice, (order - 1) as usize);
                    }
                }
                STATUS_LOG => {}
                _ => {
                    log_critical(512, c"write_mbr_i386: severe error\n".as_ptr());
                }
            }
            el = lp_next(el as *const u8);
        }
        if verbose > 1 {
            for n in 0..4 {
                let bslice = std::slice::from_raw_parts(buffer, DEFAULT_SECTOR_SIZE);
                log_dos_entry_impl(bslice, n);
            }
            let bslice = std::slice::from_raw_parts(buffer, DEFAULT_SECTOR_SIZE);
            diff_impl(bslice, org);
        }
        if ro == 0 {
            if disk_pwrite(disk, buffer.cast::<c_void>(), DEFAULT_SECTOR_SIZE, 0) != DEFAULT_SECTOR_SIZE {
                libc_free(buffer_org.cast::<c_void>());
                libc_free(buffer.cast::<c_void>());
                return 1;
            }
        }
        libc_free(buffer_org.cast::<c_void>());
        libc_free(buffer.cast::<c_void>());
    }
    0
}
unsafe fn write_all_log_i386_impl(
    disk: *mut Disk,
    list_part: *const ListPart,
    ro: c_int,
    verbose: c_int,
) -> c_int {
    // SAFETY: contrato C (write_all_log_i386).
    unsafe {
        let mut res = 0;
        if verbose > 0 {
            log_trace(2, c"write_all_log_i386: starting...\n".as_ptr());
        }
        let mut pos_ext: *const ListPart = std::ptr::null();
        let mut el = list_part;
        while !el.is_null() {
            let part = lp_part(el as *const u8) as *const u8;
            let status = (part.add(PART_STATUS) as *const i32).read_unaligned();
            if status == STATUS_EXT {
                if port::is_extended(*part.add(PT_I386) as u32) {
                    if !pos_ext.is_null() {
                        log_critical(512, c"write_all_log_i386: pos_ext already defined\n".as_ptr());
                    }
                    pos_ext = el;
                } else {
                    log_critical(512, c"write_all_log_i386: STATUS_EXT with bad part_type\n".as_ptr());
                }
            }
            el = lp_next(el as *const u8);
        }
        if pos_ext.is_null() {
            log_info(8, c"No extended partition\n".as_ptr());
            return 0;
        }
        let sector = sector_size(disk as *const u8);
        let ext_part = lp_part(pos_ext as *const u8) as *const u8;
        let mut current_pos = r64(ext_part, PART_OFFSET);
        let bloc = malloc(504) as *mut u8;
        *bloc.add(PT_I386) = P_EXTENDED;
        let ext_next = lp_next(pos_ext as *const u8);
        let next_is_log = !ext_next.is_null()
            && (lp_part(ext_next as *const u8) as *const u8)
                .add(PART_STATUS)
                .cast::<i32>()
                .read_unaligned()
                == STATUS_LOG;
        if ext_next.is_null() || !next_is_log {
            let mut buffer = [0u8; 512];
            let mut buffer_org = [0u8; 512];
            if verbose > 0 {
                log_info(
                    8,
                    c"write_all_log_i386: CHS: %u/%u/%u,lba=%lu\n".as_ptr(),
                    offset2cylinder(disk, current_pos),
                    offset2head(disk, current_pos),
                    offset2sector(disk, current_pos),
                    current_pos / sector,
                );
            }
            if disk_pread(disk, buffer_org.as_mut_ptr().cast::<c_void>(), 512, current_pos) != 512 {
                buffer_org = [0u8; 512];
            }
            buffer[..TAB_PART].copy_from_slice(&buffer_org[..TAB_PART]);
            buffer[0x1FE] = 0x55;
            buffer[0x1FF] = 0xAA;
            if ro != 0 {
                if verbose > 1 {
                    diff_impl(&buffer, &buffer_org);
                }
            } else if disk_pwrite(disk, buffer.as_ptr().cast::<c_void>(), 512, current_pos) != 512 {
                res = 1;
            }
        } else {
            let mut element = ext_next;
            while !element.is_null() {
                let epart = lp_part(element as *const u8) as *const u8;
                let estatus = (epart.add(PART_STATUS) as *const i32).read_unaligned();
                if estatus != STATUS_LOG {
                    break;
                }
                let mut buffer = [0u8; 512];
                let mut buffer_org = [0u8; 512];
                if verbose > 0 {
                    log_info(
                        8,
                        c"write_all_log_i386: CHS: %u/%u/%u,lba=%lu\n".as_ptr(),
                        offset2cylinder(disk, current_pos),
                        offset2head(disk, current_pos),
                        offset2sector(disk, current_pos),
                        current_pos / sector,
                    );
                }
                if disk_pread(disk, buffer_org.as_mut_ptr().cast::<c_void>(), 512, current_pos) != 512 {
                    buffer_org = [0u8; 512];
                }
                buffer[..TAB_PART].copy_from_slice(&buffer_org[..TAB_PART]);
                buffer[0x1FE] = 0x55;
                buffer[0x1FF] = 0xAA;
                partition2_i386_entry_impl(disk, current_pos, epart as *const Partition, &mut buffer, 0);
                let enext = lp_next(element as *const u8);
                let enext_is_log = !enext.is_null()
                    && (lp_part(enext as *const u8) as *const u8)
                        .add(PART_STATUS)
                        .cast::<i32>()
                        .read_unaligned()
                        == STATUS_LOG;
                if enext_is_log {
                    let npart = lp_part(enext as *const u8) as *const u8;
                    w64(bloc, PART_OFFSET, r64(npart, PART_OFFSET) - sector);
                    let mut nextext_start = [0u8; 16];
                    offset2CHS(disk, r64(bloc, PART_OFFSET), nextext_start.as_mut_ptr() as *mut c_void);
                    let mut nhead = (nextext_start.as_ptr().add(8) as *const u32).read_unaligned();
                    let mut ncyl = (nextext_start.as_ptr().add(0) as *const u32).read_unaligned();
                    let nsec = (nextext_start.as_ptr().add(12) as *const u32).read_unaligned();
                    let (_gc, gheads, gsph) = geom(disk as *const u8);
                    if nsec != gsph {
                        if nhead > 0 {
                            nhead -= 1;
                        } else {
                            nhead = gheads - 1;
                            ncyl = ncyl.wrapping_sub(1);
                        }
                        (nextext_start.as_mut_ptr().add(8) as *mut u32).write_unaligned(nhead);
                        (nextext_start.as_mut_ptr().add(0) as *mut u32).write_unaligned(ncyl);
                    }
                    (nextext_start.as_mut_ptr().add(12) as *mut u32).write_unaligned(1);
                    let next_end = r64(epart, PART_OFFSET) + r64(epart, PART_SIZE) - 1;
                    let log_nextext = |ns: &[u8; 16]| {
                        if verbose > 1 {
                            let c = (ns.as_ptr().add(0) as *const u32).read_unaligned();
                            let h = (ns.as_ptr().add(8) as *const u32).read_unaligned();
                            let s = (ns.as_ptr().add(12) as *const u32).read_unaligned();
                            log_verbose(
                                16,
                                c"nextext_start %lu/%u/%u %lu ? %lu\n".as_ptr(),
                                u64::from(c),
                                h,
                                s,
                                chs2offset_extern(disk, ns.as_ptr() as *const c_void) / sector,
                                next_end / sector,
                            );
                        }
                    };
                    log_nextext(&nextext_start);
                    if chs2offset_extern(disk, nextext_start.as_ptr() as *const c_void) <= next_end {
                        offset2CHS(disk, r64(bloc, PART_OFFSET), nextext_start.as_mut_ptr() as *mut c_void);
                        (nextext_start.as_mut_ptr().add(12) as *mut u32).write_unaligned(1);
                        log_nextext(&nextext_start);
                        if chs2offset_extern(disk, nextext_start.as_ptr() as *const c_void) <= next_end {
                            offset2CHS(disk, r64(bloc, PART_OFFSET), nextext_start.as_mut_ptr() as *mut c_void);
                        }
                    }
                    log_nextext(&nextext_start);
                    w64(bloc, PART_OFFSET, chs2offset_extern(disk, nextext_start.as_ptr() as *const c_void));
                    w64(
                        bloc,
                        PART_SIZE,
                        r64(npart, PART_OFFSET) + r64(npart, PART_SIZE) - r64(bloc, PART_OFFSET),
                    );
                    partition2_i386_entry_impl(disk, r64(ext_part, PART_OFFSET), bloc as *const Partition, &mut buffer, 1);
                }
                if ro != 0 {
                    if verbose > 1 {
                        for j in 0..4 {
                            if p_sys(&buffer, j) != 0 {
                                log_dos_entry_impl(&buffer, j);
                            }
                        }
                        diff_impl(&buffer, &buffer_org);
                    }
                } else if disk_pwrite(disk, buffer.as_ptr().cast::<c_void>(), 512, current_pos) != 512 {
                    res = 1;
                }
                current_pos = r64(bloc, PART_OFFSET);
                element = enext;
            }
        }
        libc_free(bloc.cast::<c_void>());
        res
    }
}
unsafe fn read_part_i386_impl(
    disk: *mut Disk,
    verbose: c_int,
    saveheader: c_int,
) -> *mut ListPart {
    // SAFETY: contrato C (read_part_i386).
    unsafe {
        let sector = sector_size(disk as *const u8);
        let buffer = malloc(sector as usize) as *mut u8;
        if buffer.is_null() {
            return std::ptr::null_mut();
        }
        screen_buffer_reset();
        if disk_pread(disk, buffer.cast::<c_void>(), sector as usize, 0) != sector as usize {
            screen_buffer_add(c"\nPartition: Read error\n".as_ptr());
            libc_free(buffer.cast::<c_void>());
            return std::ptr::null_mut();
        }
        let mut geometry = [0u8; 16];
        let slice = std::slice::from_raw_parts(buffer, 512);
        if get_geometry_from_i386mbr_impl(slice, verbose, geometry.as_mut_ptr() as *mut c_void) != 0 {
            screen_buffer_add(c"\nPartition sector doesn't have the endmark 0xAA55\n".as_ptr());
            libc_free(buffer.cast::<c_void>());
            return std::ptr::null_mut();
        }
        let mut new_list: *mut ListPart = std::ptr::null_mut();
        for n in 0..4 {
            let sys = p_sys(slice, n);
            let status = if matches!(sys, P_EXTENDX | P_EXTENDED | P_LINUXEXTENDX) {
                STATUS_EXT
            } else {
                STATUS_PRIM
            };
            if sys != P_NO_OS {
                let mut insert_error: c_int = 0;
                let new_part = partition_new(arch_i386_addr());
                i386_entry2partition_impl(
                    disk,
                    0,
                    new_part,
                    slice,
                    n,
                    status,
                    (n + 1) as u32,
                    verbose,
                    saveheader,
                );
                if verbose > 1 {
                    log_dos_entry_impl(slice, n);
                }
                aff_part_buffer(1 | 2, disk, new_part);
                let ecode = (new_part as *const u8).add(PART_ERRCODE).cast::<i32>().read_unaligned();
                if ecode != BAD_NOERR {
                    screen_buffer_add(
                        c"%s\n".as_ptr(),
                        errmsg_i386_entry2partition_impl(ecode),
                    );
                }
                new_list = insert_new_partition(new_list, new_part, 0, &mut insert_error);
                if insert_error > 0 {
                    libc_free(new_part.cast::<c_void>());
                }
            }
        }
        test_mbr_data_impl(new_list);
        test_mbr_over_impl(disk, new_list);
        new_list = get_ext_data_i386_impl(disk, new_list, verbose, saveheader);
        get_geometry_from_list_part(disk, new_list, verbose);
        libc_free(buffer.cast::<c_void>());
        new_list
    }
}
unsafe fn arch_i386_addr() -> *const c_void {
    #[cfg(feature = "shadow")]
    {
        std::ptr::addr_of!(rust_anything_arch_i386_obj) as *const c_void
    }
    #[cfg(not(feature = "shadow"))]
    {
        std::ptr::addr_of!(arch_i386) as *const c_void
    }
}
/// `recover_i386_logical` (`src/parti386.c`).
/// # Safety (C ABI): disk/buffer/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn recover_i386_logical_impl(
    disk: *mut Disk,
    buffer: *const c_void,
    partition: *mut Partition,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let slice = std::slice::from_raw_parts(buffer as *const u8, 512);
        let arch = ((partition as *const u8).add(PART_ARCH) as *const usize).read_unaligned();
        if arch != arch_i386_addr() as usize {
            return 1;
        }
        let mut n = 0usize;
        if port::is_extended(p_sys(slice, 0) as u32) {
            n = 1;
        }
        match p_sys(slice, n) {
            P_12FAT | P_16FAT | P_16FATBD | P_16FATBD_LBA | P_NTFS | P_32FAT | P_32FAT_LBA => {}
            _ => return 1,
        }
        let off = r64(partition as *const u8, PART_OFFSET);
        if off == 0 {
            return 1;
        }
        i386_entry2partition_impl(disk, off, partition, slice, n, STATUS_DELETED, 0, 0, 0);
        wu32(partition as *mut u8, PART_ORDER, NO_ORDER);
    }
    0
}
/// `parti386_can_be_ext` (`src/parti386.c`).
/// # Safety (C ABI): disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn parti386_can_be_ext_impl_pub(
    disk: *const Disk,
    partition: *const Partition,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { parti386_can_be_ext_impl(disk, partition) }
}
unsafe fn set_next_status_i386_impl(disk: *const Disk, partition: *mut Partition) {
    // SAFETY: contrato C.
    unsafe {
        let base = partition as *mut u8;
        let status = (base.add(PART_STATUS) as *const i32).read_unaligned();
        let next = match status {
            STATUS_PRIM_BOOT => {
                if parti386_can_be_ext_impl(disk, partition) != 0 {
                    STATUS_LOG
                } else {
                    STATUS_DELETED
                }
            }
            STATUS_LOG => STATUS_DELETED,
            STATUS_DELETED => STATUS_PRIM,
            _ => STATUS_PRIM_BOOT,
        };
        w32(base, PART_STATUS, next);
    }
}
unsafe fn set_prev_status_i386_impl(disk: *const Disk, partition: *mut Partition) {
    // SAFETY: contrato C.
    unsafe {
        let base = partition as *mut u8;
        let status = (base.add(PART_STATUS) as *const i32).read_unaligned();
        let prev = match status {
            STATUS_DELETED => {
                if parti386_can_be_ext_impl(disk, partition) != 0 {
                    STATUS_LOG
                } else {
                    STATUS_PRIM_BOOT
                }
            }
            STATUS_LOG => STATUS_PRIM_BOOT,
            STATUS_PRIM_BOOT => STATUS_PRIM,
            _ => STATUS_DELETED,
        };
        w32(base, PART_STATUS, prev);
    }
}
/// `init_part_order_i386` (estatica; expuesta para el harness).
/// # Safety (C ABI): lista valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_part_order_i386_impl(
    _disk: *const Disk,
    list_part: *mut ListPart,
) -> *mut ListPart {
    // SAFETY: contrato C.
    unsafe {
        let mut nbr_log = 0u32;
        let mut nbr_prim = 0u32;
        let mut el = list_part;
        while !el.is_null() {
            let part = lp_part(el as *const u8) as *const u8;
            let status = (part.add(PART_STATUS) as *const i32).read_unaligned();
            match status {
                STATUS_PRIM | STATUS_PRIM_BOOT | STATUS_EXT => {
                    nbr_prim += 1;
                    wu32(part as *mut u8, PART_ORDER, nbr_prim);
                }
                STATUS_LOG => {
                    nbr_log += 1;
                    wu32(part as *mut u8, PART_ORDER, nbr_log + 4);
                }
                _ => {
                    log_critical(512, c"init_part_order_i386: severe error\n".as_ptr());
                }
            }
            el = lp_next(el as *const u8);
        }
        list_part
    }
}
/// `write_part_i386` (estatica; expuesta para el harness).
/// # Safety (C ABI): disk/lista validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn write_part_i386_impl(
    disk: *mut Disk,
    list_part: *const ListPart,
    ro: c_int,
    verbose: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let mut res = 0;
        res += write_mbr_i386_impl(disk, list_part, ro, verbose);
        res += write_all_log_i386_impl(disk, list_part, ro, verbose);
        disk_sync(disk);
        res
    }
}
/// `write_MBR_code_i386` (estatica; expuesta para el harness).
/// # Safety (C ABI): disk valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn write_MBR_code_i386_impl(disk: *mut Disk) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let mut buffer = [0u8; 512];
        if disk_pread(disk, buffer.as_mut_ptr().cast::<c_void>(), 512, 0) != 512 {
            log_error(128, c"\nPartition: Read error\n".as_ptr());
            buffer = [0u8; 512];
        }
        write_mbr_code_aux_impl(&mut buffer);
        if disk_pwrite(disk, buffer.as_ptr().cast::<c_void>(), 512, 0) != 512 {
            return 1;
        }
        disk_sync(disk);
    }
    0
}
/// `erase_list_part_i386` (estatica; expuesta para el harness).
/// # Safety (C ABI): disk valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn erase_list_part_i386_impl(disk: *mut Disk) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let sector = sector_size(disk as *const u8);
        let mut buffer = [0u8; 512];
        if disk_pread(disk, buffer.as_mut_ptr().cast::<c_void>(), 512, 0) != 512 {
            log_error(128, c"\nPartition: Read error\n".as_ptr());
            buffer = [0u8; 512];
        }
        for b in &mut buffer[TAB_PART..TAB_PART + 0x40] {
            *b = 0;
        }
        if buffer[0] == 0x45 && buffer[1] == 0x52 {
            buffer[0] = 0;
        }
        if buffer[0x1fc] == 0xda && buffer[0x1fd] == 0xbe {
            buffer[0x1fc] = 0;
        }
        if disk_pwrite(disk, buffer.as_ptr().cast::<c_void>(), 512, 0) != 512 {
            return 1;
        }
        {
            let xbox = malloc(0x800) as *mut u8;
            if disk_pread(disk, xbox.cast::<c_void>(), 0x800, 0) == 0x800 {
                if std::slice::from_raw_parts(xbox, 0x800)[0x600..0x604] == *b"BRFR" {
                    let xslice = std::slice::from_raw_parts_mut(xbox, 0x800);
                    for b in &mut xslice[0x600..0x600 + 4] {
                        *b = 0;
                    }
                    disk_pwrite(disk, xbox.cast::<c_void>(), 0x800, 0);
                }
            }
            libc_free(xbox.cast::<c_void>());
        }
        {
            let gpt = malloc(sector as usize) as *mut u8;
            if disk_pread(disk, gpt.cast::<c_void>(), sector as usize, sector) == sector as usize {
                if std::slice::from_raw_parts(gpt, 8)[..8] == *b"EFI PART" {
                    let gslice = std::slice::from_raw_parts_mut(gpt, sector as usize);
                    for b in &mut gslice[..8] {
                        *b = 0;
                    }
                    disk_pwrite(disk, gpt.cast::<c_void>(), sector as usize, sector);
                }
            }
            libc_free(gpt.cast::<c_void>());
        }
        disk_sync(disk);
    }
    0
}
/// `add_partition_i386_cli` (`src/parti386.c`).
/// # Safety (C ABI): disk/lista/cmd validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn add_partition_i386_cli_impl(
    disk: *mut Disk,
    list_part: *mut ListPart,
    current_cmd: *mut *mut c_char,
) -> *mut ListPart {
    // SAFETY: contrato C.
    unsafe {
        let (_gc, gheads, gsph) = geom(disk as *const u8);
        let gcyl = geom(disk as *const u8).0;
        let mut start_cyl: u64 = 0;
        let mut start_head: u64 = 0;
        let mut start_sect: u64 = 1;
        let mut end_cyl: u64 = gcyl - 1;
        let mut end_head: u64 = u64::from(gheads - 1);
        let mut end_sect: u64 = u64::from(gsph);
        let new_part = partition_new(arch_i386_addr());
        loop {
            skip_comma_in_command(current_cmd);
            if check_command(current_cmd, c"c,".as_ptr(), 2) == 0 {
                start_cyl = ask_number_cli(
                    current_cmd,
                    start_cyl,
                    0,
                    gcyl - 1,
                    c"Enter the starting cylinder ".as_ptr(),
                );
            } else if check_command(current_cmd, c"h,".as_ptr(), 2) == 0 {
                start_head = ask_number_cli(
                    current_cmd,
                    start_head,
                    0,
                    u64::from(gheads - 1),
                    c"Enter the starting head ".as_ptr(),
                );
            } else if check_command(current_cmd, c"s,".as_ptr(), 2) == 0 {
                start_sect = ask_number_cli(
                    current_cmd,
                    start_sect,
                    1,
                    u64::from(gsph),
                    c"Enter the starting sector ".as_ptr(),
                );
            } else if check_command(current_cmd, c"C,".as_ptr(), 2) == 0 {
                end_cyl = ask_number_cli(
                    current_cmd,
                    end_cyl,
                    start_cyl,
                    gcyl - 1,
                    c"Enter the ending cylinder ".as_ptr(),
                );
            } else if check_command(current_cmd, c"H,".as_ptr(), 2) == 0 {
                end_head = ask_number_cli(
                    current_cmd,
                    end_head,
                    0,
                    u64::from(gheads - 1),
                    c"Enter the ending head ".as_ptr(),
                );
            } else if check_command(current_cmd, c"S,".as_ptr(), 2) == 0 {
                end_sect = ask_number_cli(
                    current_cmd,
                    end_sect,
                    1,
                    u64::from(gsph - 1),
                    c"Enter the ending sector ".as_ptr(),
                );
            } else if check_command(current_cmd, c"T,".as_ptr(), 2) == 0 {
                change_part_type_cli(disk, new_part, current_cmd);
            } else {
                let mut end_chs = [0u8; 16];
                (end_chs.as_mut_ptr().add(0) as *mut u32).write_unaligned(end_cyl as u32);
                (end_chs.as_mut_ptr().add(8) as *mut u32).write_unaligned(end_head as u32);
                (end_chs.as_mut_ptr().add(12) as *mut u32).write_unaligned(end_sect as u32);
                let end_off = c_h_s2offset_local(disk, end_cyl as u32, end_head as u32, end_sect as u32);
                let base = new_part as *mut u8;
                if end_off > r64(base, PART_OFFSET)
                    && r64(base, PART_OFFSET) > 0
                    && *base.add(PT_I386) != P_NO_OS
                {
                    let mut insert_error: c_int = 0;
                    let new_list = insert_new_partition(list_part, new_part, 0, &mut insert_error);
                    if insert_error > 0 {
                        libc_free(new_part.cast::<c_void>());
                        return new_list;
                    }
                    if test_structure_i386_impl(list_part) == 0 {
                        if parti386_can_be_ext_impl(disk, new_part) != 0 {
                            w32(base, PART_STATUS, STATUS_LOG);
                            if test_structure_i386_impl(new_list) == 0 {
                                return new_list;
                            }
                        }
                        w32(base, PART_STATUS, STATUS_PRIM_BOOT);
                        if test_structure_i386_impl(new_list) == 0 {
                            return new_list;
                        }
                        w32(base, PART_STATUS, STATUS_PRIM);
                        if test_structure_i386_impl(new_list) == 0 {
                            return new_list;
                        }
                    }
                    w32(base, PART_STATUS, STATUS_DELETED);
                    return new_list;
                } else {
                    libc_free(new_part.cast::<c_void>());
                    return list_part;
                }
            }
        }
    }
}
/// `set_part_type_i386` (estatica; expuesta para el harness).
/// # Safety (C ABI): partition valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn set_part_type_i386_impl(
    partition: *mut Partition,
    part_type: c_uint,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        if port::set_part_type_ok(part_type) {
            *((partition as *mut u8).add(PT_I386)) = part_type as u8;
            return 0;
        }
    }
    1
}
/// `is_part_known_i386` (estatica; expuesta para el harness).
/// # Safety (C ABI): partition valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_part_known_i386_impl(partition: *const Partition) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        if port::is_part_known(*(partition as *const u8).add(PT_I386) as u32) { 1 } else { 0 }
    }
}
/// `get_partition_typename_i386` (estatica; expuesta para el harness).
/// # Safety (C ABI): partition valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_partition_typename_i386_impl(
    partition: *const Partition,
) -> *const c_char {
    // SAFETY: contrato C.
    unsafe {
        let t = *(partition as *const u8).add(PT_I386) as u32;
        typename_from_table(t)
    }
}
/// `get_partition_typename_i386_aux` (estatica; expuesta para el harness).
/// # Safety (C ABI): puro.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_partition_typename_i386_aux_impl(
    part_type: c_uint,
) -> *const c_char {
    typename_from_table(part_type)
}
unsafe fn typename_from_table(part_type: u32) -> *const c_char {
    // SAFETY: literales C estaticos de la tabla.
    unsafe {
        for (t, name) in port::I386_SYS_TYPES {
            if *t == part_type {
                return match *name {
                    "No partition" => c"No partition".as_ptr(),
                    "FAT12" => c"FAT12".as_ptr(),
                    "XENIX root" => c"XENIX root".as_ptr(),
                    "XENIX /usr" => c"XENIX /usr".as_ptr(),
                    "FAT16 <32M" => c"FAT16 <32M".as_ptr(),
                    "extended" => c"extended".as_ptr(),
                    "FAT16 >32M" => c"FAT16 >32M".as_ptr(),
                    "HPFS - NTFS" => c"HPFS - NTFS".as_ptr(),
                    "AIX data" => c"AIX data".as_ptr(),
                    "OS/2 Boot Manager" => c"OS/2 Boot Manager".as_ptr(),
                    "FAT32" => c"FAT32".as_ptr(),
                    "FAT32 LBA" => c"FAT32 LBA".as_ptr(),
                    "FAT16 LBA" => c"FAT16 LBA".as_ptr(),
                    "extended LBA" => c"extended LBA".as_ptr(),
                    "OPUS" => c"OPUS".as_ptr(),
                    "hid. FAT12" => c"hid. FAT12".as_ptr(),
                    "Compaq Diagnostics" => c"Compaq Diagnostics".as_ptr(),
                    "hid. FAT16 <32M" => c"hid. FAT16 <32M".as_ptr(),
                    "hid. FAT16 >32M" => c"hid. FAT16 >32M".as_ptr(),
                    "hid. HPFS/NTFS" => c"hid. HPFS/NTFS".as_ptr(),
                    "AST swap" => c"AST swap".as_ptr(),
                    "Willowtech Photon" => c"Willowtech Photon".as_ptr(),
                    "hid. FAT32" => c"hid. FAT32".as_ptr(),
                    "hid. FAT32 LBA" => c"hid. FAT32 LBA".as_ptr(),
                    "hid. FAT16 LBA" => c"hid. FAT16 LBA".as_ptr(),
                    "Willowsoft OFS1" => c"Willowsoft OFS1".as_ptr(),
                    "NEC MS-DOS 3.x" => c"NEC MS-DOS 3.x".as_ptr(),
                    "Windows RE(store)" => c"Windows RE(store)".as_ptr(),
                    "Theos" => c"Theos".as_ptr(),
                    "PMagic recovery" => c"PMagic recovery".as_ptr(),
                    "VENIX 80286" => c"VENIX 80286".as_ptr(),
                    "PPC PReP Boot" => c"PPC PReP Boot".as_ptr(),
                    "W2K Dynamic/SFS" => c"W2K Dynamic/SFS".as_ptr(),
                    "OnTrack DM RO" => c"OnTrack DM RO".as_ptr(),
                    "OnTrack DM RW-NOVEL" => c"OnTrack DM RW-NOVEL".as_ptr(),
                    "CP/M-Microport V/386" => c"CP/M-Microport V/386".as_ptr(),
                    "OnTrack DM WO ???" => c"OnTrack DM WO ???".as_ptr(),
                    "OnTrack DM DDO" => c"OnTrack DM DDO".as_ptr(),
                    "EZ-Drive" => c"EZ-Drive".as_ptr(),
                    "GoldenBow VFeature" => c"GoldenBow VFeature".as_ptr(),
                    "SpeedStor" => c"SpeedStor".as_ptr(),
                    "Unixware, HURD, SCO" => c"Unixware, HURD, SCO".as_ptr(),
                    "NetWare 286" => c"NetWare 286".as_ptr(),
                    "NetWare 3.11+" => c"NetWare 3.11+".as_ptr(),
                    "Novell" => c"Novell".as_ptr(),
                    "DiskSecure MB" => c"DiskSecure MB".as_ptr(),
                    "PC/IX" => c"PC/IX".as_ptr(),
                    "Minix v1.1-1.4a" => c"Minix v1.1-1.4a".as_ptr(),
                    "Minix / old Linux" => c"Minix / old Linux".as_ptr(),
                    "Linux Swap" => c"Linux Swap".as_ptr(),
                    "Linux" => c"Linux".as_ptr(),
                    "Linux extended" => c"Linux extended".as_ptr(),
                    "NT FAT16 V/S set" => c"NT FAT16 V/S set".as_ptr(),
                    "HPFS FT mirror-V/S set" => c"HPFS FT mirror-V/S set".as_ptr(),
                    "Linux LVM" => c"Linux LVM".as_ptr(),
                    "Amoeba" => c"Amoeba".as_ptr(),
                    "Amoeba bad block" => c"Amoeba bad block".as_ptr(),
                    "NoteBIOS save2disk" => c"NoteBIOS save2disk".as_ptr(),
                    "FreeBSD" => c"FreeBSD".as_ptr(),
                    "OpenBSD" => c"OpenBSD".as_ptr(),
                    "Darwin UFS" => c"Darwin UFS".as_ptr(),
                    "NetBSD" => c"NetBSD".as_ptr(),
                    "Darwin boot" => c"Darwin boot".as_ptr(),
                    "HFS" => c"HFS".as_ptr(),
                    "BSDI" => c"BSDI".as_ptr(),
                    "BSDI swap" => c"BSDI swap".as_ptr(),
                    "Acronis" => c"Acronis".as_ptr(),
                    "Solaris boot" => c"Solaris boot".as_ptr(),
                    "Solaris" => c"Solaris".as_ptr(),
                    "secured FAT12" => c"secured FAT12".as_ptr(),
                    "secured FAT16" => c"secured FAT16".as_ptr(),
                    "sec. Huge-bad FAT16" => c"sec. Huge-bad FAT16".as_ptr(),
                    "Syrinx Boot-bad NTFS" => c"Syrinx Boot-bad NTFS".as_ptr(),
                    "CP/M-86" => c"CP/M-86".as_ptr(),
                    "CP/M" => c"CP/M".as_ptr(),
                    "Dell Utility" => c"Dell Utility".as_ptr(),
                    "SpeedStor FAT12 ext" => c"SpeedStor FAT12 ext".as_ptr(),
                    "DOS RO" => c"DOS RO".as_ptr(),
                    "SpeedStor FAT16 ext" => c"SpeedStor FAT16 ext".as_ptr(),
                    "Boot (BLS)" => c"Boot (BLS)".as_ptr(),
                    "BeFS" => c"BeFS".as_ptr(),
                    "EFI GPT" => c"EFI GPT".as_ptr(),
                    "EFI (FAT-12/16/32)" => c"EFI (FAT-12/16/32)".as_ptr(),
                    "Linux/PA-RISC boot" => c"Linux/PA-RISC boot".as_ptr(),
                    "Storage Dimensions" => c"Storage Dimensions".as_ptr(),
                    "DOS secondary" => c"DOS secondary".as_ptr(),
                    "VMFS" => c"VMFS".as_ptr(),
                    "Linux RAID" => c"Linux RAID".as_ptr(),
                    "LANstep" => c"LANstep".as_ptr(),
                    "Xenix bad block" => c"Xenix bad block".as_ptr(),
                    _ => std::ptr::null(),
                };
            }
        }
        std::ptr::null()
    }
}
/// `get_part_type_i386` (estatica; expuesta para el harness).
/// # Safety (C ABI): partition valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_part_type_i386_impl(partition: *const Partition) -> c_uint {
    // SAFETY: contrato C.
    unsafe { *(partition as *const u8).add(PT_I386) as c_uint }
}
/// `check_part_i386` (estatica; expuesta para el harness).
/// # Safety (C ABI): disk/partition validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_part_i386_impl_pub(
    disk: *mut Disk,
    verbose: c_int,
    partition: *mut Partition,
    saveheader: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { check_part_i386_impl(disk, verbose, partition, saveheader) }
}
/// `get_geometry_from_i386mbr` (estatica; expuesta para el harness).
/// # Safety (C ABI): buffer/geometry validos (512 bytes).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_geometry_from_i386mbr_impl_pub(
    buffer: *const c_void,
    verbose: c_int,
    geometry: *mut c_void,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let slice = std::slice::from_raw_parts(buffer as *const u8, 512);
        get_geometry_from_i386mbr_impl(slice, verbose, geometry)
    }
}

/// `struct arch_fnct_t` de 144 bytes (misma tabla que batch108).
// SAFETY: punteros a literales C estaticos.
unsafe impl Sync for ArchFnct {}
#[repr(C)]
pub struct ArchFnct {
    pub part_name: *const c_char,
    pub part_name_option: *const c_char,
    pub msg_part_type: *const c_char,
    pub read_part: Option<unsafe extern "C" fn(*mut Disk, c_int, c_int) -> *mut ListPart>,
    pub write_part:
        Option<unsafe extern "C" fn(*const Disk, *const ListPart, c_int, c_int) -> c_int>,
    pub init_part_order: Option<unsafe extern "C" fn(*const Disk, *mut ListPart) -> *mut ListPart>,
    pub get_geometry_from_mbr: Option<unsafe extern "C" fn(*const u8, c_int, *mut c_void) -> c_int>,
    pub check_part: Option<unsafe extern "C" fn(*mut Disk, c_int, *mut Partition, c_int) -> c_int>,
    pub write_MBR_code: Option<unsafe extern "C" fn(*mut Disk) -> c_int>,
    pub set_prev_status: Option<unsafe extern "C" fn(*const Disk, *mut Partition)>,
    pub set_next_status: Option<unsafe extern "C" fn(*const Disk, *mut Partition)>,
    pub test_structure: Option<unsafe extern "C" fn(*const ListPart) -> c_int>,
    pub get_part_type: Option<unsafe extern "C" fn(*const Partition) -> c_uint>,
    pub set_part_type: Option<unsafe extern "C" fn(*mut Partition, c_uint) -> c_int>,
    pub init_structure: Option<unsafe extern "C" fn(*const Disk, *mut ListPart, c_int)>,
    pub erase_list_part: Option<unsafe extern "C" fn(*mut Disk) -> c_int>,
    pub get_partition_typename: Option<unsafe extern "C" fn(*const Partition) -> *const c_char>,
    pub is_part_known: Option<unsafe extern "C" fn(*const Partition) -> c_int>,
}

/// Wrapper C-ABI para set_next/prev_status (arch vtable).
/// # Safety (C ABI): partition valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn set_next_status_i386_wrap(_disk: *const Disk, partition: *mut Partition) {
    // SAFETY: contrato C.
    unsafe { set_next_status_i386_impl(_disk, partition) }
}
/// Wrapper C-ABI para set_prev_status (arch vtable).
/// # Safety (C ABI): partition valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn set_prev_status_i386_wrap(disk: *const Disk, partition: *mut Partition) {
    // SAFETY: contrato C.
    unsafe { set_prev_status_i386_impl(disk, partition) }
}
/// Wrapper C-ABI para test_structure (arch vtable).
/// # Safety (C ABI): lista valida.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn test_structure_i386_wrap(list: *const ListPart) -> c_int {
    // SAFETY: contrato C.
    unsafe { test_structure_i386_impl(list) }
}
/// Wrapper C-ABI para init_structure (arch vtable).
/// # Safety (C ABI): disk/lista validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_structure_i386_wrap(disk: *const Disk, list: *mut ListPart, verbose: c_int) {
    // SAFETY: contrato C.
    unsafe { init_structure_i386_impl(disk, list, verbose) }
}
/// Wrapper C-ABI para get_geometry_from_mbr (arch vtable).
/// # Safety (C ABI): buffer/geometry validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_geometry_from_mbr_wrap(buffer: *const u8, verbose: c_int, geometry: *mut c_void) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let slice = std::slice::from_raw_parts(buffer, 512);
        get_geometry_from_i386mbr_impl(slice, verbose, geometry)
    }
}

/// Wrapper C-ABI para read_part (arch vtable).
/// # Safety (C ABI): disk valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn read_part_i386_wrap(disk: *mut Disk, verbose: c_int, saveheader: c_int) -> *mut ListPart {
    // SAFETY: contrato C.
    unsafe { read_part_i386_impl(disk, verbose, saveheader) }
}
/// Wrapper C-ABI para write_part (arch vtable, disk const en la C).
/// # Safety (C ABI): disk/lista validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn write_part_i386_wrap(disk: *const Disk, list_part: *const ListPart, ro: c_int, verbose: c_int) -> c_int {
    // SAFETY: contrato C.
    unsafe { write_part_i386_impl(disk as *mut Disk, list_part, ro, verbose) }
}

/// `arch_i386` (`src/parti386.c`).
#[cfg(not(feature = "shadow"))]
#[unsafe(no_mangle)]
pub static arch_i386: ArchFnct = ArchFnct {
    part_name: c"Intel".as_ptr(),
    part_name_option: c"partition_i386".as_ptr(),
    msg_part_type: c"*Primary bootable  P=Primary  L=Logical  E=Extended  D=Deleted".as_ptr(),
    read_part: Some(read_part_i386_wrap),
    write_part: Some(write_part_i386_wrap),
    init_part_order: Some(init_part_order_i386_impl),
    get_geometry_from_mbr: Some(get_geometry_from_mbr_wrap),
    check_part: Some(check_part_i386_impl_pub),
    write_MBR_code: Some(write_MBR_code_i386_impl),
    set_prev_status: Some(set_prev_status_i386_wrap),
    set_next_status: Some(set_next_status_i386_wrap),
    test_structure: Some(test_structure_i386_wrap),
    get_part_type: Some(get_part_type_i386_impl),
    set_part_type: Some(set_part_type_i386_impl),
    init_structure: Some(init_structure_i386_wrap),
    erase_list_part: Some(erase_list_part_i386_impl),
    get_partition_typename: Some(get_partition_typename_i386_impl),
    is_part_known: Some(is_part_known_i386_impl),
};
/// Shadow del objeto arch para el harness.
#[cfg(feature = "shadow")]
#[unsafe(no_mangle)]
pub static rust_anything_arch_i386_obj: ArchFnct = ArchFnct {
    part_name: c"Intel".as_ptr(),
    part_name_option: c"partition_i386".as_ptr(),
    msg_part_type: c"*Primary bootable  P=Primary  L=Logical  E=Extended  D=Deleted".as_ptr(),
    read_part: Some(read_part_i386_wrap),
    write_part: Some(write_part_i386_wrap),
    init_part_order: Some(init_part_order_i386_impl),
    get_geometry_from_mbr: Some(get_geometry_from_mbr_wrap),
    check_part: Some(check_part_i386_impl_pub),
    write_MBR_code: Some(write_MBR_code_i386_impl),
    set_prev_status: Some(set_prev_status_i386_wrap),
    set_next_status: Some(set_next_status_i386_wrap),
    test_structure: Some(test_structure_i386_wrap),
    get_part_type: Some(get_part_type_i386_impl),
    set_part_type: Some(set_part_type_i386_impl),
    init_structure: Some(init_structure_i386_wrap),
    erase_list_part: Some(erase_list_part_i386_impl),
    get_partition_typename: Some(get_partition_typename_i386_impl),
    is_part_known: Some(is_part_known_i386_impl),
};

// Getters para el harness shadow.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_read_part_i386() -> unsafe extern "C" fn(*mut Disk, c_int, c_int) -> *mut ListPart {
    read_part_i386_wrap
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_write_part_i386() -> unsafe extern "C" fn(*const Disk, *const ListPart, c_int, c_int) -> c_int {
    write_part_i386_wrap
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_init_part_order_i386() -> unsafe extern "C" fn(*const Disk, *mut ListPart) -> *mut ListPart {
    init_part_order_i386_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_get_geometry_from_i386mbr() -> unsafe extern "C" fn(*const c_void, c_int, *mut c_void) -> c_int {
    get_geometry_from_i386mbr_impl_pub
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_check_part_i386() -> unsafe extern "C" fn(*mut Disk, c_int, *mut Partition, c_int) -> c_int {
    check_part_i386_impl_pub
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_write_MBR_code_i386() -> unsafe extern "C" fn(*mut Disk) -> c_int {
    write_MBR_code_i386_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_test_structure_i386() -> unsafe extern "C" fn(*const ListPart) -> c_int {
    test_structure_i386_wrap
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_get_part_type_i386() -> unsafe extern "C" fn(*const Partition) -> c_uint {
    get_part_type_i386_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_set_part_type_i386() -> unsafe extern "C" fn(*mut Partition, c_uint) -> c_int {
    set_part_type_i386_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_erase_list_part_i386() -> unsafe extern "C" fn(*mut Disk) -> c_int {
    erase_list_part_i386_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_get_partition_typename_i386() -> unsafe extern "C" fn(*const Partition) -> *const c_char {
    get_partition_typename_i386_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_get_partition_typename_i386_aux() -> unsafe extern "C" fn(c_uint) -> *const c_char {
    get_partition_typename_i386_aux_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_is_part_known_i386() -> unsafe extern "C" fn(*const Partition) -> c_int {
    is_part_known_i386_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_recover_i386_logical() -> unsafe extern "C" fn(*mut Disk, *const c_void, *mut Partition) -> c_int {
    recover_i386_logical_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_parti386_can_be_ext() -> unsafe extern "C" fn(*const Disk, *const Partition) -> c_int {
    parti386_can_be_ext_impl_pub
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_add_partition_i386_cli() -> unsafe extern "C" fn(*mut Disk, *mut ListPart, *mut *mut c_char) -> *mut ListPart {
    add_partition_i386_cli_impl
}
