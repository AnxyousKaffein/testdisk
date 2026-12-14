//! Puerto Rust de `src/common.c` (+ el estado global de `src/log.c` que el
//! bridge de rust-anything asigno a esta crate): safe Rust; `lib.rs`
//! exporta bajo nombres C las cuatro funciones bridgeables
//! (`check_command`, `log_set_levels`, `log_flush`, `log_close`).
//!
//! Las demas funciones de `common.c` quedaron en C en el bridge por
//! ownership (`partition_t*`, `va_list`, `time_t`, punteros a buffer sin
//! tamano…). Aqui se portan como API Rust segura con la misma semantica
//! (diseno de ownership a escalares rebanadas, como en `next-rs`):
//! `strncasecmp`, `strcasestr`, `set_part_name{,_chomp}` sobre
//! `[u8; FSNAME_LEN]`, `strip_dup`, fechas DOS/NTFS con `secwest`
//! explicito o global, y cursores de comando
//! (`skip_comma_in_command`, `get_int_from_command`). Nunca panica en la
//! frontera C: entradas NULL devuelven -1 sin avanzar (en C serian UB).

#![forbid(unsafe_code)]

use std::io::Write;
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicI32, AtomicI64, AtomicU32, Ordering};

/// Tamano de `partition_t.fsname` (`src/common.h:483`).
pub const FSNAME_LEN: usize = 128;

/// Niveles de log (`src/log.h:77`).
pub const LOG_LEVEL_DEBUG: u32 = 1 << 0;
pub const LOG_LEVEL_TRACE: u32 = 1 << 1;
pub const LOG_LEVEL_QUIET: u32 = 1 << 2;
pub const LOG_LEVEL_INFO: u32 = 1 << 3;
pub const LOG_LEVEL_VERBOSE: u32 = 1 << 4;
pub const LOG_LEVEL_PROGRESS: u32 = 1 << 5;
pub const LOG_LEVEL_WARNING: u32 = 1 << 6;
pub const LOG_LEVEL_ERROR: u32 = 1 << 7;
pub const LOG_LEVEL_PERROR: u32 = 1 << 8;
pub const LOG_LEVEL_CRITICAL: u32 = 1 << 9;

/// Nivel por defecto de `log_levels` en `src/log.c:60` (todo menos DEBUG).
pub const DEFAULT_LOG_LEVELS: u32 = LOG_LEVEL_TRACE
    | LOG_LEVEL_QUIET
    | LOG_LEVEL_INFO
    | LOG_LEVEL_VERBOSE
    | LOG_LEVEL_PROGRESS
    | LOG_LEVEL_WARNING
    | LOG_LEVEL_ERROR
    | LOG_LEVEL_PERROR
    | LOG_LEVEL_CRITICAL;

/// Modo de apertura de log (`src/log.h:73`): truncar vs anexar.
pub const TD_LOG_CREATE: std::ffi::c_int = 1;

static LOG_LEVELS: AtomicU32 = AtomicU32::new(DEFAULT_LOG_LEVELS);
static F_STATUS: AtomicI32 = AtomicI32::new(0);
static LOG_HANDLE: Mutex<Option<std::fs::File>> = Mutex::new(None);
static SECWEST: AtomicI64 = AtomicI64::new(0);

fn byte_at(s: &[u8], i: usize) -> u8 {
    s.get(i).copied().unwrap_or(0)
}

fn tolower_byte(b: u8) -> u8 {
    if b.is_ascii_uppercase() {
        b + 32
    } else {
        b
    }
}

fn toupper_byte(b: u8) -> u8 {
    if b.is_ascii_lowercase() {
        b - 32
    } else {
        b
    }
}

fn is_space_byte(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r')
}

/// `strncmp(a, b, n)` con NUL virtual al final de cada rebanada (el
/// equivalente a las cadenas C sin el terminador).
fn strncmp_bytes(a: &[u8], b: &[u8], n: usize) -> std::ffi::c_int {
    for i in 0..n {
        let (x, y) = (byte_at(a, i), byte_at(b, i));
        if x != y {
            return x as std::ffi::c_int - y as std::ffi::c_int;
        }
        if x == 0 {
            return 0;
        }
    }
    0
}

