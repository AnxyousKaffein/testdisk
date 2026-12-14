//! Puerto Rust de `misc.c`: predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// Formato de `get_os` en Linux (uname).
pub fn format_os(sysname: &str, release: &str, version: &str, machine: &str) -> String {
    format!("{}, kernel {} ({}) {}", sysname, release, version, machine)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote132() {
        assert_eq!(
            format_os("Linux", "6.1", "#1 SMP", "x86_64"),
            "Linux, kernel 6.1 (#1 SMP) x86_64"
        );
    }
}
