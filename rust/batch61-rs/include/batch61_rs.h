/* C API of the Rust port of `src/file_tph.c` + `src/file_tpl.c` + `src/file_ttf.c` + `src/file_tz.c`. */
#ifndef BATCH61_RS_H
#define BATCH61_RS_H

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

extern const file_hint_t file_hint_tph;
extern const file_hint_t file_hint_tpl;
extern const file_hint_t file_hint_ttf;
extern const file_hint_t file_hint_tz;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_tph(void);
header_check_fn rust_anything_header_check_tpl(void);
header_check_fn rust_anything_header_check_ttf(void);
header_check_fn rust_anything_header_check_tz(void);
file_check_fn rust_anything_file_check_tph(void);
void rust_anything_register_header_check_tph(file_stat_t *f);
void rust_anything_register_header_check_tpl(file_stat_t *f);
void rust_anything_register_header_check_ttf(file_stat_t *f);
void rust_anything_register_header_check_tz(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_tph_obj;
extern const file_hint_t rust_anything_file_hint_tpl_obj;
extern const file_hint_t rust_anything_file_hint_ttf_obj;
extern const file_hint_t rust_anything_file_hint_tz_obj;

#endif /* BATCH61_RS_H */
