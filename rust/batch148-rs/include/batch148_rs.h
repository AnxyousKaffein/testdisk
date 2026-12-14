/* C API of the Rust port of batch148 (tlog/tdelete/tmbrcode/ext2_sbn). */
#ifndef BATCH148_RS_H
#define BATCH148_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
struct partition_struct;
struct list_part_struct;
typedef struct param_disk_struct disk_t;
typedef struct partition_struct partition_t;
typedef struct list_part_struct list_part_t;

int (*rust_anything_ask_testdisk_log_creation(void))(void);
int (*rust_anything_write_clean_table(void))(disk_t *);
int (*rust_anything_write_mbr_code(void))(disk_t *);
list_part_t *(*rust_anything_search_superblock(void))(disk_t *, partition_t *, int, int);

#endif /* BATCH148_RS_H */
