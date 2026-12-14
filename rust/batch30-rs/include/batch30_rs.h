/* C API of the Rust port of `src/file_indd.c` + `src/file_iso.c` + `src/file_it.c` + `src/file_itu.c`. */
#ifndef BATCH30_RS_H
#define BATCH30_RS_H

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

extern const file_hint_t file_hint_indd;
extern const file_hint_t file_hint_iso;
extern const file_hint_t file_hint_it;
extern const file_hint_t file_hint_itunes;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_indd(void);
header_check_fn rust_anything_header_check_iso(void);
header_check_fn rust_anything_header_check_it(void);
header_check_fn rust_anything_header_check_itunes(void);
file_check_fn rust_anything_file_check_indd(void);
void rust_anything_register_header_check_indd(file_stat_t *f);
void rust_anything_register_header_check_iso(file_stat_t *f);
void rust_anything_register_header_check_it(file_stat_t *f);
void rust_anything_register_header_check_itunes(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_indd_obj;
extern const file_hint_t rust_anything_file_hint_iso_obj;
extern const file_hint_t rust_anything_file_hint_it_obj;
extern const file_hint_t rust_anything_file_hint_itunes_obj;

#endif /* BATCH30_RS_H */
