/* C API of the Rust port of `src/file_snag.c` + `src/file_sp3.c` + `src/file_spf.c` + `src/file_spss.c`. */
#ifndef BATCH57_RS_H
#define BATCH57_RS_H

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

extern const file_hint_t file_hint_snag;
extern const file_hint_t file_hint_sp3;
extern const file_hint_t file_hint_spf;
extern const file_hint_t file_hint_spss;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_snag(void);
header_check_fn rust_anything_header_check_sp3(void);
header_check_fn rust_anything_header_check_spf(void);
header_check_fn rust_anything_header_check_spss(void);
file_check_fn rust_anything_file_check_snag(void);
file_check_fn rust_anything_file_check_spf(void);
void rust_anything_register_header_check_snag(file_stat_t *f);
void rust_anything_register_header_check_sp3(file_stat_t *f);
void rust_anything_register_header_check_spf(file_stat_t *f);
void rust_anything_register_header_check_spss(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_snag_obj;
extern const file_hint_t rust_anything_file_hint_sp3_obj;
extern const file_hint_t rust_anything_file_hint_spf_obj;
extern const file_hint_t rust_anything_file_hint_spss_obj;

#endif /* BATCH57_RS_H */
