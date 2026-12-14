/* C API of the Rust port of `src/list_sort.c`. */
#ifndef LIST_SORT_RS_H
#define LIST_SORT_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct td_list_head_rs {
    struct td_list_head_rs *next;
    struct td_list_head_rs *prev;
};
typedef struct td_list_head_rs td_list_head_rs_t;
typedef int (*td_list_cmp_rs)(const td_list_head_rs_t *a, const td_list_head_rs_t *b);

void td_list_sort(td_list_head_rs_t *head, td_list_cmp_rs cmp);

/* The same function under the `rust_anything_` name, for shadow runs. */
void rust_anything_td_list_sort(td_list_head_rs_t *head, td_list_cmp_rs cmp);

#endif /* LIST_SORT_RS_H */
