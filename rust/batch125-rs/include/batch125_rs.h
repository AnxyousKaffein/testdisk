/* C API of the Rust port of batch125 (ext2_dir, no-libext2fs build). */
#ifndef BATCH125_RS_H
#define BATCH125_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
struct partition_struct;
struct dir_data;
typedef struct param_disk_struct disk_t;
typedef struct partition_struct partition_t;

int (*rust_anything_dir_partition_ext2_init(void))(disk_t *, const partition_t *, struct dir_data *, int);
const char *(*rust_anything_td_ext2fs_version(void))(void);

#endif /* BATCH125_RS_H */
