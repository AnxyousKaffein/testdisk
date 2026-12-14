//! Puerto Rust de `src/file_pzf.c`, `src/file_pzh.c`,
//! `src/file_qdf.c` y `src/file_qkt.c`: safe Rust; `lib.rs` exporta
//! bajo los nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion contra
//! el C enlazado (mismo patron que `batch48-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `pzf`: firma PCFFGRA4; footer propio (15xFF 01 40) sin extra.
//! - `pzh`: firma binaria en 0x9c4; rename propio (lee desde
//!   0x9ce, fuerza ext "pzh" en la llamada: force=0 en el C);
//!   min=0x9c4+10.
//! - `qdf`: firma binaria de 6B; guarda adv solo si el recovery
//!   viejo es DOC (hint externa de `file_doc.c`, diferida).
//! - `qkt`: firma qktk; sin chequeo. max propio 1 GiB en hint.

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;
/// `max_filesize=1024*1024*1024` de `file_hint_qkt`.
pub const QKT_MAX_FILESIZE: u64 = 1024 * 1024 * 1024;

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

/// `file_hint_pzf` (`src/file_pzf.c:37`).
pub const PZF_HEADER: [u8; 8] = [b'P', b'C', b'F', b'F', b'G', b'R', b'A', b'4'];
pub const HINT_PZF: FormatHint = FormatHint {
    extension: "pzf",
    description: "GraphPrism 4",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &PZF_HEADER,
};
/// Footer de `file_check_pzf` sin extra: 15 bytes 0xFF, 01, 40.
pub const PZF_FOOTER: [u8; 17] = [
    0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
    0xff, 0xff, 0xff, 0x01, 0x40,
];
pub const PZF_FOOTER_EXTRA: u32 = 0;

/// `file_hint_pzh` (`src/file_pzh.c:39`).
pub const PZH_HEADER: [u8; 10] = [0x00, 0x00, 0x01, b'8', b'.', b'0', 0x00, 0x02, 0x05, 0x03];
pub const HINT_PZH: FormatHint = FormatHint {
    extension: "pzh",
    description: "Presto",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0x9c4,
    signature: &PZH_HEADER,
};
/// `min_filesize=0x9c4+sizeof(pzh_header)` y offset de lectura
/// del rename (0x9ce, fseek en el C con `fseek` plano).
pub const PZH_MIN: u64 = 0x9c4 + 10;
pub const PZH_NAME_OFF: u64 = 0x9ce;

/// `file_hint_qdf` (`src/file_qdf.c:41`).
pub const QDF_HEADER: [u8; 6] = [0xAC, 0x9E, 0xBD, 0x8F, 0x00, 0x00];
pub const HINT_QDF: FormatHint = FormatHint {
    extension: "qdf",
    description: "Quicken",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &QDF_HEADER,
};

/// `file_hint_qkt` (`src/file_qkt.c:37`).
pub const QKT_HEADER: [u8; 8] = [b'q', b'k', b't', b'k', 0x00, 0x00, 0x00, 0x08];
pub const HINT_QKT: FormatHint = FormatHint {
    extension: "qkt",
    description: "Apple QuickTake 100",
    max_filesize: QKT_MAX_FILESIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &QKT_HEADER,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hints_lote49() {
        assert_eq!(HINT_PZF.extension, "pzf");
        assert_eq!(HINT_PZF.description, "GraphPrism 4");
        assert_eq!(HINT_PZF.signature, &PZF_HEADER);
        assert_eq!(PZF_HEADER.len(), 8);
        assert_eq!(PZF_FOOTER.len(), 17);
        assert_eq!(PZF_FOOTER[15], 0x01);
        assert_eq!(PZF_FOOTER[16], 0x40);
        assert!(PZF_FOOTER[..15].iter().all(|&b| b == 0xff));
        assert_eq!(HINT_PZH.extension, "pzh");
        assert_eq!(HINT_PZH.description, "Presto");
        assert_eq!(HINT_PZH.sig_offset, 0x9c4);
        assert_eq!(HINT_PZH.signature, &PZH_HEADER);
        assert_eq!(PZH_HEADER.len(), 10);
        assert_eq!(PZH_MIN, 0x9c4 + 10);
        assert_eq!(PZH_NAME_OFF, 0x9ce);
        assert_eq!(HINT_QDF.extension, "qdf");
        assert_eq!(HINT_QDF.description, "Quicken");
        assert_eq!(HINT_QDF.signature, &QDF_HEADER);
        assert_eq!(HINT_QKT.extension, "qkt");
        assert_eq!(HINT_QKT.description, "Apple QuickTake 100");
        assert_eq!(HINT_QKT.max_filesize, QKT_MAX_FILESIZE);
        assert_eq!(QKT_MAX_FILESIZE, 1024 * 1024 * 1024);
        assert_eq!(HINT_QKT.signature, &QKT_HEADER);
        for h in [HINT_PZF, HINT_PZH, HINT_QDF] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
        assert_eq!(HINT_QKT.recover, 1);
        assert_eq!(HINT_QKT.enable_by_default, 1);
    }
}
