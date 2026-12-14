/* C API of the Rust port of `src/file_mat.c` + `src/file_max.c` + `src/file_maxis.c` + `src/file_mb.c`. */
#ifndef BATCH34_RS_H
#define BATCH34_RS_H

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

extern const file_hint_t file_hint_mat;
extern const file_hint_t file_hint_max;
extern const file_hint_t file_hint_maxis;
extern const file_hint_t file_hint_mb;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
header_check_fn rust_anything_header_check_mat(void);
header_check_fn rust_anything_header_check_max(void);
header_check_fn rust_anything_header_check_maxis(void);
header_check_fn rust_anything_header_check_mb(void);
header_check_fn rust_anything_header_check_mp(void);
void rust_anything_register_header_check_mat(file_stat_t *f);
void rust_anything_register_header_check_max(file_stat_t *f);
void rust_anything_register_header_check_maxis(file_stat_t *f);
void rust_anything_register_header_check_mb(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_mat_obj;
extern const file_hint_t rust_anything_file_hint_max_obj;
extern const file_hint_t rust_anything_file_hint_maxis_obj;
extern const file_hint_t rust_anything_file_hint_mb_obj;

#endif /* BATCH34_RS_H */
