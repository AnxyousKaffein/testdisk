/* C API of the Rust port of batch95 (crc/hfs/chgarch). */
#ifndef BATCH95_RS_H
#define BATCH95_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
struct partition_struct;
typedef struct param_disk_struct disk_t;
typedef struct partition_struct partition_t;

unsigned int (*rust_anything_get_crc32(void))(const void *, unsigned int, uint32_t);
int (*rust_anything_test_HFS(void))(const disk_t *, const void *, const partition_t *, int, int);
int (*rust_anything_recover_HFS(void))(const disk_t *, const void *, partition_t *, int, int, int);
int (*rust_anything_check_HFS(void))(disk_t *, partition_t *, int);
int (*rust_anything_change_arch_type_cli(void))(disk_t *, int, char **);

#endif /* BATCH95_RS_H */
