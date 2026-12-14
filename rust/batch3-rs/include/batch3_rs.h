/* C API of the Rust port of `src/file_ado.c` + `src/file_all.c` + `src/file_atd.c` + `src/file_bdm.c`. */
#ifndef BATCH3_RS_H
#define BATCH3_RS_H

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

extern const file_hint_t file_hint_ado;
extern const file_hint_t file_hint_all;
extern const file_hint_t file_hint_atd;
extern const file_hint_t file_hint_bdm;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
header_check_fn rust_anything_header_check_ado(void);
header_check_fn rust_anything_header_check_all(void);
header_check_fn rust_anything_header_check_atd(void);
header_check_fn rust_anything_header_check_bdm(void);
void rust_anything_register_header_check_ado(file_stat_t *f);
void rust_anything_register_header_check_all(file_stat_t *f);
void rust_anything_register_header_check_atd(file_stat_t *f);
void rust_anything_register_header_check_bdm(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_ado_obj;
extern const file_hint_t rust_anything_file_hint_all_obj;
extern const file_hint_t rust_anything_file_hint_atd_obj;
extern const file_hint_t rust_anything_file_hint_bdm_obj;

#endif /* BATCH3_RS_H */
