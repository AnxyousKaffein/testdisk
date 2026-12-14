/* C API of the Rust port of `src/file_dump.c` + `src/file_dv.c` + `src/file_dvi.c` + `src/file_dvr.c`. */
#ifndef BATCH14_RS_H
#define BATCH14_RS_H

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

extern const file_hint_t file_hint_dump;
extern const file_hint_t file_hint_dv;
extern const file_hint_t file_hint_dvi;
extern const file_hint_t file_hint_dvr;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef int (*data_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    file_recovery_t *file_recovery);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_dump(void);
header_check_fn rust_anything_header_check_dv(void);
header_check_fn rust_anything_header_check_dvi(void);
header_check_fn rust_anything_header_check_dvr(void);
data_check_fn rust_anything_data_check_ntsc(void);
data_check_fn rust_anything_data_check_pal(void);
file_check_fn rust_anything_file_check_dv_ntsc(void);
file_check_fn rust_anything_file_check_dv_pal(void);
void rust_anything_register_header_check_dump(file_stat_t *f);
void rust_anything_register_header_check_dv(file_stat_t *f);
void rust_anything_register_header_check_dvi(file_stat_t *f);
void rust_anything_register_header_check_dvr(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_dump_obj;
extern const file_hint_t rust_anything_file_hint_dv_obj;
extern const file_hint_t rust_anything_file_hint_dvi_obj;
extern const file_hint_t rust_anything_file_hint_dvr_obj;

#endif /* BATCH14_RS_H */
