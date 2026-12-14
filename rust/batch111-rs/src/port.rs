//! Puerto Rust de `partsun.c`: predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// Tabla de tipos Sun (`sun_sys_types`) en orden.
pub const SUN_SYS_TYPES: &[(u32, &str)] = &[
    (0, "Empty"),
    (1, "Boot"),
    (2, "SunOS root"),
    (3, "SunOS swap"),
    (4, "SunOS usr"),
    (5, "Whole disk"),
    (6, "SunOS stand"),
    (7, "SunOS var"),
    (8, "SunOS home"),
    (9, "SunOS alt."),
    (10, "SunOS cachefs"),
    (130, "Linux swap"),
    (131, "Linux native"),
    (142, "Linux LVM"),
    (253, "Linux raid autodetect"),
];

/// `get_partition_typename_sun_aux`.
pub fn sun_typename(part_type: u32) -> Option<&'static str> {
    SUN_SYS_TYPES
        .iter()
        .find(|(t, _)| *t == part_type)
        .map(|(_, n)| *n)
}

/// `set_part_type_sun`: valido si 1..=255.
pub fn set_part_type_ok(v: u32) -> bool {
    v > 0 && v <= 255
}

/// `is_part_known_sun`: tipo != PSUN_UNK (255).
pub fn is_part_known(type_sun: u32) -> bool {
    type_sun != 255
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote111() {
        assert_eq!(sun_typename(2), Some("SunOS root"));
        assert_eq!(sun_typename(253), Some("Linux raid autodetect"));
        assert_eq!(sun_typename(99), None);
        assert!(set_part_type_ok(255));
        assert!(!set_part_type_ok(0));
        assert!(is_part_known(2));
        assert!(!is_part_known(255));
    }
}
