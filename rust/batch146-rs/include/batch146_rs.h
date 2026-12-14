/* C API of the Rust port of batch146 (intrfn core, no-ncurses build). */
#ifndef BATCH146_RS_H
#define BATCH146_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

const char *(*rust_anything_td_curses_version(void))(void);
void (*rust_anything_display_message(void))(const char *);

#endif /* BATCH146_RS_H */
