/* C API of the Rust port of batch115 (dirpart). */
#ifndef BATCH115_RS_H
#define BATCH115_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
struct partition_struct;
typedef struct param_disk_struct disk_t;
typedef struct partition_struct partition_t;

int (*rust_anything_dir_partition(void))(disk_t *, const partition_t *, int, int, char **);
int (*rust_anything_dir_partition_init(void))(disk_t *, const partition_t *, int, int, void *);

#endif /* BATCH115_RS_H */
