/* C API of the Rust port of `src/file_sib.c` + `src/file_sit.c` + `src/file_skd.c` + `src/file_skp.c`. */
#ifndef BATCH56_RS_H
#define BATCH56_RS_H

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

extern const file_hint_t file_hint_sib;
extern const file_hint_t file_hint_sit;
extern const file_hint_t file_hint_skd;
extern const file_hint_t file_hint_skp;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
header_check_fn rust_anything_header_check_sib(void);
header_check_fn rust_anything_header_check_sit(void);
header_check_fn rust_anything_header_check_skd(void);
header_check_fn rust_anything_header_check_skp(void);
void rust_anything_register_header_check_sib(file_stat_t *f);
void rust_anything_register_header_check_sit(file_stat_t *f);
void rust_anything_register_header_check_skd(file_stat_t *f);
void rust_anything_register_header_check_skp(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_sib_obj;
extern const file_hint_t rust_anything_file_hint_sit_obj;
extern const file_hint_t rust_anything_file_hint_skd_obj;
extern const file_hint_t rust_anything_file_hint_skp_obj;

#endif /* BATCH56_RS_H */
