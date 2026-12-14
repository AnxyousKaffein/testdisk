/* C API of the Rust port of `src/file_mp3.c`. */
#ifndef BATCH78_RS_H
#define BATCH78_RS_H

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

extern const file_hint_t file_hint_mp3;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef int (*data_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_id3(void);
header_check_fn rust_anything_header_check_mp3(void);
data_check_fn rust_anything_data_check_mp3(void);
data_check_fn rust_anything_data_check_id3(void);
void rust_anything_register_header_check_mp3(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_mp3_obj;

#endif /* BATCH78_RS_H */
