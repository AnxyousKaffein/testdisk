//! C ABI del bloque geometry/fatp/partauto/io_redir,
//! escrita a mano (mismo patron que `batch97-rs`). Todo el
//! `unsafe` vive en este fichero; `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

/// Tipos opacos C (solo direcciones).
pub type Disk = c_void;
pub type Partition = c_void;
pub type ListPart = c_void;
pub type AllocData = c_void;

const DISK_GEOM: usize = 256;
const DISK_SIZE: usize = 280;
const DISK_REAL_SIZE: usize = 392;
const DISK_DESCRIPTION: usize = 320;
const DISK_PREAD_FN: usize = 336;
const DISK_PWRITE_FN: usize = 344;
const DISK_CLEAN_FN: usize = 360;
const DISK_ARCH: usize = 368;
const DISK_ARCH_AUTO: usize = 376;
const DISK_DATA: usize = 384;
const DISK_WRITE_USED: usize = 456;
const DISK_UNIT: usize = 468;
const DISK_SECTOR_SIZE: usize = 472;
const GEOM_CYL: usize = 0;
const GEOM_HEADS: usize = 8;
const GEOM_SPH: usize = 12;
const PART_UPART: usize = 476;
const PART_OFFSET: usize = 384;
const ARCH_READ_PART: usize = 24;
const ARCH_PART_NAME: usize = 0;
const LIST_PART_PTR: usize = 0;
const LIST_NEXT: usize = 16;

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_info(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_error(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "log_redirect"]
    fn log_critical(level: c_uint, fmt: *const c_char, ...);
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn del_search_space(list: *mut AllocData, start: u64, end: u64);
    fn check_command(cmd: *mut *mut c_char, needle: *const c_char, len: usize) -> c_int;
    fn skip_comma_in_command(cmd: *mut *mut c_char);
    fn get_int_from_command(cmd: *mut *mut c_char) -> c_int;
    fn autoset_unit(disk: *mut Disk);
    fn log_set_levels(levels: c_uint) -> c_uint;
    fn part_free_list(list: *mut ListPart);
    fn arch_none();
    fn arch_gpt();
    fn arch_humax();
    fn arch_i386();
    fn arch_mac();
    fn arch_sun();
    fn arch_xbox();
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
unsafe fn w64(p: *mut u8, off: usize, v: u64) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut u64, v) }
}
unsafe fn wu32(p: *mut u8, off: usize, v: u32) {
    // SAFETY: offsets medidos.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut u32, v) }
}
unsafe fn r64(p: *const u8, off: usize) -> u64 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const u64).read_unaligned() }
}
unsafe fn disk_description(disk: *const Disk) -> *const c_char {
    // SAFETY: contrato C (disk->description fn ptr @320).
    unsafe {
        let base = disk as *const u8;
        let fp = (base.add(DISK_DESCRIPTION) as *const usize).read_unaligned();
        if fp == 0 {
            return std::ptr::null();
        }
        let f: unsafe extern "C" fn(*const Disk) -> *const c_char = std::mem::transmute(fp);
        f(disk)
    }
}
unsafe fn geom_of(disk: *const u8) -> (u64, u32, u32) {
    // SAFETY: offsets medidos.
    unsafe {
        let cyl = r64(disk, DISK_GEOM + GEOM_CYL);
        let heads = (disk.add(DISK_GEOM + GEOM_HEADS) as *const u32).read_unaligned();
        let sph = (disk.add(DISK_GEOM + GEOM_SPH) as *const u32).read_unaligned();
        (cyl, heads, sph)
    }
}

