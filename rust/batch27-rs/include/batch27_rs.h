/* C API of the Rust port of `src/file_hds.c` + `src/file_hfsp.c` + `src/file_hr9.c` + `src/file_http.c`. */
#ifndef BATCH27_RS_H
#define BATCH27_RS_H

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

extern const file_hint_t file_hint_hds;
extern const file_hint_t file_hint_hfsp;
extern const file_hint_t file_hint_hr9;
extern const file_hint_t file_hint_http;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_hds(void);
header_check_fn rust_anything_header_check_hfsp(void);
header_check_fn rust_anything_header_check_hr9(void);
header_check_fn rust_anything_header_check_http(void);
file_check_fn rust_anything_file_check_hr9(void);
void rust_anything_register_header_check_hds(file_stat_t *f);
void rust_anything_register_header_check_hfsp(file_stat_t *f);
void rust_anything_register_header_check_hr9(file_stat_t *f);
void rust_anything_register_header_check_http(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_hds_obj;
extern const file_hint_t rust_anything_file_hint_hfsp_obj;
extern const file_hint_t rust_anything_file_hint_hr9_obj;
extern const file_hint_t rust_anything_file_hint_http_obj;

#endif /* BATCH27_RS_H */
