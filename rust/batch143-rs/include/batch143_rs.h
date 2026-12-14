/* C API of the Rust port of batch143 (tntfs + thfs, no-ncurses build). */
#ifndef BATCH143_RS_H
#define BATCH143_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
struct partition_struct;
typedef struct param_disk_struct disk_t;
typedef struct partition_struct partition_t;

int (*rust_anything_ntfs_boot_sector(void))(disk_t *, partition_t *, int, unsigned int, char **);
int (*rust_anything_hfs_boot_sector(void))(disk_t *, partition_t *, int, char **);

#endif /* BATCH143_RS_H */
