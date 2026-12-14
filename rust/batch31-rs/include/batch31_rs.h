/* C API of the Rust port of `src/file_jks.c` + `src/file_kdbx.c` + `src/file_key.c` + `src/file_ldf.c`. */
#ifndef BATCH31_RS_H
#define BATCH31_RS_H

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

extern const file_hint_t file_hint_jks;
extern const file_hint_t file_hint_kdbx;
extern const file_hint_t file_hint_key;
extern const file_hint_t file_hint_ldf;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
header_check_fn rust_anything_header_check_jks(void);
header_check_fn rust_anything_header_check_kdbx(void);
header_check_fn rust_anything_header_check_key(void);
header_check_fn rust_anything_header_check_ldf(void);
void rust_anything_register_header_check_jks(file_stat_t *f);
void rust_anything_register_header_check_kdbx(file_stat_t *f);
void rust_anything_register_header_check_key(file_stat_t *f);
void rust_anything_register_header_check_ldf(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_jks_obj;
extern const file_hint_t rust_anything_file_hint_kdbx_obj;
extern const file_hint_t rust_anything_file_hint_key_obj;
extern const file_hint_t rust_anything_file_hint_ldf_obj;

#endif /* BATCH31_RS_H */
