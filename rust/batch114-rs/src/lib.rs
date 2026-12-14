//! C ABI de `partgptw.c`, escrita a mano (mismo patron que
//! `batch113-rs`). Todo el `unsafe` vive en este fichero;
//! `port.rs` es safe Rust.

pub mod port;

use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Disk = c_void;
pub type Partition = c_void;
pub type ListPart = c_void;

const PART_TYPE_I386: usize = 460;
const PART_TYPE_GPT: usize = 440;
const PART_UUID: usize = 424;
const PART_OFFSET: usize = 384;
const PART_SIZE: usize = 392;
const PART_ORDER: usize = 484;
const PART_STATUS: usize = 480;
const PART_PARTNAME: usize = 128;
const PART_ARCH: usize = 496;
const DISK_SIZE: usize = 280;
const DISK_PREAD_FN: usize = 336;
const DISK_PWRITE_FN: usize = 344;
const DISK_SYNC_FN: usize = 352;
const DISK_SECTOR_SIZE: usize = 472;
const LP_PART: usize = 0;
const LP_NEXT: usize = 16;
const ARCH_WRITE_PART: usize = 32;
const ENT_SIZE: usize = 128;
const HDR_ENTRIES: usize = 128;
const ENTRIES_SIZE: usize = HDR_ENTRIES * ENT_SIZE;
const STATUS_PRIM: i32 = 1;

const GPT_ENT_TYPE_UNUSED: [u8; 16] = [0; 16];

