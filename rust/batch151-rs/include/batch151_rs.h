/* C API of the Rust port of batch151 (pdiskseln/ppartseln/psearchn/tdisksel/tdiskop). */
#ifndef BATCH151_RS_H
#define BATCH151_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
struct partition_struct;
struct list_part_struct;
struct list_disk_struct;
struct ph_param;
struct ph_options;
struct alloc_data_struct;
typedef struct param_disk_struct disk_t;
typedef struct partition_struct partition_t;
typedef struct list_part_struct list_part_t;
typedef struct list_disk_struct list_disk_t;

int (*rust_anything_do_curses_photorec(void))(struct ph_param *, struct ph_options *, const list_disk_t *);
void (*rust_anything_menu_photorec(void))(struct ph_param *, struct ph_options *, struct alloc_data_struct *);
int (*rust_anything_photorec_aux(void))(struct ph_param *, const struct ph_options *, struct alloc_data_struct *);
int (*rust_anything_do_curses_testdisk(void))(int, int, const list_disk_t *, int, const char *, char **);
int (*rust_anything_menu_disk(void))(disk_t *, int, int, int, char **);

#endif /* BATCH151_RS_H */
