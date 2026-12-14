/* C API of the Rust port of `src/file_wpb.c` + `src/file_wpd.c` + `src/file_wtv.c` + `src/file_wv.c`. */
#ifndef BATCH67_RS_H
#define BATCH67_RS_H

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

extern const file_hint_t file_hint_wpb;
extern const file_hint_t file_hint_wpd;
extern const file_hint_t file_hint_wtv;
extern const file_hint_t file_hint_wv;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef int (*data_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_wpb(void);
header_check_fn rust_anything_header_check_wpd(void);
header_check_fn rust_anything_header_check_wtv(void);
header_check_fn rust_anything_header_check_wv(void);
data_check_fn rust_anything_data_check_wv(void);
void rust_anything_register_header_check_wpb(file_stat_t *f);
void rust_anything_register_header_check_wpd(file_stat_t *f);
void rust_anything_register_header_check_wtv(file_stat_t *f);
void rust_anything_register_header_check_wv(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_wpb_obj;
extern const file_hint_t rust_anything_file_hint_wpd_obj;
extern const file_hint_t rust_anything_file_hint_wtv_obj;
extern const file_hint_t rust_anything_file_hint_wv_obj;

#endif /* BATCH67_RS_H */
