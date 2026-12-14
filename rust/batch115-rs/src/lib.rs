//! C ABI de `dirpart.c`, escrita a mano (mismo patron que
//! `batch114-rs`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Disk = c_void;
pub type Partition = c_void;

const PART_UPART: usize = 476;
const DD_DISPLAY: usize = 0;
const DD_CURRENT_INODE: usize = 1032;
const DD_VERBOSE: usize = 1040;
const DD_PARAM: usize = 1044;
const DD_GET_DIR: usize = 1056;
const DD_CLOSE: usize = 1072;
const DD_LOCAL_DIR: usize = 1080;
const DIR_DATA_SIZE: usize = 1096;

unsafe extern "C" {
    #[link_name = "log_redirect"]
    fn log_info(level: c_uint, fmt: *const c_char, ...);
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn fflush(stream: *mut c_void) -> c_int;
    static stderr: *mut c_void;
    fn is_part_fat(partition: *const Partition) -> c_int;
    fn is_part_ntfs(partition: *const Partition) -> c_int;
    fn is_part_linux(partition: *const Partition) -> c_int;
    fn dir_partition_fat_init(disk: *mut Disk, partition: *const Partition, dir_data: *mut c_void, verbose: c_int) -> c_int;
    fn dir_partition_ntfs_init(disk: *mut Disk, partition: *const Partition, dir_data: *mut c_void, verbose: c_int, expert: c_int) -> c_int;
    fn dir_partition_exfat_init(disk: *mut Disk, partition: *const Partition, dir_data: *mut c_void, verbose: c_int) -> c_int;
    fn dir_partition_ext2_init(disk: *mut Disk, partition: *const Partition, dir_data: *mut c_void, verbose: c_int) -> c_int;
    fn dir_partition_reiser_init(disk: *mut Disk, partition: *const Partition, dir_data: *mut c_void, verbose: c_int) -> c_int;
    fn log_partition(disk: *const Disk, partition: *const Partition);
    fn screen_buffer_reset();
    fn screen_buffer_add(fmt: *const c_char, ...);
    fn screen_buffer_to_log();
    fn skip_comma_in_command(cmd: *mut *mut c_char);
    fn check_command(cmd: *mut *mut c_char, needle: *const c_char, len: usize) -> c_int;
    fn dir_whole_partition_log(disk: *mut Disk, partition: *const Partition, dir_data: *mut c_void, inode: u64) -> c_int;
    fn dir_whole_partition_copy(disk: *mut Disk, partition: *const Partition, dir_data: *mut c_void, inode: u64);
    fn dir_aff_log(dir_data: *const c_void, dir_list: *const c_void) -> c_int;
    fn delete_list_file(list: *mut c_void) -> c_uint;
}

type GetDirFn = unsafe extern "C" fn(*mut Disk, *const Partition, *mut c_void, u64, *mut c_void) -> c_int;
type CloseFn = unsafe extern "C" fn(*mut c_void);

