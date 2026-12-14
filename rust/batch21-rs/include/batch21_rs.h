/* C API of the Rust port of `src/file_filevault.c` + `src/file_fit.c` + `src/file_fits.c` + `src/file_flac.c`. */
#ifndef BATCH21_RS_H
#define BATCH21_RS_H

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

extern const file_hint_t file_hint_filevault;
extern const file_hint_t file_hint_fit;
extern const file_hint_t file_hint_fits;
extern const file_hint_t file_hint_flac;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef int (*data_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_filevault(void);
header_check_fn rust_anything_header_check_fit(void);
header_check_fn rust_anything_header_check_fits(void);
header_check_fn rust_anything_header_check_flac(void);
data_check_fn rust_anything_data_check_fits(void);
data_check_fn rust_anything_data_check_flac_metadata(void);
void rust_anything_register_header_check_filevault(file_stat_t *f);
void rust_anything_register_header_check_fit(file_stat_t *f);
void rust_anything_register_header_check_fits(file_stat_t *f);
void rust_anything_register_header_check_flac(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_filevault_obj;
extern const file_hint_t rust_anything_file_hint_fit_obj;
extern const file_hint_t rust_anything_file_hint_fits_obj;
extern const file_hint_t rust_anything_file_hint_flac_obj;

#endif /* BATCH21_RS_H */
