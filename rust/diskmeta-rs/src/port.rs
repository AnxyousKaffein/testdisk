//! Puerto Rust de `src/setdate.c`, `src/hidden.c` y `src/autoset.c`:
//! safe Rust; `lib.rs` exporta bajo los nombres C `set_date`,
//! `is_hpa_or_dco` y `autoset_unit` para verificacion contra el C
//! enlazado.
//!
//! El bridge de rust-anything dejo las tres unidades en C por
//! ownership (`disk_t*`, identidad de puntero `arch`, `time_t`); aqui
//! la ownership se redisena a escalares, como en `next-rs`:
//! `is_hpa_or_dco` recibe `(user_max, native_max, dco)` y
//! `autoset_unit` decide desde `(arch_es_sector, heads, sectors)`.
//! La frontera C de `lib.rs` lee los campos de `disk_t` (offsets
//! medidos en x86_64 LP64) y hace la identidad `arch==&arch_gpt|...`
//! con los simbolos externos reales.
//!
//! Semantica transliterada, incluidos los quirks:
//! - `is_hpa_or_dco`: la rama HPA exige `user_max < native_max+1`
//!   (asi que `user_max == native_max` TAMBIEN marca HPA) y la rama
//!   DCO exige `user_max < dco+1`. Con `native_max = u64::MAX` el
//!   `+1` envuelve a 0 (overflow definido en C para `uint64_t`) y la
//!   primera rama nunca entra; se reproduce con `wrapping_add`.
//!   Devuelve `(res, rama_dco_sola)`: `res`=1 HPA, 2 DCO, 3 ambos;
//!   `rama_dco_sola` indica la rama `else if` que en C emite el
//!   `log_info("user_max=%llu dco=%llu")` antes de los warnings.
//! - `autoset_unit`: GPT/HUMAX/MAC o geometria 1x1 -> `UNIT_SECTOR`
//!   (1); en otro caso `UNIT_CHS` (2). NULL es no-op en C.
//! - `set_date`: NULL -> -1 sin log; fallo de `utime` -> -1 con
//!   `log_error`. La API segura usa `File::set_times` (futimens)
//!   sobre un fd abierto solo-lectura u O_RDONLY|O_NONBLOCK: mismo
//!   resultado atime/mtime, sin depender del path tras abrir.

#![forbid(unsafe_code)]

use std::fs::{File, OpenOptions};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// `UNIT_SECTOR` (`src/common.h:314`).
pub const UNIT_SECTOR: i32 = 1;
/// `UNIT_CHS` (`src/common.h:315`).
pub const UNIT_CHS: i32 = 2;

/// Resultado de `is_hpa_or_dco` (`src/hidden.c:32`): bits 1=HPA,
/// 2=DCO, y si se tomo la rama DCO-sola (la que loguea info).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HpaDco {
    pub res: i32,
    pub dco_only_branch: bool,
}

/// Port of `int is_hpa_or_dco(const disk_t *disk)` reducida a
/// escalares. Transliteracion exacta incluida la rama de log.
pub fn is_hpa_or_dco(user_max: u64, native_max: u64, dco: u64) -> HpaDco {
    let mut res: i32 = 0;
    let mut dco_only_branch = false;
    if native_max > 0 && user_max < native_max.wrapping_add(1) {
        res = 1;
        if native_max < dco {
            res |= 2;
        }
    } else if dco > 0 && user_max < dco.wrapping_add(1) {
        dco_only_branch = true;
        res |= 2;
    }
    HpaDco {
        res,
        dco_only_branch,
    }
}

/// Decision de `autoset_unit` (`src/autoset.c:40`) sin el puntero:
/// `sector_arch` = `disk->arch` es `&arch_gpt`, `&arch_humax` o
/// `&arch_mac`. Devuelve `UNIT_SECTOR` o `UNIT_CHS`.
pub fn autoset_unit_value(sector_arch: bool, heads_per_cylinder: u32, sectors_per_head: u32) -> i32 {
    if sector_arch || (heads_per_cylinder == 1 && sectors_per_head == 1) {
        UNIT_SECTOR
    } else {
        UNIT_CHS
    }
}

fn system_time(t: i64) -> SystemTime {
    if t >= 0 {
        UNIX_EPOCH + Duration::from_secs(t as u64)
    } else {
        UNIX_EPOCH - Duration::from_secs(t.unsigned_abs())
    }
}

/// `set_date` sobre un fichero ya abierto (futimens): 0 si fija
/// atime/mtime, -1 en error. Equivalente observable a `utime()`.
pub fn set_date_file(file: &File, actime: i64, modtime: i64) -> i32 {
    let times = std::fs::FileTimes::new()
        .set_accessed(system_time(actime))
        .set_modified(system_time(modtime));
    match file.set_times(times) {
        Ok(()) => 0,
        Err(_) => -1,
    }
}

