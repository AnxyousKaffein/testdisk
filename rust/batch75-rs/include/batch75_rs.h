/* C API of the Rust port of `src/file_mpg.c` + `src/file_riff.c` + `src/file_pdf.c`. */
#ifndef BATCH75_RS_H
#define BATCH75_RS_H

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

extern const file_hint_t file_hint_mpg;
extern const file_hint_t file_hint_riff;
extern const file_hint_t file_hint_pdf;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef int (*data_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    file_recovery_t *file_recovery);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_mpg_pack(void);
header_check_fn rust_anything_header_check_mpg_system(void);
header_check_fn rust_anything_header_check_mpg_sequence(void);
header_check_fn rust_anything_header_check_mpg_elemvideo(void);
header_check_fn rust_anything_header_check_riff(void);
header_check_fn rust_anything_header_check_rifx(void);
header_check_fn rust_anything_header_check_pdf(void);
data_check_fn rust_anything_data_check_avi(void);
data_check_fn rust_anything_data_check_avi_stream(void);
data_check_fn data_check_mpg(void);
file_check_fn rust_anything_file_check_avi(void);
file_check_fn rust_anything_file_rename_pdf(void);
file_check_fn rust_anything_file_check_pdf(void);
file_check_fn rust_anything_file_check_pdf_and_size(void);
void rust_anything_register_header_check_mpg(file_stat_t *f);
void rust_anything_register_header_check_riff(file_stat_t *f);
void rust_anything_register_header_check_pdf(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_mpg_obj;
extern const file_hint_t rust_anything_file_hint_riff_obj;
extern const file_hint_t rust_anything_file_hint_pdf_obj;

#endif /* BATCH75_RS_H */
