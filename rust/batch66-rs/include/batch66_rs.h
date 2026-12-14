/* C API of the Rust port of `src/file_wld.c` + `src/file_wmf.c` + `src/file_wnk.c` + `src/file_woff.c`. */
#ifndef BATCH66_RS_H
#define BATCH66_RS_H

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

extern const file_hint_t file_hint_wld;
extern const file_hint_t file_hint_wmf;
extern const file_hint_t file_hint_wnk;
extern const file_hint_t file_hint_woff;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_wld(void);
header_check_fn rust_anything_header_check_wmf(void);
header_check_fn rust_anything_header_check_wmf_placeable(void);
header_check_fn rust_anything_header_check_wnk(void);
header_check_fn rust_anything_header_check_woff(void);
file_check_fn rust_anything_file_rename_wld(void);
void rust_anything_register_header_check_wld(file_stat_t *f);
void rust_anything_register_header_check_wmf(file_stat_t *f);
void rust_anything_register_header_check_wnk(file_stat_t *f);
void rust_anything_register_header_check_woff(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_wld_obj;
extern const file_hint_t rust_anything_file_hint_wmf_obj;
extern const file_hint_t rust_anything_file_hint_wnk_obj;
extern const file_hint_t rust_anything_file_hint_woff_obj;

#endif /* BATCH66_RS_H */