// ---------------------------------------------------------------------------
// geometry.c
// ---------------------------------------------------------------------------
/// `set_cylinders_from_size_up` (`src/geometry.c`).
/// # Safety (C ABI): disk valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn set_cylinders_from_size_up_impl(disk: *mut Disk) {
    // SAFETY: contrato C.
    unsafe {
        let base = disk as *mut u8;
        let disk_size = r64(base, DISK_SIZE);
        let sector = r64(base, DISK_SECTOR_SIZE);
        let (_, heads, sph) = geom_of(base);
        // La formula C divide por (sph*heads): con 0 el C hace div-by-zero (SIGFPE);
        // aqui se replica el resultado via helper con guarda 0 -> 0 cylinders.
        let cyl = port::cylinders_from_size_up(disk_size, sector, heads, sph);
        w64(base, DISK_GEOM + GEOM_CYL, cyl);
    }
}
/// `change_sector_size` (`src/geometry.c`).
/// # Safety (C ABI): disk valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn change_sector_size_impl(
    disk: *mut Disk,
    cyl_modified: c_int,
    sector_size: c_uint,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        if port::sector_size_ok(sector_size) {
            w64(disk as *mut u8, DISK_SECTOR_SIZE, u64::from(sector_size));
            if cyl_modified == 0 {
                set_cylinders_from_size_up_impl(disk);
            }
            return 0;
        }
    }
    1
}
unsafe fn disk_size_recompute(base: *mut u8) {
    // SAFETY: contrato C.
    unsafe {
        let (cyl, heads, sph) = geom_of(base);
        w64(
            base,
            DISK_SIZE,
            cyl * u64::from(heads) * u64::from(sph) * r64(base, DISK_SECTOR_SIZE),
        );
    }
}
/// `change_geometry_cli` (`src/geometry.c`).
/// # Safety (C ABI): disk/cmd validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn change_geometry_cli_impl(
    disk: *mut Disk,
    current_cmd: *mut *mut c_char,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        if (*current_cmd).is_null() {
            return 0;
        }
        let base = disk as *mut u8;
        log_info(
            8,
            c"Current geometry\n%s sector_size=%u\n".as_ptr(),
            disk_description(disk),
            r64(base, DISK_SECTOR_SIZE) as u32,
        );
        let mut done = false;
        let mut cyl_modified = false;
        let mut geo_modified: i32 = 0;
        while !done {
            skip_comma_in_command(current_cmd);
            if check_command(current_cmd, c"C,".as_ptr(), 2) == 0 {
                let tmp = get_int_from_command(current_cmd);
                if tmp > 0 {
                    w64(base, DISK_GEOM + GEOM_CYL, tmp as u64);
                    cyl_modified = true;
                    if geo_modified == 0 {
                        geo_modified = 1;
                    }
                } else {
                    log_error(128, c"Illegal cylinders value\n".as_ptr());
                }
            } else if check_command(current_cmd, c"H,".as_ptr(), 2) == 0 {
                let tmp = get_int_from_command(current_cmd);
                if tmp > 0 && tmp <= 255 {
                    (base.add(DISK_GEOM + GEOM_HEADS) as *mut u32).write_unaligned(tmp as u32);
                    if geo_modified == 0 {
                        geo_modified = 1;
                    }
                    if !cyl_modified {
                        set_cylinders_from_size_up_impl(disk);
                    }
                } else {
                    log_error(128, c"Illegal heads value\n".as_ptr());
                }
            } else if check_command(current_cmd, c"S,".as_ptr(), 2) == 0 {
                let tmp = get_int_from_command(current_cmd);
                if tmp > 0 {
                    (base.add(DISK_GEOM + GEOM_SPH) as *mut u32).write_unaligned(tmp as u32);
                    if geo_modified == 0 {
                        geo_modified = 1;
                    }
                    if !cyl_modified {
                        set_cylinders_from_size_up_impl(disk);
                    }
                } else {
                    log_error(128, c"Illegal sectors value\n".as_ptr());
                }
            } else if check_command(current_cmd, c"N,".as_ptr(), 2) == 0 {
                let tmp = get_int_from_command(current_cmd);
                if change_sector_size_impl(disk, cyl_modified as c_int, tmp as c_uint) == 0 {
                    geo_modified = 2;
                } else {
                    log_error(128, c"Illegal sector size\n".as_ptr());
                }
            } else {
                done = true;
            }
            if cyl_modified {
                disk_size_recompute(base);
            }
        }
        if geo_modified != 0 {
            disk_size_recompute(base);
            log_info(
                8,
                c"New geometry\n%s sector_size=%u\n".as_ptr(),
                disk_description(disk),
                r64(base, DISK_SECTOR_SIZE) as u32,
            );
            autoset_unit(disk);
            if geo_modified == 2 {
                return 1;
            }
        }
    }
    0
}

