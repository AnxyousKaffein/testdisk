/* C API of the Rust port of batch117 (phcli). */
#ifndef BATCH117_RS_H
#define BATCH117_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct ph_param_rs;
struct ph_options_rs;
struct alloc_data_rs;
struct list_part_rs;

int (*rust_anything_menu_photorec_cli(void))(struct list_part_rs *, struct ph_param_rs *, struct ph_options_rs *, struct alloc_data_rs *);
int (*rust_anything_file_select_cli(void))(void *, char **);

#endif /* BATCH117_RS_H */
