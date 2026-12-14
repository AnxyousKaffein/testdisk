/* C API of the Rust port of `src/file_compress.c` + `src/file_cow.c` + `src/file_crw.c` + `src/file_csh.c`. */
#ifndef BATCH7_RS_H
#define BATCH7_RS_H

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

extern const file_hint_t file_hint_compress;
extern const file_hint_t file_hint_cow;
extern const file_hint_t file_hint_crw;
extern const file_hint_t file_hint_csh;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_compress(void);
header_check_fn rust_anything_header_check_cow(void);
header_check_fn rust_anything_header_check_qcow2(void);
header_check_fn rust_anything_header_check_crw(void);
header_check_fn rust_anything_header_check_csh(void);
file_check_fn rust_anything_file_check_crw(void);
void rust_anything_register_header_check_compress(file_stat_t *f);
void rust_anything_register_header_check_cow(file_stat_t *f);
void rust_anything_register_header_check_crw(file_stat_t *f);
void rust_anything_register_header_check_csh(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_compress_obj;
extern const file_hint_t rust_anything_file_hint_cow_obj;
extern const file_hint_t rust_anything_file_hint_crw_obj;
extern const file_hint_t rust_anything_file_hint_csh_obj;

#endif /* BATCH7_RS_H */
