/* C API of the Rust port of `src/file_cab.c` + `src/file_caf.c` + `src/file_catdrawing.c` + `src/file_cdt.c`. */
#ifndef BATCH5_RS_H
#define BATCH5_RS_H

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

extern const file_hint_t file_hint_cab;
extern const file_hint_t file_hint_caf;
extern const file_hint_t file_hint_catdrawing;
extern const file_hint_t file_hint_cdt;

/* Shadow/harness helpers (the C ones are static; data_check_caf too). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef int (*data_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_cab(void);
header_check_fn rust_anything_header_check_caf(void);
header_check_fn rust_anything_header_check_catdrawing(void);
header_check_fn rust_anything_header_check_cdt(void);
data_check_fn rust_anything_data_check_caf(void);
data_check_fn rust_anything_data_check_size(void);
void rust_anything_register_header_check_cab(file_stat_t *f);
void rust_anything_register_header_check_caf(file_stat_t *f);
void rust_anything_register_header_check_catdrawing(file_stat_t *f);
void rust_anything_register_header_check_cdt(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_cab_obj;
extern const file_hint_t rust_anything_file_hint_caf_obj;
extern const file_hint_t rust_anything_file_hint_catdrawing_obj;
extern const file_hint_t rust_anything_file_hint_cdt_obj;

#endif /* BATCH5_RS_H */
