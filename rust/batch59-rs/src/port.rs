//! Puerto Rust de `src/file_stu.c` (internalmente
//! `file_stuffit.c`), `src/file_studio.c`, `src/file_tax.c` y
//! `src/file_template.c`: safe Rust; `lib.rs` exporta bajo los
//! nombres C las hints y los `header_check_*` /
//! `register_header_check_*` equivalentes para verificacion
//! contra el C enlazado (mismo patron que `batch58-rs`).
//!
//! Quirks por formato (fieles al C):
//! - `stuffit` (fichero `file_stu.c`): firma "StuffIt"; sin
//!   chequeo. Extension de hint "sit".
//! - `studio`: firma "silhouette04;"; calc le32@14+77 sin
//!   chequeo previo; min=77. Size compartidos.
//! - `tax`: firma "TTFN\x01\x01"; sin chequeo. max propio
//!   100 MiB en la hint.
//! - `template`: PLANTILLA sin compilar (macros
//!   HEADER_MAGIC/etc. sin definir): no aporta firma real al
//!   binario; se porta su hint/check transliterados con
//!   constantes documentadas como NO enlazadas contra el C
//!   compilado (verificado por inspeccion: `gcc -E` lo deja
//!   sin simbolos). Se incluye para cerrar la unidad de
//!   analisis como las demas, con su propio test.

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;
/// `max_filesize=100*1024*1024` de `file_hint_tax`.
pub const TAX_MAX_FILESIZE: u64 = 100 * 1024 * 1024;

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

fn le32_at(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

/// `file_hint_stuffit` (`src/file_stu.c:38`, fichero de
/// StuffIt; el guard de compilacion es `SINGLE_FORMAT_stuffit`).
pub const STUFFIT_HEADER: [u8; 7] = [b'S', b't', b'u', b'f', b'f', b'I', b't'];
pub const HINT_STUFFIT: FormatHint = FormatHint {
    extension: "sit",
    description: "StuffIt Archive",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &STUFFIT_HEADER,
};

/// `file_hint_studio` (`src/file_studio.c:38`).
pub const HINT_STUDIO: FormatHint = FormatHint {
    extension: "studio",
    description: "Silhouette Cameo cutting machine",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"silhouette04;",
};
/// `sizeof(struct silhouette_header)`=18; size le32@14
/// (12+2, packed sin padding); suma fija 77 y min=77.
pub const STUDIO_HEADER_SIZE: usize = 18;
pub const STUDIO_SIZE_OFF: usize = 14;
pub const STUDIO_ADD: u64 = 77;

/// Calc de `header_check_studio`: le32@14 + 77 (sin chequeo).
pub fn studio_calc(buffer: &[u8]) -> Option<u64> {
    Some(u64::from(le32_at(buffer, STUDIO_SIZE_OFF)?) + STUDIO_ADD)
}

/// `file_hint_tax` (`src/file_tax.c:38`).
pub const TAX_HEADER: [u8; 6] = [b'T', b'T', b'F', b'N', 0x01, 0x01];
pub const HINT_TAX: FormatHint = FormatHint {
    extension: "tax",
    description: "Turbo Tax",
    max_filesize: TAX_MAX_FILESIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: &TAX_HEADER,
};

/// `file_hint_EXTENSION` (`src/file_template.c:37`): plantilla.
/// La firma/footer reales son macros sin definir en el arbol;
/// el hint/check transliterados usan la extension literal.
pub const HINT_TEMPLATE: FormatHint = FormatHint {
    extension: "EXTENSION",
    description: "EXTENSION",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
    sig_offset: 0,
    signature: b"",
};

#[cfg(test)]
mod tests {
    use super::*;

    fn put32le(b: &mut [u8], off: usize, v: u32) {
        b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }

    #[test]
    fn hints_lote59() {
        assert_eq!(HINT_STUFFIT.extension, "sit");
        assert_eq!(HINT_STUFFIT.description, "StuffIt Archive");
        assert_eq!(HINT_STUFFIT.signature, &STUFFIT_HEADER);
        assert_eq!(STUFFIT_HEADER.len(), 7);
        assert_eq!(HINT_STUDIO.extension, "studio");
        assert_eq!(HINT_STUDIO.description, "Silhouette Cameo cutting machine");
        assert_eq!(HINT_STUDIO.signature, b"silhouette04;");
        assert_eq!(STUDIO_HEADER_SIZE, 18);
        assert_eq!(STUDIO_SIZE_OFF, 14);
        assert_eq!(STUDIO_ADD, 77);
        assert_eq!(HINT_TAX.extension, "tax");
        assert_eq!(HINT_TAX.description, "Turbo Tax");
        assert_eq!(HINT_TAX.max_filesize, TAX_MAX_FILESIZE);
        assert_eq!(HINT_TAX.signature, &TAX_HEADER);
        assert_eq!(HINT_TEMPLATE.extension, "EXTENSION");
        assert_eq!(HINT_TEMPLATE.description, "EXTENSION");
        assert_eq!(HINT_TEMPLATE.signature.len(), 0);
        for h in [HINT_STUFFIT, HINT_STUDIO, HINT_TEMPLATE] {
            assert_eq!(h.max_filesize, PHOTOREC_MAX_FILE_SIZE);
            assert_eq!(h.recover, 1);
            assert_eq!(h.enable_by_default, 1);
        }
        assert_eq!(HINT_TAX.recover, 1);
        assert_eq!(HINT_TAX.enable_by_default, 1);
    }

    #[test]
    fn aceptaciones_lote59() {
        let mut s = vec![0u8; 18];
        s[0..13].copy_from_slice(b"silhouette04;");
        put32le(&mut s, STUDIO_SIZE_OFF, 1000);
        assert_eq!(studio_calc(&s), Some(1077));
        assert_eq!(studio_calc(&[0u8; 8]), None);
    }
}
