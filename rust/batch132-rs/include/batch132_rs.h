/* C API of the Rust port of batch132 (misc, Linux build). */
#ifndef BATCH132_RS_H
#define BATCH132_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

const char *(*rust_anything_get_os(void))(void);
const char *(*rust_anything_get_compiler(void))(void);
const char *(*rust_anything_get_compilation_date(void))(void);

#endif /* BATCH132_RS_H */
