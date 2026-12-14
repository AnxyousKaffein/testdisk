/* C API of the Rust port of batch139 (adv, no-ncurses build). */
#ifndef BATCH139_RS_H
#define BATCH139_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
struct partition_struct;
struct list_part_struct;
typedef struct param_disk_struct disk_t;
typedef struct partition_struct partition_t;

void (*rust_anything_interface_adv(void))(disk_t *, int, int, unsigned int, char **);

#endif /* BATCH139_RS_H */