/// `set_date` por path sin abrir en escritura: abre O_RDONLY
/// (O_NONBLOCK para no bloquear en FIFOs, donde `utime` no abre)
/// y fija las fechas. 0 ok, -1 error (path invalido o sin permiso).
pub fn set_date_path(pathname: &Path, actime: i64, modtime: i64) -> i32 {
    // O_NONBLOCK en Linux x86_64.
    const O_NONBLOCK: i32 = 0o0004000;
    let file = match OpenOptions::new()
        .read(true)
        .custom_flags(O_NONBLOCK)
        .open(pathname)
    {
        Ok(f) => f,
        Err(_) => return -1,
    };
    set_date_file(&file, actime, modtime)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hpa_basico() {
        // user < native+1 con native>0 -> HPA; dco mayor -> +2
        assert_eq!(is_hpa_or_dco(100, 200, 0), HpaDco { res: 1, dco_only_branch: false });
        assert_eq!(is_hpa_or_dco(100, 200, 300), HpaDco { res: 3, dco_only_branch: false });
        // quirk: user==native tambien marca HPA (native_max+1)
        assert_eq!(is_hpa_or_dco(200, 200, 0).res, 1);
        // user==native+1: sin HPA; sin dco -> 0
        assert_eq!(is_hpa_or_dco(201, 200, 0), HpaDco { res: 0, dco_only_branch: false });
        // dco solo: user < dco+1
        assert_eq!(is_hpa_or_dco(201, 200, 300), HpaDco { res: 2, dco_only_branch: true });
        assert_eq!(is_hpa_or_dco(300, 200, 300), HpaDco { res: 2, dco_only_branch: true });
        assert_eq!(is_hpa_or_dco(301, 200, 300), HpaDco { res: 0, dco_only_branch: false });
        // native=0 cae a la rama dco
        assert_eq!(is_hpa_or_dco(0, 0, 50), HpaDco { res: 2, dco_only_branch: true });
        assert_eq!(is_hpa_or_dco(0, 0, 0).res, 0);
        // dco == native: HPA sin DCO (native<dco falso)
        assert_eq!(is_hpa_or_dco(100, 200, 200).res, 1);
    }

    #[test]
    fn hpa_overflow() {
        // native_max = u64::MAX: native_max+1 envuelve a 0 -> nunca HPA
        assert_eq!(is_hpa_or_dco(0, u64::MAX, 0).res, 0);
        assert_eq!(is_hpa_or_dco(5, u64::MAX, 10), HpaDco { res: 2, dco_only_branch: true });
        // dco = u64::MAX: dco+1 envuelve a 0 -> user<0 falso -> 0
        assert_eq!(is_hpa_or_dco(0, 0, u64::MAX).res, 0);
    }

    #[test]
    fn autoset_decision() {
        assert_eq!(autoset_unit_value(true, 255, 63), UNIT_SECTOR);
        assert_eq!(autoset_unit_value(true, 0, 0), UNIT_SECTOR);
        assert_eq!(autoset_unit_value(false, 1, 1), UNIT_SECTOR);
        assert_eq!(autoset_unit_value(false, 1, 63), UNIT_CHS);
        assert_eq!(autoset_unit_value(false, 255, 1), UNIT_CHS);
        assert_eq!(autoset_unit_value(false, 0, 0), UNIT_CHS);
    }

    #[test]
    fn set_date_fichero() {
        let dir = std::env::var("DISKMETA_TEST_DIR")
            .unwrap_or_else(|_| std::env::temp_dir().to_string_lossy().into_owned());
        let path = Path::new(&dir).join(format!("diskmeta-test-{}", std::process::id()));
        let f = File::create(&path).expect("create temp file");
        assert_eq!(set_date_file(&f, 1_000_000_000, 1_200_000_000), 0);
        drop(f);
        // por path, sobre fichero de solo lectura (0444): futimens ok
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o444));
        }
        assert_eq!(set_date_path(&path, 1_100_000_000, 1_300_000_000), 0);
        let md = std::fs::metadata(&path).expect("stat");
        let atime = md.accessed().expect("atime")
            .duration_since(UNIX_EPOCH).expect("atime>=epoch").as_secs();
        let mtime = md.modified().expect("mtime")
            .duration_since(UNIX_EPOCH).expect("mtime>=epoch").as_secs();
        assert_eq!(atime, 1_100_000_000);
        assert_eq!(mtime, 1_300_000_000);
        let _ = std::fs::remove_file(&path);
        // inexistente -> -1
        assert_eq!(set_date_path(Path::new("/nonexistent-diskmeta/x"), 1, 2), -1);
    }
}
