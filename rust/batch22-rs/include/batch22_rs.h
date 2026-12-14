/* C API of the Rust port of `src/file_flp.c` + `src/file_flv.c` + `src/file_fm.c` + `src/file_fob.c`. */
#ifndef BATCH22_RS_H
#define BATCH22_RS_H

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

extern const file_hint_t file_hint_flp;
extern const file_hint_t file_hint_flv;
extern const file_hint_t file_hint_fm;
extern const file_hint_t file_hint_fob;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef int (*data_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_flp(void);
header_check_fn rust_anything_header_check_flv(void);
header_check_fn rust_anything_header_check_fm(void);
header_check_fn rust_anything_header_check_fob(void);
data_check_fn rust_anything_data_check_flv(void);
void rust_anything_register_header_check_flp(file_stat_t *f);
void rust_anything_register_header_check_flv(file_stat_t *f);
void rust_anything_register_header_check_fm(file_stat_t *f);
void rust_anything_register_header_check_fob(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_flp_obj;
extern const file_hint_t rust_anything_file_hint_flv_obj;
extern const file_hint_t rust_anything_file_hint_fm_obj;
extern const file_hint_t rust_anything_file_hint_fob_obj;

#endif /* BATCH22_RS_H */
