/* C API of the Rust port of batch102 (md). */
#ifndef BATCH102_RS_H
#define BATCH102_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
struct partition_struct;
typedef struct param_disk_struct disk_t;
typedef struct partition_struct partition_t;

int (*rust_anything_recover_MD(void))(const disk_t *, const void *, partition_t *, int, int);
int (*rust_anything_check_MD(void))(disk_t *, partition_t *, int);
int (*rust_anything_recover_MD_from_partition(void))(disk_t *, partition_t *, int);

#endif /* BATCH102_RS_H */
