/* C API of the Rust port of `src/file_che.c` + `src/file_chm.c` + `src/file_class.c` + `src/file_clip.c`. */
#ifndef BATCH6_RS_H
#define BATCH6_RS_H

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

extern const file_hint_t file_hint_che;
extern const file_hint_t file_hint_chm;
extern const file_hint_t file_hint_class;
extern const file_hint_t file_hint_clip;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef int (*data_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    file_recovery_t *file_recovery);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_che(void);
header_check_fn rust_anything_header_check_chm(void);
header_check_fn rust_anything_header_check_class(void);
header_check_fn rust_anything_header_check_clip(void);
data_check_fn rust_anything_data_check_clip(void);
file_check_fn rust_anything_file_check_che(void);
void rust_anything_register_header_check_che(file_stat_t *f);
void rust_anything_register_header_check_chm(file_stat_t *f);
void rust_anything_register_header_check_class(file_stat_t *f);
void rust_anything_register_header_check_clip(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_che_obj;
extern const file_hint_t rust_anything_file_hint_chm_obj;
extern const file_hint_t rust_anything_file_hint_class_obj;
extern const file_hint_t rust_anything_file_hint_clip_obj;

#endif /* BATCH6_RS_H */
