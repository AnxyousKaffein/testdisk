//! Puerto Rust de `ntfs.c`: predicados puros; `lib.rs` frontera C.

#![forbid(unsafe_code)]

fn le32_at(b: &[u8], off: usize) -> u32 {
    b.get(off..off + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
        .unwrap_or(0)
}
fn le64_at(b: &[u8], off: usize) -> u64 {
    b.get(off..off + 8)
        .map(|s| u64::from_le_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]]))
        .unwrap_or(0)
}
fn le16_at(b: &[u8], off: usize) -> u16 {
    b.get(off..off + 2)
        .map(|s| u16::from_le_bytes([s[0], s[1]]))
        .unwrap_or(0)
}

/// `ntfs_sector_size` (`src/ntfs.c`): bytes@11 LE.
pub fn ntfs_sector_size(boot: &[u8]) -> u32 {
    let lo = boot.get(11).copied().unwrap_or(0) as u32;
    let hi = boot.get(12).copied().unwrap_or(0) as u32;
    (hi << 8) + lo
}

/// `test_NTFS` parte estructural (sin los warnings de geometria).
pub fn ntfs_boot_ok(boot: &[u8]) -> bool {
    le16_at(boot, 510) == 0xaa55
        && le16_at(boot, 14) == 0
        && boot.get(16).copied().unwrap_or(0) == 0
        && boot.get(17).copied().unwrap_or(0) == 0
        && boot.get(18).copied().unwrap_or(0) == 0
        && boot.get(19).copied().unwrap_or(0) == 0
        && boot.get(20).copied().unwrap_or(0) == 0
        && le16_at(boot, 22) == 0
        && le32_at(boot, 32) == 0
        && boot.get(3..7) == Some(b"NTFS")
        && le64_at(boot, 40) != 0
        && matches!(
            boot.get(13).copied().unwrap_or(0),
            1 | 2 | 4 | 8 | 16 | 32 | 64 | 128
        )
}

/// Primera cabecera de atributo valida o None (offset dentro del record).
pub fn ntfs_attrs_offset(record: &[u8]) -> Option<usize> {
    if le32_at(record, 0) != 0x454c_4946 {
        return None;
    }
    let off = le16_at(record, 20) as usize;
    if off % 8 != 0 || off < 42 {
        return None;
    }
    Some(off)
}

/// Busca atributo `attr_type` desde `start` (offset en record); devuelve su offset.
pub fn ntfs_find_attribute(record: &[u8], start: Option<usize>, attr_type: u32) -> Option<usize> {
    let mut attrib = start?;
    let end = record.len();
    while attrib + 16 < end && le32_at(record, attrib) != 0xffff_ffff {
        let attr_len = le32_at(record, attrib + 4) as usize;
        if attr_len % 8 != 0 || attr_len < 0x18 || attr_len > 0x1000_0000 || attrib + attr_len >= end
        {
            return None;
        }
        if le32_at(record, attrib) == attr_type {
            return Some(attrib);
        }
        attrib += attr_len;
    }
    None
}

/// Datos del atributo residente en `attrib_off`: (offAttribData@+20, cbAttribData@+16).
pub fn ntfs_resident_data(record: &[u8], attrib_off: usize) -> Option<(usize, usize)> {
    let off_data = le16_at(record, attrib_off + 20) as usize;
    let cb_data = le32_at(record, attrib_off + 16) as usize;
    let cb_attr = le32_at(record, attrib_off + 4) as usize;
    if off_data + cb_data > cb_attr || attrib_off + off_data > record.len() {
        return None;
    }
    Some((attrib_off + off_data, cb_data))
}

