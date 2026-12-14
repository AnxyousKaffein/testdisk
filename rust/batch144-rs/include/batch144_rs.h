/* C API of the Rust port of batch144 (askloc core, no-ncurses build). */
#ifndef BATCH144_RS_H
#define BATCH144_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

char *(*rust_anything_td_getcwd(void))(char *, unsigned long);
char *(*rust_anything_get_default_location(void))(void);

#endif /* BATCH144_RS_H */
