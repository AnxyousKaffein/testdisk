//! C ABI de `adv.c` (build sin ncurses), escrita a mano.
//! Todo el `unsafe` vive en este fichero; `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Disk = c_void;
pub type Partition = c_void;
pub type ListPart = c_void;

const DISK_ARCH: usize = 368;
const PART_OFFSET: usize = 384;
const PART_SIZE: usize = 392;
const PART_SBORG: usize = 400;
const PART_SBOFF: usize = 408;
const PART_SBSIZE: usize = 416;
const PART_TYPE_GPT: usize = 440;
const PART_TYPE_I386: usize = 460;
const PART_TYPE_MAC: usize = 464;
const PART_TYPE_SUN: usize = 468;
const PART_UPART: usize = 476;
const PART_ORDER: usize = 484;
const PART_ARCH: usize = 496;
const LP_PART: usize = 0;
const LP_PREV: usize = 8;
const LP_NEXT: usize = 16;
const ARCH_READ_PART: usize = 24;

type ReadPartFn =
    unsafe extern "C" fn(*mut Disk, c_int, c_int) -> *mut ListPart;

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_info(level: c_uint, fmt: *const c_char, ...);
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn strlen(s: *const c_char) -> usize;
    fn strcpy(dst: *mut c_char, src: *const c_char) -> *mut c_char;
    fn strcat(dst: *mut c_char, src: *const c_char) -> *mut c_char;
    fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> c_int;
    fn isdigit(c: c_int) -> c_int;
    fn check_command(cmd: *mut *mut c_char, needle: *const c_char, len: usize) -> c_int;
    fn skip_comma_in_command(cmd: *mut *mut c_char);
    fn get_int_from_command(cmd: *mut *mut c_char) -> u64;
    fn td_getcwd(buf: *mut c_char, size: usize) -> *mut c_char;
    fn disk_image(disk: *mut Disk, part: *const Partition, name: *const c_char) -> c_int;
    fn part_free_list(list: *mut ListPart);
    fn log_all_partitions(disk: *const Disk, list: *const ListPart);
    fn add_partition_cli(disk: *mut Disk, list: *mut ListPart, cmd: *mut *mut c_char) -> *mut ListPart;
    fn change_part_type_cli(disk: *mut Disk, part: *const Partition, cmd: *mut *mut c_char);
    fn io_redir_add_redir(disk: *mut Disk, org: u64, size: c_uint, newoff: u64, mem: *const c_void) -> c_int;
    fn io_redir_del_redir(disk: *mut Disk, org: u64) -> c_int;
    fn dir_partition(disk: *mut Disk, part: *const Partition, verbose: c_int, expert: c_int, cmd: *mut *mut c_char) -> c_int;
    fn ntfs_undelete_part(disk: *mut Disk, part: *const Partition, verbose: c_int, cmd: *mut *mut c_char) -> c_int;
    fn fat32_boot_sector(disk: *mut Disk, part: *mut Partition, verbose: c_int, dump: c_int, expert: c_uint, cmd: *mut *mut c_char) -> c_int;
    fn fat1x_boot_sector(disk: *mut Disk, part: *mut Partition, verbose: c_int, dump: c_int, expert: c_uint, cmd: *mut *mut c_char) -> c_int;
    fn ntfs_boot_sector(disk: *mut Disk, part: *mut Partition, verbose: c_int, expert: c_uint, cmd: *mut *mut c_char) -> c_int;
    fn exFAT_boot_sector(disk: *mut Disk, part: *mut Partition, cmd: *mut *mut c_char) -> c_int;
    fn is_part_fat32(part: *const Partition) -> c_int;
    fn is_part_fat12(part: *const Partition) -> c_int;
    fn is_part_fat16(part: *const Partition) -> c_int;
    fn is_part_ntfs(part: *const Partition) -> c_int;
    fn search_superblock(disk: *mut Disk, part: *mut Partition, verbose: c_int, dump: c_int) -> *mut ListPart;
    fn interface_superblock(disk: *mut Disk, list: *mut ListPart, cmd: *mut *mut c_char) -> c_int;
    fn HFS_HFSP_boot_sector(disk: *mut Disk, part: *mut Partition, verbose: c_int, cmd: *mut *mut c_char) -> c_int;
    static arch_none: u8;
    static arch_i386: u8;
    static arch_sun: u8;
    static arch_mac: u8;
    static arch_gpt: u8;
}

