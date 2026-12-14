/* C API of the Rust port of batch153 (fat_adv, no-ncurses build). */
#ifndef BATCH153_RS_H
#define BATCH153_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
struct partition_struct;
typedef struct param_disk_struct disk_t;
typedef struct partition_struct partition_t;

int (*rust_anything_rebuild_fat_bs(void))(disk_t *, partition_t *, int, int, unsigned int, char **);
int (*rust_anything_fat_init_rootdir(void))(disk_t *, partition_t *, int, char **);
int (*rust_anything_repair_fat_table(void))(disk_t *, partition_t *, int, char **);

#endif /* BATCH153_RS_H */
