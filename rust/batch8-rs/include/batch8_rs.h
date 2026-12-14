/* C API of the Rust port of `src/file_ctg.c` + `src/file_cwk.c` + `src/file_dar.c` + `src/file_dat.c`. */
#ifndef BATCH8_RS_H
#define BATCH8_RS_H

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

extern const file_hint_t file_hint_ctg;
extern const file_hint_t file_hint_cwk;
extern const file_hint_t file_hint_dar;
extern const file_hint_t file_hint_dat;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_ctg(void);
header_check_fn rust_anything_header_check_cwk(void);
header_check_fn rust_anything_header_check_dar(void);
header_check_fn rust_anything_header_check_dat(void);
header_check_fn rust_anything_header_check_datie(void);
header_check_fn rust_anything_header_check_dat_history4(void);
header_check_fn rust_anything_header_check_dat_history10(void);
file_check_fn rust_anything_file_check_cwk(void);
void rust_anything_register_header_check_ctg(file_stat_t *f);
void rust_anything_register_header_check_cwk(file_stat_t *f);
void rust_anything_register_header_check_dar(file_stat_t *f);
void rust_anything_register_header_check_dat(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_ctg_obj;
extern const file_hint_t rust_anything_file_hint_cwk_obj;
extern const file_hint_t rust_anything_file_hint_dar_obj;
extern const file_hint_t rust_anything_file_hint_dat_obj;

#endif /* BATCH8_RS_H */
