/* C API of the Rust port of `src/file_evt.c` + `src/file_evtx.c` + `src/file_exr.c` + `src/file_exs.c`. */
#ifndef BATCH17_RS_H
#define BATCH17_RS_H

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

extern const file_hint_t file_hint_evt;
extern const file_hint_t file_hint_evtx;
extern const file_hint_t file_hint_exr;
extern const file_hint_t file_hint_exs;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef int (*data_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    file_recovery_t *file_recovery);
typedef void (*file_rename_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_evt(void);
header_check_fn rust_anything_header_check_evtx(void);
header_check_fn rust_anything_header_check_exr(void);
header_check_fn rust_anything_header_check_exs(void);
data_check_fn rust_anything_data_check_evt(void);
file_rename_fn rust_anything_file_rename_exs(void);
void rust_anything_register_header_check_evt(file_stat_t *f);
void rust_anything_register_header_check_evtx(file_stat_t *f);
void rust_anything_register_header_check_exr(file_stat_t *f);
void rust_anything_register_header_check_exs(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_evt_obj;
extern const file_hint_t rust_anything_file_hint_evtx_obj;
extern const file_hint_t rust_anything_file_hint_exr_obj;
extern const file_hint_t rust_anything_file_hint_exs_obj;

#endif /* BATCH17_RS_H */
