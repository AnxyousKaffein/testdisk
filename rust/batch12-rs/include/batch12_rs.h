/* C API of the Rust port of `src/file_drw.c` + `src/file_drw2.c` + `src/file_ds2.c` + `src/file_dsc.c`. */
#ifndef BATCH12_RS_H
#define BATCH12_RS_H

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

extern const file_hint_t file_hint_drw;
extern const file_hint_t file_hint_drw2;
extern const file_hint_t file_hint_ds2;
extern const file_hint_t file_hint_dsc;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_drw(void);
header_check_fn rust_anything_header_check_drw2(void);
header_check_fn rust_anything_header_check_ds2(void);
header_check_fn rust_anything_header_check_dsc(void);
file_check_fn rust_anything_file_check_drw(void);
void rust_anything_register_header_check_drw(file_stat_t *f);
void rust_anything_register_header_check_drw2(file_stat_t *f);
void rust_anything_register_header_check_ds2(file_stat_t *f);
void rust_anything_register_header_check_dsc(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_drw_obj;
extern const file_hint_t rust_anything_file_hint_drw2_obj;
extern const file_hint_t rust_anything_file_hint_ds2_obj;
extern const file_hint_t rust_anything_file_hint_dsc_obj;

#endif /* BATCH12_RS_H */
