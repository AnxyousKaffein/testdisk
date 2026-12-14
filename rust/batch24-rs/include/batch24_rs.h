/* C API of the Rust port of `src/file_gam.c` + `src/file_gct.c` + `src/file_gpx.c` + `src/file_gi.c`. */
#ifndef BATCH24_RS_H
#define BATCH24_RS_H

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

extern const file_hint_t file_hint_gam;
extern const file_hint_t file_hint_gct;
extern const file_hint_t file_hint_gpx;
extern const file_hint_t file_hint_gi;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
header_check_fn rust_anything_header_check_gam(void);
header_check_fn rust_anything_header_check_gct(void);
header_check_fn rust_anything_header_check_gpx(void);
header_check_fn rust_anything_header_check_gi(void);
void rust_anything_register_header_check_gam(file_stat_t *f);
void rust_anything_register_header_check_gct(file_stat_t *f);
void rust_anything_register_header_check_gpx(file_stat_t *f);
void rust_anything_register_header_check_gi(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_gam_obj;
extern const file_hint_t rust_anything_file_hint_gct_obj;
extern const file_hint_t rust_anything_file_hint_gpx_obj;
extern const file_hint_t rust_anything_file_hint_gi_obj;

#endif /* BATCH24_RS_H */
