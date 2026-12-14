/* C API of the Rust port of `src/file_mig.c` + `src/file_mk5.c` + `src/file_mkv.c` + `src/file_mobi.c`. */
#ifndef BATCH37_RS_H
#define BATCH37_RS_H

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

extern const file_hint_t file_hint_mig;
extern const file_hint_t file_hint_mk5;
extern const file_hint_t file_hint_mkv;
extern const file_hint_t file_hint_mobi;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_mig(void);
header_check_fn rust_anything_header_check_mk5(void);
header_check_fn rust_anything_header_check_mkv(void);
header_check_fn rust_anything_header_check_mobi(void);
file_check_fn rust_anything_file_check_mig(void);
file_check_fn rust_anything_file_check_mobi(void);
void rust_anything_register_header_check_mig(file_stat_t *f);
void rust_anything_register_header_check_mk5(file_stat_t *f);
void rust_anything_register_header_check_mkv(file_stat_t *f);
void rust_anything_register_header_check_mobi(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_mig_obj;
extern const file_hint_t rust_anything_file_hint_mk5_obj;
extern const file_hint_t rust_anything_file_hint_mkv_obj;
extern const file_hint_t rust_anything_file_hint_mobi_obj;

#endif /* BATCH37_RS_H */