unsafe fn dir_partition_init_impl(
    disk: *mut Disk,
    partition: *const Partition,
    verbose: c_int,
    expert: c_int,
    dir_data: *mut c_void,
) -> c_int {
    // SAFETY: contrato C (dir_partition_init, estatica).
    unsafe {
        if is_part_fat(partition) != 0 {
            if dir_partition_fat_init(disk, partition, dir_data, verbose) == port::DIR_PART_OK {
                return port::DIR_PART_OK;
            }
        } else if is_part_ntfs(partition) != 0 {
            if dir_partition_ntfs_init(disk, partition, dir_data, verbose, expert) == port::DIR_PART_OK {
                return port::DIR_PART_OK;
            }
            if dir_partition_exfat_init(disk, partition, dir_data, verbose) == port::DIR_PART_OK {
                return port::DIR_PART_OK;
            }
        } else if is_part_linux(partition) != 0 {
            if dir_partition_ext2_init(disk, partition, dir_data, verbose) == port::DIR_PART_OK {
                return port::DIR_PART_OK;
            }
            if dir_partition_reiser_init(disk, partition, dir_data, verbose) == port::DIR_PART_OK {
                return port::DIR_PART_OK;
            }
        }
        let up = (partition as *const u8).add(PART_UPART).cast::<i32>().read_unaligned();
        match port::upart_branch(up) {
            "fat" => dir_partition_fat_init(disk, partition, dir_data, verbose),
            "ext2" => dir_partition_ext2_init(disk, partition, dir_data, verbose),
            "reiser" => dir_partition_reiser_init(disk, partition, dir_data, verbose),
            "ntfs" => dir_partition_ntfs_init(disk, partition, dir_data, verbose, expert),
            "exfat" => dir_partition_exfat_init(disk, partition, dir_data, verbose),
            _ => port::DIR_PART_ENOIMP,
        }
    }
}
/// `dir_partition` (`src/dirpart.c`, variante sin ncurses).
/// # Safety (C ABI): disk/partition validos; current_cmd puede ser nulo.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dir_partition_impl(
    disk: *mut Disk,
    partition: *const Partition,
    verbose: c_int,
    expert: c_int,
    current_cmd: *mut *mut c_char,
) -> c_int {
    // SAFETY: contrato C.
    unsafe {
        let mut dir_data = vec![0u8; DIR_DATA_SIZE];
        let dd = dir_data.as_mut_ptr() as *mut c_void;
        fflush(stderr);
        (dd as *mut u8).add(DD_LOCAL_DIR).cast::<*mut c_void>().write_unaligned(std::ptr::null_mut());
        let res = dir_partition_init_impl(disk, partition, verbose, expert, dd);
        (dd as *mut u8).add(DD_DISPLAY).cast::<usize>().write_unaligned(0);
        log_info(8, c"\n".as_ptr());
        match res {
            port::DIR_PART_ENOIMP => {
                screen_buffer_reset();
                log_partition(disk, partition);
                screen_buffer_add(c"Support for this filesystem hasn't been implemented.\n".as_ptr());
                screen_buffer_to_log();
            }
            port::DIR_PART_ENOSYS => {
                screen_buffer_reset();
                log_partition(disk, partition);
                screen_buffer_add(c"Support for this filesystem wasn't enabled during compilation.\n".as_ptr());
                screen_buffer_to_log();
            }
            port::DIR_PART_EIO => {
                screen_buffer_reset();
                log_partition(disk, partition);
                screen_buffer_add(c"Can't open filesystem. Filesystem seems damaged.\n".as_ptr());
                screen_buffer_to_log();
            }
            port::DIR_PART_OK => {
                let mut recursive = 0;
                let mut copy_files = 0;
                if !current_cmd.is_null() && !(*current_cmd).is_null() {
                    let mut do_continue = true;
                    while do_continue {
                        do_continue = false;
                        skip_comma_in_command(current_cmd);
                        if check_command(current_cmd, c"recursive".as_ptr(), 9) == 0 {
                            recursive = 1;
                            do_continue = true;
                        } else if check_command(current_cmd, c"fullpathname".as_ptr(), 12) == 0 {
                            let p = (dd as *const u8).add(DD_PARAM).cast::<u32>().read_unaligned();
                            (dd as *mut u8).add(DD_PARAM).cast::<u32>().write_unaligned(p | port::FLAG_LIST_PATHNAME);
                            do_continue = true;
                        } else if check_command(current_cmd, c"filecopy".as_ptr(), 8) == 0 {
                            copy_files = 1;
                            do_continue = true;
                        }
                    }
                }
                let inode = (dd as *const u8).add(DD_CURRENT_INODE).cast::<u64>().read_unaligned();
                if recursive > 0 {
                    dir_whole_partition_log(disk, partition, dd, inode);
                } else {
                    let verbose_dd = (dd as *const u8).add(DD_VERBOSE).cast::<i32>().read_unaligned();
                    if verbose_dd > 0 {
                        log_info(8, c"\ndir_partition inode=%lu\n".as_ptr(), inode);
                        log_partition(disk, partition);
                    }
                    let mut dir_list = [0u8; 48];
                    let lp = dir_list.as_mut_ptr() as usize;
                    (dir_list.as_mut_ptr() as *mut usize).write_unaligned(lp);
                    (dir_list.as_mut_ptr().add(1) as *mut usize).write_unaligned(lp);
                    let get_dir_fp = (dd as *const u8).add(DD_GET_DIR).cast::<usize>().read_unaligned();
                    if get_dir_fp != 0 {
                        let f: GetDirFn = std::mem::transmute(get_dir_fp);
                        f(disk, partition, dd, inode, dir_list.as_mut_ptr() as *mut c_void);
                    }
                    dir_aff_log(dd, dir_list.as_ptr() as *const c_void);
                    delete_list_file(dir_list.as_mut_ptr() as *mut c_void);
                }
                if copy_files > 0 {
                    dir_whole_partition_copy(disk, partition, dd, inode);
                }
                let close_fp = (dd as *const u8).add(DD_CLOSE).cast::<usize>().read_unaligned();
                if close_fp != 0 {
                    let f: CloseFn = std::mem::transmute(close_fp);
                    f(dd);
                }
            }
            _ => {
                // En la C, otros valores caen sin accion (switch sin default).
            }
        }
        fflush(stderr);
        let local_dir = (dd as *const u8).add(DD_LOCAL_DIR).cast::<*mut c_void>().read_unaligned();
        libc_free(local_dir);
        res
    }
}
/// `dir_partition_init` (estatica; expuesta para el harness).
/// # Safety (C ABI): disk/partition/dir_data validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dir_partition_init_impl_pub(
    disk: *mut Disk,
    partition: *const Partition,
    verbose: c_int,
    expert: c_int,
    dir_data: *mut c_void,
) -> c_int {
    // SAFETY: contrato C.
    unsafe { dir_partition_init_impl(disk, partition, verbose, expert, dir_data) }
}

// Getters para el harness shadow.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_dir_partition() -> unsafe extern "C" fn(*mut Disk, *const Partition, c_int, c_int, *mut *mut c_char) -> c_int {
    dir_partition_impl
}
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_dir_partition_init() -> unsafe extern "C" fn(*mut Disk, *const Partition, c_int, c_int, *mut c_void) -> c_int {
    dir_partition_init_impl_pub
}
