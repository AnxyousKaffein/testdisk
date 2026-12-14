/* C API of the Rust port of `src/file_raf.c` + `src/file_rar.c` + `src/file_raw.c` + `src/file_rdc.c`. */
#ifndef BATCH51_RS_H
#define BATCH51_RS_H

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

extern const file_hint_t file_hint_raf;
extern const file_hint_t file_hint_rar;
extern const file_hint_t file_hint_raw;
extern const file_hint_t file_hint_rdc;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_raf(void);
header_check_fn rust_anything_header_check_rar15fmt(void);
header_check_fn rust_anything_header_check_rar50fmt(void);
header_check_fn rust_anything_header_check_raw(void);
header_check_fn rust_anything_header_check_rdc(void);
file_check_fn rust_anything_file_check_rar15fmt(void);
file_check_fn rust_anything_file_check_rar50fmt(void);
void rust_anything_register_header_check_raf(file_stat_t *f);
void rust_anything_register_header_check_rar(file_stat_t *f);
void rust_anything_register_header_check_raw(file_stat_t *f);
void rust_anything_register_header_check_rdc(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_raf_obj;
extern const file_hint_t rust_anything_file_hint_rar_obj;
extern const file_hint_t rust_anything_file_hint_raw_obj;
extern const file_hint_t rust_anything_file_hint_rdc_obj;

#endif /* BATCH51_RS_H */
