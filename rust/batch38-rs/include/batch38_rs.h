/* C API of the Rust port of `src/file_mlv.c` + `src/file_mrw.c` + `src/file_msa.c` + `src/file_mus.c`. */
#ifndef BATCH38_RS_H
#define BATCH38_RS_H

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

extern const file_hint_t file_hint_mlv;
extern const file_hint_t file_hint_mrw;
extern const file_hint_t file_hint_msa;
extern const file_hint_t file_hint_mus;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef int (*data_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    file_recovery_t *file_recovery);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
typedef void (*file_rename_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_mlv(void);
header_check_fn rust_anything_header_check_mrw(void);
header_check_fn rust_anything_header_check_msa(void);
header_check_fn rust_anything_header_check_mus(void);
file_check_fn rust_anything_file_check_mlv(void);
file_check_fn rust_anything_file_check_mus(void);
data_check_fn rust_anything_data_check_mlv(void);
file_rename_fn rust_anything_file_rename_mlv(void);
void rust_anything_register_header_check_mlv(file_stat_t *f);
void rust_anything_register_header_check_mrw(file_stat_t *f);
void rust_anything_register_header_check_msa(file_stat_t *f);
void rust_anything_register_header_check_mus(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_mlv_obj;
extern const file_hint_t rust_anything_file_hint_mrw_obj;
extern const file_hint_t rust_anything_file_hint_msa_obj;
extern const file_hint_t rust_anything_file_hint_mus_obj;

#endif /* BATCH38_RS_H */
