/* C API of the Rust port of batch149 (apfs/bfs/refs/pdisksel/tanalyse/toptions/tpartwr). */
#ifndef BATCH149_RS_H
#define BATCH149_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
struct partition_struct;
struct list_part_struct;
struct list_disk_struct;
struct nx_superblock;
typedef struct param_disk_struct disk_t;
typedef struct partition_struct partition_t;
typedef struct list_part_struct list_part_t;
typedef struct list_disk_struct list_disk_t;

int (*rust_anything_test_apfs(void))(const struct nx_superblock *, const partition_t *);
int (*rust_anything_check_befs(void))(disk_t *, partition_t *);
int (*rust_anything_recover_befs(void))(disk_t *, const void *, partition_t *, int);
int (*rust_anything_check_refs(void))(disk_t *, partition_t *);
int (*rust_anything_recover_refs(void))(disk_t *, const void *, partition_t *);
disk_t *(*rust_anything_photorec_disk_selection_cli(void))(const char *, const list_disk_t *, void *);
list_part_t *(*rust_anything_interface_analyse(void))(disk_t *, int, int, char **);
void (*rust_anything_interface_options(void))(int *, int *, unsigned int *, char **);
int (*rust_anything_interface_write(void))(disk_t *, list_part_t *, int, int, int *, char **, unsigned int *);

#endif /* BATCH149_RS_H */
