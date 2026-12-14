/* C API of the Rust port of batch112 (partxbox). */
#ifndef BATCH112_RS_H
#define BATCH112_RS_H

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

list_part_t *(*rust_anything_read_part_xbox(void))(disk_t *, int, int);
int (*rust_anything_write_part_xbox(void))(const disk_t *, const list_part_t *, int, int);
list_part_t *(*rust_anything_init_part_order_xbox(void))(const disk_t *, list_part_t *);
list_part_t *(*rust_anything_add_partition_xbox_cli(void))(disk_t *, list_part_t *, char **);
int (*rust_anything_test_structure_xbox(void))(const list_part_t *);
int (*rust_anything_set_part_type_xbox(void))(partition_t *, unsigned int);
int (*rust_anything_is_part_known_xbox(void))(const partition_t *);
const char *(*rust_anything_get_partition_typename_xbox(void))(const partition_t *);
const char *(*rust_anything_get_partition_typename_xbox_aux(void))(unsigned int);
unsigned int (*rust_anything_get_part_type_xbox(void))(const partition_t *);
int (*rust_anything_check_part_xbox(void))(disk_t *, int, partition_t *, int);

#endif /* BATCH112_RS_H */
