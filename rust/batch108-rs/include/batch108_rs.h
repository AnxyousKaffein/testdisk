/* C API of the Rust port of batch108 (partmac). */
#ifndef BATCH108_RS_H
#define BATCH108_RS_H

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

list_part_t *(*rust_anything_read_part_mac(void))(disk_t *, int, int);
int (*rust_anything_write_part_mac(void))(const disk_t *, const list_part_t *, int, int);
list_part_t *(*rust_anything_init_part_order_mac(void))(const disk_t *, list_part_t *);
list_part_t *(*rust_anything_add_partition_mac_cli(void))(disk_t *, list_part_t *, char **);
int (*rust_anything_test_structure_mac(void))(const list_part_t *);
int (*rust_anything_set_part_type_mac(void))(partition_t *, unsigned int);
int (*rust_anything_is_part_known_mac(void))(const partition_t *);
const char *(*rust_anything_get_partition_typename_mac(void))(const partition_t *);
const char *(*rust_anything_get_partition_typename_mac_aux(void))(unsigned int);
unsigned int (*rust_anything_get_part_type_mac(void))(const partition_t *);
int (*rust_anything_check_part_mac(void))(disk_t *, int, partition_t *, int);

#endif /* BATCH108_RS_H */
