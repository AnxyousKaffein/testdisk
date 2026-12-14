//! Puerto Rust de `src/list_sort.c`: merge sort in-place O(n log n)
//! sobre una lista doblemente enlazada circular con nodo centinela
//! (`struct td_list_head { next, prev }`), transliterado 1:1.
//!
//! El bridge de rust-anything dejo la unidad en C por ownership
//! («passes a pointer (`struct td_list_head*`)» + callback `cmp`);
//! aqui la ownership se disena como punteros crudos validados en la
//! frontera (`lib.rs`), con todo el `unsafe` confinado a los helpers
//! `node_next`/`node_prev`/`set_next`/`set_prev`/`call_cmp` de este
//! fichero. Semantica fiel al C, incluidos los quirks:
//! - Estable: en empates se toma siempre el elemento de la lista `a`.
//! - `merge_and_restore_back_links` llama `cmp(tail->next, tail->next)`
//!   una vez por elemento restante (hook de reprogramacion del cliente,
//!   Linux `cond_resched`): aqui se invoca el callback igual.
//! - Tope `MAX_LIST_LENGTH_BITS = 20`: si el nivel supera 20 se
//!   decrementa antes de registrar `max_lev` (listas de mas de 2^20
//!   elementos pierden la garantia de profundidad del algoritmo).
//! - Lista vacia (`head.next == head`) retorna sin tocar nada.
//!
//! Contrato (como en C): `head` y cada nodo deben ser validos para
//! lectura/escritura durante la llamada, la cadena `next` debe
//! terminar en `head`, y `cmp` no debe mutar la lista. Nulos (UB en
//! C) devuelven sin panic.

use std::ffi::c_int;

/// Lista doblemente enlazada circular (`src/list.h:44`): layout
/// `{ next, prev }` identico al de C en punteros (16 bytes).
#[repr(C)]
pub struct TdListHead {
    pub next: *mut TdListHead,
    pub prev: *mut TdListHead,
}

/// Comparador C: negativo si `a` va antes, positivo si despues, 0 si
/// equivalentes (se preserva el orden original).
pub type CmpFn = unsafe extern "C" fn(*const TdListHead, *const TdListHead) -> c_int;

const MAX_LIST_LENGTH_BITS: usize = 20;

/// # Safety
/// `n` must be non-null and point to a valid `TdListHead`.
unsafe fn node_next(n: *mut TdListHead) -> *mut TdListHead {
    // SAFETY: documented precondition; every caller checks non-null first.
    unsafe { (*n).next }
}

/// # Safety
/// Same precondition as `node_next`.
unsafe fn node_prev(n: *mut TdListHead) -> *mut TdListHead {
    // SAFETY: documented precondition.
    unsafe { (*n).prev }
}

/// # Safety
/// `n` must be non-null and writable.
unsafe fn set_next(n: *mut TdListHead, v: *mut TdListHead) {
    // SAFETY: documented precondition.
    unsafe { (*n).next = v };
}

/// # Safety
/// `n` must be non-null and writable.
unsafe fn set_prev(n: *mut TdListHead, v: *mut TdListHead) {
    // SAFETY: documented precondition.
    unsafe { (*n).prev = v };
}

/// # Safety
/// `cmp` must be a valid callback and `a`/`b` valid node pointers (or
/// the same node twice, as in the restore hook).
unsafe fn call_cmp(cmp: CmpFn, a: *const TdListHead, b: *const TdListHead) -> c_int {
    // SAFETY: documented precondition.
    unsafe { cmp(a, b) }
}

