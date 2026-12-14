/* C API of the Rust port of batch128 (ntfs_dir, libntfs-3g build). */
#ifndef BATCH128_RS_H
#define BATCH128_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
struct partition_struct;
struct dir_data;
typedef struct param_disk_struct disk_t;
typedef struct partition_struct partition_t;

int (*rust_anything_dir_partition_ntfs_init(void))(disk_t *, const partition_t *, struct dir_data *, int, int);
const char *(*rust_anything_td_ntfs_version(void))(void);

#endif /* BATCH128_RS_H */
