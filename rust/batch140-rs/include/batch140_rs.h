/* C API of the Rust port of batch140 (dimage + edit stub). */
#ifndef BATCH140_RS_H
#define BATCH140_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
struct partition_struct;
typedef struct param_disk_struct disk_t;
typedef struct partition_struct partition_t;

int (*rust_anything_disk_image(void))(disk_t *, const partition_t *, const char *);
void (*rust_anything_interface_editor(void))(disk_t *);

#endif /* BATCH140_RS_H */
