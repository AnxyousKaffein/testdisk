//! Puerto Rust de `parti386.c`: predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// Tabla de tipos i386 (`i386_sys_types`) en orden de la C.
pub const I386_SYS_TYPES: &[(u32, &str)] = &[
    (0x00, "No partition"),
    (0x01, "FAT12"),
    (0x02, "XENIX root"),
    (0x03, "XENIX /usr"),
    (0x04, "FAT16 <32M"),
    (0x05, "extended"),
    (0x06, "FAT16 >32M"),
    (0x07, "HPFS - NTFS"),
    (0x09, "AIX data"),
    (0x0a, "OS/2 Boot Manager"),
    (0x0b, "FAT32"),
    (0x0c, "FAT32 LBA"),
    (0x0e, "FAT16 LBA"),
    (0x0f, "extended LBA"),
    (0x10, "OPUS"),
    (0x11, "hid. FAT12"),
    (0x12, "Compaq Diagnostics"),
    (0x14, "hid. FAT16 <32M"),
    (0x16, "hid. FAT16 >32M"),
    (0x17, "hid. HPFS/NTFS"),
    (0x18, "AST swap"),
    (0x19, "Willowtech Photon"),
    (0x1b, "hid. FAT32"),
    (0x1c, "hid. FAT32 LBA"),
    (0x1e, "hid. FAT16 LBA"),
    (0x20, "Willowsoft OFS1"),
    (0x24, "NEC MS-DOS 3.x"),
    (0x27, "Windows RE(store)"),
    (0x38, "Theos"),
    (0x3c, "PMagic recovery"),
    (0x40, "VENIX 80286"),
    (0x41, "PPC PReP Boot"),
    (0x42, "W2K Dynamic/SFS"),
    (0x50, "OnTrack DM RO"),
    (0x51, "OnTrack DM RW-NOVEL"),
    (0x52, "CP/M-Microport V/386"),
    (0x53, "OnTrack DM WO ???"),
    (0x54, "OnTrack DM DDO"),
    (0x55, "EZ-Drive"),
    (0x56, "GoldenBow VFeature"),
    (0x61, "SpeedStor"),
    (0x63, "Unixware, HURD, SCO"),
    (0x64, "NetWare 286"),
    (0x65, "NetWare 3.11+"),
    (0x67, "Novell"),
    (0x68, "Novell"),
    (0x69, "Novell"),
    (0x70, "DiskSecure MB"),
    (0x75, "PC/IX"),
    (0x80, "Minix v1.1-1.4a"),
    (0x81, "Minix / old Linux"),
    (0x82, "Linux Swap"),
    (0x83, "Linux"),
    (0x85, "Linux extended"),
    (0x86, "NT FAT16 V/S set"),
    (0x87, "HPFS FT mirror-V/S set"),
    (0x8e, "Linux LVM"),
    (0x93, "Amoeba"),
    (0x94, "Amoeba bad block"),
    (0xa0, "NoteBIOS save2disk"),
    (0xa5, "FreeBSD"),
    (0xa6, "OpenBSD"),
    (0xa8, "Darwin UFS"),
    (0xa9, "NetBSD"),
    (0xab, "Darwin boot"),
    (0xaf, "HFS"),
    (0xb7, "BSDI"),
    (0xb8, "BSDI swap"),
    (0xbc, "Acronis"),
    (0xbe, "Solaris boot"),
    (0xbf, "Solaris"),
    (0xc1, "secured FAT12"),
    (0xc4, "secured FAT16"),
    (0xc6, "sec. Huge-bad FAT16"),
    (0xc7, "Syrinx Boot-bad NTFS"),
    (0xd8, "CP/M-86"),
    (0xdb, "CP/M"),
    (0xde, "Dell Utility"),
    (0xe1, "SpeedStor FAT12 ext"),
    (0xe3, "DOS RO"),
    (0xe4, "SpeedStor FAT16 ext"),
    (0xea, "Boot (BLS)"),
    (0xeb, "BeFS"),
    (0xee, "EFI GPT"),
    (0xef, "EFI (FAT-12/16/32)"),
    (0xf0, "Linux/PA-RISC boot"),
    (0xf1, "Storage Dimensions"),
    (0xf2, "DOS secondary"),
    (0xf4, "SpeedStor"),
    (0xfb, "VMFS"),
    (0xfd, "Linux RAID"),
    (0xfe, "LANstep"),
    (0xff, "Xenix bad block"),
];

/// `get_partition_typename_i386_aux`.
pub fn i386_typename(part_type: u32) -> Option<&'static str> {
    I386_SYS_TYPES
        .iter()
        .find(|(t, _)| *t == part_type)
        .map(|(_, n)| *n)
}

/// `is_extended`.
pub fn is_extended(part_type: u32) -> bool {
    matches!(part_type, 0x0f | 0x05 | 0x85)
}

/// `set_part_type_i386`: valido si !=0, <=255 y no extendido.
pub fn set_part_type_ok(v: u32) -> bool {
    v != 0 && v <= 255 && !is_extended(v)
}

/// `is_part_known_i386`: != P_NO_OS (0) y != P_UNK (255).
pub fn is_part_known(type_i386: u32) -> bool {
    type_i386 != 0 && type_i386 != 255
}

/// Geometria candidatas aceptada en `get_geometry_from_i386mbr`.
pub fn geom_is_trusted(heads: u32, sph: u32) -> bool {
    sph == 32
        || (sph == 63 && matches!(heads, 16 | 32 | 64 | 128 | 240 | 255))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote109() {
        assert_eq!(i386_typename(0x83), Some("Linux"));
        assert_eq!(i386_typename(0xee), Some("EFI GPT"));
        assert_eq!(i386_typename(0x08), None);
        assert!(is_extended(0x05) && is_extended(0x0f) && is_extended(0x85));
        assert!(!is_extended(0x83));
        assert!(set_part_type_ok(0x83));
        assert!(!set_part_type_ok(0x05));
        assert!(!set_part_type_ok(0));
        assert!(is_part_known(0x83));
        assert!(!is_part_known(0xff));
        assert!(geom_is_trusted(16, 63));
        assert!(!geom_is_trusted(17, 63));
        assert!(geom_is_trusted(99, 32));
    }
}