// ---------------------------------------------------------------------------
// fatp.c
// ---------------------------------------------------------------------------
unsafe fn fat_remove_range(
    disk: *mut Disk,
    partition: *const Partition,
    list: *mut AllocData,
    fat_offset: u64,
    no_of_cluster: u64,
    start_data: u64,
    cluster_size: u64,
    sector_size: u64,
    kind: u32, // 12/16/32
) {
    // SAFETY: contrato C (fat{12,16,32}_remove_used_space unificados).
    unsafe {
        let part_off = r64(partition as *const u8, PART_OFFSET);
        let hd_offset0 = part_off + fat_offset * sector_size;
        let mut start_free: u64 = 0;
        let mut end_free: u64 = 0;
        log_info(2, match kind {
            12 => c"fat12_remove_used_space\n".as_ptr(),
            16 => c"fat16_remove_used_space\n".as_ptr(),
            _ => c"fat32_remove_used_space\n".as_ptr(),
        });
        let bufsize = if kind == 12 { 2 * sector_size } else { sector_size } as usize;
        let buffer = malloc(bufsize);
        if buffer.is_null() {
            return;
        }
        // del_search_space(part, part + start_data*sector - 1)
        del_search_space(
            list,
            part_off,
            part_off + start_data * sector_size - 1,
        );
        let mut hd_offset = hd_offset0;
        let mut offset_s_prev: u64 = 0;
        let disk_sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
        for cluster in 2..=(no_of_cluster + 1) {
            let used: bool = match kind {
                12 => {
                    let offset_s = (cluster + cluster / 2) / disk_sector;
                    let offset_o = ((cluster + cluster / 2) % disk_sector) as usize;
                    if offset_s != offset_s_prev || cluster == 2 {
                        offset_s_prev = offset_s;
                        let _ = disk_pread(
                            disk,
                            buffer,
                            bufsize,
                            hd_offset + offset_s * disk_sector,
                        );
                    }
                    let raw = u16::from_le_bytes([
                        *(buffer as *const u8).add(offset_o),
                        *(buffer as *const u8).add(offset_o + 1),
                    ]);
                    let next = if cluster & 1 != 0 {
                        (raw >> 4) as u64
                    } else {
                        (raw & 0x0fff) as u64
                    };
                    next != 0
                }
                16 => {
                    let offset_o = (cluster % (sector_size / 2)) as usize;
                    if offset_o == 0 || cluster == 2 {
                        let _ = disk_pread(disk, buffer, sector_size as usize, hd_offset);
                        hd_offset += sector_size;
                    }
                    let v = u16::from_le_bytes([
                        *(buffer as *const u8).add(offset_o * 2),
                        *(buffer as *const u8).add(offset_o * 2 + 1),
                    ]);
                    v != 0
                }
                _ => {
                    let offset_o = (cluster % (sector_size / 4)) as usize;
                    if offset_o == 0 || cluster == 2 {
                        let _ = disk_pread(disk, buffer, sector_size as usize, hd_offset);
                        hd_offset += sector_size;
                    }
                    let v = u32::from_le_bytes([
                        *(buffer as *const u8).add(offset_o * 4),
                        *(buffer as *const u8).add(offset_o * 4 + 1),
                        *(buffer as *const u8).add(offset_o * 4 + 2),
                        *(buffer as *const u8).add(offset_o * 4 + 3),
                    ]);
                    (v & 0xffff_fff) != 0
                }
            };
            if used {
                let coff = part_off + (start_data + (cluster - 2) * cluster_size) * sector_size;
                if end_free + 1 == coff {
                    end_free += cluster_size * sector_size;
                } else {
                    if start_free != end_free {
                        del_search_space(list, start_free, end_free);
                    }
                    start_free = coff;
                    end_free = start_free + cluster_size * sector_size - 1;
                }
            }
        }
        libc_free(buffer);
        if start_free != end_free {
            del_search_space(list, start_free, end_free);
        }
    }
}
/// `fat_remove_used_space` (`src/fatp.c`).
/// # Safety (C ABI): disk/partition/lista validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fat_remove_used_space_impl(
    disk: *mut Disk,
    partition: *const Partition,
    list: *mut AllocData,
) -> c_uint {
    // SAFETY: contrato C.
    unsafe {
        let disk_sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
        let buf = malloc(3 * disk_sector as usize);
        if buf.is_null() {
            return 0;
        }
        let part_off = r64(partition as *const u8, PART_OFFSET);
        if disk_pread(disk, buf, 3 * disk_sector as usize, part_off)
            != 3 * disk_sector as usize
        {
            libc_free(buf);
            return 0;
        }
        let slice = std::slice::from_raw_parts(buf as *const u8, 3 * disk_sector as usize);
        let Some(params) = port::fat_params(slice) else {
            libc_free(buf);
            return 0;
        };
        let upart = (partition as *const u8)
            .add(PART_UPART)
            .cast::<i32>()
            .read_unaligned();
        let kind = match upart {
            10 => 12,
            11 => 16,
            12 => 32,
            _ => 0,
        };
        if kind != 0 {
            fat_remove_range(
                disk,
                partition,
                list,
                params.start_fat1,
                params.no_of_cluster,
                params.start_data,
                u64::from(params.sectors_per_cluster),
                u64::from(params.sector_size),
                kind,
            );
        }
        let res = params.sectors_per_cluster * params.sector_size;
        libc_free(buf);
        res
    }
}

