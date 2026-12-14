/* C API of the Rust port of `src/file_dcm.c` + `src/file_ddf.c` + `src/file_dex.c` + `src/file_djv.c`. */
#ifndef BATCH10_RS_H
#define BATCH10_RS_H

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

extern const file_hint_t file_hint_dcm;
extern const file_hint_t file_hint_ddf;
extern const file_hint_t file_hint_dex;
extern const file_hint_t file_hint_djv;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
header_check_fn rust_anything_header_check_dcm(void);
header_check_fn rust_anything_header_check_ddf(void);
header_check_fn rust_anything_header_check_ddf4(void);
header_check_fn rust_anything_header_check_ddf5(void);
header_check_fn rust_anything_header_check_dex(void);
header_check_fn rust_anything_header_check_djv(void);
void rust_anything_register_header_check_dcm(file_stat_t *f);
void rust_anything_register_header_check_ddf(file_stat_t *f);
void rust_anything_register_header_check_dex(file_stat_t *f);
void rust_anything_register_header_check_djv(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_dcm_obj;
extern const file_hint_t rust_anything_file_hint_ddf_obj;
extern const file_hint_t rust_anything_file_hint_dex_obj;
extern const file_hint_t rust_anything_file_hint_djv_obj;

#endif /* BATCH10_RS_H */
