//! Puerto Rust del bloque hpa_dco/sessionp/json_log:
//! predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

/// `read_native_max` tras task: ((t6&0xf)<<24)|(t5<<16)|(t4<<8)|t3.
pub fn native_max_from_task(t: &[u8; 7]) -> u64 {
    ((u64::from(t[6] & 0xf)) << 24)
        + (u64::from(t[5]) << 16)
        + (u64::from(t[4]) << 8)
        + u64::from(t[3])
}
/// `sg_read_native_max_ext` desde sense buffer (word u16 LE en sb+10).
pub fn native_max_ext_from_sense(sb: &[u8; 32]) -> u64 {
    let w = |i: usize| u16::from_le_bytes([sb[i], sb[i + 1]]);
    ((u64::from(w(10 + 4) >> 8))
        | (u64::from(w(10 + 6) >> 8) << 8)
        | (u64::from(w(10 + 8) >> 8) << 16)
        | (u64::from(w(10 + 4) & 0xff) << 24)
        | (u64::from(w(10 + 6) & 0xff) << 32)
        | (u64::from(w(10 + 8) & 0xff) << 48))
}
/// `sg_device_configuration_identify`: (hdsize, ok).
pub fn dco_from_identify(data: &[u8; 512]) -> Option<u64> {
    let mut sum: u32 = 0;
    for &b in data.iter() {
        sum += u32::from(b);
    }
    if data[510] & 0xff != 0xa5 {
        // word[255] low byte (LE u16@510)
        return None;
    }
    if sum & 0xff != 0 {
        return None;
    }
    let w = |i: usize| u16::from_le_bytes([data[i * 2], data[i * 2 + 1]]);
    Some(
        u64::from(w(3))
            | (u64::from(w(4)) << 16)
            | (u64::from(w(5)) << 32)
            | (u64::from(w(6)) << 48),
    )
}

/// `log_level_to_string` (`src/json_log.c`).
pub fn log_level_name(level: u32) -> &'static str {
    match level {
        1 => "debug",
        2 => "trace",
        4 => "quiet",
        8 => "info",
        16 => "verbose",
        32 => "progress",
        64 => "warning",
        128 => "error",
        256 => "perror",
        512 => "critical",
        _ => "unknown",
    }
}
/// Equivalente C-string (NUL-terminada) para fprintf %s.
pub fn log_level_cstr(level: u32) -> &'static std::ffi::CStr {
    match level {
        1 => c"debug",
        2 => c"trace",
        4 => c"quiet",
        8 => c"info",
        16 => c"verbose",
        32 => c"progress",
        64 => c"warning",
        128 => c"error",
        256 => c"perror",
        512 => c"critical",
        _ => c"unknown",
    }
}

/// `clean_log_message` (`src/json_log.c`): quita \n y \t, recorta espacios.
pub fn clean_log_message(msg: &[u8]) -> Vec<u8> {
    let mut start = 0usize;
    while start < msg.len() && (msg[start] == b' ' || msg[start] == b'\t') {
        start += 1;
    }
    let mut out: Vec<u8> = Vec::new();
    for &b in &msg[start..] {
        if b != b'\n' && b != b'\t' {
            out.push(b);
        }
    }
    while matches!(out.last(), Some(b' ') | Some(b'\t')) {
        out.pop();
    }
    out
}

/// Escape JSON de `json_escape_string`.
pub fn json_escape(s: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len() + 2);
    out.push(b'"');
    for &b in s {
        match b {
            b'"' => out.extend_from_slice(b"\\\""),
            b'\\' => out.extend_from_slice(b"\\\\"),
            0x08 => out.extend_from_slice(b"\\b"),
            0x0c => out.extend_from_slice(b"\\f"),
            b'\n' => out.extend_from_slice(b"\\n"),
            b'\r' => out.extend_from_slice(b"\\r"),
            b'\t' => out.extend_from_slice(b"\\t"),
            0x00..=0x1f => {
                out.extend_from_slice(format!("\\u{b:04x}").as_bytes());
            }
            _ => out.push(b),
        }
    }
    out.push(b'"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote100() {
        let t = [0u8, 0, 0, 0x34, 0x12, 0x56, 0x78];
        assert_eq!(native_max_from_task(&t), 0x85612_34);
        assert_eq!(log_level_name(512), "critical");
        assert_eq!(log_level_name(999), "unknown");
        assert_eq!(clean_log_message(b"  hello\nworld\t "), b"helloworld".to_vec());
        assert_eq!(json_escape(b"a\"b\n"), b"\"a\\\"b\\n\"".to_vec());
    }
}
