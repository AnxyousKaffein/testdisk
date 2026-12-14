/* C API of the Rust port of batch88 hints (bac/berkeley/bfa/bkf/bld/bmp/bpg/bvr). */
#ifndef BATCH88_RS_H
#define BATCH88_RS_H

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

extern const file_hint_t file_hint_bac;
extern const file_hint_t file_hint_berkeley;
extern const file_hint_t file_hint_bfa;
extern const file_hint_t file_hint_bkf;
extern const file_hint_t file_hint_blend;
extern const file_hint_t file_hint_bmp;
extern const file_hint_t file_hint_bpg;
extern const file_hint_t file_hint_bvr;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef int (*data_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    file_recovery_t *file_recovery);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_bac(void);
header_check_fn rust_anything_header_check_berkeley(void);
header_check_fn rust_anything_header_check_bfa(void);
header_check_fn rust_anything_header_check_bkf(void);
header_check_fn rust_anything_header_check_blend(void);
header_check_fn rust_anything_header_check_bmp(void);
header_check_fn rust_anything_header_check_bpg(void);
header_check_fn rust_anything_header_check_bvr(void);
data_check_fn rust_anything_data_check_bac(void);
data_check_fn rust_anything_data_check_blend4le(void);
data_check_fn rust_anything_data_check_blend8le(void);
data_check_fn rust_anything_data_check_blend4be(void);
data_check_fn rust_anything_data_check_blend8be(void);
data_check_fn rust_anything_data_check_bvr(void);
file_check_fn rust_anything_file_check_bkf(void);
void rust_anything_register_header_check_bac(file_stat_t *f);
void rust_anything_register_header_check_berkeley(file_stat_t *f);
void rust_anything_register_header_check_bfa(file_stat_t *f);
void rust_anything_register_header_check_bkf(file_stat_t *f);
void rust_anything_register_header_check_blend(file_stat_t *f);
void rust_anything_register_header_check_bmp(file_stat_t *f);
void rust_anything_register_header_check_bpg(file_stat_t *f);
void rust_anything_register_header_check_bvr(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_bac_obj;
extern const file_hint_t rust_anything_file_hint_berkeley_obj;
extern const file_hint_t rust_anything_file_hint_bfa_obj;
extern const file_hint_t rust_anything_file_hint_bkf_obj;
extern const file_hint_t rust_anything_file_hint_blend_obj;
extern const file_hint_t rust_anything_file_hint_bmp_obj;
extern const file_hint_t rust_anything_file_hint_bpg_obj;
extern const file_hint_t rust_anything_file_hint_bvr_obj;

#endif /* BATCH88_RS_H */
