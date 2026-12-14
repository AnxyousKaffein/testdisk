/* C API of the Rust port of `src/file_gm6.c` + `src/file_gp2.c` + `src/file_gp5.c` + `src/file_gpg.c`. */
#ifndef BATCH25_RS_H
#define BATCH25_RS_H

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

extern const file_hint_t file_hint_gm6;
extern const file_hint_t file_hint_gp2;
extern const file_hint_t file_hint_gp5;
extern const file_hint_t file_hint_gpg;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_gm6(void);
header_check_fn rust_anything_header_check_gmk(void);
header_check_fn rust_anything_header_check_gm6_real(void);
header_check_fn rust_anything_header_check_gmd(void);
header_check_fn rust_anything_header_check_gp2(void);
header_check_fn rust_anything_header_check_gp5(void);
header_check_fn rust_anything_header_check_gpg(void);
file_check_fn rust_anything_file_check_gp2(void);
file_check_fn rust_anything_file_check_gp5(void);
file_check_fn rust_anything_file_check_gpg(void);
void rust_anything_register_header_check_gm6(file_stat_t *f);
void rust_anything_register_header_check_gp2(file_stat_t *f);
void rust_anything_register_header_check_gp5(file_stat_t *f);
void rust_anything_register_header_check_gpg(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_gm6_obj;
extern const file_hint_t rust_anything_file_hint_gp2_obj;
extern const file_hint_t rust_anything_file_hint_gp5_obj;
extern const file_hint_t rust_anything_file_hint_gpg_obj;

#endif /* BATCH25_RS_H */
