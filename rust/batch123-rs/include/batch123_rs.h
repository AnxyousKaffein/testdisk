/* C API of the Rust port of batch123 (hpa_dco, Linux branch). */
#ifndef BATCH123_RS_H
#define BATCH123_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
typedef struct param_disk_struct disk_t;

void (*rust_anything_disk_get_hpa_dco(void))(int, disk_t *);

#endif /* BATCH123_RS_H */
