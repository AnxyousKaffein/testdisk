/* C API of the Rust port of `src/file_ses.c` + `src/file_sgcta.c` + `src/file_shn.c` + `src/file_shp.c`. */
#ifndef BATCH55_RS_H
#define BATCH55_RS_H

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

extern const file_hint_t file_hint_ses;
extern const file_hint_t file_hint_sgcta;
extern const file_hint_t file_hint_shn;
extern const file_hint_t file_hint_shp;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
header_check_fn rust_anything_header_check_ses(void);
header_check_fn rust_anything_header_check_sgcta(void);
header_check_fn rust_anything_header_check_shn(void);
header_check_fn rust_anything_header_check_shp(void);
void rust_anything_register_header_check_ses(file_stat_t *f);
void rust_anything_register_header_check_sgcta(file_stat_t *f);
void rust_anything_register_header_check_shn(file_stat_t *f);
void rust_anything_register_header_check_shp(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_ses_obj;
extern const file_hint_t rust_anything_file_hint_sgcta_obj;
extern const file_hint_t rust_anything_file_hint_shn_obj;
extern const file_hint_t rust_anything_file_hint_shp_obj;

#endif /* BATCH55_RS_H */
