/* C API of the Rust port of batch127 (rfs_dir, no-libreiserfs build). */
#ifndef BATCH127_RS_H
#define BATCH127_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
struct partition_struct;
struct dir_data;
typedef struct param_disk_struct disk_t;
typedef struct partition_struct partition_t;

int (*rust_anything_dir_partition_reiser_init(void))(disk_t *, const partition_t *, struct dir_data *, int);
const char *(*rust_anything_td_reiserfs_version(void))(void);

#endif /* BATCH127_RS_H */
