/* C API of the Rust port of `src/file_prt.c` + `src/file_psf.c` + `src/file_psp.c` + `src/file_ptb.c`. */
#ifndef BATCH47_RS_H
#define BATCH47_RS_H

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

extern const file_hint_t file_hint_prt;
extern const file_hint_t file_hint_psf;
extern const file_hint_t file_hint_psp;
extern const file_hint_t file_hint_ptb;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef int (*data_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    file_recovery_t *file_recovery);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_prt(void);
header_check_fn rust_anything_header_check_psf(void);
header_check_fn rust_anything_header_check_psp(void);
header_check_fn rust_anything_header_check_ptb(void);
file_check_fn rust_anything_file_check_prt(void);
data_check_fn rust_anything_data_check_psp(void);
void rust_anything_register_header_check_prt(file_stat_t *f);
void rust_anything_register_header_check_psf(file_stat_t *f);
void rust_anything_register_header_check_psp(file_stat_t *f);
void rust_anything_register_header_check_ptb(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_prt_obj;
extern const file_hint_t rust_anything_file_hint_psf_obj;
extern const file_hint_t rust_anything_file_hint_psp_obj;
extern const file_hint_t rust_anything_file_hint_ptb_obj;

#endif /* BATCH47_RS_H */