unsafe fn r64(p: *const u8, off: usize) -> u64 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const u64).read_unaligned() }
}
unsafe fn r32(p: *const u8, off: usize) -> u32 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const u32).read_unaligned() }
}
unsafe fn rptr(p: *const u8, off: usize) -> usize {
    // SAFETY: offsets medidos.
    unsafe { (p.add(off) as *const usize).read_unaligned() }
}
unsafe fn upart(p: *const u8) -> i32 {
    // SAFETY: offsets medidos.
    unsafe { (p.add(PART_UPART) as *const i32).read_unaligned() }
}
unsafe fn part_arch(part: *const u8) -> usize {
    // SAFETY: offsets medidos.
    unsafe { rptr(part, PART_ARCH) }
}
unsafe fn guid_eq(gpt: *const u8, rhs: *const u8) -> bool {
    // SAFETY: macros GPT_ENT_TYPE_* en la C (16B packed); se compara
    // por memcmp de los 16 bytes (equivalente exacto a guid_cmp).
    unsafe { memcmp(gpt.cast::<c_void>(), rhs.cast::<c_void>(), 16) == 0 }
}
unsafe fn guid_is(gpt: *const u8, expected: &[u8; 16]) -> bool {
    // SAFETY: constante local de 16 bytes.
    unsafe { memcmp(gpt.cast::<c_void>(), expected.as_ptr().cast::<c_void>(), 16) == 0 }
}
unsafe fn is_part_hfs_impl(partition: *const u8) -> bool {
    // SAFETY: contrato C (is_part_hfs estatica).
    unsafe {
        let ti = *partition.add(PART_TYPE_I386);
        let tm = *partition.add(PART_TYPE_MAC);
        if ti == port::P_HFS || tm == port::PMAC_HFS {
            return true;
        }
        guid_is(partition.add(PART_TYPE_GPT), &port::GPT_MAC_HFS)
    }
}
unsafe fn is_part_hfsp_impl(partition: *const u8) -> bool {
    // SAFETY: contrato C (is_part_hfsp estatica).
    unsafe {
        let ti = *partition.add(PART_TYPE_I386);
        let tm = *partition.add(PART_TYPE_MAC);
        if ti == port::P_HFS || tm == port::PMAC_HFS {
            return true;
        }
        guid_is(partition.add(PART_TYPE_GPT), &port::GPT_MAC_HFS)
    }
}
unsafe fn is_part_linux_impl(partition: *const u8) -> bool {
    // SAFETY: contrato C (is_part_linux en adv.c).
    unsafe {
        let arch = part_arch(partition);
        if arch == std::ptr::addr_of!(arch_i386) as usize
            && *partition.add(PART_TYPE_I386) == port::P_LINUX
        {
            return true;
        }
        if arch == std::ptr::addr_of!(arch_sun) as usize
            && *partition.add(PART_TYPE_SUN) == port::P_LINUX
        {
            return true;
        }
        if arch == std::ptr::addr_of!(arch_mac) as usize
            && *partition.add(PART_TYPE_MAC) == port::PMAC_LINUX
        {
            return true;
        }
        if arch == std::ptr::addr_of!(arch_gpt) as usize {
            let g = partition.add(PART_TYPE_GPT);
            if guid_is(g, &port::GPT_LINUX_DATA)
                || guid_is(g, &port::GPT_LINUX_HOME)
                || guid_is(g, &port::GPT_LINUX_SRV)
            {
                return true;
            }
        }
        false
    }
}
unsafe fn is_exfat_impl(partition: *const u8) -> bool {
    // SAFETY: contrato C (is_exfat estatica).
    unsafe { is_part_ntfs(partition as *const Partition) != 0 || upart(partition) == port::UP_EXFAT }
}
unsafe fn is_hfs_impl(partition: *const u8) -> bool {
    // SAFETY: contrato C (is_hfs estatica).
    unsafe { is_part_hfs_impl(partition) || upart(partition) == port::UP_HFS }
}
unsafe fn is_hfsp_impl(partition: *const u8) -> bool {
    // SAFETY: contrato C (is_hfsp estatica).
    unsafe {
        is_part_hfsp_impl(partition)
            || upart(partition) == port::UP_HFSP
            || upart(partition) == port::UP_HFSX
    }
}
unsafe fn is_linux_impl(partition: *const u8) -> bool {
    // SAFETY: contrato C (is_linux estatica).
    unsafe { is_part_linux_impl(partition) || port::is_linux_upart(upart(partition)) }
}
unsafe fn adv_string_to_command_impl(
    current_cmd: *mut *mut c_char,
    current_element: *mut *mut ListPart,
    list_part: *mut ListPart,
) -> c_int {
    // SAFETY: contrato C (adv_string_to_command estatica, sin assert).
    unsafe {
        let mut keep_asking: c_int = 0;
        let mut command: c_int = b'q' as c_int;
        loop {
            keep_asking = 0;
            skip_comma_in_command(current_cmd);
            if !(*current_cmd).is_null() {
                let c0 = **current_cmd;
                if check_command(current_cmd, c"type".as_ptr(), 4) == 0 {
                    command = b't' as c_int;
                } else if check_command(current_cmd, c"addpart".as_ptr(), 7) == 0 {
                    command = b'a' as c_int;
                } else if check_command(current_cmd, c"boot".as_ptr(), 4) == 0 {
                    command = b'b' as c_int;
                } else if check_command(current_cmd, c"copy".as_ptr(), 4) == 0 {
                    command = b'c' as c_int;
                } else if check_command(current_cmd, c"list".as_ptr(), 4) == 0 {
                    command = b'l' as c_int;
                } else if check_command(current_cmd, c"undelete".as_ptr(), 8) == 0 {
                    command = b'u' as c_int;
                } else if check_command(current_cmd, c"superblock".as_ptr(), 10) == 0 {
                    command = b's' as c_int;
                } else if isdigit(c0 as c_int) != 0 {
                    let order = get_int_from_command(current_cmd);
                    let mut element = list_part as usize;
                    while element != 0 {
                        let eb = element as *const u8;
                        let epart = rptr(eb, LP_PART) as *const u8;
                        let eorder = r32(epart, PART_ORDER) as u64;
                        if eorder == order {
                            break;
                        }
                        element = rptr(eb, LP_NEXT);
                    }
                    if element != 0 {
                        *current_element = element as *mut ListPart;
                        keep_asking = 1;
                    }
                }
            }
            if keep_asking == 0 {
                break;
            }
        }
        command
    }
}
unsafe fn adv_menu_boot_selected_impl(
    disk: *mut Disk,
    partition_: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
    expert: c_uint,
    current_cmd: *mut *mut c_char,
) -> c_int {
    // SAFETY: contrato C (adv_menu_boot_selected estatica).
    unsafe {
        let pb = partition_ as *const u8;
        let u = upart(pb);
        if is_part_fat32(partition_) != 0 {
            fat32_boot_sector(disk, partition_, verbose, dump_ind, expert, current_cmd);
            return 1;
        } else if is_part_fat12(partition_) != 0 || is_part_fat16(partition_) != 0 {
            fat1x_boot_sector(disk, partition_, verbose, dump_ind, expert, current_cmd);
            return 1;
        } else if is_part_ntfs(partition_) != 0 {
            if u == port::UP_EXFAT {
                exFAT_boot_sector(disk, partition_, current_cmd);
            } else {
                ntfs_boot_sector(disk, partition_, verbose, expert, current_cmd);
            }
            return 1;
        } else if u == port::UP_FAT32 {
            fat32_boot_sector(disk, partition_, verbose, dump_ind, expert, current_cmd);
            return 1;
        } else if u == port::UP_FAT12 || u == port::UP_FAT16 {
            fat1x_boot_sector(disk, partition_, verbose, dump_ind, expert, current_cmd);
            return 1;
        } else if u == port::UP_NTFS {
            ntfs_boot_sector(disk, partition_, verbose, expert, current_cmd);
            return 1;
        } else if u == port::UP_EXFAT {
            exFAT_boot_sector(disk, partition_, current_cmd);
            return 1;
        }
        0
    }
}
unsafe fn adv_menu_image_selected_impl(
    disk: *mut Disk,
    partition_: *const Partition,
    current_cmd: *mut *mut c_char,
) {
    // SAFETY: contrato C (adv_menu_image_selected estatica, sin ncurses).
    unsafe {
        let _ = current_cmd;
        let mut dst_path = [0u8; 4096];
        td_getcwd(dst_path.as_mut_ptr() as *mut c_char, 4096);
        if dst_path[0] != 0 {
            let len = strlen(dst_path.as_ptr() as *const c_char);
            let name_len = port::DEFAULT_IMAGE_NAME.len();
            let filename = malloc(len + 1 + name_len + 1) as *mut c_char;
            strcpy(filename, dst_path.as_ptr() as *const c_char);
            strcat(filename, c"/".as_ptr());
            strcat(filename, port::DEFAULT_IMAGE_NAME.as_ptr() as *const c_char);
            disk_image(disk, partition_, filename);
            libc_free(filename.cast::<c_void>());
        }
    }
}
unsafe fn adv_menu_undelete_selected_impl(
    disk: *mut Disk,
    partition_: *const Partition,
    verbose: c_int,
    current_cmd: *mut *mut c_char,
) {
    // SAFETY: contrato C (adv_menu_undelete_selected estatica).
    unsafe {
        let pb = partition_ as *const u8;
        let sb_off = r64(pb, PART_SBOFF);
        let sb_size = r32(pb, PART_SBSIZE);
        let u = upart(pb);
        if sb_off != 0 && sb_size > 0 {
            let org = r64(pb, PART_OFFSET) + r64(pb, PART_SBORG);
            let newoff = r64(pb, PART_OFFSET) + sb_off;
            io_redir_add_redir(disk, org, sb_size, newoff, std::ptr::null());
            // En la C, is_part_ntfs se evalua dentro de la condicion
            // despues del add_redir (orden observable en el harness).
            let is_ntfs_branch = u == port::UP_NTFS
                || (is_part_ntfs(partition_) != 0 && u != port::UP_EXFAT);
            if is_ntfs_branch {
                ntfs_undelete_part(disk, partition_, verbose, current_cmd);
            } else {
                dir_partition(disk, partition_, 0, 0, current_cmd);
            }
            io_redir_del_redir(disk, org);
        } else if u == port::UP_NTFS
            || (is_part_ntfs(partition_) != 0 && u != port::UP_EXFAT)
        {
            ntfs_undelete_part(disk, partition_, verbose, current_cmd);
        } else {
            dir_partition(disk, partition_, 0, 0, current_cmd);
        }
    }
}
unsafe fn adv_menu_list_selected_impl(
    disk: *mut Disk,
    partition_: *const Partition,
    verbose: c_int,
    expert: c_int,
    current_cmd: *mut *mut c_char,
) {
    // SAFETY: contrato C (adv_menu_list_selected estatica).
    unsafe {
        let pb = partition_ as *const u8;
        let sb_off = r64(pb, PART_SBOFF);
        let sb_size = r32(pb, PART_SBSIZE);
        if sb_off != 0 && sb_size > 0 {
            let org = r64(pb, PART_OFFSET) + r64(pb, PART_SBORG);
            let newoff = r64(pb, PART_OFFSET) + sb_off;
            io_redir_add_redir(disk, org, sb_size, newoff, std::ptr::null());
            dir_partition(disk, partition_, verbose, expert, current_cmd);
            io_redir_del_redir(disk, org);
        } else {
            dir_partition(disk, partition_, verbose, expert, current_cmd);
        }
    }
}
unsafe fn adv_menu_superblock_selected_impl(
    disk: *mut Disk,
    partition_: *mut Partition,
    verbose: c_int,
    dump_ind: c_int,
    current_cmd: *mut *mut c_char,
) {
    // SAFETY: contrato C (adv_menu_superblock_selected estatica).
    unsafe {
        let pb = partition_ as *const u8;
        if is_linux_impl(pb) {
            let list_sb = search_superblock(disk, partition_, verbose, dump_ind);
            interface_superblock(disk, list_sb, current_cmd);
            part_free_list(list_sb);
        }
        if is_hfs_impl(pb) || is_hfsp_impl(pb) {
            HFS_HFSP_boot_sector(disk, partition_, verbose, current_cmd);
        }
    }
}
/// `interface_adv` (`src/adv.c`, sin ncurses).
/// # Safety (C ABI): disk_car/current_cmd validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn interface_adv_impl(
    disk_car: *mut Disk,
    verbose: c_int,
    dump_ind: c_int,
    expert: c_uint,
    current_cmd: *mut *mut c_char,
) {
    // SAFETY: contrato C.
    unsafe {
        // Divergencia documentada: la C hace assert(current_cmd!=NULL)
        // y desreferencia *current_cmd sin comprobar el puntero
        // (UB si es NULL). El puerto lo trata como "sin comando"
        // y sale con 'q' como hace la rama sin ncurses.
        log_info(8, c"\nInterface Advanced\n".as_ptr());
        let arch = rptr(disk_car as *const u8, DISK_ARCH);
        let read_part: ReadPartFn = std::mem::transmute(
            (arch as *const u8).add(ARCH_READ_PART).cast::<usize>().read_unaligned() as *const c_void,
        );
        let mut list_part = read_part(disk_car, verbose, 0);
        let mut current_element = list_part;
        let mut current_element_num: c_int = 0;
        log_all_partitions(disk_car, list_part);
        loop {
            let mut command: c_int;
            if current_element.is_null() {
                // sin ncurses: options="q" sin efecto
            } else {
                let _menu_note = current_element_num;
            }
            let has_cmd = !current_cmd.is_null() && !(*current_cmd).is_null();
            if has_cmd {
                command = adv_string_to_command_impl(current_cmd, &mut current_element, list_part);
            } else {
                command = b'q' as c_int;
            }
            match command as u8 {
                b'q' | b'Q' => {
                    part_free_list(list_part);
                    return;
                }
                b'a' | b'A' => {
                    let disk_arch = rptr(disk_car as *const u8, DISK_ARCH);
                    if disk_arch != std::ptr::addr_of!(arch_none) as usize {
                        if has_cmd {
                            list_part = add_partition_cli(disk_car, list_part, current_cmd);
                        }
                        current_element = list_part;
                    }
                }
                _ => {}
            }
            if !current_element.is_null() {
                let cur_part = rptr(current_element as *const u8, LP_PART) as *mut Partition;
                match command as u8 {
                    b'p' | b'P' => {
                        let prev = rptr(current_element as *const u8, LP_PREV);
                        if prev != 0 {
                            current_element = prev as *mut ListPart;
                            current_element_num -= 1;
                        }
                    }
                    b'n' | b'N' => {
                        let next = rptr(current_element as *const u8, LP_NEXT);
                        if next != 0 {
                            current_element = next as *mut ListPart;
                            current_element_num += 1;
                        }
                    }
                    b'b' | b'B' => {
                        adv_menu_boot_selected_impl(disk_car, cur_part, verbose, dump_ind, expert, current_cmd);
                    }
                    b'c' | b'C' => {
                        adv_menu_image_selected_impl(disk_car, cur_part, current_cmd);
                    }
                    b'u' | b'U' => {
                        adv_menu_undelete_selected_impl(disk_car, cur_part, verbose, current_cmd);
                    }
                    b'l' | b'L' => {
                        adv_menu_list_selected_impl(disk_car, cur_part, verbose, expert as c_int, current_cmd);
                    }
                    b's' | b'S' => {
                        adv_menu_superblock_selected_impl(disk_car, cur_part, verbose, dump_ind, current_cmd);
                    }
                    b't' | b'T' => {
                        if has_cmd {
                            change_part_type_cli(disk_car, cur_part, current_cmd);
                        }
                    }
                    _ => {}
                }
            }
        }
    }
}

/// Getter harness.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_interface_adv(
) -> unsafe extern "C" fn(*mut Disk, c_int, c_int, c_uint, *mut *mut c_char) {
    interface_adv_impl
}
