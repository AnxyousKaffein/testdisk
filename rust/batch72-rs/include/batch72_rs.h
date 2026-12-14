/* C API of the Rust port of `src/file_psd.c` + `src/file_psb.c`. */
#ifndef BATCH72_RS_H
#define BATCH72_RS_H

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

extern const file_hint_t file_hint_psd;
extern const file_hint_t file_hint_psb;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef int (*data_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_psd(void);
header_check_fn rust_anything_header_check_psb(void);
data_check_fn rust_anything_data_check_psd_color(void);
data_check_fn rust_anything_data_check_psb_color(void);
void rust_anything_register_header_check_psd(file_stat_t *f);
void rust_anything_register_header_check_psb(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_psd_obj;
extern const file_hint_t rust_anything_file_hint_psb_obj;

#endif /* BATCH72_RS_H */
