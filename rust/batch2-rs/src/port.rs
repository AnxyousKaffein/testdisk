//! Puerto Rust de los hints firma-only `src/file_c4d.c`,
//! `src/file_cpi.c`, `src/file_dim.c` y `src/file_mpl.c`: safe Rust;
//! `lib.rs` exporta bajo los nombres C `file_hint_{c4d,cpi,dim,mpl}`
//! y los `header_check_*` / `register_header_check_*` equivalentes
//! para verificacion contra el C enlazado (mismo patron que `cam-rs`).
//!
//! La decision `header_check` es constante en los cuatro: reset +
//! extension del hint + return 1 (el matching de la firma lo hace el
//! motor de `filegen.c` comparando offset/longitud/bytes).
//! `max_filesize` es `PHOTOREC_MAX_FILE_SIZE=(1<<41)-1` en los cuatro.

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;

/// Tabla pura de un formato (campos de `file_hint_t` + firma registrada).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormatHint {
    pub extension: &'static str,
    pub description: &'static str,
    pub max_filesize: u64,
    pub recover: i32,
    pub enable_by_default: u32,
    pub sig_offset: u32,
    pub signature: &'static [u8],
}

/// `file_hint_c4d` (`src/file_c4d.c:37`): firma `"QC4DC4D6"` en 0.
pub const HINT_C4D: FormatHint = FormatHint {
    extension: "c4d",
    description: "Cinema 4d",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"QC4DC4D6",
};

/// `file_hint_cpi` (`src/file_cpi.c:37`): firma `"HDMV0100"` en 0.
pub const HINT_CPI: FormatHint = FormatHint {
    extension: "cpi",
    description: "AVCHD Clip Information",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"HDMV0100",
};

/// `file_hint_dim` (`src/file_dim.c:37`): firma `"SPCI"` en 0x0c.
pub const HINT_DIM: FormatHint = FormatHint {
    extension: "diskimage",
    description: "SunPCI Disk Image",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0x0c,
    signature: b"SPCI",
};

/// `file_hint_mpl` (`src/file_mpl.c:37`): firma `"MPLS0100"` en 0.
pub const HINT_MPL: FormatHint = FormatHint {
    extension: "mpl",
    description: "AVHCD playlist",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"MPLS0100",
};

/// Decision de `header_check_*` de firma-only (los cuatro): siempre 1.
pub fn header_check_accepts() -> (bool, i32) {
    (true, 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hints_lote2() {
        assert_eq!(HINT_C4D.extension, "c4d");
        assert_eq!(HINT_C4D.description, "Cinema 4d");
        assert_eq!(HINT_C4D.signature, b"QC4DC4D6");
        assert_eq!(HINT_C4D.sig_offset, 0);
        assert_eq!(HINT_CPI.extension, "cpi");
        assert_eq!(HINT_CPI.description, "AVCHD Clip Information");
        assert_eq!(HINT_CPI.signature, b"HDMV0100");
        assert_eq!(HINT_DIM.extension, "diskimage");
        assert_eq!(HINT_DIM.description, "SunPCI Disk Image");
        assert_eq!(HINT_DIM.signature, b"SPCI");
        assert_eq!(HINT_DIM.sig_offset, 0x0c);
        assert_eq!(HINT_MPL.extension, "mpl");
        assert_eq!(HINT_MPL.description, "AVHCD playlist");
        assert_eq!(HINT_MPL.signature, b"MPLS0100");
        for h in [HINT_C4D, HINT_CPI, HINT_DIM, HINT_MPL] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
        assert_eq!(PHOTOREC_MAX_FILE_SIZE, (1u64 << 41) - 1);
        assert_eq!(header_check_accepts(), (true, 1));
    }
}
