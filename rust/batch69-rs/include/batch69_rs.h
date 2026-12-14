/* C API of the Rust port of `src/file_xcf.c` + `src/file_xfi.c` + `src/file_xfs.c` + `src/file_xm.c`. */
#ifndef BATCH69_RS_H
#define BATCH69_RS_H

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

extern const file_hint_t file_hint_xcf;
extern const file_hint_t file_hint_xfi;
extern const file_hint_t file_hint_xfs;
extern const file_hint_t file_hint_xm;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_xcf(void);
header_check_fn rust_anything_header_check_xfi(void);
header_check_fn rust_anything_header_check_xfs_sb(void);
header_check_fn rust_anything_header_save_xfs(void);
header_check_fn rust_anything_header_check_xfs_inode(void);
header_check_fn rust_anything_header_check_xm(void);
file_check_fn rust_anything_file_check_xm(void);
void rust_anything_register_header_check_xcf(file_stat_t *f);
void rust_anything_register_header_check_xfi(file_stat_t *f);
void rust_anything_register_header_check_xfs(file_stat_t *f);
void rust_anything_register_header_check_xm(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_xcf_obj;
extern const file_hint_t rust_anything_file_hint_xfi_obj;
extern const file_hint_t rust_anything_file_hint_xfs_obj;
extern const file_hint_t rust_anything_file_hint_xm_obj;

#endif /* BATCH69_RS_H */
