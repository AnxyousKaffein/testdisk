//! C ABI de `exfat_dir.c`, escrita a mano (mismo patron que
//! `batch125-rs`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.
//!
//! Variante compilada del arbol (HAVE_ICONV=1): la
//! conversion UTF-16LE->UTF-8 usa iconv_open/iconv/
//! iconv_close de libc igual que la C.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Disk = c_void;
pub type Partition = c_void;
pub type DirData = c_void;
pub type FileInfo = c_void;

const DD_CURDIR: usize = 8;
const DD_INODE: usize = 1032;
const DD_VERBOSE: usize = 1040;
const DD_PARAM: usize = 1044;
const DD_CAPA: usize = 1048;
const DD_GET_DIR: usize = 1056;
const DD_COPY_FILE: usize = 1064;
const DD_CLOSE: usize = 1072;
const DD_LOCAL_DIR: usize = 1080;
const DD_PRIVATE: usize = 1088;
const FI_NAME: usize = 16;
const FI_INO: usize = 24;
const FI_MODE: usize = 28;
const FI_UID: usize = 32;
const FI_GID: usize = 36;
const FI_SIZE: usize = 40;
const FI_ATIME: usize = 48;
const FI_MTIME: usize = 56;
const FI_CTIME: usize = 64;
const FI_STATUS: usize = 72;
const PART_UPART: usize = 476;
const PART_OFFSET: usize = 384;
const DISK_PREAD_FN: usize = 336;
const DISK_SECTOR_SIZE: usize = 472;
const SB_OEM: usize = 3;
const SB_FAT_BLK: usize = 80;
const SB_CLUS_BLK: usize = 88;
const SB_TOT_CLUS: usize = 92;
const SB_ROOTDIR: usize = 96;
const SB_BLKBITS: usize = 108;
const SB_CLUSBITS: usize = 109;
const SB_SIG: usize = 510;
const FLAG_LIST_DELETED: u32 = 1;
const CAPA_LIST_DELETED: u32 = 1;
const FILE_STATUS_DELETED: u32 = 1;
const CP_OK: i32 = 0;
const CP_CREATE_FAILED: i32 = -2;
const CP_NOSPACE: i32 = -5;
const NBR_CLUSTER_MAX: usize = 30;
const METHOD_FOLLOW: i32 = 0;
const METHOD_NEXT_FREE: i32 = 1;
const METHOD_NEXT: i32 = 2;

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_error(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_critical(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_trace(level: c_uint, fmt: *const c_char, ...);
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn memcpy(dst: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    fn memset(s: *mut c_void, c: c_int, n: usize) -> *mut c_void;
    fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> c_int;
    fn strlen(s: *const c_char) -> usize;
    fn strcpy(dst: *mut c_char, src: *const c_char) -> *mut c_char;
    fn strncpy(dst: *mut c_char, src: *const c_char, n: usize) -> *mut c_char;
    fn strerror(errnum: c_int) -> *mut c_char;
    fn __errno_location() -> *mut c_int;
    fn iconv_open(tocode: *const c_char, fromcode: *const c_char) -> *mut c_void;
    fn iconv(cd: *mut c_void, inbuf: *mut *const c_char, inbytesleft: *mut usize, outbuf: *mut *mut c_char, outbytesleft: *mut usize) -> usize;
    fn iconv_close(cd: *mut c_void) -> c_int;
    fn exfat_read_cluster(disk: *mut Disk, partition: *const Partition, header: *const c_void, buffer: *mut c_void, cluster: c_uint) -> c_int;
    fn date_dos2unix(date: u16, time: u16) -> i64;
    fn set_secwest();
    fn set_date(pathname: *const c_char, actime: i64, modtime: i64) -> c_int;
    fn fopen_local(localfilename: *mut *mut c_char, localroot: *const c_char, filename: *const c_char) -> *mut c_void;
    fn fwrite(ptr: *const c_void, size: usize, nmemb: usize, stream: *mut c_void) -> usize;
    fn fclose(stream: *mut c_void) -> c_int;
}

type PreadFn = unsafe extern "C" fn(*mut Disk, *mut c_void, c_uint, u64) -> c_int;
type ExfatDirFn = unsafe extern "C" fn(*mut Disk, *const Partition, *mut DirData, u64, *mut FileInfo) -> c_int;
type ExfatCopyFn = unsafe extern "C" fn(*mut Disk, *const Partition, *mut DirData, *const FileInfo) -> c_int;
type ExfatCloseFn = unsafe extern "C" fn(*mut DirData);

unsafe fn errno_val() -> c_int {
    // SAFETY: errno TLS.
    unsafe { *__errno_location() }
}
unsafe fn disk_pread(disk: *mut Disk, buf: *mut c_void, size: usize, off: u64) -> usize {
    // SAFETY: contrato C.
    unsafe {
        let base = disk as *const u8;
        let fp = (base.add(DISK_PREAD_FN) as *const PreadFn).read_unaligned();
        let r = fp(disk, buf, size as c_uint, off);
        if r < 0 { 0 } else { r as usize }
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
unsafe fn le16_at(b: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([b.get(off).copied().unwrap_or(0), b.get(off + 1).copied().unwrap_or(0)])
}
unsafe fn le32_at(b: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([
        b.get(off).copied().unwrap_or(0),
        b.get(off + 1).copied().unwrap_or(0),
        b.get(off + 2).copied().unwrap_or(0),
        b.get(off + 3).copied().unwrap_or(0),
    ])
}
unsafe fn le64_at(b: &[u8], off: usize) -> u64 {
    let mut a = [0u8; 8];
    for i in 0..8 {
        a[i] = b.get(off + i).copied().unwrap_or(0);
    }
    u64::from_le_bytes(a)
}
unsafe fn set_ptr(p: *mut u8, off: usize, v: usize) {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *mut usize).write_unaligned(v) }
}
unsafe fn get_ptr(p: *const u8, off: usize) -> usize {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const usize).read_unaligned() }
}
unsafe fn exfat_ucstoutf8_impl(
    cd: *mut c_void,
    ins: *const u8,
    ins_len: u32,
    outs: *mut *mut c_char,
    outs_len: u32,
) -> c_int {
    // SAFETY: contrato C (exfat_ucstoutf8 estatica).
    unsafe {
        if cd as isize == -1 {
            return -1;
        }
        let mut inp = ins as *const c_char;
        let mut outp = *outs;
        let mut inb_left = ins_len as usize;
        let mut outb_left = (outs_len - 1) as usize;
        let r = iconv(cd, &mut inp, &mut inb_left, &mut outp, &mut outb_left);
        if r == usize::MAX {
            log_error(128, c"exfat_ucstoutf8: iconv failed %s\n".as_ptr(), strerror(errno_val()));
            return -1;
        }
        *outp = 0;
        *outs = outp;
        0
    }
}
unsafe fn exfat_get_next_cluster_impl(
    disk: *mut Disk,
    partition: *const Partition,
    offset: u64,
    cluster: c_uint,
) -> c_uint {
    // SAFETY: contrato C (exfat_get_next_cluster estatica).
    unsafe {
        let sector = r64(disk as *const u8, DISK_SECTOR_SIZE) as usize;
        let buffer = malloc(sector) as *mut u8;
        if buffer.is_null() {
            return 0;
        }
        let offset_s = (cluster as u64) / (sector as u64 / 4);
        let offset_o = ((cluster as u64) % (sector as u64 / 4)) as usize;
        let off = r64(partition as *const u8, PART_OFFSET) + offset + offset_s * sector as u64;
        if disk_pread(disk, buffer.cast::<c_void>(), sector, off) != sector {
            log_error(128, c"exfat_get_next_cluster read error\n".as_ptr());
            libc_free(buffer.cast::<c_void>());
            return 0;
        }
        let bytes = std::slice::from_raw_parts(buffer, sector);
        let next_cluster = le32_at(bytes, offset_o * 4);
        libc_free(buffer.cast::<c_void>());
        next_cluster
    }
}
/// `dir_exfat_aux` (estatica; expuesta para el harness).
/// # Safety (C ABI): buffer/dir_data/dir_list validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dir_exfat_aux_impl(
    buffer: *const u8,
    size: c_uint,
    dir_data: *const DirData,
    dir_list: *mut FileInfo,
) -> c_int {
    // SAFETY: contrato C (dir_exfat_aux estatica, variante HAVE_ICONV).
    unsafe {
        let buf = std::slice::from_raw_parts(buffer, size as usize);
        let ls = get_ptr(dir_data as *const u8, DD_PRIVATE) as *const u8;
        let cd = if ls.is_null() { std::ptr::null_mut() } else { get_ptr(ls, 8) as *mut c_void };
        let param = (dir_data as *const u8).add(DD_PARAM).cast::<u32>().read_unaligned();
        let mut current_file: *mut u8 = std::ptr::null_mut();
        let mut sec_count: u32 = 0;
        let mut offset: usize = 0;
        while offset < size as usize {
            let first = buf[offset];
            if first & 0x80 == 0 && param & FLAG_LIST_DELETED != FLAG_LIST_DELETED {
                offset += 0x20;
                continue;
            }
            if first & 0x7f == 0x05 {
                let new_file = malloc(80) as *mut u8;
                if new_file.is_null() {
                    return -1;
                }
                std::ptr::write_bytes(new_file, 0, 80);
                sec_count = buf[offset + 1] as u32;
                let name_buf = malloc(512) as *mut c_char;
                if name_buf.is_null() {
                    libc_free(new_file.cast::<c_void>());
                    return -1;
                }
                *name_buf = 0;
                set_ptr(new_file, FI_NAME, name_buf as usize);
                wu32(new_file, FI_INO, 0);
                let attr = le16_at(buf, offset + 4);
                wu32(new_file, FI_MODE, port::exfat_mkmode(attr) & !0o022);
                wu32(new_file, FI_UID, 0);
                wu32(new_file, FI_GID, 0);
                w64(new_file, FI_SIZE, 0);
                let atime = date_dos2unix(le16_at(buf, offset + 18), le16_at(buf, offset + 16));
                let ctime = date_dos2unix(le16_at(buf, offset + 10), le16_at(buf, offset + 8));
                let mtime = date_dos2unix(le16_at(buf, offset + 14), le16_at(buf, offset + 12));
                w64(new_file, FI_ATIME, atime as u64);
                w64(new_file, FI_CTIME, ctime as u64);
                w64(new_file, FI_MTIME, mtime as u64);
                wi32(new_file, FI_STATUS, if first & 0x80 == 0x80 { 0 } else { FILE_STATUS_DELETED as i32 });
                current_file = new_file;
                // td_list_add_tail
                let head = (dir_list as *mut u8).add(0);
                let prev = (head.add(8) as *const usize).read_unaligned() as *mut u8;
                (new_file.add(0) as *mut usize).write_unaligned(head as usize);
                (new_file.add(8) as *mut usize).write_unaligned(prev as usize);
                (head.add(8) as *mut usize).write_unaligned(new_file as usize);
                (prev.add(0) as *mut usize).write_unaligned(new_file as usize);
            } else if sec_count > 0 && !current_file.is_null() {
                if first & 0x7f == 0x40 {
                    w64(current_file, FI_SIZE, le64_at(buf, offset + 24));
                    wu32(current_file, FI_INO, le32_at(buf, offset + 20));
                } else if first & 0x7f == 0x41 {
                    let name_ptr = get_ptr(current_file, FI_NAME) as *mut c_char;
                    let mut j = 0usize;
                    while j < 255 && *name_ptr.add(j) != 0 {
                        j += 1;
                    }
                    let mut i = 2usize;
                    while i < 32 && (buf[offset + i] != 0 || buf[offset + i + 1] != 0) {
                        i += 2;
                    }
                    i -= 2;
                    let mut outs = name_ptr.add(j);
                    if exfat_ucstoutf8_impl(cd, buf.as_ptr().add(offset + 2), i as u32, &mut outs, (512 - j) as u32) < 0 {
                        let mut jj = j;
                        let mut k = 2usize;
                        while k < 32 {
                            *name_ptr.add(jj) = buf[offset + k] as c_char;
                            jj += 1;
                            k += 2;
                        }
                        *name_ptr.add(jj) = 0;
                    }
                }
                sec_count -= 1;
            }
            offset += 0x20;
        }
        0
    }
}
unsafe fn exfat_dir_impl(
    disk: *mut Disk,
    partition: *const Partition,
    dir_data: *mut DirData,
    first_cluster: u64,
    dir_list: *mut FileInfo,
) -> c_int {
    // SAFETY: contrato C (exfat_dir estatica).
    unsafe {
        let ls = get_ptr(dir_data as *const u8, DD_PRIVATE) as *const u8;
        let header = get_ptr(ls, 0) as *const u8;
        let hdr = std::slice::from_raw_parts(header, 512);
        let cluster_shift = hdr[SB_CLUSBITS] as u32 + hdr[SB_BLKBITS] as u32;
        let cluster_size = 1usize << cluster_shift;
        let buffer_dir = malloc(NBR_CLUSTER_MAX * cluster_size) as *mut u8;
        if buffer_dir.is_null() {
            return -1;
        }
        memset(buffer_dir.cast::<c_void>(), 0, NBR_CLUSTER_MAX << cluster_shift);
        let total_clusters = le32_at(hdr, SB_TOT_CLUS);
        let mut exfat_meth: i32 = METHOD_FOLLOW;
        let start_exfat1 = (le32_at(hdr, SB_FAT_BLK) as u64) << hdr[SB_BLKBITS];
        let mut cluster: u32 = if first_cluster < 2 { le32_at(hdr, SB_ROOTDIR) } else { first_cluster as u32 };
        let mut nbr_cluster: u32 = 0;
        let mut stop = 0;
        while !port::is_eoc(cluster) && cluster >= 2 && nbr_cluster < NBR_CLUSTER_MAX as u32 && stop == 0 {
            let dst = buffer_dir.add((nbr_cluster as usize) << cluster_shift);
            if exfat_read_cluster(disk, partition, header as *const c_void, dst.cast::<c_void>(), cluster) != (1 << cluster_shift) as c_int {
                log_error(128, c"exFAT: Can't read directory cluster.\n".as_ptr());
                stop = 1;
            }
            if stop == 0 {
                if exfat_meth == METHOD_FOLLOW {
                    let next_cluster = exfat_get_next_cluster_impl(disk, partition, start_exfat1, cluster);
                    if (next_cluster >= 2 && next_cluster <= total_clusters) || port::is_eoc(next_cluster) {
                        cluster = next_cluster;
                    } else if next_cluster == 0 {
                        cluster = 0;
                    } else {
                        exfat_meth = METHOD_NEXT;
                    }
                }
                if exfat_meth == METHOD_NEXT {
                    cluster += 1;
                }
                nbr_cluster += 1;
            }
        }
        if nbr_cluster > 0 {
            dir_exfat_aux_impl(buffer_dir, (nbr_cluster << cluster_shift) as c_uint, dir_data, dir_list);
        }
        libc_free(buffer_dir.cast::<c_void>());
        0
    }
}
unsafe fn exfat_copy_impl(
    disk: *mut Disk,
    partition: *const Partition,
    dir_data: *mut DirData,
    file: *const FileInfo,
) -> c_int {
    // SAFETY: contrato C (exfat_copy estatica).
    unsafe {
        let ls = get_ptr(dir_data as *const u8, DD_PRIVATE) as *const u8;
        let header = get_ptr(ls, 0) as *const u8;
        let hdr = std::slice::from_raw_parts(header, 512);
        let cluster_shift = hdr[SB_CLUSBITS] as u32 + hdr[SB_BLKBITS] as u32;
        let cluster_size = 1usize << cluster_shift;
        let buffer_file = malloc(cluster_size) as *mut u8;
        if buffer_file.is_null() {
            return CP_CREATE_FAILED;
        }
        let mut cluster = rd_u32(file as *const u8, FI_INO);
        let mut file_size = r64(file as *const u8, FI_SIZE);
        let mut exfat_meth: i32 = METHOD_FOLLOW;
        let start_exfat1 = (le32_at(hdr, SB_FAT_BLK) as u64) << hdr[SB_BLKBITS];
        let total_clusters = le32_at(hdr, SB_TOT_CLUS) as u64;
        let local_dir = get_ptr(dir_data as *const u8, DD_LOCAL_DIR) as *const c_char;
        let cur_dir = (dir_data as *const u8).add(DD_CURDIR) as *const c_char;
        let mut new_file: *mut c_char = std::ptr::null_mut();
        let f_out = fopen_local(&mut new_file, local_dir, cur_dir);
        if f_out.is_null() {
            log_critical(512, c"Can't create file %s: \n".as_ptr(), new_file);
            libc_free(new_file.cast::<c_void>());
            libc_free(buffer_file.cast::<c_void>());
            return CP_CREATE_FAILED;
        }
        log_trace(
            2,
            c"exfat_copy dst=%s first_cluster=%u (%llu) size=%lu\n".as_ptr(),
            new_file,
            cluster,
            (((cluster as u64 - 2) << hdr[SB_CLUSBITS]) + le32_at(hdr, SB_CLUS_BLK) as u64),
            file_size,
        );
        while cluster >= 2 && cluster as u64 <= total_clusters && file_size > 0 {
            let mut toread = cluster_size as u64;
            if toread > file_size {
                toread = file_size;
            }
            if exfat_read_cluster(disk, partition, header as *const c_void, buffer_file.cast::<c_void>(), cluster) < toread as c_int {
                log_error(128, c"exfat_copy: Can't read cluster %u.\n".as_ptr(), cluster);
            }
            if fwrite(buffer_file as *const c_void, 1, toread as usize, f_out) != toread as usize {
                log_error(128, c"exfat_copy: no space left on destination.\n".as_ptr());
                fclose(f_out);
                set_date(new_file, r64(file as *const u8, FI_ATIME) as i64, r64(file as *const u8, FI_MTIME) as i64);
                libc_free(new_file.cast::<c_void>());
                libc_free(buffer_file.cast::<c_void>());
                return CP_NOSPACE;
            }
            file_size -= toread;
            if file_size > 0 {
                if exfat_meth == METHOD_FOLLOW {
                    let next_cluster = exfat_get_next_cluster_impl(disk, partition, start_exfat1, cluster);
                    if next_cluster >= 2 && next_cluster as u64 <= total_clusters {
                        cluster = next_cluster;
                    } else if cluster == rd_u32(file as *const u8, FI_INO) && next_cluster == 0 {
                        exfat_meth = METHOD_NEXT_FREE;
                    } else {
                        exfat_meth = METHOD_NEXT;
                    }
                }
                if exfat_meth == METHOD_NEXT {
                    cluster += 1;
                } else if exfat_meth == METHOD_NEXT_FREE {
                    while {
                        cluster += 1;
                        (cluster as u64) < total_clusters
                            && exfat_get_next_cluster_impl(disk, partition, start_exfat1, cluster) != 0
                    } {}
                }
            }
        }
        fclose(f_out);
        set_date(new_file, r64(file as *const u8, FI_ATIME) as i64, r64(file as *const u8, FI_MTIME) as i64);
        libc_free(new_file.cast::<c_void>());
        libc_free(buffer_file.cast::<c_void>());
        CP_OK
    }
}
/// Wrapper C-ABI para exfat_dir (campo get_dir).
/// # Safety (C ABI): contrato C.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn exfat_dir_wrap(
    disk: *mut Disk,
    partition: *const Partition,
    dir_data: *mut DirData,
    first_cluster: u64,
    dir_list: *mut FileInfo,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { exfat_dir_impl(disk, partition, dir_data, first_cluster, dir_list) }
}
/// Wrapper C-ABI para exfat_copy (campo copy_file).
/// # Safety (C ABI): contrato C.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn exfat_copy_wrap(
    disk: *mut Disk,
    partition: *const Partition,
    dir_data: *mut DirData,
    file: *const FileInfo,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { exfat_copy_impl(disk, partition, dir_data, file) }
}
unsafe fn dir_partition_exfat_close_impl(dir_data: *mut DirData) {
    // SAFETY: contrato C (dir_partition_exfat_close estatica).
    unsafe {
        let ls = get_ptr(dir_data as *const u8, DD_PRIVATE) as *mut u8;
        if ls.is_null() {
            return;
        }
        let boot = get_ptr(ls, 0);
        if boot != 0 {
            libc_free(boot as *mut c_void);
        }
        let cd = get_ptr(ls, 8);
        if cd as isize != -1 && cd != 0 {
            iconv_close(cd as *mut c_void);
        }
        libc_free(ls.cast::<c_void>());
    }
}
/// Wrapper C-ABI para dir_partition_exfat_close (campo close).
/// # Safety (C ABI): contrato C.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dir_partition_exfat_close_wrap(dir_data: *mut DirData) {
    // SAFETY: contrato C.
    unsafe { dir_partition_exfat_close_impl(dir_data) }
}
/// `dir_partition_exfat_init` (`src/exfat_dir.c`).
/// # Safety (C ABI): disk/partition/dir_data validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dir_partition_exfat_init_impl(
    disk: *mut Disk,
    partition: *const Partition,
    dir_data: *mut DirData,
    verbose: c_int,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        set_secwest();
        let header = malloc(0x200) as *mut u8;
        if header.is_null() {
            return -1;
        }
        if disk_pread(disk, header.cast::<c_void>(), 0x200, r64(partition as *const u8, PART_OFFSET)) != 0x200 {
            log_error(128, c"Can't read exFAT boot sector.\n".as_ptr());
            libc_free(header.cast::<c_void>());
            return -1;
        }
        let hdr = std::slice::from_raw_parts(header, 512);
        if le16_at(hdr, SB_SIG) != 0xAA55 || &hdr[SB_OEM..SB_OEM + 8] != b"EXFAT   " {
            log_error(128, c"Not an exFAT boot sector.\n".as_ptr());
            libc_free(header.cast::<c_void>());
            return -1;
        }
        let ls = malloc(16) as *mut u8;
        if ls.is_null() {
            libc_free(header.cast::<c_void>());
            return -1;
        }
        std::ptr::write_bytes(ls, 0, 16);
        set_ptr(ls, 0, header as usize);
        let cd = iconv_open(c"UTF-8".as_ptr(), c"UTF-16LE".as_ptr());
        if cd as isize == -1 {
            log_error(128, c"dir_partition_exfat_init: iconv_open failed\n".as_ptr());
        }
        set_ptr(ls, 8, cd as usize);
        let dd = dir_data as *mut u8;
        strncpy(dd.add(DD_CURDIR) as *mut c_char, c"/".as_ptr(), 1024);
        w64(dd, DD_INODE, 0);
        wu32(dd, DD_PARAM, FLAG_LIST_DELETED);
        wi32(dd, DD_VERBOSE, verbose);
        wu32(dd, DD_CAPA, CAPA_LIST_DELETED);
        set_ptr(dd, DD_COPY_FILE, exfat_copy_wrap as usize);
        set_ptr(dd, DD_CLOSE, dir_partition_exfat_close_wrap as usize);
        set_ptr(dd, DD_LOCAL_DIR, 0);
        set_ptr(dd, DD_PRIVATE, ls as usize);
        set_ptr(dd, DD_GET_DIR, exfat_dir_wrap as usize);
        0
    }
}

// Getters para el harness shadow.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_dir_exfat_aux() -> unsafe extern "C" fn(*const u8, c_uint, *const DirData, *mut FileInfo) -> c_int {
    dir_exfat_aux_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_dir_partition_exfat_init() -> unsafe extern "C" fn(*mut Disk, *const Partition, *mut DirData, c_int) -> c_int {
    dir_partition_exfat_init_impl
}
