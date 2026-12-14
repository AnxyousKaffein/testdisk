/* C API of the Rust port of batch119 (hdaccess, Linux branch). */
#ifndef BATCH119_RS_H
#define BATCH119_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
struct list_disk_struct;
typedef struct param_disk_struct disk_t;
typedef struct list_disk_struct list_disk_t;

list_disk_t *(*rust_anything_hd_parse(void))(list_disk_t *, int, int);
disk_t *(*rust_anything_file_test_availability(void))(const char *, int, int);
void (*rust_anything_generic_clean(void))(disk_t *);
void (*rust_anything_update_disk_car_fields(void))(disk_t *);
void (*rust_anything_hd_update_geometry(void))(disk_t *, int);
void (*rust_anything_hd_update_all_geometry(void))(const list_disk_t *, int);
void (*rust_anything_init_disk(void))(disk_t *);

#endif /* BATCH119_RS_H */
