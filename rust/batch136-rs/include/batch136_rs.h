/* C API of the Rust port of batch136 (diskacc, no-ncurses build). */
#ifndef BATCH136_RS_H
#define BATCH136_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct param_disk_struct;
typedef struct param_disk_struct disk_t;

int (*rust_anything_interface_check_disk_access(void))(disk_t *, char **);

#endif /* BATCH136_RS_H */
