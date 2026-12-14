/* C API of the Rust port of batch110 (partgpt). */
#ifndef BATCH110_RS_H
#define BATCH110_RS_H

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

list_part_t *(*rust_anything_read_part_gpt(void))(disk_t *, int, int);
list_part_t *(*rust_anything_init_part_order_gpt(void))(const disk_t *, list_part_t *);
list_part_t *(*rust_anything_add_partition_gpt_cli(void))(disk_t *, list_part_t *, char **);
int (*rust_anything_test_structure_gpt(void))(const list_part_t *);
int (*rust_anything_is_part_known_gpt(void))(const partition_t *);
const char *(*rust_anything_get_partition_typename_gpt(void))(const partition_t *);
const char *(*rust_anything_get_gpt_typename(void))(const void *);
int (*rust_anything_check_part_gpt(void))(disk_t *, int, partition_t *, int);

#endif /* BATCH110_RS_H */
