/* C API of the Rust port of batch131 (phmain, no-ncurses build). */
#ifndef BATCH131_RS_H
#define BATCH131_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

int (*rust_anything_photorec_main(void))(int, char **);

#endif /* BATCH131_RS_H */
