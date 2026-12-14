/* C API of the Rust port of batch134 (fat32, no-ncurses build). */
#ifndef BATCH134_RS_H
#define BATCH134_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
struct partition_struct;
typedef struct param_disk_struct disk_t;
typedef struct partition_struct partition_t;

int (*rust_anything_fat32_boot_sector(void))(disk_t *, partition_t *, int, int, unsigned int, char **);

#endif /* BATCH134_RS_H */