/// `merge` transliterado (`src/list_sort.c:42`): fusiona dos listas
/// terminadas en NULL (sin centinela, `prev` no mantenido) de forma
/// estable. Devuelve la cabeza fusionada (o NULL si ambas vacias).
///
/// # Safety
/// `a`/`b` are NULL-terminated chains of valid nodes (or NULL);
/// `cmp` is valid and does not mutate the lists.
unsafe fn merge(cmp: CmpFn, a0: *mut TdListHead, b0: *mut TdListHead) -> *mut TdListHead {
    let (mut a, mut b) = (a0, b0);
    let mut head: TdListHead = TdListHead {
        next: std::ptr::null_mut(),
        prev: std::ptr::null_mut(),
    };
    let mut tail: *mut TdListHead = &mut head;
    while !a.is_null() && !b.is_null() {
        // SAFETY: `a`/`b` non-null and valid per precondition.
        let take_a = unsafe { call_cmp(cmp, a, b) <= 0 };
        if take_a {
            // SAFETY: `tail` is `head` or a valid node just linked.
            unsafe { set_next(tail, a) };
            // SAFETY: `a` valid here.
            a = unsafe { node_next(a) };
        } else {
            // SAFETY: as above.
            unsafe { set_next(tail, b) };
            // SAFETY: `b` valid here.
            b = unsafe { node_next(b) };
        }
        // SAFETY: `tail->next` is the node just linked.
        tail = unsafe { node_next(tail) };
    }
    let rest = if !a.is_null() { a } else { b };
    // SAFETY: `tail` is `head` or a valid node.
    unsafe { set_next(tail, rest) };
    head.next
}

/// `merge_and_restore_back_links` transliterado (`src/list_sort.c:79`):
/// fusion final restaurando `prev` y cerrando el circulo en `head`.
/// Como en C, invoca `cmp(x, x)` una vez por elemento del resto
/// (hook de reprogramacion del cliente).
///
/// # Safety
/// `head`, `a` and `b` satisfy merge's precondition; `head` is the
/// circular sentinel the result must close on.
unsafe fn merge_and_restore_back_links(
    cmp: CmpFn,
    head: *mut TdListHead,
    a0: *mut TdListHead,
    b0: *mut TdListHead,
) {
    let (mut a, mut b) = (a0, b0);
    let mut tail: *mut TdListHead = head;
    while !a.is_null() && !b.is_null() {
        // SAFETY: valid nodes per precondition.
        let take_a = unsafe { call_cmp(cmp, a, b) <= 0 };
        if take_a {
            // SAFETY: `tail` valid (sentinel or linked node).
            unsafe {
                set_next(tail, a);
                set_prev(a, tail);
            }
            // SAFETY: `a` valid here.
            a = unsafe { node_next(a) };
        } else {
            // SAFETY: as above.
            unsafe {
                set_next(tail, b);
                set_prev(b, tail);
            }
            // SAFETY: `b` valid here.
            b = unsafe { node_next(b) };
        }
        // SAFETY: `tail->next` just linked.
        tail = unsafe { node_next(tail) };
    }
    let rest = if !a.is_null() { a } else { b };
    // SAFETY: `tail` valid.
    unsafe { set_next(tail, rest) };

    loop {
        // SAFETY: `tail` is the sentinel or a valid linked node.
        let next = unsafe { node_next(tail) };
        if next.is_null() {
            break;
        }
        // SAFETY: `next` is a valid node; cmp(x, x) is the reschedule hook.
        unsafe {
            let _ = call_cmp(cmp, next, next);
            set_prev(next, tail);
        }
        tail = next;
        // SAFETY: `tail` valid.
        if unsafe { node_next(tail) }.is_null() {
            break;
        }
    }
    // SAFETY: `tail` and `head` valid.
    unsafe {
        set_next(tail, head);
        set_prev(head, tail);
    }
}

