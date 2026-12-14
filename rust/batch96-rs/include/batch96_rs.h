/* C API of the Rust port of batch96 (savehdr/phcfg/sun/xfs/hfsp). */
#ifndef BATCH96_RS_H
#define BATCH96_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
struct partition_struct;
struct list_part_struct;
struct backup_disk_struct;
typedef struct param_disk_struct disk_t;
typedef struct partition_struct partition_t;
typedef struct list_part_struct list_part_t;
typedef struct backup_disk_struct backup_disk_t;

int (*rust_anything_save_header(void))(disk_t *, const partition_t *, int);
int (*rust_anything_partition_save(void))(disk_t *, const list_part_t *, int);
backup_disk_t *(*rust_anything_partition_load(void))(const disk_t *, int);
void (*rust_anything_reset_array_file_enable(void))(void *);
int (*rust_anything_file_options_save(void))(const void *);
int (*rust_anything_file_options_load(void))(void *);
int (*rust_anything_recover_sun_i386(void))(const disk_t *, const void *, partition_t *, int, int);
int (*rust_anything_check_sun_i386(void))(disk_t *, partition_t *, int);
int (*rust_anything_recover_xfs(void))(const disk_t *, const void *, partition_t *, int, int);
int (*rust_anything_check_xfs(void))(disk_t *, partition_t *, int);
int (*rust_anything_test_HFSP(void))(const disk_t *, const void *, const partition_t *, int, int);
int (*rust_anything_recover_HFSP(void))(const disk_t *, const void *, partition_t *, int, int, int);
int (*rust_anything_check_HFSP(void))(disk_t *, partition_t *, int);

#endif /* BATCH96_RS_H */