unsafe extern "C" {
    fn malloc(size: usize) -> *mut c_void;
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
    fn memcpy(dst: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> c_int;
    fn partition_new(arch: *const c_void) -> *mut Partition;
    fn dup_partition_t(dst: *mut Partition, src: *const Partition);
    fn insert_new_partition(
        list: *mut ListPart,
        part: *mut Partition,
        force: c_int,
        err: *mut c_int,
    ) -> *mut ListPart;
    fn part_free_list(list: *mut ListPart);
    fn guid_cpy(dst: *mut u8, src: *const u8);
    fn guid_cmp(a: *const u8, b: *const u8) -> c_int;
    fn str2UCSle(to: *mut u16, from: *const c_char, len: usize) -> c_uint;
    fn get_crc32(data: *const c_void, len: usize, crc: u32) -> u32;
    fn uuid_generate(out: *mut u8);
}

type PreadFn = unsafe extern "C" fn(*mut Disk, *mut c_void, c_uint, u64) -> c_int;
type PwriteFn = unsafe extern "C" fn(*mut Disk, *const c_void, c_uint, u64) -> c_int;
type SyncFn = unsafe extern "C" fn(*mut Disk);
type WritePartFn = unsafe extern "C" fn(*const Disk, *const ListPart, c_int, c_int) -> c_int;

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
unsafe fn arch_i386_addr() -> *const c_void {
    #[cfg(feature = "shadow")]
    {
        unsafe extern "C" {
            static rust_anything_arch_i386_obj: u8;
        }
        std::ptr::addr_of!(rust_anything_arch_i386_obj) as *const c_void
    }
    #[cfg(not(feature = "shadow"))]
    {
        unsafe extern "C" {
            static arch_i386: u8;
        }
        std::ptr::addr_of!(arch_i386) as *const c_void
    }
}
unsafe extern "C" {
    #[link_name = "swap_uuid_and_efi_guid"]
    fn swap_uuid_raw(guid: *mut u8);
}
unsafe fn efi_generate_uuid_impl(ent_uuid: *mut u8) {
    // SAFETY: contrato C (swap_uuid_and_efi_guid estatica en la C; aqui inline).
    unsafe {
        uuid_generate(ent_uuid);
        // swap_uuid_and_efi_guid: le32/le16 en host little-endian = identidad,
        // pero por fidelidad se aplican las conversiones del original.
        let tl = u32::from_le_bytes([*ent_uuid, *ent_uuid.add(1), *ent_uuid.add(2), *ent_uuid.add(3)]);
        let b = tl.to_le_bytes();
        *ent_uuid = b[0];
        *ent_uuid.add(1) = b[1];
        *ent_uuid.add(2) = b[2];
        *ent_uuid.add(3) = b[3];
        let tm = u16::from_le_bytes([*ent_uuid.add(4), *ent_uuid.add(5)]);
        let b2 = tm.to_le_bytes();
        *ent_uuid.add(4) = b2[0];
        *ent_uuid.add(5) = b2[1];
        let th = u16::from_le_bytes([*ent_uuid.add(6), *ent_uuid.add(7)]);
        let b3 = th.to_le_bytes();
        *ent_uuid.add(6) = b3[0];
        *ent_uuid.add(7) = b3[1];
    }
}
unsafe fn le64_at(b: &[u8], off: usize) -> u64 {
    let mut a = [0u8; 8];
    for i in 0..8 {
        a[i] = b.get(off + i).copied().unwrap_or(0);
    }
    u64::from_le_bytes(a)
}
unsafe fn find_gpt_entry_impl(lba_start: u64, entries_org: *const u8) -> i32 {
    // SAFETY: contrato C (find_gpt_entry).
    unsafe {
        if entries_org.is_null() {
            return -1;
        }
        let slice = std::slice::from_raw_parts(entries_org, HDR_ENTRIES * ENT_SIZE);
        let mut arrs: Vec<[u8; 128]> = Vec::with_capacity(HDR_ENTRIES);
        for i in 0..HDR_ENTRIES {
            let mut a = [0u8; 128];
            a.copy_from_slice(&slice[i * ENT_SIZE..(i + 1) * ENT_SIZE]);
            arrs.push(a);
        }
        port::find_gpt_entry(lba_start, &arrs)
    }
}
unsafe fn partition_generate_gpt_entry_impl(
    gpt_entry: *mut u8,
    partition: *const Partition,
    disk: *const Disk,
    entries_org: *const u8,
) {
    // SAFETY: contrato C (partition_generate_gpt_entry).
    unsafe {
        let sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
        let base = partition as *const u8;
        let entry = find_gpt_entry_impl(r64(base, PART_OFFSET) / sector, entries_org);
        guid_cpy(gpt_entry, base.add(PART_TYPE_GPT));
        w64(gpt_entry, 32, r64(base, PART_OFFSET) / sector);
        w64(gpt_entry, 40, (r64(base, PART_OFFSET) + r64(base, PART_SIZE) - 1) / sector);
        str2UCSle(
            gpt_entry.add(56) as *mut u16,
            base.add(PART_PARTNAME) as *const c_char,
            36,
        );
        if entry >= 0 {
            guid_cpy(gpt_entry.add(16), entries_org.add(entry as usize * ENT_SIZE + 16));
        } else if memcmp(
            base.add(PART_UUID) as *const c_void,
            GPT_ENT_TYPE_UNUSED.as_ptr() as *const c_void,
            16,
        ) != 0
        {
            guid_cpy(gpt_entry.add(16), base.add(PART_UUID));
        } else {
            efi_generate_uuid_impl(gpt_entry.add(16));
        }
        w64(gpt_entry, 48, 0);
    }
}
unsafe fn write_part_gpt_i386_impl(disk: *mut Disk, list_part: *const ListPart) -> c_int {
    // SAFETY: contrato C (write_part_gpt_i386).
    unsafe {
        let arch_addr = arch_i386_addr();
        let disk_size = r64(disk as *const u8, DISK_SIZE);
        let sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
        let mut efi_psize = disk_size;
        let mut part_mac: *const Partition = std::ptr::null();
        let mut part_linux: *const Partition = std::ptr::null();
        let mut part_windows: *const Partition = std::ptr::null();
        let mut el = list_part;
        while !el.is_null() {
            let part = *(el as *const *const u8) as *const u8;
            let t = *part.add(PART_TYPE_I386);
            if part_mac.is_null() && t == 0xaf {
                part_mac = part as *const Partition;
            } else if part_linux.is_null() && t == 0x83 {
                part_linux = part as *const Partition;
            } else if part_windows.is_null() && t == 0x07 {
                part_windows = part as *const Partition;
            }
            el = (el as *const u8).add(LP_NEXT).cast::<*const ListPart>().read_unaligned();
        }
        let mut list_i386: *mut ListPart = std::ptr::null_mut();
        if !part_mac.is_null() && (!part_linux.is_null() || !part_windows.is_null()) {
            let insert_one =
                |list: *mut ListPart, src: *const Partition, order: u32, efi_psize: &mut u64| -> *mut ListPart {
                    let mut insert_error: c_int = 0;
                    let new_part = partition_new(std::ptr::null());
                    dup_partition_t(new_part, src);
                    let nb = new_part as *mut u8;
                    (nb.add(PART_ARCH) as *mut usize).write_unaligned(arch_addr as usize);
                    w32(nb, PART_STATUS, STATUS_PRIM);
                    wu32(nb, PART_ORDER, order);
                    let nl = insert_new_partition(list, new_part, 0, &mut insert_error);
                    if insert_error > 0 {
                        libc_free(new_part.cast::<c_void>());
                    } else if *efi_psize > r64(nb, PART_OFFSET) {
                        *efi_psize = r64(nb, PART_OFFSET);
                    }
                    nl
                };
            list_i386 = insert_one(list_i386, part_mac, 2, &mut efi_psize);
            if !part_linux.is_null() {
                list_i386 = insert_one(list_i386, part_linux, 3, &mut efi_psize);
            }
            if !part_windows.is_null() {
                list_i386 = insert_one(list_i386, part_windows, 4, &mut efi_psize);
            }
            {
                let mut insert_error: c_int = 0;
                let new_part = partition_new(arch_addr);
                let nb = new_part as *mut u8;
                w32(nb, PART_STATUS, STATUS_PRIM);
                wu32(nb, PART_ORDER, 1);
                *nb.add(PART_TYPE_I386) = 0xee;
                w64(nb, PART_OFFSET, sector);
                w64(nb, PART_SIZE, efi_psize - sector);
                list_i386 = insert_new_partition(list_i386, new_part, 0, &mut insert_error);
                if insert_error > 0 {
                    libc_free(new_part.cast::<c_void>());
                }
            }
        } else {
            let mut insert_error: c_int = 0;
            let new_part = partition_new(arch_addr);
            let nb = new_part as *mut u8;
            w32(nb, PART_STATUS, STATUS_PRIM);
            wu32(nb, PART_ORDER, 1);
            *nb.add(PART_TYPE_I386) = 0xee;
            w64(nb, PART_OFFSET, sector);
            w64(nb, PART_SIZE, disk_size - sector);
            list_i386 = insert_new_partition(list_i386, new_part, 0, &mut insert_error);
            if insert_error > 0 {
                libc_free(new_part.cast::<c_void>());
            }
        }
        let write_fp = (arch_addr as *const u8).add(ARCH_WRITE_PART).cast::<WritePartFn>().read_unaligned();
        write_fp(disk, list_i386, 0, 0);
        part_free_list(list_i386);
    }
    0
}
/// `write_part_gpt` (`src/partgptw.c`).
/// # Safety (C ABI): disk/lista validos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn write_part_gpt_impl(
    disk: *mut Disk,
    list_part: *const ListPart,
    ro: c_int,
    _verbose: c_int,
) -> c_int {
    // SAFETY: contrato C (write_part_gpt).
    unsafe {
        let sector = r64(disk as *const u8, DISK_SECTOR_SIZE);
        let disk_size = r64(disk as *const u8, DISK_SIZE);
        if ro > 0 {
            return 0;
        }
        let entries_org = malloc(ENTRIES_SIZE) as *mut u8;
        disk_pread(disk, entries_org.cast::<c_void>(), ENTRIES_SIZE, 2 * sector);
        let entries = malloc(ENTRIES_SIZE) as *mut u8;
        std::ptr::write_bytes(entries, 0, ENTRIES_SIZE);
        let mut el = list_part;
        while !el.is_null() {
            let part = *(el as *const *const u8) as *const u8;
            let order = (part.add(PART_ORDER) as *const u32).read_unaligned();
            if order > 0 && (order as usize) <= HDR_ENTRIES {
                partition_generate_gpt_entry_impl(
                    entries.add((order as usize - 1) * ENT_SIZE),
                    part as *const Partition,
                    disk,
                    entries_org,
                );
            }
            el = (el as *const u8).add(LP_NEXT).cast::<*const ListPart>().read_unaligned();
        }
        let gpt = malloc(sector as usize) as *mut u8;
        let gpt_org = malloc(sector as usize) as *mut u8;
        if disk_pread(disk, gpt_org.cast::<c_void>(), sector as usize, sector) == sector as usize {
            guid_cpy(gpt.add(56), gpt_org.add(56));
        } else {
            efi_generate_uuid_impl(gpt.add(56));
        }
        memcpy(gpt.cast::<c_void>(), b"EFI PART".as_ptr() as *const c_void, 8);
        let put32 = |p: *mut u8, off: usize, v: u32| {
            let b = v.to_le_bytes();
            for i in 0..4 {
                unsafe { *p.add(off + i) = b[i] };
            }
        };
        let put64 = |p: *mut u8, off: usize, v: u64| {
            let b = v.to_le_bytes();
            for i in 0..8 {
                unsafe { *p.add(off + i) = b[i] };
            }
        };
        put32(gpt, 8, 0x0001_0000);
        put32(gpt, 12, 92);
        put32(gpt, 80, HDR_ENTRIES as u32);
        put32(gpt, 84, ENT_SIZE as u32);
        put32(gpt, 20, 0);
        put64(gpt, 40, port::hdr_lba_start(ENTRIES_SIZE as u64, sector));
        put64(gpt, 48, port::hdr_lba_end(disk_size, ENTRIES_SIZE as u64, sector));
        let crc_tab = get_crc32(entries.cast::<c_void>(), ENTRIES_SIZE, 0xFFFF_FFFF) ^ 0xFFFF_FFFF;
        put32(gpt, 88, crc_tab);
        put64(gpt, 24, 1);
        put64(gpt, 32, (disk_size - 1) / sector);
        put64(gpt, 72, 2);
        put32(gpt, 16, 0);
        let hdr_size = 92u32;
        let crc_self = get_crc32(gpt.cast::<c_void>(), hdr_size as usize, 0xFFFF_FFFF) ^ 0xFFFF_FFFF;
        put32(gpt, 16, crc_self);
        let cleanup = |a: *mut u8, b: *mut u8, c: *mut u8, d: *mut u8| {
            libc_free(a.cast::<c_void>());
            libc_free(b.cast::<c_void>());
            libc_free(c.cast::<c_void>());
            libc_free(d.cast::<c_void>());
        };
        if disk_pwrite(disk, entries.cast::<c_void>(), ENTRIES_SIZE, 2 * sector) != ENTRIES_SIZE {
            cleanup(gpt_org, entries_org, gpt, entries);
            return 1;
        }
        if disk_pwrite(disk, gpt.cast::<c_void>(), sector as usize, sector) != sector as usize {
            cleanup(gpt_org, entries_org, gpt, entries);
            return 1;
        }
        put64(gpt, 24, (disk_size - 1) / sector);
        put64(gpt, 32, 1);
        put64(gpt, 72, (disk_size - 1 - ENTRIES_SIZE as u64) / sector);
        put32(gpt, 16, 0);
        let crc_self2 = get_crc32(gpt.cast::<c_void>(), hdr_size as usize, 0xFFFF_FFFF) ^ 0xFFFF_FFFF;
        put32(gpt, 16, crc_self2);
        if disk_pwrite(disk, entries.cast::<c_void>(), ENTRIES_SIZE, ((disk_size - 1 - ENTRIES_SIZE as u64) / sector) * sector) != ENTRIES_SIZE {
            cleanup(gpt_org, entries_org, gpt, entries);
            return 1;
        }
        if disk_pwrite(disk, gpt.cast::<c_void>(), sector as usize, (disk_size - 1) / sector * sector) != sector as usize {
            cleanup(gpt_org, entries_org, gpt, entries);
            return 1;
        }
        cleanup(gpt_org, entries_org, gpt, entries);
        write_part_gpt_i386_impl(disk, list_part);
        disk_sync(disk);
    }
    0
}

// Getters para el harness shadow.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_write_part_gpt() -> unsafe extern "C" fn(*mut Disk, *const ListPart, c_int, c_int) -> c_int {
    write_part_gpt_impl
}
