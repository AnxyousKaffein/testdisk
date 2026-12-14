/* C API of the Rust port of `src/file_gsm.c` + `src/file_hdf5.c` + `src/file_hdf.c` + `src/file_hdr.c`. */
#ifndef BATCH26_RS_H
#define BATCH26_RS_H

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

extern const file_hint_t file_hint_gsm;
extern const file_hint_t file_hint_hdf5;
extern const file_hint_t file_hint_hdf;
extern const file_hint_t file_hint_hdr;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef int (*data_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    file_recovery_t *file_recovery);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_gsm(void);
header_check_fn rust_anything_header_check_hdf5(void);
header_check_fn rust_anything_header_check_hdf(void);
header_check_fn rust_anything_header_check_hdr(void);
data_check_fn rust_anything_data_check_gsm(void);
file_check_fn rust_anything_file_check_hdf(void);
void rust_anything_register_header_check_gsm(file_stat_t *f);
void rust_anything_register_header_check_hdf5(file_stat_t *f);
void rust_anything_register_header_check_hdf(file_stat_t *f);
void rust_anything_register_header_check_hdr(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_gsm_obj;
extern const file_hint_t rust_anything_file_hint_hdf5_obj;
extern const file_hint_t rust_anything_file_hint_hdf_obj;
extern const file_hint_t rust_anything_file_hint_hdr_obj;

#endif /* BATCH26_RS_H */
