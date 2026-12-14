//! Puerto Rust de `partmac.c`: predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// Tabla de tipos Mac (part_type -> nombre) en el orden de `mac_sys_types`.
pub const MAC_SYS_TYPES: &[(u32, &str)] = &[
    (1, "Driver43"),
    (2, "Driver_ATA"),
    (3, "Driver_IOKit"),
    (4, "Free"),
    (5, "FWDriver"),
    (0x82, "Swap"),
    (0x83, "Linux"),
    (0xEB, "BeFS"),
    (0xAF, "HFS"),
    (6, "partition_map"),
    (7, "Patches"),
    (8, "Unknown"),
    (9, "NewWorld"),
    (10, "Driver"),
    (11, "MFS"),
    (12, "ProDOS"),
    (13, "DOS_FAT_32"),
];

/// `get_partition_typename_mac_aux`.
pub fn mac_typename(part_type_mac: u32) -> Option<&'static str> {
    MAC_SYS_TYPES
        .iter()
        .find(|(t, _)| *t == part_type_mac)
        .map(|(_, n)| *n)
}

/// Mapeo dpme_type (con nombre) -> part_type_mac de `read_part_mac`.
pub fn mac_type_from_dpme(dpme_type: &[u8], dpme_name: &[u8]) -> u32 {
    let t = cstr(dpme_type);
    match t.as_str() {
        "Apple_UNIX_SVR2" => {
            let n = cstr(dpme_name);
            if n == "Swap" || n == "swap" {
                0x82
            } else {
                0x83
            }
        }
        "Apple_Bootstrap" => 9,
        "Apple_Scratch" => 0x82,
        "Apple_Driver" => 10,
        "Apple_Driver43" => 1,
        "Apple_Driver_ATA" => 2,
        "Apple_Driver_IOKit" => 3,
        "Apple_Free" => 4,
        "Apple_FWDriver" => 5,
        "Apple_partition_map" => 6,
        "Apple_Patches" => 7,
        "Apple_HFS" => 0xAF,
        "Apple_MFS" => 11,
        "Apple_PRODOS" => 12,
        "Be_BFS" => 0xEB,
        "DOS_FAT_32" => 13,
        _ => 8,
    }
}

fn cstr(b: &[u8]) -> String {
    let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
    String::from_utf8_lossy(&b[..end]).into_owned()
}

/// `set_part_type_mac`: valido si 1..=255.
pub fn set_part_type_ok(v: u32) -> bool {
    v > 0 && v <= 255
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote108() {
        assert_eq!(mac_typename(0xAF), Some("HFS"));
        assert_eq!(mac_typename(13), Some("DOS_FAT_32"));
        assert_eq!(mac_typename(99), None);
        assert_eq!(
            mac_type_from_dpme(b"Apple_UNIX_SVR2\0xxxx", b"Swap\0xxxx"),
            0x82
        );
        assert_eq!(mac_type_from_dpme(b"Apple_HFS\0", b"\0"), 0xAF);
        assert!(set_part_type_ok(255));
        assert!(!set_part_type_ok(0));
        assert!(!set_part_type_ok(256));
    }
}
