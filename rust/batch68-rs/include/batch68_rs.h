/* C API of the Rust port of `src/file_x3f.c` + `src/file_x3i.c` + `src/file_x4a.c` + `src/file_xar.c`. */
#ifndef BATCH68_RS_H
#define BATCH68_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct file_hint_struct;
struct file_stat_struct;
struct file_recovery_struct;
typedef struct file_hint_struct file_hint_t;
typedef struct file_stat_struct file_stat_t;
typedef struct file_recovery_struct file_recovery_t;

extern const file_hint_t file_hint_x3f;
extern const file_hint_t file_hint_x3i;
extern const file_hint_t file_hint_x4a;
extern const file_hint_t file_hint_xar;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_x3f(void);
header_check_fn rust_anything_header_check_x3i(void);
header_check_fn rust_anything_header_check_x4a(void);
header_check_fn rust_anything_header_check_xar(void);
file_check_fn rust_anything_file_check_x4a(void);
void rust_anything_register_header_check_x3f(file_stat_t *f);
void rust_anything_register_header_check_x3i(file_stat_t *f);
void rust_anything_register_header_check_x4a(file_stat_t *f);
void rust_anything_register_header_check_xar(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_x3f_obj;
extern const file_hint_t rust_anything_file_hint_x3i_obj;
extern const file_hint_t rust_anything_file_hint_x4a_obj;
extern const file_hint_t rust_anything_file_hint_xar_obj;

#endif /* BATCH68_RS_H */
