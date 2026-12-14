/* C API of the Rust port of batch145 (ntfs_adv, no-ncurses build). */
#ifndef BATCH145_RS_H
#define BATCH145_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
struct partition_struct;
struct ntfs_boot_sector;
typedef struct param_disk_struct disk_t;
typedef struct partition_struct partition_t;

int (*rust_anything_rebuild_ntfs_bs(void))(disk_t *, partition_t *, int, unsigned int, char **);
int (*rust_anything_log_ntfs2_info(void))(const struct ntfs_boot_sector *, const struct ntfs_boot_sector *);

#endif /* BATCH145_RS_H */
