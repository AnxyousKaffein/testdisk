/* C API of the Rust port of `src/file_lnk.c` + `src/file_logic.c` + `src/file_lso.c` + `src/file_luks.c`. */
#ifndef BATCH32_RS_H
#define BATCH32_RS_H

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

extern const file_hint_t file_hint_lnk;
extern const file_hint_t file_hint_logic;
extern const file_hint_t file_hint_lso;
extern const file_hint_t file_hint_luks;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_lnk(void);
header_check_fn rust_anything_header_check_logic(void);
header_check_fn rust_anything_header_check_lso(void);
header_check_fn rust_anything_header_check_luks(void);
file_check_fn rust_anything_file_check_lso(void);
void rust_anything_register_header_check_lnk(file_stat_t *f);
void rust_anything_register_header_check_logic(file_stat_t *f);
void rust_anything_register_header_check_lso(file_stat_t *f);
void rust_anything_register_header_check_luks(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_lnk_obj;
extern const file_hint_t rust_anything_file_hint_logic_obj;
extern const file_hint_t rust_anything_file_hint_lso_obj;
extern const file_hint_t rust_anything_file_hint_luks_obj;

#endif /* BATCH32_RS_H */
