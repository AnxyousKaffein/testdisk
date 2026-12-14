/* C API of the Rust port of batch137 (phbf, no-ncurses build). */
#ifndef BATCH137_RS_H
#define BATCH137_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
struct ph_param;
struct ph_options;
struct alloc_data_struct;
typedef struct param_disk_struct disk_t;
typedef struct ph_param ph_param_t;
typedef struct ph_options ph_options_t;

int (*rust_anything_photorec_bf(void))(ph_param_t *, const ph_options_t *, struct alloc_data_struct *);

#endif /* BATCH137_RS_H */
