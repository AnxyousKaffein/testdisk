/* C API of the Rust port of batch150 (intrface/parthumax/phbs/ntfs_fix). */
#ifndef BATCH150_RS_H
#define BATCH150_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
struct partition_struct;
struct list_part_struct;
struct ph_param;
struct ph_options;
struct alloc_data_struct;
typedef struct param_disk_struct disk_t;
typedef struct partition_struct partition_t;
typedef struct list_part_struct list_part_t;

void (*rust_anything_interface_list(void))(disk_t *, int, int, int);
list_part_t *(*rust_anything_ask_structure(void))(disk_t *, list_part_t *, int, char **);
list_part_t *(*rust_anything_add_partition_humax_cli(void))(const disk_t *, list_part_t *, char **);
int (*rust_anything_photorec_find_blocksize(void))(struct ph_param *, const struct ph_options *, struct alloc_data_struct *);
int (*rust_anything_repair_mft(void))(disk_t *, partition_t *, int, unsigned int, char **);

#endif /* BATCH150_RS_H */
