/* C API of the Rust port of `src/file_ps.c` + `src/file_pst.c` + `src/file_ptf.c` + `src/file_pyc.c`. */
#ifndef BATCH48_RS_H
#define BATCH48_RS_H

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

extern const file_hint_t file_hint_ps;
extern const file_hint_t file_hint_pst;
extern const file_hint_t file_hint_ptf;
extern const file_hint_t file_hint_pyc;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef int (*data_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    file_recovery_t *file_recovery);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_ps(void);
header_check_fn rust_anything_header_check_pst(void);
header_check_fn rust_anything_header_check_dbx(void);
header_check_fn rust_anything_header_check_wab(void);
header_check_fn rust_anything_header_check_ptf(void);
header_check_fn rust_anything_header_check_pyc(void);
data_check_fn rust_anything_data_check_ps(void);
file_check_fn rust_anything_file_check_ps(void);
void rust_anything_register_header_check_ps(file_stat_t *f);
void rust_anything_register_header_check_pst(file_stat_t *f);
void rust_anything_register_header_check_ptf(file_stat_t *f);
void rust_anything_register_header_check_pyc(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_ps_obj;
extern const file_hint_t rust_anything_file_hint_pst_obj;
extern const file_hint_t rust_anything_file_hint_ptf_obj;
extern const file_hint_t rust_anything_file_hint_pyc_obj;

#endif /* BATCH48_RS_H */
