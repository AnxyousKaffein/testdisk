/* C API of the Rust port of batch152 (phrecn, no-ncurses DFXML build). */
#ifndef BATCH152_RS_H
#define BATCH152_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct ph_param;
struct ph_options;
struct alloc_data_struct;

int (*rust_anything_photorec(void))(struct ph_param *, const struct ph_options *, struct alloc_data_struct *);

#endif /* BATCH152_RS_H */
