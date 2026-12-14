/* C API of the Rust port of batch106 (fat). */
#ifndef BATCH106_RS_H
#define BATCH106_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
struct partition_struct;
typedef struct param_disk_struct disk_t;
typedef struct partition_struct partition_t;

int (*rust_anything_log_fat_info(void))(const void *, int, unsigned int);
int (*rust_anything_log_fat2_info(void))(const void *, const void *, int, unsigned int);
int (*rust_anything_check_FAT(void))(disk_t *, partition_t *, int);
unsigned int (*rust_anything_get_next_cluster(void))(disk_t *, const partition_t *, int, int, unsigned int);
int (*rust_anything_set_next_cluster(void))(disk_t *, const partition_t *, int, int, unsigned int, unsigned int);
unsigned int (*rust_anything_fat32_get_prev_cluster(void))(disk_t *, const partition_t *, unsigned int, unsigned int, unsigned int);
int (*rust_anything_test_FAT(void))(const disk_t *, const void *, const partition_t *, int, int);
int (*rust_anything_comp_FAT(void))(disk_t *, const partition_t *, unsigned long, unsigned long);
unsigned long (*rust_anything_fat32_get_free_count(void))(const void *, unsigned int);
unsigned long (*rust_anything_fat32_get_next_free(void))(const void *, unsigned int);
int (*rust_anything_recover_FAT(void))(disk_t *, const void *, partition_t *, int, int, int);
int (*rust_anything_check_OS2MB(void))(disk_t *, partition_t *, int);
int (*rust_anything_recover_OS2MB(void))(const disk_t *, const void *, partition_t *, int, int);
int (*rust_anything_is_fat(void))(const partition_t *);
int (*rust_anything_is_part_fat(void))(const partition_t *);
int (*rust_anything_is_part_fat12(void))(const partition_t *);
int (*rust_anything_is_part_fat16(void))(const partition_t *);
int (*rust_anything_is_part_fat32(void))(const partition_t *);
int (*rust_anything_fat32_free_info(void))(disk_t *, const partition_t *, unsigned int, unsigned int, unsigned int *, unsigned int *);
int (*rust_anything_check_VFAT_volume_name(void))(const char *, unsigned int);

#endif /* BATCH106_RS_H */
