/* C API of the Rust port of `src/file_dir.c` + `src/file_dmp.c` + `src/file_dovecot.c` + `src/file_dpx.c`. */
#ifndef BATCH11_RS_H
#define BATCH11_RS_H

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

extern const file_hint_t file_hint_dir;
extern const file_hint_t file_hint_dmp;
extern const file_hint_t file_hint_dovecot;
extern const file_hint_t file_hint_dpx;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef int (*data_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    file_recovery_t *file_recovery);
typedef void (*file_rename_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_dir(void);
header_check_fn rust_anything_header_check_dmp(void);
header_check_fn rust_anything_header_check_dovecot(void);
header_check_fn rust_anything_header_check_dpx(void);
data_check_fn rust_anything_data_check_fatdir(void);
data_check_fn rust_anything_data_check_dovecot(void);
data_check_fn rust_anything_data_check_dovecot2(void);
file_rename_fn rust_anything_file_rename_fatdir(void);
void rust_anything_register_header_check_dir(file_stat_t *f);
void rust_anything_register_header_check_dmp(file_stat_t *f);
void rust_anything_register_header_check_dovecot(file_stat_t *f);
void rust_anything_register_header_check_dpx(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_dir_obj;
extern const file_hint_t rust_anything_file_hint_dmp_obj;
extern const file_hint_t rust_anything_file_hint_dovecot_obj;
extern const file_hint_t rust_anything_file_hint_dpx_obj;

#endif /* BATCH11_RS_H */
