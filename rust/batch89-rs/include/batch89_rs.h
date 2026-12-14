/* C API of the Rust port of batch89 hints (fp5/fp7/frm/fs/fxp/gpg). */
#ifndef BATCH89_RS_H
#define BATCH89_RS_H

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

extern const file_hint_t file_hint_fp5;
extern const file_hint_t file_hint_fp7;
extern const file_hint_t file_hint_frm;
extern const file_hint_t file_hint_fs;
extern const file_hint_t file_hint_fxp;
extern const file_hint_t file_hint_gpg;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef int (*data_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    file_recovery_t *file_recovery);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_fp5(void);
header_check_fn rust_anything_header_check_fp7(void);
header_check_fn rust_anything_header_check_frm(void);
header_check_fn rust_anything_header_check_fs(void);
header_check_fn rust_anything_header_check_fxp(void);
header_check_fn rust_anything_header_check_gpg(void);
data_check_fn rust_anything_data_check_fs(void);
file_check_fn rust_anything_file_check_fp7(void);
file_check_fn rust_anything_file_check_frm(void);
file_check_fn rust_anything_file_check_gpg(void);
void rust_anything_register_header_check_fp5(file_stat_t *f);
void rust_anything_register_header_check_fp7(file_stat_t *f);
void rust_anything_register_header_check_frm(file_stat_t *f);
void rust_anything_register_header_check_fs(file_stat_t *f);
void rust_anything_register_header_check_fxp(file_stat_t *f);
void rust_anything_register_header_check_gpg(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_fp5_obj;
extern const file_hint_t rust_anything_file_hint_fp7_obj;
extern const file_hint_t rust_anything_file_hint_frm_obj;
extern const file_hint_t rust_anything_file_hint_fs_obj;
extern const file_hint_t rust_anything_file_hint_fxp_obj;
extern const file_hint_t rust_anything_file_hint_gpg_obj;

#endif /* BATCH89_RS_H */
