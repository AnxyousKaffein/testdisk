//! Puerto Rust de `src/file_txt.c` (parte pura): safe Rust;
//! `lib.rs` exporta bajo los nombres C las hints
//! `file_hint_fasttxt/snz/txt` y los header/data/file checks
//! equivalentes para verificacion contra el C enlazado
//! (mismo patron que `batch83-rs`).
//!
//! Quirks (fieles al C):
//! - `filtre`: tabla de caracteres de texto permitidos.
//! - `UTF2Lat`: UTF-8 -> latin1 minúsculas con rechazo temprano.
//! - `is_random`: índice de coincidencia chi² normalizado.
//! - `header_check_txt` gigante con buffer_lower estático:
//!   emlx/bat/asp/vb/vcf/shebang y detección por contenido.

#![forbid(unsafe_code)]

/// `PHOTOREC_MAX_FILE_SIZE` en LP64 no-DJGPP (`src/filegen.h:36`).
pub const PHOTOREC_MAX_FILE_SIZE: u64 = (1u64 << 41) - 1;

/// Tabla pura de una hint (`file_txt.c`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormatHint {
    pub extension: &'static str,
    pub description: &'static str,
    pub max_filesize: u64,
    pub recover: i32,
    pub enable_by_default: u32,
}

/// `file_hint_fasttxt` (`src/file_txt.c:137`).
pub const HINT_FASTTXT: FormatHint = FormatHint {
    extension: "tx?",
    description: "Text files with header: rtf,xml,xhtml,mbox/imm,pm,ram,reg,sh,slk,stp,jad,url",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_snz` (`src/file_txt.c:146`).
pub const HINT_SNZ: FormatHint = FormatHint {
    extension: "snz",
    description: "Olfaction SeeNez odorama",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};
/// `file_hint_txt` (`src/file_txt.c:155`).
pub const HINT_TXT: FormatHint = FormatHint {
    extension: "txt",
    description: "Other text files: txt,html,asp,bat,C,jsp,perl,php,py/emlx... scripts",
    max_filesize: PHOTOREC_MAX_FILE_SIZE,
    recover: 1,
    enable_by_default: 1,
};

/// Cabecera fasttxt (string, len, extension) — transliterada de
/// `fasttxt_headers` (`src/file_txt.c:166`), sin la rama
/// DISABLED_FOR_FRAMAC (el resto sí se compila).
pub const FASTTXT_HEADERS: &[(&[u8], &'static str)] = &[
    (b"#!/bin/bash", "sh"),
    (b"#!/bin/ksh", "sh"),
    (b"#!/bin/sh", "sh"),
    (b"#! /bin/bash", "sh"),
    (b"#! /bin/ksh", "sh"),
    (b"#! /bin/sh", "sh"),
    (b"#!/usr/bin/env groovy", "groovy"),
    (b"#!/usr/bin/env perl", "pl"),
    (b"#!/usr/bin/env php", "php"),
    (b"#!/usr/bin/env python", "py"),
    (b"#!/usr/bin/env ruby", "rb"),
    (b"Opera Hotlist version 2.0", "adr"),
    (b"VERSION 1.0 CLASS\r\nBEGIN", "cls"),
    (b"REM GENRE ", "cue"),
    (b"FILE \"", "cue"),
    (b"TABLE\r\n0,1\r\n", "dif"),
    (b"vSg4q7j8GLrtf", "dp"),
    (b"-----BEGIN DSA PRIVATE KEY-----", "dsa"),
    (b"1\t\t\t\t\tthis file\t", "emka"),
    (b"package main", "go"),
    (b"ENVI\r\ndescription", "hdr"),
    (b"MIDlet-1:", "jad"),
    (b"{\"title\":\"\",\"id\":1,\"dateAdded\":", "json"),
    (b"-----BEGIN RSA PRIVATE KEY-----", "key"),
    (b"#LyX 1.", "lyx"),
    (b"#LyX 2.", "lyx"),
    (b"\n\\version \"", "ly"),
    (b"#EXTM3U", "m3u"),
    (b"--- Mnemosyne Data Base --- Format Version 2 ---", "mem"),
    (b"// <!-- <mdb:mork:z", "msf"),
    (b"-- MySQL dump ", "sql"),
    (b"-- phpMyAdmin SQL Dump", "sql"),
    (b"--\n-- PostgreSQL database cluster dump", "sql"),
    (b"--\r\n-- PostgreSQL database cluster dump", "sql"),
    (b"# ************************************************************\n# Sequel Pro SQL dump", "sql"),
    (b"---- BEGIN SSH2 PUBLIC KEY ----", "ppk"),
    (b"PuTTY-User-Key-File-2:", "ppk"),
    (b"-----BEGIN PGP PRIVATE KEY BLOCK-----", "priv"),
    (b"-----BEGIN PGP PUBLIC KEY BLOCK-----", "pub"),
    (b"# ptGui project file", "pts"),
    (b"ssh-dss AAAAB3", "pub"),
    (b"ssh-rsa AAAAB3", "pub"),
    (b"<!DOCTYPE qgis ", "qgs"),
    (b"rtsp://", "ram"),
    (b"REGEDIT4", "reg"),
    (b"<REAPER_PROJECT ", "rpp"),
    (b"#SeeNez ", "SeeNezSST"),
    (b"ID;PSCALC3", "slk"),
    (b"ISO-10303-21;", "stp"),
    (b"[InternetShortcut]", "url"),
    (b"<BackupMeta Id=\"", "vbm"),
    (b"<?wpl version=\"1.0\"?>", "wpl"),
    (b"BEGIN:VBKM", "url"),
    (b"({\"windows\":[{\"tabs\":[{\"entries\":[{\"url\":\"", "sessionstore.js"),
    (b"Model {", "mdl"),
    (b"[.ShellClassInfo]", "Desktop.ini"),
    (b"<fotobook ", "mcf"),
    (b"{\r\n    \"accounts\": {", "wallet"),
    (b"{\r\n    \"keystore\": {", "wallet"),
    (b"{\r\n    \"addresses\": {", "wallet"),
    (b"{\r\n    \"addr_history\": {", "wallet"),
    (b"{\r\n    \"accounts_expanded\": {", "wallet"),
    (b"{\n    \"accounts\": {", "wallet"),
    (b"{\n    \"keystore\": {", "wallet"),
    (b"{\n    \"addresses\": {", "wallet"),
    (b"{\n    \"addr_history\": {", "wallet"),
    (b"{\n    \"accounts_expanded\": {", "wallet"),
    (b"{\n  \"encrypted_seed\": ", "wallet"),
];

/// `filtre` (`src/file_txt.c:299`).
pub fn filtre(car: u32) -> bool {
    match car {
        0x7c | 0x80 | 0x92 | 0x99 | 0x9c | 0xa0 | 0xa1 | 0xa2 | 0xa3 | 0xa7 | 0xa8
        | 0xa9 | 0xab | 0xae | 0xb0 | 0xb4 | 0xb7 | 0xbb | 0xc0 | 0xc7 | 0xc9 | 0xd6
        | 0xd7 | 0xd9 | 0xdf | 0xe0 | 0xe1 | 0xe2 | 0xe3 | 0xe4 | 0xe6 | 0xe7 | 0xe8
        | 0xe9 | 0xea | 0xeb | 0xed | 0xee | 0xef | 0xf4 | 0xf6 | 0xf8 | 0xf9 | 0xfa
        | 0xfb | 0xfc => return true,
        _ => {}
    }
    car == 0x08
        || car == 0x09
        || car == 0x0d
        || car == 0x0a
        || (0x20..=0x7e).contains(&car)
        || (0x82..=0x8d).contains(&car)
        || (0x93..=0x98).contains(&car)
}

/// `has_newline` (`src/file_txt.c:365`).
pub fn has_newline(buffer: &[u8]) -> bool {
    let n = buffer.len().min(512);
    for i in 0..n {
        if buffer[i] == 0 {
            break;
        }
        if buffer[i] == b'\n' {
            return true;
        }
    }
    false
}

/// `is_csv` (`src/file_txt.c:388`).
pub fn is_csv(buffer: &[u8]) -> bool {
    let mut cur: u32 = 0;
    let mut per_line: u32 = 0;
    let mut lines: u32 = 0;
    for &c in buffer {
        if c == b';' {
            cur += 1;
        } else if c == b'\n' {
            if lines == 0 {
                if cur == 0 {
                    return false;
                }
                per_line = cur;
            }
            if cur != per_line {
                return false;
            }
            lines += 1;
            cur = 0;
        }
    }
    lines >= 10
}

/// `is_fortran` (`src/file_txt.c:430`): buffer NUL-terminado.
pub fn is_fortran(buffer: &[u8]) -> bool {
    let text: &[u8] = match buffer.iter().position(|b| *b == 0) {
        Some(i) => &buffer[..i],
        None => buffer,
    };
    let mut pos = 0usize;
    for _ in 0..10 {
        match find_subslice(&text[pos..], b"\n      ") {
            Some(off) => {
                pos += off + 1;
            }
            None => return false,
        }
    }
    find_subslice(text, b"integer").is_some()
}

/// `is_ini` (`src/file_txt.c:466`): buffer NUL-terminado.
pub fn is_ini(buffer: &[u8]) -> bool {
    let text: &[u8] = match buffer.iter().position(|b| *b == 0) {
        Some(i) => &buffer[..i],
        None => buffer,
    };
    if text.first() != Some(&b'[') {
        return false;
    }
    let mut i = 1usize;
    while i < text.len() {
        let c = text[i];
        if c == b']' {
            return i > 3;
        }
        if !c.is_ascii_alphanumeric() && c != b' ' {
            return false;
        }
        i += 1;
    }
    false
}

/// `is_random` (`src/file_txt.c:507`): índice de coincidencia.
pub fn is_random(buffer: &[u8]) -> f64 {
    if buffer.len() < 2 {
        return 1.0;
    }
    let mut stats = [0u64; 256];
    for &b in buffer {
        stats[b as usize] += 1;
    }
    let mut ind: u64 = 0;
    for &c in &stats {
        if c > 0 {
            ind += c * (c - 1);
        }
    }
    let n = buffer.len() as f64;
    ind as f64 / n / (n - 1.0)
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// `UTF2Lat` (`src/file_txt.c:569`): escribe en `dst` (con un byte
/// extra para NUL) y devuelve bytes escritos (sin NUL).
pub fn utf2lat(dst: &mut [u8], src: &[u8]) -> usize {
    let buf_len = dst.len();
    if buf_len == 0 {
        return 0;
    }
    let mut offset_dst = 0usize;
    let mut p = 0usize;
    // El C itera con p+2-buf < buf_len(destino); en el uso real el
    // origen cabe en el destino, asi que equivale a recorrer todo
    // el origen con guardas de lectura por construccion.
    while p < src.len() && offset_dst + 1 < buf_len {
        let b0 = src[p];
        if b0 == 0 {
            break;
        }
        let mut q: u8 = 0;
        if (b0 & 0xf0) == 0xe0 && p + 2 < src.len() && (src[p + 1] & 0xc0) == 0x80 && (src[p + 2] & 0xc0) == 0x80 {
            // UTF8 l=3
            if b0 == 0xE2 {
                match (src[p + 1], src[p + 2]) {
                    (0x80, 0x93) => q = 150,
                    (0x80, 0x94) => q = 151,
                    (0x80, 0x98) => q = 145,
                    (0x80, 0x99) => q = b'\'',
                    (0x80, 0x9A) => q = 130,
                    (0x80, 0x9C) => q = 147,
                    (0x80, 0x9D) => q = 148,
                    (0x80, 0x9E) => q = 132,
                    (0x80, 0xA0) => q = 134,
                    (0x80, 0xA1) => q = 135,
                    (0x80, 0xA2) => q = 149,
                    (0x80, 0xA6) => q = 133,
                    (0x80, 0xB0) => q = 137,
                    (0x80, 0xB9) => q = 139,
                    (0x80, 0xBA) => q = 155,
                    (0x82, 0xAC) => q = 128,
                    (0x84, 0xA2) => q = 153,
                    _ => {}
                }
            }
            p += 3;
        } else if (b0 & 0xe0) == 0xc0 && p + 1 < src.len() && (src[p + 1] & 0xc0) == 0x80 {
            // UTF8 l=2
            if b0 == 0xC2 {
                let tmp = (src[p + 1] | 0x80) & 0xBF;
                q = if tmp == 0xA0 { b' ' } else { tmp };
            } else if b0 == 0xC3 {
                q = if src[p + 1] == 0xB3 { 162 } else { src[p + 1] | 0xC0 };
            } else if b0 == 0xC5 {
                q = match src[p + 1] {
                    0x92 => 140,
                    0x93 => 156,
                    0xA0 => 138,
                    0xA1 => 154,
                    0xB8 => 143,
                    0xBD => 142,
                    0xBE => 158,
                    _ => 0,
                };
            } else if b0 == 0xC6 {
                if src[p + 1] == 0x92 {
                    q = 131;
                }
            } else if b0 == 0xCB {
                q = match src[p + 1] {
                    0x86 => 136,
                    0x9C => 152,
                    _ => 0,
                };
            }
            p += 2;
        } else if b0.is_ascii_uppercase() {
            q = b0 - b'A' + b'a';
            p += 1;
        } else {
            q = b0;
            p += 1;
        }
        if q == 0 || !filtre(u32::from(q)) {
            dst[offset_dst] = 0;
            return offset_dst;
        }
        dst[offset_dst] = q;
        offset_dst += 1;
    }
    if offset_dst < buf_len {
        dst[offset_dst] = 0;
    }
    offset_dst
}

/// `she_bang_to_ext` (`src/file_txt.c:1608`).
pub fn she_bang_to_ext(haystack: &[u8]) -> Option<&'static str> {
    if find_subslice(haystack, b"groovy").is_some() {
        Some("groovy")
    } else if find_subslice(haystack, b"perl").is_some() {
        Some("pl")
    } else if find_subslice(haystack, b"php").is_some() {
        Some("php")
    } else if find_subslice(haystack, b"python").is_some() {
        Some("py")
    } else if find_subslice(haystack, b"ruby").is_some() {
        Some("rb")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote84() {
        assert_eq!(HINT_FASTTXT.extension, "tx?");
        assert_eq!(HINT_SNZ.extension, "snz");
        assert_eq!(HINT_TXT.extension, "txt");
        assert!(!FASTTXT_HEADERS.is_empty());
        assert!(filtre(b'A' as u32));
        assert!(!filtre(0x01));
        assert!(filtre(0xe9));
        assert!(is_csv(b"a;b\nc;d\ne;f\ng;h\ni;j\nk;l\nm;n\no;p\nq;r\ns;t\nu;v\n"));
        assert!(!is_csv(b"abc\ndef\n"));
        assert!(is_ini(b"[section]\0"));
        assert!(!is_ini(b"[a]\0extra"));
        let mut dst = [0u8; 64];
        let n = utf2lat(&mut dst, b"AbC\xc3\xa9zz");
        assert_eq!(&dst[..n], b"abc\xe9zz");
        let n2 = utf2lat(&mut dst, b"HELLO");
        assert_eq!(&dst[..n2], b"hello");
        assert_eq!(she_bang_to_ext(b"/usr/bin/env python"), Some("py"));
    }
}
