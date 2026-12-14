/* C API of the Rust port of `src/file_ibd.c` + `src/file_icc.c` + `src/file_icns.c` + `src/file_info.c`. */
#ifndef BATCH28_RS_H
#define BATCH28_RS_H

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

extern const file_hint_t file_hint_ibd;
extern const file_hint_t file_hint_icc;
extern const file_hint_t file_hint_icns;
extern const file_hint_t file_hint_info;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
header_check_fn rust_anything_header_check_ibd(void);
header_check_fn rust_anything_header_check_icc(void);
header_check_fn rust_anything_header_check_icns(void);
header_check_fn rust_anything_header_check_info(void);
void rust_anything_register_header_check_ibd(file_stat_t *f);
void rust_anything_register_header_check_icc(file_stat_t *f);
void rust_anything_register_header_check_icns(file_stat_t *f);
void rust_anything_register_header_check_info(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_ibd_obj;
extern const file_hint_t rust_anything_file_hint_icc_obj;
extern const file_hint_t rust_anything_file_hint_icns_obj;
extern const file_hint_t rust_anything_file_hint_info_obj;

#endif /* BATCH28_RS_H */