/// Port of `int check_command(char **current_cmd, const char *cmd, const size_t n)` (`src/common.c:453`).
///
/// `current_cmd`: the two C strings as independent slices: el puntero
/// detras de `char**` (`None` para `NULL`) y la cadena a la que apunta
/// (`None` para `NULL`); al avanzar se escribe el sufijo restante de
/// esa cadena en el slot interior.
///
/// `cmd`: the bytes of the C string, without its NUL; `None` for `NULL`.
///
/// Semantica C: `res = strncmp(*current_cmd, cmd, n)`; si `res == 0`
/// avanza `*current_cmd += n` y devuelve 0; si no devuelve `res` sin
/// avanzar. Nota: el modelo `outptr:1` del bridge (offset dentro del
/// buffer de `cmd`) NO representa el uso real, donde `*current_cmd`
/// apunta dentro de la linea de comandos y `cmd` es otra cadena; por
/// eso `lib.rs` lee ambos punteros de forma independiente (verificado
/// contra el C enlazado: sufijo-vs-prefijo del mismo buffer daba
/// -116/-44 donde el original daba 0). Entradas NULL (UB en C)
/// devuelven -1 sin avanzar.
pub fn check_command(
    current_cmd: Option<&mut (Option<&[u8]>, Option<&[u8]>)>,
    cmd: Option<&[u8]>,
    n: usize,
) -> std::ffi::c_int {
    let (Some(slot), Some(cmd_bytes)) = (current_cmd, cmd) else {
        return -1;
    };
    let line = match slot.1 {
        Some(s) => s,
        None => return -1,
    };
    let _ = slot.0;
    let res = strncmp_bytes(line, cmd_bytes, n);
    if res == 0 {
        slot.1 = Some(line.get(n..).unwrap_or(&[]));
    }
    res
}

/// Nucleo de `check_command` para buffers distintos (semantica real de
/// los llamantes en C): compara `current[..]` con `cmd[..]` hasta `n`
/// bytes; devuelve `(res, avance)` con `avance == n` solo si `res == 0`.
pub fn check_command_slice(current: &[u8], cmd: &[u8], n: usize) -> (std::ffi::c_int, usize) {
    let res = strncmp_bytes(current, cmd, n);
    (res, if res == 0 { n } else { 0 })
}

/// `check_command` como cursor Rust: consume `n` bytes de `cur` si casan.
pub fn check_command_cursor(cur: &mut &[u8], cmd: &[u8], n: usize) -> std::ffi::c_int {
    let (res, adv) = check_command_slice(cur, cmd, n);
    *cur = &cur[adv.min(cur.len())..];
    res
}

/// Bytes de ',' iniciales (equivalente a `skip_comma_in_command`, `src/common.c:466`).
pub fn skip_comma_in_command_at(cur: &[u8]) -> usize {
    cur.iter().take_while(|&&b| b == b',').count()
}

/// `skip_comma_in_command` como cursor Rust.
pub fn skip_comma_in_command(cur: &mut &[u8]) {
    let adv = skip_comma_in_command_at(cur);
    *cur = &cur[adv..];
}

/// Entero decimal inicial y bytes consumidos
/// (equivalente a `get_int_from_command`, `src/common.c:480`, rama no
/// FRAMAC: acumulacion `u64` con wraparound, como en C).
pub fn get_int_from_command_at(cur: &[u8]) -> (u64, usize) {
    let mut tmp: u64 = 0;
    let mut i = 0usize;
    while i < cur.len() && cur[i].is_ascii_digit() {
        tmp = tmp.wrapping_mul(10).wrapping_add(u64::from(cur[i] - b'0'));
        i += 1;
    }
    (tmp, i)
}

/// `get_int_from_command` como cursor Rust.
pub fn get_int_from_command(cur: &mut &[u8]) -> u64 {
    let (v, adv) = get_int_from_command_at(cur);
    *cur = &cur[adv..];
    v
}

/// Port transliterado de `strncasecmp` (`src/common.c:145`): incluye el
/// decremento con wraparound de `len` cuando `len == 0` entra al bucle.
pub fn strncasecmp(s1: &[u8], s2: &[u8], mut len: usize) -> std::ffi::c_int {
    let (mut i, mut j) = (0usize, 0usize);
    loop {
        let c1 = byte_at(s1, i);
        if c1 == 0 {
            break;
        }
        let c2 = byte_at(s2, j);
        if c1 != c2 && tolower_byte(c1) != tolower_byte(c2) {
            break;
        }
        len = len.wrapping_sub(1);
        if len == 0 {
            return 0;
        }
        i += 1;
        j += 1;
    }
    byte_at(s1, i) as std::ffi::c_int - byte_at(s2, j) as std::ffi::c_int
}

