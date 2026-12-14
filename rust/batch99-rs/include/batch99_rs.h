/* C API of the Rust port of batch99 (ntfsp/ntfs_utl). */
#ifndef BATCH99_RS_H
#define BATCH99_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
struct partition_struct;
struct alloc_data_s;
typedef struct param_disk_struct disk_t;
typedef struct partition_struct partition_t;
typedef struct alloc_data_s alloc_data_t;

unsigned int (*rust_anything_ntfs_remove_used_space(void))(disk_t *, const partition_t *, alloc_data_t *);
int (*rust_anything_utils_cluster_in_use(void))(void *, long long);
void *(*rust_anything_find_attribute(void))(unsigned int, void *);
void *(*rust_anything_find_first_attribute(void))(unsigned int, void *);

#endif /* BATCH99_RS_H */
