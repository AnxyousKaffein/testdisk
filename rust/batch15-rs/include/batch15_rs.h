/* C API of the Rust port of `src/file_dwg.c` + `src/file_dxf.c` + `src/file_e01.c` + `src/file_ess.c`. */
#ifndef BATCH15_RS_H
#define BATCH15_RS_H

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

extern const file_hint_t file_hint_dwg;
extern const file_hint_t file_hint_dxf;
extern const file_hint_t file_hint_e01;
extern const file_hint_t file_hint_ess;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef int (*data_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    file_recovery_t *file_recovery);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_dwg(void);
header_check_fn rust_anything_header_check_dxf(void);
header_check_fn rust_anything_header_check_e01(void);
header_check_fn rust_anything_header_check_ess(void);
data_check_fn rust_anything_data_check_dxf(void);
file_check_fn rust_anything_file_check_dxf(void);
file_check_fn rust_anything_file_check_e01(void);
void rust_anything_register_header_check_dwg(file_stat_t *f);
void rust_anything_register_header_check_dxf(file_stat_t *f);
void rust_anything_register_header_check_e01(file_stat_t *f);
void rust_anything_register_header_check_ess(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_dwg_obj;
extern const file_hint_t rust_anything_file_hint_dxf_obj;
extern const file_hint_t rust_anything_file_hint_e01_obj;
extern const file_hint_t rust_anything_file_hint_ess_obj;

#endif /* BATCH15_RS_H */
