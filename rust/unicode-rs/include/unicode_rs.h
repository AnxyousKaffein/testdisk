/* C API of the Rust port of `src/unicode.c` + `src/utfsize.c`. */
#ifndef UNICODE_RS_H
#define UNICODE_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

unsigned int UCSle2str(char *to, const uint16_t *from, const unsigned int len);
unsigned int str2UCSle(uint16_t *to, const char *from, const unsigned int len);
int UTFsize(const unsigned char *buffer, const unsigned int buf_len);

/* The same functions under `rust_anything_` names, for shadow runs. */
unsigned int rust_anything_UCSle2str(char *to, const uint16_t *from, const unsigned int len);
unsigned int rust_anything_str2UCSle(uint16_t *to, const char *from, const unsigned int len);
int rust_anything_UTFsize(const unsigned char *buffer, const unsigned int buf_len);

#endif /* UNICODE_RS_H */
