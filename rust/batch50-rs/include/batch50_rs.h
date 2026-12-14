/* C API of the Rust port of `src/file_qbb.c` + `src/file_qxd.c` + `src/file_ra.c` + `src/file_r3d.c`. */
#ifndef BATCH50_RS_H
#define BATCH50_RS_H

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

extern const file_hint_t file_hint_qbb;
extern const file_hint_t file_hint_qxd;
extern const file_hint_t file_hint_ra;
extern const file_hint_t file_hint_r3d;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef int (*data_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    file_recovery_t *file_recovery);
typedef void (*file_rename_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_qbb(void);
header_check_fn rust_anything_header_check_qbw(void);
header_check_fn rust_anything_header_check_qbw2(void);
header_check_fn rust_anything_header_check_qxd(void);
header_check_fn rust_anything_header_check_qxp(void);
header_check_fn rust_anything_header_check_ra(void);
header_check_fn rust_anything_header_check_r3d(void);
header_check_fn rust_anything_header_check_r3d_v2(void);
data_check_fn rust_anything_data_check_r3d(void);
file_rename_fn rust_anything_file_rename_qbb(void);
file_rename_fn rust_anything_file_rename_r3d(void);
void rust_anything_register_header_check_qbb(file_stat_t *f);
void rust_anything_register_header_check_qxd(file_stat_t *f);
void rust_anything_register_header_check_ra(file_stat_t *f);
void rust_anything_register_header_check_r3d(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_qbb_obj;
extern const file_hint_t rust_anything_file_hint_qxd_obj;
extern const file_hint_t rust_anything_file_hint_ra_obj;
extern const file_hint_t rust_anything_file_hint_r3d_obj;

#endif /* BATCH50_RS_H */
