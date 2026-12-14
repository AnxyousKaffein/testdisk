/* C API of the Rust port of `src/file_reg.c` + `src/file_res.c` + `src/file_rfp.c` + `src/file_rm.c`. */
#ifndef BATCH52_RS_H
#define BATCH52_RS_H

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

extern const file_hint_t file_hint_reg;
extern const file_hint_t file_hint_res;
extern const file_hint_t file_hint_rfp;
extern const file_hint_t file_hint_rm;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
header_check_fn rust_anything_header_check_reg_nt(void);
header_check_fn rust_anything_header_check_reg_9x(void);
header_check_fn rust_anything_header_check_res(void);
header_check_fn rust_anything_header_check_rfp(void);
header_check_fn rust_anything_header_check_rm(void);
void rust_anything_register_header_check_reg(file_stat_t *f);
void rust_anything_register_header_check_res(file_stat_t *f);
void rust_anything_register_header_check_rfp(file_stat_t *f);
void rust_anything_register_header_check_rm(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_reg_obj;
extern const file_hint_t rust_anything_file_hint_res_obj;
extern const file_hint_t rust_anything_file_hint_rfp_obj;
extern const file_hint_t rust_anything_file_hint_rm_obj;

#endif /* BATCH52_RS_H */
