/* C API of the Rust port of `src/file_bim.c` + `src/file_bz2.c` + `src/file_gho.c` + `src/file_hm.c`. */
#ifndef BATCH4_RS_H
#define BATCH4_RS_H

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

extern const file_hint_t file_hint_bim;
extern const file_hint_t file_hint_bz2;
extern const file_hint_t file_hint_gho;
extern const file_hint_t file_hint_hm;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
header_check_fn rust_anything_header_check_bim(void);
header_check_fn rust_anything_header_check_bz2(void);
header_check_fn rust_anything_header_check_ghost(void);
header_check_fn rust_anything_header_check_hm(void);
void rust_anything_register_header_check_bim(file_stat_t *f);
void rust_anything_register_header_check_bz2(file_stat_t *f);
void rust_anything_register_header_check_gho(file_stat_t *f);
void rust_anything_register_header_check_hm(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_bim_obj;
extern const file_hint_t rust_anything_file_hint_bz2_obj;
extern const file_hint_t rust_anything_file_hint_gho_obj;
extern const file_hint_t rust_anything_file_hint_hm_obj;

#endif /* BATCH4_RS_H */