// ---------------------------------------------------------------------------
// io_redir.c
// ---------------------------------------------------------------------------
struct RedirNode {
    org_offset: u64,
    new_offset: u64,
    size: u32,
    mem: *const c_void,
    prev: *mut RedirNode,
    next: *mut RedirNode,
}
struct RedirInfo {
    disk_car: *mut Disk,
    list_redir: *mut RedirNode,
}

unsafe fn redir_pread(
    disk: *mut Disk,
    buffer: *mut c_void,
    count: c_uint,
    offset: u64,
) -> c_int {
    // SAFETY: contrato C (io_redir_pread).
    unsafe {
        let data = (disk as *mut u8).add(DISK_DATA).cast::<*mut RedirInfo>().read_unaligned();
        let mut current_offset = offset;
        let mut current_count = count;
        let mut buf = buffer as *mut u8;
        while current_count != 0 {
            let mut cur = (*data).list_redir;
            while !cur.is_null()
                && !((*cur).org_offset <= offset
                    && offset < (*cur).org_offset + u64::from((*cur).size))
            {
                cur = (*cur).next;
            }
            let read_size: u32;
            let res: i32;
            if !cur.is_null() {
                let node = &*cur;
                if node.org_offset > current_offset {
                    read_size = (node.org_offset - current_offset) as u32;
                    res = disk_pread((*data).disk_car, buf.cast::<c_void>(), read_size as usize, current_offset) as i32;
                    current_count -= read_size;
                    current_offset += u64::from(read_size);
                    buf = buf.add(read_size as usize);
                } else {
                    read_size = u32::min(current_count, node.size);
                    if !node.mem.is_null() {
                        std::ptr::copy_nonoverlapping(
                            (node.mem as *const u8).add((current_offset - node.org_offset) as usize),
                            buf,
                            read_size as usize,
                        );
                        res = read_size as i32;
                    } else {
                        res = disk_pread(
                            (*data).disk_car,
                            buf.cast::<c_void>(),
                            read_size as usize,
                            node.new_offset + current_offset - node.org_offset,
                        ) as i32;
                    }
                }
            } else {
                read_size = current_count;
                res = disk_pread((*data).disk_car, buf.cast::<c_void>(), read_size as usize, current_offset) as i32;
            }
            if res as u32 != read_size {
                return res;
            }
            current_count -= read_size;
            current_offset += u64::from(read_size);
            buf = buf.add(read_size as usize);
        }
        count as c_int
    }
}
unsafe fn redir_clean(disk: *mut Disk) {
    // SAFETY: contrato C (io_redir_clean).
    unsafe {
        let data_ptr = (disk as *mut u8).add(DISK_DATA).cast::<*mut RedirInfo>().read_unaligned();
        if !data_ptr.is_null() {
            let data = &*data_ptr;
            let old = data.disk_car;
            let clean_fp = (old as *const u8).add(DISK_CLEAN_FN).cast::<usize>().read_unaligned();
            if clean_fp != 0 {
                let f: unsafe extern "C" fn(*mut Disk) = std::mem::transmute(clean_fp);
                f(old);
            }
            libc_free(old.cast::<c_void>());
            libc_free(data_ptr.cast::<c_void>());
            (disk as *mut u8).add(DISK_DATA).cast::<usize>().write_unaligned(0);
        }
    }
}
/// `io_redir_add_redir` (`src/io_redir.c`).
/// # Safety (C ABI): disk valido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn io_redir_add_redir_impl(
    disk: *mut Disk,
    org_offset: u64,
    size: c_uint,
    new_offset: u64,
    mem: *const c_void,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let cur_pread = (disk as *const u8).add(DISK_PREAD_FN).cast::<usize>().read_unaligned();
        let mine = redir_pread as *const () as usize;
        if cur_pread != mine {
            let data = malloc(std::mem::size_of::<RedirInfo>()) as *mut RedirInfo;
            let old = malloc(480) as *mut Disk;
            if data.is_null() || old.is_null() {
                return 1;
            }
            std::ptr::copy_nonoverlapping(disk as *const u8, old as *mut u8, 480);
            (*data).disk_car = old;
            (*data).list_redir = std::ptr::null_mut();
            (disk as *mut u8).add(DISK_WRITE_USED).cast::<u32>().write_unaligned(0);
            (disk as *mut u8).add(DISK_DATA).cast::<*mut RedirInfo>().write_unaligned(data);
            // description/pwrite desde old_disk_car
            let desc = (old as *const u8).add(DISK_DESCRIPTION).cast::<usize>().read_unaligned();
            (disk as *mut u8).add(DISK_DESCRIPTION).cast::<usize>().write_unaligned(desc);
            let pw = (old as *const u8).add(DISK_PWRITE_FN).cast::<usize>().read_unaligned();
            (disk as *mut u8).add(DISK_PWRITE_FN).cast::<usize>().write_unaligned(pw);
            (disk as *mut u8).add(DISK_PREAD_FN).cast::<usize>().write_unaligned(mine);
            let clean_addr = redir_clean as *const () as usize;
            (disk as *mut u8).add(DISK_CLEAN_FN).cast::<usize>().write_unaligned(clean_addr);
        }
        let data = (disk as *mut u8).add(DISK_DATA).cast::<*mut RedirInfo>().read_unaligned();
        let mut prev: *mut RedirNode = std::ptr::null_mut();
        let mut cur = (*data).list_redir;
        while !cur.is_null() && org_offset < (*cur).org_offset + u64::from((*cur).size) {
            prev = cur;
            cur = (*cur).next;
        }
        if !cur.is_null() && org_offset >= (*cur).org_offset {
            log_critical(512, c"io_redir_add_redir failed: already redirected\n".as_ptr());
            return 1;
        }
        let node = malloc(std::mem::size_of::<RedirNode>()) as *mut RedirNode;
        if node.is_null() {
            return 1;
        }
        (*node) = RedirNode {
            org_offset,
            new_offset,
            size,
            mem,
            prev,
            next: cur,
        };
        if !prev.is_null() {
            (*prev).next = node;
        } else {
            (*data).list_redir = node;
        }
        if !cur.is_null() {
            (*cur).prev = node;
        }
    }
    0
}
/// `io_redir_del_redir` (`src/io_redir.c`).
/// # Safety (C ABI): disk valido con redirecciones.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn io_redir_del_redir_impl(disk: *mut Disk, org_offset: u64) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let cur_pread = (disk as *const u8).add(DISK_PREAD_FN).cast::<usize>().read_unaligned();
        if cur_pread != redir_pread as *const () as usize {
            log_critical(512, c"io_redir_del_redir: BUG, no redirection present.\n".as_ptr());
            return 1;
        }
        let data = (disk as *mut u8).add(DISK_DATA).cast::<*mut RedirInfo>().read_unaligned();
        let dref = &mut *data;
        let mut cur = dref.list_redir;
        while !cur.is_null() && org_offset != (*cur).org_offset {
            cur = (*cur).next;
        }
        if cur.is_null() {
            log_critical(512, c"io_redir_del_redir: redirection not found\n".as_ptr());
            return 1;
        }
        if !(*cur).prev.is_null() {
            (*(*cur).prev).next = (*cur).next;
        }
        if !(*cur).next.is_null() {
            (*(*cur).next).prev = (*cur).prev;
        }
        if dref.list_redir == cur {
            dref.list_redir = (*cur).next;
        }
        libc_free(cur.cast::<c_void>());
        if dref.list_redir.is_null() {
            std::ptr::copy_nonoverlapping(dref.disk_car as *const u8, disk as *mut u8, 480);
            libc_free(dref.disk_car.cast::<c_void>());
            libc_free(data.cast::<c_void>());
        }
    }
    0
}

