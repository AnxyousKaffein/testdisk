/* C API of the Rust port of batch109 (parti386). */
#ifndef BATCH109_RS_H
#define BATCH109_RS_H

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

list_part_t *(*rust_anything_read_part_i386(void))(disk_t *, int, int);
int (*rust_anything_write_part_i386(void))(const disk_t *, const list_part_t *, int, int);
list_part_t *(*rust_anything_init_part_order_i386(void))(const disk_t *, list_part_t *);
int (*rust_anything_get_geometry_from_i386mbr(void))(const void *, int, void *);
int (*rust_anything_check_part_i386(void))(disk_t *, int, partition_t *, int);
int (*rust_anything_write_MBR_code_i386(void))(disk_t *);
int (*rust_anything_test_structure_i386(void))(const list_part_t *);
unsigned int (*rust_anything_get_part_type_i386(void))(const partition_t *);
int (*rust_anything_set_part_type_i386(void))(partition_t *, unsigned int);
int (*rust_anything_erase_list_part_i386(void))(disk_t *);
const char *(*rust_anything_get_partition_typename_i386(void))(const partition_t *);
const char *(*rust_anything_get_partition_typename_i386_aux(void))(unsigned int);
int (*rust_anything_is_part_known_i386(void))(const partition_t *);
int (*rust_anything_recover_i386_logical(void))(disk_t *, const void *, partition_t *);
int (*rust_anything_parti386_can_be_ext(void))(const disk_t *, const partition_t *);
list_part_t *(*rust_anything_add_partition_i386_cli(void))(disk_t *, list_part_t *, char **);

#endif /* BATCH109_RS_H */
