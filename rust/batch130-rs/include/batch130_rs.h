/* C API of the Rust port of batch130 (testdisk main, no-ncurses build). */
#ifndef BATCH130_RS_H
#define BATCH130_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

int (*rust_anything_testdisk_main(void))(int, char **);

#endif /* BATCH130_RS_H */
