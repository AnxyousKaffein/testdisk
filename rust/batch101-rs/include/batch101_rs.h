/* C API of the Rust port of batch101 (log). */
#ifndef BATCH101_RS_H
#define BATCH101_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdarg.h>
#include <sys/types.h>

unsigned int (*rust_anything_log_set_levels(void))(unsigned int);
void (*rust_anything_log_set_json_handler(void))(void (*)(unsigned int, const char *, va_list), int);
int (*rust_anything_log_open(void))(const char *, int, int *);
int (*rust_anything_log_open_default(void))(const char *, int, int *);
int (*rust_anything_log_flush(void))(void);
int (*rust_anything_log_close(void))(void);
int (*rust_anything_log_redirect(void))(unsigned int, const char *, va_list);
int (*rust_anything_log_redirect_nojson(void))(unsigned int, const char *, va_list);
void (*rust_anything_dump_log(void))(const void *, unsigned int);
void (*rust_anything_dump2_log(void))(const void *, const void *, unsigned int);

#endif /* BATCH101_RS_H */
