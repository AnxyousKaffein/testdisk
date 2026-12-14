/* C API of the Rust port of batch104 (ntfs). */
#ifndef BATCH104_RS_H
#define BATCH104_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
struct partition_struct;
typedef struct param_disk_struct disk_t;
typedef struct partition_struct partition_t;

unsigned int (*rust_anything_ntfs_sector_size(void))(const void *);
int (*rust_anything_check_NTFS(void))(disk_t *, partition_t *, int, int);
int (*rust_anything_recover_NTFS(void))(disk_t *, const void *, partition_t *, int, int, int);
int (*rust_anything_test_NTFS(void))(const disk_t *, const void *, const partition_t *, int, int);
const void *(*rust_anything_ntfs_findattribute(void))(const void *, uint32_t, const char *);
const char *(*rust_anything_ntfs_getattributedata(void))(const void *, const char *);
long int (*rust_anything_ntfs_get_first_rl_element(void))(const void *, const char *);
int (*rust_anything_is_part_ntfs(void))(const partition_t *);
int (*rust_anything_is_ntfs(void))(const partition_t *);
int (*rust_anything_log_ntfs_info(void))(const void *);

#endif /* BATCH104_RS_H */
