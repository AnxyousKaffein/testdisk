/* C API of the Rust port of `src/file_txt.c`. */
#ifndef BATCH84_RS_H
#define BATCH84_RS_H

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

extern const file_hint_t file_hint_fasttxt;
extern const file_hint_t file_hint_snz;
extern const file_hint_t file_hint_txt;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef int (*data_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    file_recovery_t *file_recovery);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_fasttxt(void);
header_check_fn rust_anything_header_check_txt(void);
header_check_fn rust_anything_header_check_html(void);
header_check_fn rust_anything_header_check_xml(void);
data_check_fn rust_anything_data_check_txt(void);
data_check_fn rust_anything_data_check_html(void);
file_check_fn rust_anything_file_check_emlx(void);
void rust_anything_register_header_check_fasttxt(file_stat_t *f);
void rust_anything_register_header_check_txt(file_stat_t *f);
void rust_anything_register_header_check_snz(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_fasttxt_obj;
extern const file_hint_t rust_anything_file_hint_snz_obj;
extern const file_hint_t rust_anything_file_hint_txt_obj;

#endif /* BATCH84_RS_H */
