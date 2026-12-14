/* C API of the Rust port of `src/file_png.c` + `src/file_swf.c` + `src/file_spe.c`. */
#ifndef BATCH74_RS_H
#define BATCH74_RS_H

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

extern const file_hint_t file_hint_png;
extern const file_hint_t file_hint_swf;
extern const file_hint_t file_hint_spe;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef int (*data_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    file_recovery_t *file_recovery);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_png(void);
header_check_fn rust_anything_header_check_mng(void);
header_check_fn rust_anything_header_check_jng(void);
header_check_fn rust_anything_header_check_swf(void);
header_check_fn rust_anything_header_check_swfc(void);
header_check_fn rust_anything_header_check_swfz(void);
header_check_fn rust_anything_header_check_spe(void);
data_check_fn rust_anything_data_check_png(void);
data_check_fn rust_anything_data_check_mng(void);
file_check_fn rust_anything_file_check_png(void);
void rust_anything_register_header_check_png(file_stat_t *f);
void rust_anything_register_header_check_swf(file_stat_t *f);
void rust_anything_register_header_check_spe(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_png_obj;
extern const file_hint_t rust_anything_file_hint_swf_obj;
extern const file_hint_t rust_anything_file_hint_spe_obj;

#endif /* BATCH74_RS_H */
