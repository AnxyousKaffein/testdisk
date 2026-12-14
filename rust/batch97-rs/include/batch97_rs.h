/* C API of the Rust port of batch97 (bsd/swap/ext2/lvm/ufs/rfs). */
#ifndef BATCH97_RS_H
#define BATCH97_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
struct partition_struct;
typedef struct param_disk_struct disk_t;
typedef struct partition_struct partition_t;

int (*rust_anything_recover_BSD(void))(const disk_t *, const void *, partition_t *, int, int);
int (*rust_anything_check_BSD(void))(disk_t *, partition_t *, int, unsigned int);
int (*rust_anything_recover_Linux_SWAP(void))(const void *, partition_t *);
int (*rust_anything_check_Linux_SWAP(void))(disk_t *, partition_t *);
int (*rust_anything_recover_EXT2(void))(const disk_t *, const void *, partition_t *, int, int);
int (*rust_anything_check_EXT2(void))(disk_t *, partition_t *, int);
int (*rust_anything_recover_LVM(void))(const disk_t *, const void *, partition_t *, int, int);
int (*rust_anything_check_LVM(void))(disk_t *, partition_t *, int);
int (*rust_anything_recover_LVM2(void))(const disk_t *, const void *, partition_t *, int, int);
int (*rust_anything_check_LVM2(void))(disk_t *, partition_t *, int);
int (*rust_anything_recover_ufs(void))(const disk_t *, const void *, partition_t *, int, int);
int (*rust_anything_check_ufs(void))(disk_t *, partition_t *, int);
int (*rust_anything_recover_rfs(void))(const disk_t *, const void *, partition_t *, int, int);
int (*rust_anything_check_rfs(void))(disk_t *, partition_t *, int);

#endif /* BATCH97_RS_H */