/// Port of `void td_list_sort(struct td_list_head *head,
/// int (*cmp)(...))` (`src/list_sort.c:131`): merge sort in-place
/// estable O(n log n) con tope de 20 niveles de listas parciales.
///
/// # Safety
/// `head` (if non-null) must point to a circular doubly-linked list
/// sentinel as in C, every node reachable via `next` must stay valid
/// and unmutated by `cmp`, and the `next` chain must terminate by
/// returning to `head`. Passing NULL head/cmp is a no-op (UB in C).
pub unsafe fn td_list_sort(head: *mut TdListHead, cmp: Option<CmpFn>) {
    let Some(cmp) = cmp else {
        return;
    };
    if head.is_null() {
        return;
    }
    // SAFETY: `head` valid per contract.
    if unsafe { node_next(head) } == head {
        return; // td_list_empty(head)
    }

    let mut part: [*mut TdListHead; MAX_LIST_LENGTH_BITS + 1] =
        [std::ptr::null_mut(); MAX_LIST_LENGTH_BITS + 1];
    let mut max_lev: usize = 0;

    // head->prev->next = NULL (circular -> NULL-terminated)
    // SAFETY: `head` valid; its prev is the last node (or head itself,
    // already handled by the empty check).
    let tail = unsafe { node_prev(head) };
    if !tail.is_null() {
        // SAFETY: `tail` is a valid node by the list invariant.
        unsafe { set_next(tail, std::ptr::null_mut()) };
    }
    // SAFETY: `head` valid.
    let mut list = unsafe { node_next(head) };

    while !list.is_null() {
        let mut cur = list;
        // SAFETY: `list`/`cur` valid nodes.
        list = unsafe { node_next(list) };
        // SAFETY: `cur` valid; detach as a singleton run.
        unsafe { set_next(cur, std::ptr::null_mut()) };

        let mut lev = 0usize;
        while !part[lev].is_null() {
            // SAFETY: `part[lev]` and `cur` are valid NULL-terminated runs.
            cur = unsafe { merge(cmp, part[lev], cur) };
            part[lev] = std::ptr::null_mut();
            lev += 1;
        }
        if lev > max_lev {
            if lev >= MAX_LIST_LENGTH_BITS {
                lev -= 1;
            }
            max_lev = lev;
        }
        part[lev] = cur;
    }

    for lev in 0..max_lev {
        if !part[lev].is_null() {
            // SAFETY: valid runs per the algorithm invariant.
            list = unsafe { merge(cmp, part[lev], list) };
        }
    }

    // SAFETY: valid runs + sentinel per contract.
    unsafe { merge_and_restore_back_links(cmp, head, part[max_lev], list) };
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    struct Node {
        head: TdListHead,
        key: i32,
        seq: i32,
    }

    // SAFETY: compares by `key` through the container_of head member;
    // nodes in tests outlive the sort (owned by a Vec<Box<Node>>).
    unsafe extern "C" fn cmp_key(a: *const TdListHead, b: *const TdListHead) -> c_int {
        // SAFETY: test contract above.
        let (ka, kb) = unsafe {
            (
                (*(a as *const Node)).key,
                (*(b as *const Node)).key,
            )
        };
        (ka > kb) as c_int - (ka < kb) as c_int
    }

    thread_local! {
        static CMP_CALLS: Cell<usize> = const { Cell::new(0) };
    }

    // SAFETY: counting wrapper used by the big-list test.
    unsafe extern "C" fn cmp_key_counting(a: *const TdListHead, b: *const TdListHead) -> c_int {
        CMP_CALLS.with(|c| c.set(c.get() + 1));
        // SAFETY: as in `cmp_key`.
        unsafe { cmp_key(a, b) }
    }

    struct Arena {
        nodes: Vec<Box<Node>>,
        head: Box<TdListHead>,
    }

    fn build(keys: &[i32]) -> Arena {
        let mut nodes: Vec<Box<Node>> = keys
            .iter()
            .enumerate()
            .map(|(i, &k)| {
                Box::new(Node {
                    head: TdListHead {
                        next: std::ptr::null_mut(),
                        prev: std::ptr::null_mut(),
                    },
                    key: k,
                    seq: i as i32,
                })
            })
            .collect();
        let mut head = Box::new(TdListHead {
            next: std::ptr::null_mut(),
            prev: std::ptr::null_mut(),
        });
        head.next = &mut *head as *mut TdListHead;
        head.prev = &mut *head as *mut TdListHead;
        for n in nodes.iter_mut() {
            let np = &mut n.head as *mut TdListHead;
            let prev = head.prev;
            // SAFETY: all pointers are to live arena nodes/sentinel.
            unsafe {
                (*prev).next = np;
                (*np).prev = prev;
                (*np).next = &mut *head;
                (*head).prev = np;
            }
        }
        Arena { nodes, head }
    }

    fn collect(head: &TdListHead) -> (Vec<(i32, i32)>, Vec<(i32, i32)>) {
        let hp = head as *const TdListHead as *mut TdListHead;
        let mut fwd = Vec::new();
        let mut n = head.next;
        while n != hp {
            // SAFETY: arena nodes outlive the sort.
            let node = unsafe { &*(n as *const Node) };
            fwd.push((node.key, node.seq));
            // SAFETY: `n` is a live node.
            n = unsafe { (*n).next };
        }
        let mut bwd = Vec::new();
        let mut n = head.prev;
        while n != hp {
            // SAFETY: as above.
            let node = unsafe { &*(n as *const Node) };
            bwd.push((node.key, node.seq));
            // SAFETY: `n` live.
            n = unsafe { (*n).prev };
        }
        (fwd, bwd)
    }

    fn sort(arena: &mut Arena) {
        // SAFETY: arena satisfies the `td_list_sort` contract.
        unsafe { td_list_sort(&mut *arena.head, Some(cmp_key)) };
    }

    #[test]
    fn ordena_estable_y_restaura_prev() {
        let mut a = build(&[3, 1, 2, 1, 3, 1]);
        sort(&mut a);
        let (fwd, bwd) = collect(&a.head);
        assert_eq!(fwd, vec![(1, 1), (1, 3), (1, 5), (2, 2), (3, 0), (3, 4)]);
        let mut rev = fwd.clone();
        rev.reverse();
        assert_eq!(bwd, rev);
    }

    #[test]
    fn vacia_unitaria_y_ordenada() {
        let mut a = build(&[]);
        sort(&mut a);
        assert_eq!(collect(&a.head).0, Vec::<(i32, i32)>::new());
        let mut a = build(&[42]);
        sort(&mut a);
        assert_eq!(collect(&a.head).0, vec![(42, 0)]);
        let mut a = build(&[1, 2, 3, 4]);
        sort(&mut a);
        assert_eq!(collect(&a.head).0, vec![(1, 0), (2, 1), (3, 2), (4, 3)]);
        let mut a = build(&[5, 4, 3, 2, 1]);
        sort(&mut a);
        assert_eq!(collect(&a.head).0, vec![(1, 4), (2, 3), (3, 2), (4, 1), (5, 0)]);
    }

    #[test]
    fn reverse_grande() {
        let keys: Vec<i32> = (0..1000i32).rev().collect();
        let mut a = build(&keys);
        CMP_CALLS.with(|c| c.set(0));
        // SAFETY: arena contract.
        unsafe { td_list_sort(&mut *a.head, Some(cmp_key_counting)) };
        let (fwd, bwd) = collect(&a.head);
        let expect: Vec<(i32, i32)> = (0..1000i32).map(|k| (k, 999 - k)).collect();
        assert_eq!(fwd, expect);
        let mut rev = expect.clone();
        rev.reverse();
        assert_eq!(bwd, rev);
        // Merge sort ascendente sobre 1000 inversos: miles de comparaciones.
        assert!(CMP_CALLS.with(|c| c.get()) > 1000);
    }

    #[test]
    fn nulos_no_panican() {
        // SAFETY: NULL head is documented as a no-op in this port.
        unsafe { td_list_sort(std::ptr::null_mut(), Some(cmp_key)) };
        let mut head = TdListHead {
            next: std::ptr::null_mut(),
            prev: std::ptr::null_mut(),
        };
        head.next = &mut head as *mut TdListHead;
        head.prev = &mut head as *mut TdListHead;
        // SAFETY: empty sentinel; cmp=None exercises the early return.
        unsafe { td_list_sort(&mut head, None) };
    }
}
