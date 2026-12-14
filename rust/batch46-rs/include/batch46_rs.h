/* C API of the Rust port of `src/file_plt.c` + `src/file_pnm.c` + `src/file_prc.c` + `src/file_prd.c`. */
#ifndef BATCH46_RS_H
#define BATCH46_RS_H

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

extern const file_hint_t file_hint_plt;
extern const file_hint_t file_hint_pnm;
extern const file_hint_t file_hint_prc;
extern const file_hint_t file_hint_prd;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
header_check_fn rust_anything_header_check_plt(void);
header_check_fn rust_anything_header_check_pbm(void);
header_check_fn rust_anything_header_check_pgm(void);
header_check_fn rust_anything_header_check_ppm(void);
header_check_fn rust_anything_header_check_prc(void);
header_check_fn rust_anything_header_check_prd(void);
void rust_anything_register_header_check_plt(file_stat_t *f);
void rust_anything_register_header_check_pnm(file_stat_t *f);
void rust_anything_register_header_check_prc(file_stat_t *f);
void rust_anything_register_header_check_prd(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_plt_obj;
extern const file_hint_t rust_anything_file_hint_pnm_obj;
extern const file_hint_t rust_anything_file_hint_prc_obj;
extern const file_hint_t rust_anything_file_hint_prd_obj;

#endif /* BATCH46_RS_H */
