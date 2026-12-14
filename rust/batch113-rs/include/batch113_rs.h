/* C API of the Rust port of batch113 (partnone). */
#ifndef BATCH113_RS_H
#define BATCH113_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
struct partition_struct;
struct list_part_struct;
typedef struct param_disk_struct disk_t;
typedef struct partition_struct partition_t;
typedef struct list_part_struct list_part_t;

list_part_t *(*rust_anything_read_part_none(void))(disk_t *, int, int);
list_part_t *(*rust_anything_init_part_order_none(void))(const disk_t *, list_part_t *);
int (*rust_anything_test_structure_none(void))(const list_part_t *);
int (*rust_anything_set_part_type_none(void))(partition_t *, unsigned int);
int (*rust_anything_is_part_known_none(void))(const partition_t *);
const char *(*rust_anything_get_partition_typename_none(void))(const partition_t *);
const char *(*rust_anything_get_partition_typename_none_aux(void))(unsigned int);
unsigned int (*rust_anything_get_part_type_none(void))(const partition_t *);
int (*rust_anything_check_part_none(void))(disk_t *, int, partition_t *, int);
int (*rust_anything_get_geometry_from_nonembr(void))(const void *, int, void *);

#endif /* BATCH113_RS_H */
