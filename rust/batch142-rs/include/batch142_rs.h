/* C API of the Rust port of batch142 (texfat, no-ncurses build). */
#ifndef BATCH142_RS_H
#define BATCH142_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
struct partition_struct;
typedef struct param_disk_struct disk_t;
typedef struct partition_struct partition_t;

int (*rust_anything_exfat_boot_sector(void))(disk_t *, partition_t *, char **);

#endif /* BATCH142_RS_H */
