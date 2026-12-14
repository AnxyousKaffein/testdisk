/* C API of the Rust port of `src/file_c4d.c` + `src/file_cpi.c` + `src/file_dim.c` + `src/file_mpl.c`. */
#ifndef BATCH2_RS_H
#define BATCH2_RS_H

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

extern const file_hint_t file_hint_c4d;
extern const file_hint_t file_hint_cpi;
extern const file_hint_t file_hint_dim;
extern const file_hint_t file_hint_mpl;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
header_check_fn rust_anything_header_check_c4d(void);
header_check_fn rust_anything_header_check_cpi(void);
header_check_fn rust_anything_header_check_dim(void);
header_check_fn rust_anything_header_check_mpl(void);
void rust_anything_register_header_check_c4d(file_stat_t *f);
void rust_anything_register_header_check_cpi(file_stat_t *f);
void rust_anything_register_header_check_dim(file_stat_t *f);
void rust_anything_register_header_check_mpl(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_c4d_obj;
extern const file_hint_t rust_anything_file_hint_cpi_obj;
extern const file_hint_t rust_anything_file_hint_dim_obj;
extern const file_hint_t rust_anything_file_hint_mpl_obj;

#endif /* BATCH2_RS_H */