/// Busqueda insensible a mayusculas ASCII: indice de la primera
/// coincidencia de `needle` en `haystack`.
///
/// Ojo: el fallback C de `src/common.c:160` (solo compilado sin
/// `HAVE_STRCASESTR`; aqui `config.h` lo define) tiene bugs — no
/// reintenta en la posicion del fallo y la aguja vacia nunca casa. El
/// comportamiento que el binario realmente usa es el de libc
/// `strcasestr`, que es el que se porta: aguja vacia casa en 0 y la
/// busqueda es completa.
pub fn strcasestr(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() {
        return Some(0);
    }
    if needle.len() > haystack.len() {
        return None;
    }
    (0..=haystack.len() - needle.len()).find(|&start| {
        (0..needle.len()).all(|k| toupper_byte(haystack[start + k]) == toupper_byte(needle[k]))
    })
}

/// Copia como `set_part_name` (`src/common.c:192`): hasta
/// `min(FSNAME_LEN - 1, max_size)` bytes o el primer NUL de `src`, y
/// siempre NUL-termina en `dst`. El resto de `dst` queda intacto.
pub fn set_part_name(dst: &mut [u8; FSNAME_LEN], src: &[u8], max_size: usize) {
    let limit = (FSNAME_LEN - 1).min(max_size);
    let mut i = 0usize;
    while i < limit {
        let b = byte_at(src, i);
        if b == 0 {
            break;
        }
        dst[i] = b;
        i += 1;
    }
    dst[i] = 0;
}

/// Como `set_part_name` mas recorte de espacios finales
/// (`set_part_name_chomp`, `src/common.c:209`).
pub fn set_part_name_chomp(dst: &mut [u8; FSNAME_LEN], src: &[u8], max_size: usize) {
    set_part_name(dst, src, max_size);
    let mut i = dst.iter().position(|&b| b == 0).unwrap_or(FSNAME_LEN - 1);
    while i > 0 && dst[i - 1] == b' ' {
        i -= 1;
    }
    dst[i] = 0;
}

/// Port transliterado de `strip_dup` (`src/common.c:234`), incluido su
/// quirk: con una sola caracter no-espacio (o ninguno) devuelve `None`
/// porque `str == end`; en caso contrario recorta espacios extremos y
/// conserva los interiores.
pub fn strip_dup(s: &[u8]) -> Option<Vec<u8>> {
    let mut start = 0usize;
    while start < s.len() && is_space_byte(s[start]) {
        start += 1;
    }
    let mut end = start;
    let mut tmp = start;
    while tmp < s.len() {
        if !is_space_byte(s[tmp]) {
            end = tmp;
        }
        tmp += 1;
    }
    if start == end {
        None
    } else {
        Some(s[start..=end].to_vec())
    }
}

const DAYS_IN_YEAR: [u64; 16] = [0, 0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334, 0, 0, 0];
const DAYS_DELTA: u64 = 365 * 10 + 2;
const YEAR_2100: u64 = 120;

fn date_get_leap_day(year: u64, month: u64) -> u64 {
    let mut leap_day = if year > YEAR_2100 {
        (year + 3) / 4 - 1
    } else {
        (year + 3) / 4
    };
    let is_leap = (year & 3) == 0 && year != YEAR_2100;
    if is_leap && month > 2 {
        leap_day += 1;
    }
    leap_day
}

/// Port de `date_dos2unix` (`src/common.c:367`) con `secwest` explicito
/// (en C es el global fijado por `set_secwest`): epoch FAT 1980,
/// mes/dia con suelo en 1, 2100 no bisiesto.
pub fn date_dos2unix(f_time: u16, f_date: u16, secwest: i64) -> i64 {
    let year = u64::from(f_date >> 9);
    let month = u64::from((f_date >> 5) & 0xf).max(1);
    let day = u64::from(f_date & 0x1f).max(1) - 1;
    let leap_day = date_get_leap_day(year, month);
    let days = DAYS_IN_YEAR[month as usize] + year * 365 + leap_day + day + DAYS_DELTA;
    // En C los operandos se ensanchan a unsigned long antes de operar;
    // aqui se ensancha antes del desplazamiento para tiempos DOS con
    // hora >= 8 (f_time >= 16384) sin overflow de u16.
    let secs = (u64::from(f_time & 0x1f) << 1)
        + u64::from((f_time >> 5) & 0x3f) * 60
        + u64::from(f_time >> 11) * 3600
        + days * 86400;
    secs as i64 + secwest
}