/// `ntfs_get_first_rl_element`: primer LCN del runlist o 0 (con mensaje via log).
/// Devuelve (lcn, error_kind) donde error_kind 0=ok(hole incluido),1=missing len,
/// 2=bad size (primer tramo),3=invalid len<0,4=bad size (segundo tramo),5=lcn<-1.
pub fn ntfs_first_rl(record: &[u8], attr_off: usize) -> (i64, u8) {
    let attr_len = le32_at(record, attr_off + 4) as usize;
    let off_runs = le16_at(record, attr_off + 32) as usize;
    if attr_off + 64 > record.len() {
        return (0, 2);
    }
    if attr_len < 64 {
        return (0, 2);
    }
    let attr_end = attr_off + attr_len;
    if attr_end > record.len() {
        return (0, 2);
    }
    if off_runs < 64 || off_runs >= attr_len {
        return (0, 2);
    }
    let buf = attr_off + off_runs;
    let b0 = record[buf];
    let b = (b0 & 0xf) as usize;
    if b == 0 {
        return (0, 1);
    }
    if buf + b >= attr_end {
        return (0, 2);
    }
    // for (deltaxcn = (int8_t)buf[b--]; b; b--) deltaxcn = (deltaxcn<<8)+buf[b];
    let mut deltaxcn: i64 = (record[buf + b] as i8) as i64;
    let mut bb = b;
    while bb > 0 {
        bb -= 1;
        if bb == 0 {
            break;
        }
        deltaxcn = (deltaxcn << 8) + i64::from(record[buf + bb]);
    }
    if deltaxcn < 0 {
        return (0, 3);
    }
    if b0 & 0xf0 == 0 {
        return (0, 0); // LCN_HOLE (el C loguea y devuelve 0)
    }
    let b2 = (b0 & 0xf) as usize;
    let mut bb = b2 + ((b0 >> 4) & 0xf) as usize;
    if buf + bb >= attr_end {
        return (0, 4);
    }
    // for (deltaxcn = (int8_t)buf[b--]; b > b2; b--) ...
    let mut d2: i64 = (record[buf + bb] as i8) as i64;
    loop {
        if bb <= b2 {
            break;
        }
        bb -= 1;
        if bb <= b2 {
            break;
        }
        d2 = (d2 << 8) + i64::from(record[buf + bb]);
    }
    if d2 < -1 {
        return (0, 5);
    }
    (d2, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote104() {
        let mut b = vec![0u8; 512];
        b[3..7].copy_from_slice(b"NTFS");
        b[11..13].copy_from_slice(&512u16.to_le_bytes());
        b[13] = 8;
        b[510..512].copy_from_slice(&0xaa55u16.to_le_bytes());
        b[40..48].copy_from_slice(&100000u64.to_le_bytes());
        assert!(ntfs_boot_ok(&b));
        assert_eq!(ntfs_sector_size(&b), 512);

        // record FILE con atributo tipo 0x60 residente "VOL01\0" en UTF16
        let mut r = vec![0u8; 1024];
        r[0..4].copy_from_slice(&0x454c_4946u32.to_le_bytes());
        r[20..22].copy_from_slice(&48u16.to_le_bytes());
        let a = 48;
        r[a..a + 4].copy_from_slice(&0x60u32.to_le_bytes());
        r[a + 4..a + 8].copy_from_slice(&64u32.to_le_bytes());
        r[a + 8] = 0;
        r[a + 16..a + 20].copy_from_slice(&12u32.to_le_bytes()); // cbAttribData
        r[a + 20..a + 22].copy_from_slice(&24u16.to_le_bytes()); // offAttribData
        let name: Vec<u8> = "VOL01".encode_utf16().flat_map(|c| c.to_le_bytes()).collect();
        r[a + 24..a + 24 + name.len()].copy_from_slice(&name);
        let found = ntfs_find_attribute(&r, ntfs_attrs_offset(&r), 0x60);
        assert_eq!(found, Some(a));
        let (doff, dlen) = ntfs_resident_data(&r, a).unwrap();
        assert_eq!(dlen, 12);
        assert_eq!(&r[doff..doff + 4], b"V\0O\0");
    }
}
