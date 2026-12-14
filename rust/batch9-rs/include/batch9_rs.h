/* C API of the Rust port of `src/file_d2s.c` + `src/file_dad.c` + `src/file_dbf.c` + `src/file_dbn.c`. */
#ifndef BATCH9_RS_H
#define BATCH9_RS_H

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

extern const file_hint_t file_hint_d2s;
extern const file_hint_t file_hint_dad;
extern const file_hint_t file_hint_dbf;
extern const file_hint_t file_hint_dbn;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef int (*data_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    file_recovery_t *file_recovery);
typedef void (*file_rename_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_d2s(void);
header_check_fn rust_anything_header_check_dad(void);
header_check_fn rust_anything_header_check_dbf(void);
header_check_fn rust_anything_header_check_dbn(void);
data_check_fn rust_anything_data_check_dad(void);
file_rename_fn rust_anything_file_rename_d2s(void);
void rust_anything_register_header_check_d2s(file_stat_t *f);
void rust_anything_register_header_check_dad(file_stat_t *f);
void rust_anything_register_header_check_dbf(file_stat_t *f);
void rust_anything_register_header_check_dbn(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_d2s_obj;
extern const file_hint_t rust_anything_file_hint_dad_obj;
extern const file_hint_t rust_anything_file_hint_dbf_obj;
extern const file_hint_t rust_anything_file_hint_dbn_obj;

#endif /* BATCH9_RS_H */
