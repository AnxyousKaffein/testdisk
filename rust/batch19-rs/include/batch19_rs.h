/* C API of the Rust port of `src/file_fbk.c` + `src/file_fbx.c` + `src/file_fcp.c` + `src/file_fcs.c`. */
#ifndef BATCH19_RS_H
#define BATCH19_RS_H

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

extern const file_hint_t file_hint_fbk;
extern const file_hint_t file_hint_fbx;
extern const file_hint_t file_hint_fcp;
extern const file_hint_t file_hint_fcs;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_fbk(void);
header_check_fn rust_anything_header_check_fbx(void);
header_check_fn rust_anything_header_check_fcp(void);
header_check_fn rust_anything_header_check_fcs(void);
file_check_fn rust_anything_file_check_fbx(void);
void rust_anything_register_header_check_fbk(file_stat_t *f);
void rust_anything_register_header_check_fbx(file_stat_t *f);
void rust_anything_register_header_check_fcp(file_stat_t *f);
void rust_anything_register_header_check_fcs(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_fbk_obj;
extern const file_hint_t rust_anything_file_hint_fbx_obj;
extern const file_hint_t rust_anything_file_hint_fcp_obj;
extern const file_hint_t rust_anything_file_hint_fcs_obj;

#endif /* BATCH19_RS_H */
