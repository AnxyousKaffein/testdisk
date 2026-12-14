//! Puerto Rust de `phmain.c`: predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// VERSION del arbol.
pub const VERSION: &str = "7.3-WIP";
/// TESTDISKDATE del arbol.
pub const TESTDISKDATE: &str = "August 2026";
/// VERSION_C como CStr (printf %s).
pub const VERSION_C: &std::ffi::CStr = c"7.3-WIP";
/// TESTDISKDATE_C como CStr.
pub const TESTDISKDATE_C: &std::ffi::CStr = c"August 2026";
/// DEFAULT_RECUP_DIR.
pub const DEFAULT_RECUP_DIR: &str = "recup_dir";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote131() {
        assert_eq!(DEFAULT_RECUP_DIR, "recup_dir");
        assert_eq!(VERSION_C.to_str().unwrap(), "7.3-WIP");
    }
}
