/* C API of the Rust port of `src/file_pzf.c` + `src/file_pzh.c` + `src/file_qdf.c` + `src/file_qkt.c`. */
#ifndef BATCH49_RS_H
#define BATCH49_RS_H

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

extern const file_hint_t file_hint_pzf;
extern const file_hint_t file_hint_pzh;
extern const file_hint_t file_hint_qdf;
extern const file_hint_t file_hint_qkt;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
typedef void (*file_rename_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_pzf(void);
header_check_fn rust_anything_header_check_pzh(void);
header_check_fn rust_anything_header_check_qdf(void);
header_check_fn rust_anything_header_check_qkt(void);
file_check_fn rust_anything_file_check_pzf(void);
file_rename_fn rust_anything_file_rename_pzh(void);
void rust_anything_register_header_check_pzf(file_stat_t *f);
void rust_anything_register_header_check_pzh(file_stat_t *f);
void rust_anything_register_header_check_qdf(file_stat_t *f);
void rust_anything_register_header_check_qkt(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_pzf_obj;
extern const file_hint_t rust_anything_file_hint_pzh_obj;
extern const file_hint_t rust_anything_file_hint_qdf_obj;
extern const file_hint_t rust_anything_file_hint_qkt_obj;

#endif /* BATCH49_RS_H */
