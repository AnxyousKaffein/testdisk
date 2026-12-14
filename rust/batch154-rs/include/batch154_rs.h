/* C API of the Rust port of batch154 (ntfs_udl, no-ncurses build). */
#ifndef BATCH154_RS_H
#define BATCH154_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
struct partition_struct;
typedef struct param_disk_struct disk_t;
typedef struct partition_struct partition_t;

int (*rust_anything_ntfs_undelete_part(void))(disk_t *, const partition_t *, int, char **);

#endif /* BATCH154_RS_H */
