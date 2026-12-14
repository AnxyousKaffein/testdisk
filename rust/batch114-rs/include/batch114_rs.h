/* C API of the Rust port of batch114 (partgptw). */
#ifndef BATCH114_RS_H
#define BATCH114_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
struct partition_struct;
struct list_part_struct;
typedef struct param_disk_struct disk_t;
typedef struct partition_struct partition_t;
typedef struct list_part_struct list_part_t;

int (*rust_anything_write_part_gpt(void))(disk_t *, const list_part_t *, int, int);

#endif /* BATCH114_RS_H */