// ---------------------------------------------------------------------------
// partauto.c
// ---------------------------------------------------------------------------
unsafe fn arch_read_part(arch: *const u8, disk: *mut Disk) -> *mut ListPart {
    // SAFETY: contrato C (arch->read_part @24).
    unsafe {
        let fp = (arch.add(ARCH_READ_PART) as *const usize).read_unaligned();
        if fp == 0 {
            return std::ptr::null_mut();
        }
        let f: unsafe extern "C" fn(*mut Disk, c_int, c_int) -> *mut ListPart =
            std::mem::transmute(fp);
        f(disk, 0, 0)
    }
}
unsafe fn arch_part_name(arch: *const u8) -> *const c_char {
    // SAFETY: offsets medidos.
    unsafe { (arch.add(ARCH_PART_NAME) as *const *const c_char).read_unaligned() }
}
/// `autodetect_arch` (`src/partauto.c`).
/// # Safety (C ABI): disk valido; arch puede ser nulo.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn autodetect_arch_impl(disk: *mut Disk, arch: *const c_void) {
    // SAFETY: contrato C.
    unsafe {
        let old_levels = log_set_levels(0);
        let base = disk as *mut u8;
        let try_arch = |a: *const u8, base: *mut u8| -> *mut ListPart {
            (base.add(DISK_ARCH) as *mut usize).write_unaligned(a as *const () as usize);
            arch_read_part(a, disk)
        };
        (base.add(DISK_ARCH) as *mut usize)
            .write_unaligned(arch_none as *const () as usize);
        let mut list = arch_read_part(arch_none as *const () as usize as *const u8, disk);
        if !list.is_null() {
            let part = (list as *const usize).read_unaligned() as *const u8;
            if !part.is_null() && *(part.add(PART_UPART) as *const i32) == 0 {
                part_free_list(list);
                list = std::ptr::null_mut();
            }
        }
        let candidates: [*const u8; 6] = [
            arch_xbox as *const () as usize as *const u8,
            arch_gpt as *const () as usize as *const u8,
            arch_humax as *const () as usize as *const u8,
            arch_i386 as *const () as usize as *const u8,
            arch_sun as *const () as usize as *const u8,
            arch_mac as *const () as usize as *const u8,
        ];
        for &a in candidates.iter() {
            if list.is_null() {
                list = try_arch(a, base);
            }
        }
        log_set_levels(old_levels);
        if !list.is_null() {
            let cur_arch = (base.add(DISK_ARCH) as *const usize).read_unaligned();
            (base.add(DISK_ARCH_AUTO) as *mut usize).write_unaligned(cur_arch);
            log_info(
                8,
                c"Partition table type (auto): %s\n".as_ptr(),
                arch_part_name(cur_arch as *const u8),
            );
            part_free_list(list);
            return;
        }
        (base.add(DISK_ARCH_AUTO) as *mut usize).write_unaligned(0);
        if !arch.is_null() {
            (base.add(DISK_ARCH) as *mut usize)
                .write_unaligned(arch as *const () as usize);
        } else {
            let disk_size = r64(base, DISK_SIZE);
            let chosen = if disk_size < (1u64 << 41) {
                arch_i386 as *const () as usize
            } else {
                arch_gpt as *const () as usize
            };
            (base.add(DISK_ARCH) as *mut usize).write_unaligned(chosen);
        }
        let cur_arch = (base.add(DISK_ARCH) as *const usize).read_unaligned();
        log_info(
            8,
            c"Partition table type defaults to %s\n".as_ptr(),
            arch_part_name(cur_arch as *const u8),
        );
    }
}

// Getters para el harness shadow.
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_set_cylinders_from_size_up() -> unsafe extern "C" fn(*mut Disk) {
    set_cylinders_from_size_up_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_change_sector_size() -> unsafe extern "C" fn(*mut Disk, c_int, c_uint) -> c_int {
    change_sector_size_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_change_geometry_cli() -> unsafe extern "C" fn(*mut Disk, *mut *mut c_char) -> c_int {
    change_geometry_cli_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_fat_remove_used_space() -> unsafe extern "C" fn(*mut Disk, *const Partition, *mut AllocData) -> c_uint {
    fat_remove_used_space_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_io_redir_add_redir() -> unsafe extern "C" fn(*mut Disk, u64, c_uint, u64, *const c_void) -> c_int {
    io_redir_add_redir_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_io_redir_del_redir() -> unsafe extern "C" fn(*mut Disk, u64) -> c_int {
    io_redir_del_redir_impl
}
/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_autodetect_arch() -> unsafe extern "C" fn(*mut Disk, *const c_void) {
    autodetect_arch_impl
}
