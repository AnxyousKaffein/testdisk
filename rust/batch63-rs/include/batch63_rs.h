/* C API of the Rust port of `src/file_vdi.c` + `src/file_vfb.c` + `src/file_vib.c` + `src/file_vmg.c`. */
#ifndef BATCH63_RS_H
#define BATCH63_RS_H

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

extern const file_hint_t file_hint_vdi;
extern const file_hint_t file_hint_vfb;
extern const file_hint_t file_hint_vib;
extern const file_hint_t file_hint_vmg;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_vdi(void);
header_check_fn rust_anything_header_check_vfb(void);
header_check_fn rust_anything_header_check_vib(void);
header_check_fn rust_anything_header_check_vmg(void);
file_check_fn rust_anything_file_check_vfb(void);
file_check_fn rust_anything_file_check_vmg(void);
void rust_anything_register_header_check_vdi(file_stat_t *f);
void rust_anything_register_header_check_vfb(file_stat_t *f);
void rust_anything_register_header_check_vib(file_stat_t *f);
void rust_anything_register_header_check_vmg(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_vdi_obj;
extern const file_hint_t rust_anything_file_hint_vfb_obj;
extern const file_hint_t rust_anything_file_hint_vib_obj;
extern const file_hint_t rust_anything_file_hint_vmg_obj;

#endif /* BATCH63_RS_H */
