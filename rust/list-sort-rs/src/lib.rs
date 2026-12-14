//! C ABI de `src/list_sort.c`, escrita a mano (el bridge de
//! rust-anything dejo la unidad keep-in-C por ownership del puntero
//! a la lista y del callback). Todo el `unsafe` vive en este fichero
//! y en `port.rs` (acceso puntual a nodos); el puerto es transliterado.

pub mod port;

use port::{CmpFn, TdListHead};

/// `void td_list_sort(struct td_list_head *head, int (*cmp)(...))` (`src/list_sort.c:131`).
#[cfg(not(feature = "shadow"))]
// SAFETY: exported under the C name it replaces: link it instead of the original object.
#[unsafe(no_mangle)]
pub extern "C" fn td_list_sort(head: *mut TdListHead, cmp: Option<CmpFn>) {
    // SAFETY: the C contract for `td_list_sort` requires a valid
    // circular list and a non-mutating comparator; NULL is a no-op
    // (UB in C, handled inside the port).
    unsafe { port::td_list_sort(head, cmp) }
}

/// `td_list_sort` as `rust_anything_td_list_sort`, for shadow builds beside the original.
// SAFETY: a name no C code defines.
#[unsafe(no_mangle)]
pub extern "C" fn rust_anything_td_list_sort(head: *mut TdListHead, cmp: Option<CmpFn>) {
    // SAFETY: as in `td_list_sort` above.
    unsafe { port::td_list_sort(head, cmp) }
}
