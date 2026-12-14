/* C API of the Rust port of batch94 filesystem helpers. */
#ifndef BATCH94_RS_H
#define BATCH94_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
struct partition_struct;
struct list_part_struct;
struct alloc_data_s;
typedef struct param_disk_struct disk_t;
typedef struct partition_struct partition_t;
typedef struct list_part_struct list_part_t;
typedef struct alloc_data_s alloc_data_t;

uint64_t (*rust_anything_td_ext2fs_blocks_count(void))(const void *);
uint64_t (*rust_anything_td_ext2fs_free_blocks_count(void))(const void *);
int (*rust_anything_test_EXT2(void))(const void *, const partition_t *);
unsigned int (*rust_anything_ext2_fix_group(void))(alloc_data_t *, disk_t *, const partition_t *);
unsigned int (*rust_anything_ext2_fix_inode(void))(alloc_data_t *, disk_t *, const partition_t *);
int (*rust_anything_test_exFAT(void))(const void *);
uint64_t (*rust_anything_exfat_cluster_to_offset(void))(const void *, unsigned int);
int (*rust_anything_exfat_read_cluster(void))(disk_t *, const partition_t *, const void *, void *, unsigned int);
int (*rust_anything_recover_exFAT(void))(const disk_t *, const void *, partition_t *);
int (*rust_anything_check_exFAT(void))(disk_t *, partition_t *);
unsigned int (*rust_anything_exfat_remove_used_space(void))(disk_t *, const partition_t *, alloc_data_t *);
int (*rust_anything_recover_btrfs(void))(const disk_t *, const void *, partition_t *, int, int);
int (*rust_anything_check_btrfs(void))(disk_t *, partition_t *);
int (*rust_anything_recover_JFS(void))(const disk_t *, const void *, partition_t *, int, int);
int (*rust_anything_check_JFS(void))(disk_t *, partition_t *);
int (*rust_anything_recover_sysv(void))(const disk_t *, const void *, partition_t *, int, int);
int (*rust_anything_check_sysv(void))(disk_t *, partition_t *, int);
int (*rust_anything_recover_ISO(void))(const void *, partition_t *);
int (*rust_anything_check_ISO(void))(disk_t *, partition_t *);
void (*rust_anything_interface_options_photorec_cli(void))(void *, char **);
void (*rust_anything_interface_options_photorec_log(void))(const void *);

#endif /* BATCH94_RS_H */
