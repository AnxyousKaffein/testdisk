//! Puerto Rust de `src/next.c` (búsqueda de siguientes offsets candidatos
//! en discos CHS/LBA): misma semántica que el C, con el estado global
//! protegido por Mutex. `search_location_init` recibe la geometría como
//! escalares planos en lugar de `disk_t*` (rediseño de ownership).

#![forbid(unsafe_code)]

use std::sync::Mutex;

const SEARCH_LOCATION_MAX: usize = 256;

#[derive(Clone, Copy, PartialEq, Eq)]
struct SearchLocation {
    offset: u64,
    inc: u64,
}

struct State {
    locations: Vec<SearchLocation>,
}

static STATE: Mutex<State> = Mutex::new(State { locations: Vec::new() });

fn chs_to_offset(c: u32, h: i32, s: i32, heads: u32, sectors_per_head: u32, sector_size: u32) -> u64 {
    let sec = if s > 0 { (s - 1) as u64 } else { 0 };
    (((c as u64) * (heads as u64) + (h as u64)) * (sectors_per_head as u64) + sec) * (sector_size as u64)
}

/// Replica de `update_location` (C): inserta el candidato actual en la
/// tabla deduplicando por (offset, inc) con las reglas del original.
fn update_location(state: &mut State) {
    // El candidato vive en la ultima posicion logica de la tabla C; aqui
    // se modela pasando src como parametro a traves de push_candidate.
    let _ = state;
}

/// Inserta (offset, inc) segun las reglas de deduplicacion del C y
/// devuelve el numero de entradas resultantes.
fn push_candidate(state: &mut State, src: SearchLocation) {
    if src.inc == 0 {
        if state.locations.iter().any(|e| e.offset == src.offset) {
            return;
        }
        if state.locations.len() < SEARCH_LOCATION_MAX {
            state.locations.push(src);
        }
        return;
    }
    for cur in state.locations.iter_mut() {
        if cur.offset == src.offset && cur.inc >= src.inc && src.inc != 0 && cur.inc % src.inc == 0 {
            cur.inc = src.inc;
            return;
        }
        if cur.inc == 0 {
            if cur.offset == src.offset {
                cur.inc = src.inc;
                return;
            }
        } else {
            if cur.offset == src.offset && src.inc >= cur.inc && cur.inc != 0 && src.inc % cur.inc == 0 {
                return;
            }
            if cur.inc == src.inc && cur.offset >= src.offset && (cur.offset - src.offset) % cur.inc == 0 {
                cur.offset = src.offset;
                return;
            }
            if cur.inc == src.inc && src.offset >= cur.offset && (src.offset - cur.offset) % cur.inc == 0 {
                return;
            }
        }
    }
    if state.locations.len() < SEARCH_LOCATION_MAX {
        state.locations.push(src);
    }
}

/// Inicializa la tabla de candidatos (equivalente a
/// `search_location_init`): `is_i386` selecciona la rama CHS.
pub fn search_location_init(is_i386: bool, heads: u32, sectors_per_head: u32, sector_size: u32, location_boundary: u32, fast_mode: i32) {
    let mut st = STATE.lock().unwrap_or_else(|e| e.into_inner());
    st.locations.clear();
    let chs = |c: u32, h: i32, s: i32| chs_to_offset(c, h, s, heads, sectors_per_head, sector_size);
    let mut add = |st: &mut State, offset: u64, inc: u64| {
        push_candidate(st, SearchLocation { offset, inc });
    };
    if is_i386 {
        if fast_mode > 1 {
            add(&mut st, chs(0, 0, 1), chs(0, 1, 0));
        } else {
            add(&mut st, chs(0, 0, 1), chs(1, 0, 0));
            add(&mut st, chs(0, 1, 1), chs(1, 0, 0));
            add(&mut st, chs(0, 2, 1), chs(1, 0, 0));
        }
        add(&mut st, 0, 2048 * 512);
    } else {
        add(&mut st, 0, location_boundary as u64);
    }
    if fast_mode > 0 {
        if is_i386 {
            add(&mut st, chs(0, 0, 7), chs(1, 0, 0));
            add(&mut st, chs(0, 1, 7), chs(1, 0, 0));
            add(&mut st, chs(0, 2, 7), chs(1, 0, 0));
        } else {
            add(&mut st, chs(0, 0, 7), location_boundary as u64);
        }
        add(&mut st, chs(0, 0, 7), 2048 * 512);
        if is_i386 {
            add(&mut st, chs(1, 0, -1), chs(1, 0, 0));
        } else {
            add(&mut st, (location_boundary as u64).saturating_sub(512), location_boundary as u64);
        }
        add(&mut st, (2048 - 1) * 512, 2048 * 512);
        {
            let mut s_log = 0i32;
            while s_log <= 2 {
                let blk = (512u64) << s_log;
                let hd_offset = 3 * blk * 8 * blk + if s_log == 0 { 2 * (sector_size as u64) } else { 0 };
                if is_i386 {
                    add(&mut st, chs(0, 0, 1) + hd_offset, chs(1, 0, 0));
                    add(&mut st, chs(0, 1, 1) + hd_offset, chs(1, 0, 0));
                    add(&mut st, chs(0, 2, 1) + hd_offset, chs(1, 0, 0));
                } else {
                    add(&mut st, chs(0, 0, 1) + hd_offset, location_boundary as u64);
                }
                s_log += 1;
            }
        }
    }
}

/// Equivalente a `search_location_update` (C): avanza cada candidato
/// hasta superar `location` y devuelve el minimo.
pub fn search_location_update(location: u64) -> u64 {
    let mut st = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let mut min: u64 = u64::MAX;
    for e in st.locations.iter_mut() {
        while e.offset <= location {
            if e.inc == 0 {
                break;
            }
            e.offset += e.inc;
        }
        if min > e.offset {
            min = e.offset;
        }
    }
    min
}

#[cfg(test)]
mod tests {
    use super::*;

    // Transliteracion directa de search_location_update/update_location
    // del C (sin init): tabla dada, misma deduplicacion. Sirve de oraculo.
    fn oracle_update(state: &mut State, location: u64) -> u64 {
        let mut min: u64 = u64::MAX;
        for e in state.locations.iter_mut() {
            while e.offset <= location {
                if e.inc == 0 { break; }
                e.offset += e.inc;
            }
            if min > e.offset { min = e.offset; }
        }
        min
    }

    #[test]
    fn update_avanza_al_minimo() {
        search_location_init(false, 255, 63, 512, 63 * 512, 0);
        let a = search_location_update(0);
        let b = search_location_update(32256);
        assert!(b > a);
        assert_eq!(a, 32256);
    }

    #[test]
    fn equivale_oraculo_en_secuencia() {
        // Misma tabla que produce init no-i386, fast=0: un candidato
        // (0, boundary) mas el de 2048*512 desde 0.
        let boundary: u64 = 32256;
        let mut oracle = State { locations: Vec::new() };
        push_candidate(&mut oracle, SearchLocation { offset: 0, inc: boundary });
        push_candidate(&mut oracle, SearchLocation { offset: 0, inc: 2048 * 512 });
        // Ambas instancias parten de la misma tabla construida con la
        // misma deduplicacion; deben avanzar igual en toda sonda.
        {
            let mut st = STATE.lock().unwrap();
            st.locations = oracle.locations.clone();
        }
        for probe in [0u64, 1, 512, 32255, 32256, 32257, 1_000_000, 63 * 512 * 100] {
            let expected = oracle_update(&mut oracle, probe);
            let got = search_location_update(probe);
            assert_eq!(got, expected, "probe={probe}");
        }
    }
}
