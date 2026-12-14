/* C API of the Rust port of batch147 (godmode, no-ncurses build). */
#ifndef BATCH147_RS_H
#define BATCH147_RS_H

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

int (*rust_anything_interface_recovery(void))(disk_t *, const list_part_t *, int, int, int, int, unsigned int, char **);
void (*rust_anything_only_one_bootable(void))(list_part_t *, const list_part_t *);

#endif /* BATCH147_RS_H */
