/* C API of the Rust port of `src/file_rns.c` + `src/file_rpm.c` + `src/file_rvl.c` + `src/file_rw2.c`. */
#ifndef BATCH53_RS_H
#define BATCH53_RS_H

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

extern const file_hint_t file_hint_rns;
extern const file_hint_t file_hint_rpm;
extern const file_hint_t file_hint_rvl;
extern const file_hint_t file_hint_rw2;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef void (*file_rename_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_rns(void);
header_check_fn rust_anything_header_check_rpm(void);
header_check_fn rust_anything_header_check_rvl(void);
header_check_fn rust_anything_header_check_rw2(void);
file_rename_fn rust_anything_file_rename_rpm(void);
void rust_anything_register_header_check_rns(file_stat_t *f);
void rust_anything_register_header_check_rpm(file_stat_t *f);
void rust_anything_register_header_check_rvl(file_stat_t *f);
void rust_anything_register_header_check_rw2(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_rns_obj;
extern const file_hint_t rust_anything_file_hint_rpm_obj;
extern const file_hint_t rust_anything_file_hint_rvl_obj;
extern const file_hint_t rust_anything_file_hint_rw2_obj;

#endif /* BATCH53_RS_H */
