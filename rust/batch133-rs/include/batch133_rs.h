/* C API of the Rust port of batch133 (fat1x, no-ncurses build). */
#ifndef BATCH133_RS_H
#define BATCH133_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
struct partition_struct;
typedef struct param_disk_struct disk_t;
typedef struct partition_struct partition_t;

int (*rust_anything_fat1x_boot_sector(void))(disk_t *, partition_t *, int, int, unsigned int, char **);

#endif /* BATCH133_RS_H */
