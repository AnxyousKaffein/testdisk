/* C API of the Rust port of `src/file_v2i.c` + `src/file_vault.c` + `src/file_vdj.c` + `src/file_veg.c`. */
#ifndef BATCH62_RS_H
#define BATCH62_RS_H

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

extern const file_hint_t file_hint_v2i;
extern const file_hint_t file_hint_vault;
extern const file_hint_t file_hint_vdj;
extern const file_hint_t file_hint_veg;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef int (*data_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    file_recovery_t *file_recovery);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_v2i(void);
header_check_fn rust_anything_header_check_vault(void);
header_check_fn rust_anything_header_check_vdj(void);
header_check_fn rust_anything_header_check_veg(void);
data_check_fn rust_anything_data_check_vault(void);
void rust_anything_register_header_check_v2i(file_stat_t *f);
void rust_anything_register_header_check_vault(file_stat_t *f);
void rust_anything_register_header_check_vdj(file_stat_t *f);
void rust_anything_register_header_check_veg(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_v2i_obj;
extern const file_hint_t rust_anything_file_hint_vault_obj;
extern const file_hint_t rust_anything_file_hint_vdj_obj;
extern const file_hint_t rust_anything_file_hint_veg_obj;

#endif /* BATCH62_RS_H */
