/* C API of the Rust port of batch98 (geometry/fatp/partauto/io_redir). */
#ifndef BATCH98_RS_H
#define BATCH98_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
struct partition_struct;
struct alloc_data_s;
typedef struct param_disk_struct disk_t;
typedef struct partition_struct partition_t;
typedef struct alloc_data_s alloc_data_t;

void (*rust_anything_set_cylinders_from_size_up(void))(disk_t *);
int (*rust_anything_change_sector_size(void))(disk_t *, int, unsigned int);
int (*rust_anything_change_geometry_cli(void))(disk_t *, char **);
unsigned int (*rust_anything_fat_remove_used_space(void))(disk_t *, const partition_t *, alloc_data_t *);
int (*rust_anything_io_redir_add_redir(void))(disk_t *, uint64_t, unsigned int, uint64_t, const void *);
int (*rust_anything_io_redir_del_redir(void))(disk_t *, uint64_t);
void (*rust_anything_autodetect_arch(void))(disk_t *, const void *);

#endif /* BATCH98_RS_H */