/// Desplazamiento global analogo al `secwest` estatico de `common.c`
/// (0 hasta que se llama a `set_secwest_value`, como en C).
pub fn secwest() -> i64 {
    SECWEST.load(Ordering::SeqCst)
}

/// Fija el desplazamiento global (equivalente Rust de `set_secwest`
/// sin leer el reloj ni `tm_gmtoff`: el llamante aporta el valor).
pub fn set_secwest_value(v: i64) {
    SECWEST.store(v, Ordering::SeqCst);
}

/// `date_dos2unix` usando el `secwest` global (semantica de la llamada C).
pub fn date_dos2unix_local(f_time: u16, f_date: u16) -> i64 {
    date_dos2unix(f_time, f_date, secwest())
}

/// `(369 * 365 + 89) * 24 * 3600 * 10^7`: intervalos de 100ns entre
/// 1601-01-01 y 1970-01-01 (`src/common.c:445`).
const NTFS_TIME_OFFSET: i64 = 116_444_736_000_000_000;

/// Port of `td_ntfs2utc` (`src/common.c:446`).
pub fn td_ntfs2utc(ntfstime: i64) -> i64 {
    if ntfstime < NTFS_TIME_OFFSET {
        0
    } else {
        (ntfstime - NTFS_TIME_OFFSET) / 10_000_000
    }
}

/// Port of `unsigned int log_set_levels(const unsigned int levels)` (`src/log.c:63`).
pub fn log_set_levels(levels: std::ffi::c_uint) -> std::ffi::c_uint {
    LOG_LEVELS.swap(levels, Ordering::SeqCst)
}

/// Nivel de log actual (lectura del global de `log.c`; en C solo se
/// consulta dentro de `log_redirect`).
pub fn log_levels() -> std::ffi::c_uint {
    LOG_LEVELS.load(Ordering::SeqCst)
}

fn lock_log() -> std::sync::MutexGuard<'static, Option<std::fs::File>> {
    LOG_HANDLE.lock().unwrap_or_else(|e| e.into_inner())
}

/// Apertura del fichero de log como API Rust (en C es `log_open`,
/// `src/log.c:81`, que el bridge dejo en C por imprimir). Devuelve 1 si
/// abrio y 0 si fallo; `mode == TD_LOG_CREATE` trunca, en otro caso
/// anexa. No hace el `dup2` a stderr del original.
pub fn log_open(path: &Path, mode: std::ffi::c_int) -> std::ffi::c_int {
    let mut oo = std::fs::OpenOptions::new();
    oo.write(true).create(true);
    if mode == TD_LOG_CREATE {
        oo.truncate(true);
    } else {
        oo.append(true);
    }
    match oo.open(path) {
        Ok(f) => {
            *lock_log() = Some(f);
            1
        }
        Err(_) => 0,
    }
}

/// ¿Hay un handle de log abierto? (en C: `log_handle != NULL`).
pub fn log_is_open() -> bool {
    lock_log().is_some()
}

/// Port of `int log_flush(void)` (`src/log.c:165`): `fflush(log_handle)`.
/// Sin handle devuelve 0, como `fflush(NULL)` en glibc; con handle, 0
/// si vacia y EOF (-1) si falla.
pub fn log_flush() -> std::ffi::c_int {
    match lock_log().as_mut() {
        Some(f) => match f.flush() {
            Ok(()) => 0,
            Err(_) => -1,
        },
        None => 0,
    }
}

