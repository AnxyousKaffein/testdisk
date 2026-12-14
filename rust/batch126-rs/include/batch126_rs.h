/* C API of the Rust port of batch126 (exfat_dir). */
#ifndef BATCH126_RS_H
#define BATCH126_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
struct partition_struct;
struct dir_data;
struct file_info;
typedef struct param_disk_struct disk_t;
typedef struct partition_struct partition_t;

int (*rust_anything_dir_exfat_aux(void))(const unsigned char *, unsigned int, const struct dir_data *, struct file_info *);
int (*rust_anything_dir_partition_exfat_init(void))(disk_t *, const partition_t *, struct dir_data *, int);

#endif /* BATCH126_RS_H */
