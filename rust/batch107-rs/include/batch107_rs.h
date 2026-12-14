/* C API of the Rust port of batch107 (fnctdsk). */
#ifndef BATCH107_RS_H
#define BATCH107_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
struct partition_struct;
struct list_part_struct;
struct list_disk_struct;
typedef struct param_disk_struct disk_t;
typedef struct partition_struct partition_t;
typedef struct list_part_struct list_part_t;
typedef struct list_disk_struct list_disk_t;

unsigned long (*rust_anything_C_H_S2LBA(void))(const disk_t *, unsigned int, unsigned int, unsigned int);
uint64_t (*rust_anything_CHS2offset(void))(const disk_t *, const void *);
unsigned int (*rust_anything_offset2sector(void))(const disk_t *, uint64_t);
unsigned int (*rust_anything_offset2head(void))(const disk_t *, uint64_t);
unsigned int (*rust_anything_offset2cylinder(void))(const disk_t *, uint64_t);
void (*rust_anything_offset2CHS(void))(const disk_t *, uint64_t, void *);
void (*rust_anything_dup_partition_t(void))(partition_t *, const partition_t *);
list_disk_t *(*rust_anything_insert_new_disk_aux(void))(list_disk_t *, disk_t *, disk_t **);
list_disk_t *(*rust_anything_insert_new_disk(void))(list_disk_t *, disk_t *);
list_part_t *(*rust_anything_insert_new_partition(void))(list_part_t *, partition_t *, int, int *);
int (*rust_anything_delete_list_disk(void))(list_disk_t *);
list_part_t *(*rust_anything_sort_partition_list(void))(list_part_t *);
list_part_t *(*rust_anything_gen_sorted_partition_list(void))(const list_part_t *);
void (*rust_anything_part_free_list(void))(list_part_t *);
void (*rust_anything_part_free_list_only(void))(list_part_t *);
int (*rust_anything_is_part_overlapping(void))(const list_part_t *);
void (*rust_anything_partition_reset(void))(partition_t *, const void *);
partition_t *(*rust_anything_partition_new(void))(const void *);
unsigned int (*rust_anything_get_geometry_from_list_part(void))(const disk_t *, const list_part_t *, int);
void (*rust_anything_size_to_unit(void))(uint64_t, char *);
void (*rust_anything_log_disk_list(void))(const list_disk_t *);

#endif /* BATCH107_RS_H */