/// Port of `int log_close(void)` (`src/log.c:202`): cierra el handle si
/// lo hay (marcando `f_status = 1` si el vaciado previo falla) y
/// devuelve `f_status` (pegajoso, como en C).
pub fn log_close() -> std::ffi::c_int {
    let taken = lock_log().take();
    if let Some(mut f) = taken {
        if f.flush().is_err() {
            F_STATUS.store(1, Ordering::SeqCst);
        }
        drop(f);
    }
    F_STATUS.load(Ordering::SeqCst)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_command_bridge_avanza_solo_si_casa() {
        // Uso real: linea de comandos y palabra buscada en buffers distintos.
        let line: &[u8] = b"type,42";
        let mut slot: (Option<&[u8]>, Option<&[u8]>) = (None, Some(line));
        assert_eq!(check_command(Some(&mut slot), Some(b"type"), 4), 0);
        assert_eq!(slot.1, Some(b",42" as &[u8]));
        // sin coincidencia: devuelve la diferencia y no avanza
        let mut slot: (Option<&[u8]>, Option<&[u8]>) = (None, Some(line));
        assert_eq!(
            check_command(Some(&mut slot), Some(b"typo"), 4),
            b'e' as i32 - b'o' as i32
        );
        assert_eq!(slot.1, Some(line));
        // n = 0 siempre casa y no avanza
        let mut slot: (Option<&[u8]>, Option<&[u8]>) = (None, Some(line));
        assert_eq!(check_command(Some(&mut slot), Some(b"type"), 0), 0);
        assert_eq!(slot.1, Some(line));
        // cursor al NUL final: strncmp ve "" y casa con n = 0
        let mut slot: (Option<&[u8]>, Option<&[u8]>) = (None, Some(b""));
        assert_eq!(check_command(Some(&mut slot), Some(b""), 0), 0);
        assert_eq!(slot.1, Some(b"" as &[u8]));
        // NULL (UB en C): -1 sin avanzar ni panico
        assert_eq!(check_command(None, Some(b"type"), 4), -1);
        let mut slot: (Option<&[u8]>, Option<&[u8]>) = (None, None);
        assert_eq!(check_command(Some(&mut slot), Some(b"type"), 4), -1);
        assert_eq!(check_command(Some(&mut slot), None, 4), -1);
    }

    #[test]
    fn check_command_slice_buffers_distintos() {
        assert_eq!(check_command_slice(b"type,42", b"type", 4), (0, 4));
        assert_eq!(check_command_slice(b"typX", b"type", 4), (b'X' as i32 - b'e' as i32, 0));
        assert_eq!(check_command_slice(b"ty", b"type", 4), (-(b'p' as i32), 0));
        assert_eq!(check_command_slice(b"", b"", 0), (0, 0));
        let mut cur: &[u8] = b",,type,7";
        skip_comma_in_command(&mut cur);
        assert_eq!(check_command_cursor(&mut cur, b"type", 4), 0);
        assert_eq!(cur, b",7");
    }

    #[test]
    fn cursores_skip_y_get_int() {
        assert_eq!(skip_comma_in_command_at(b",,,abc"), 3);
        assert_eq!(skip_comma_in_command_at(b"abc"), 0);
        assert_eq!(skip_comma_in_command_at(b""), 0);
        assert_eq!(get_int_from_command_at(b"42abc"), (42, 2));
        assert_eq!(get_int_from_command_at(b"007"), (7, 3));
        assert_eq!(get_int_from_command_at(b"abc"), (0, 0));
        assert_eq!(get_int_from_command_at(b"18446744073709551615"), (u64::MAX, 20));
        // wraparound u64 como en C: 2^64 == 0
        assert_eq!(get_int_from_command_at(b"18446744073709551616"), (0, 20));
        let mut cur: &[u8] = b",123x";
        skip_comma_in_command(&mut cur);
        assert_eq!(get_int_from_command(&mut cur), 123);
        assert_eq!(cur, b"x");
    }

    #[test]
    fn strncasecmp_semantics() {
        assert_eq!(strncasecmp(b"Hello", b"hello", 5), 0);
        assert_eq!(strncasecmp(b"Hello", b"hellp", 5), b'o' as i32 - b'p' as i32);
        assert_eq!(strncasecmp(b"abc", b"abcd", 10), -(b'd' as i32));
        assert_eq!(strncasecmp(b"abcd", b"abce", 2), 0);
        assert_eq!(strncasecmp(b"ab", b"ab", 0), 0);
        assert_eq!(strncasecmp(b"a", b"b", 5), b'a' as i32 - b'b' as i32);
    }

    #[test]
    fn strcasestr_semantics() {
        assert_eq!(strcasestr(b"Hello World", b"world"), Some(6));
        assert_eq!(strcasestr(b"aaab", b"aab"), Some(1));
        assert_eq!(strcasestr(b"", b""), Some(0));
        assert_eq!(strcasestr(b"abc", b""), Some(0));
        assert_eq!(strcasestr(b"abc", b"d"), None);
        assert_eq!(strcasestr(b"abc", b"abcd"), None);
    }

    #[test]
    fn part_name_copia_y_recorte() {
        let mut dst = [0xffu8; FSNAME_LEN];
        set_part_name(&mut dst, b"hello", 128);
        assert_eq!(&dst[..6], b"hello\0");
        assert_eq!(dst[6], 0xff); // el resto queda intacto, como en C
        let mut dst = [0u8; FSNAME_LEN];
        set_part_name(&mut dst, b"hel\0lo", 128);
        assert_eq!(&dst[..4], b"hel\0");
        let mut dst = [0u8; FSNAME_LEN];
        set_part_name(&mut dst, &[b'a'; 200], 128);
        assert_eq!(dst[126], b'a');
        assert_eq!(dst[127], 0);
        let mut dst = [0u8; FSNAME_LEN];
        set_part_name(&mut dst, b"hello", 3);
        assert_eq!(&dst[..4], b"hel\0");
        let mut dst = [0u8; FSNAME_LEN];
        set_part_name_chomp(&mut dst, b"hello   ", 128);
        assert_eq!(&dst[..6], b"hello\0");
        let mut dst = [0u8; FSNAME_LEN];
        set_part_name_chomp(&mut dst, b"   ", 128);
        assert_eq!(dst[0], 0);
    }

    #[test]
    fn strip_dup_quirks() {
        assert_eq!(strip_dup(b"  ab  "), Some(b"ab".to_vec()));
        assert_eq!(strip_dup(b"ab"), Some(b"ab".to_vec()));
        assert_eq!(strip_dup(b"a"), None);
        assert_eq!(strip_dup(b" a "), None);
        assert_eq!(strip_dup(b"   "), None);
        assert_eq!(strip_dup(b""), None);
        assert_eq!(strip_dup(b"a b "), Some(b"a b".to_vec()));
        assert_eq!(strip_dup(b"\txy\n"), Some(b"xy".to_vec()));
    }

    #[test]
    fn fechas_dos_y_ntfs() {
        // 1980-01-01 00:00:00 UTC
        assert_eq!(date_dos2unix(0, 33, 0), 315_532_800);
        // 1980-01-01 23:59:58 UTC
        assert_eq!(date_dos2unix(49_021, 33, 0), 315_532_800 + 86_398);
        // 2024-02-29 12:34:56 UTC (bisiesto)
        assert_eq!(date_dos2unix(25_692, 22_621, 0), 1_709_210_096);
        // 2100-03-01: 2100 no es bisiesto
        assert_eq!(date_dos2unix(0, 61_537, 0), 4_107_542_400);
        // mes/dia 0 se claman a 1
        assert_eq!(date_dos2unix(0, 0, 0), 315_532_800);
        // secwest desplaza
        assert_eq!(date_dos2unix(0, 33, -3_600), 315_532_800 - 3_600);
        assert_eq!(td_ntfs2utc(0), 0);
        assert_eq!(td_ntfs2utc(-5), 0);
        assert_eq!(td_ntfs2utc(NTFS_TIME_OFFSET - 1), 0);
        assert_eq!(td_ntfs2utc(NTFS_TIME_OFFSET), 0);
        assert_eq!(td_ntfs2utc(NTFS_TIME_OFFSET + 10_000_000), 1);
        assert_eq!(td_ntfs2utc(NTFS_TIME_OFFSET + 19_999_999), 1);
    }

    #[test]
    fn secwest_global() {
        set_secwest_value(-3_600);
        assert_eq!(secwest(), -3_600);
        assert_eq!(date_dos2unix_local(0, 33), 315_532_800 - 3_600);
        set_secwest_value(0);
        assert_eq!(date_dos2unix_local(0, 33), 315_532_800);
    }

    #[test]
    fn log_state_sequence() {
        // unico test que toca el estado global de log: secuencia completa
        assert_eq!(log_set_levels(0), DEFAULT_LOG_LEVELS);
        assert_eq!(log_set_levels(0xFFFF), 0);
        assert_eq!(log_levels(), 0xFFFF);
        assert_eq!(log_flush(), 0); // sin handle: fflush(NULL) == 0 en glibc
        assert_eq!(log_close(), 0);
        let path = std::env::temp_dir().join(format!("common-rs-log-{}.log", std::process::id()));
        assert_eq!(log_open(&path, TD_LOG_CREATE), 1);
        assert!(log_is_open());
        assert_eq!(log_flush(), 0);
        assert_eq!(log_close(), 0);
        assert!(!log_is_open());
        assert_eq!(log_close(), 0);
        assert_eq!(log_open(&path.join("nope"), TD_LOG_CREATE), 0);
        let _ = std::fs::remove_file(&path);
        assert_eq!(log_set_levels(DEFAULT_LOG_LEVELS), 0xFFFF);
    }
}
