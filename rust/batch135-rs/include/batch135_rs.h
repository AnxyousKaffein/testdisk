/* C API of the Rust port of batch135 (fat_unformat, no-ncurses build). */
#ifndef BATCH135_RS_H
#define BATCH135_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
struct partition_struct;
struct ph_param;
struct ph_options;
struct alloc_data_struct;
typedef struct param_disk_struct disk_t;
typedef struct partition_struct partition_t;
typedef struct ph_param ph_param_t;
typedef struct ph_options ph_options_t;

int (*rust_anything_fat_unformat(void))(ph_param_t *, const ph_options_t *, struct alloc_data_struct *);

#endif /* BATCH135_RS_H */
