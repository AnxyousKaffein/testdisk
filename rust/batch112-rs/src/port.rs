//! Puerto Rust de `partxbox.c`: predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// Tabla de tipos XBOX (`xbox_sys_types`) en orden.
pub const XBOX_SYS_TYPES: &[(u32, Option<&str>)] = &[(0, Some("Unknown")), (1, Some("FATX"))];

/// `get_partition_typename_xbox_aux`.
pub fn xbox_typename(part_type: u32) -> Option<&'static str> {
    XBOX_SYS_TYPES
        .iter()
        .find(|(t, _)| *t == part_type)
        .and_then(|(_, n)| *n)
}

/// Offsets de particiones XBOX de `read_part_xbox`.
pub const XBOX_OFFSETS: [u64; 5] = [0x0008_0000, 0x2ee8_0000, 0x5dc8_0000, 0x8ca8_0000, 0xabe8_0000];

/// `set_part_type_xbox`: valido si 1..=255.
pub fn set_part_type_ok(v: u32) -> bool {
    v > 0 && v <= 255
}

/// `is_part_known_xbox`: tipo != PXBOX_UNK (0).
pub fn is_part_known(type_xbox: u32) -> bool {
    type_xbox != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote112() {
        assert_eq!(xbox_typename(0), Some("Unknown"));
        assert_eq!(xbox_typename(1), Some("FATX"));
        assert_eq!(xbox_typename(2), None);
        assert!(set_part_type_ok(1));
        assert!(!set_part_type_ok(0));
        assert!(is_part_known(1));
        assert!(!is_part_known(0));
        assert_eq!(XBOX_OFFSETS[0], 0x80000);
    }
}
