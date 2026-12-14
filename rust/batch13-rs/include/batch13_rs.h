/* C API of the Rust port of `src/file_dss.c` + `src/file_ds_store.c` + `src/file_dst.c` + `src/file_dta.c`. */
#ifndef BATCH13_RS_H
#define BATCH13_RS_H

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

extern const file_hint_t file_hint_dss;
extern const file_hint_t file_hint_ds_store;
extern const file_hint_t file_hint_dst;
extern const file_hint_t file_hint_dta;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
header_check_fn rust_anything_header_check_dss(void);
header_check_fn rust_anything_header_check_ds_store(void);
header_check_fn rust_anything_header_check_dst(void);
header_check_fn rust_anything_header_check_dta(void);
void rust_anything_register_header_check_dss(file_stat_t *f);
void rust_anything_register_header_check_ds_store(file_stat_t *f);
void rust_anything_register_header_check_dst(file_stat_t *f);
void rust_anything_register_header_check_dta(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_dss_obj;
extern const file_hint_t rust_anything_file_hint_ds_store_obj;
extern const file_hint_t rust_anything_file_hint_dst_obj;
extern const file_hint_t rust_anything_file_hint_dta_obj;

#endif /* BATCH13_RS_H */
