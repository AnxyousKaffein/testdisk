//! Puerto Rust de `fidentify.c` (build sin FramaC):
//! predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// READ_SIZE de fidentify.
pub const READ_SIZE: usize = 1024 * 512;
/// OPT_CHECK.
pub const OPT_CHECK: u32 = 1;
/// OPT_TIME.
pub const OPT_TIME: u32 = 2;
/// PHOTOREC_MAX_FILE_SIZE (2^41-1 en este build).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = ((1u64 << 41) - 1);
/// DC_CONTINUE.
pub const DC_CONTINUE: i32 = 1;
/// DC_STOP.
pub const DC_STOP: i32 = 2;
/// DC_ERROR.
pub const DC_ERROR: i32 = 3;
/// VERSION del arbol.
pub const VERSION: &str = "7.3-WIP";
/// TESTDISKDATE del arbol.
pub const TESTDISKDATE: &str = "August 2026";
/// VERSION_C como CStr.
pub const VERSION_C: &std::ffi::CStr = c"7.3-WIP";
/// TESTDISKDATE_C como CStr.
pub const TESTDISKDATE_C: &std::ffi::CStr = c"August 2026";

/// Condicion de entrada a data_check en file_identify.
pub fn needs_check(has_file_check: bool, has_data_check: bool, options: u32, time: i64) -> bool {
    (has_file_check || has_data_check) && ((options & OPT_CHECK) != 0 || ((options & OPT_TIME) != 0 && time == 0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote141() {
        assert_eq!(READ_SIZE, 512 * 1024);
        assert_eq!(PHOTOREC_MAX_FILE_SIZE, 2199023255551);
        assert!(needs_check(true, false, OPT_CHECK, 0));
        assert!(needs_check(false, true, OPT_TIME, 0));
        assert!(!needs_check(false, true, OPT_TIME, 123));
        assert!(!needs_check(false, false, OPT_CHECK, 0));
    }
}
