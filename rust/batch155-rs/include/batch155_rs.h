/* C API of the Rust port of batch155 (file_a/file_bin/file_kdb hints). */
#ifndef BATCH155_RS_H
#define BATCH155_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct file_hint_struct;
struct file_stat_struct;
struct file_recovery_struct;
struct file_enable_struct;
typedef struct file_hint_struct file_hint_t;
typedef struct file_stat_struct file_stat_t;
typedef struct file_recovery_struct file_recovery_t;
typedef struct file_enable_struct file_enable_t;

extern const file_hint_t file_hint_a;
extern const file_hint_t file_hint_bin;
extern const file_hint_t file_hint_kdb;
extern const file_hint_t rust_anything_file_hint_a_obj;
extern const file_hint_t rust_anything_file_hint_bin_obj;
extern const file_hint_t rust_anything_file_hint_kdb_obj;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
header_check_fn rust_anything_header_check_a(void);
header_check_fn rust_anything_header_check_bin(void);
header_check_fn rust_anything_header_check_kdb(void);
void rust_anything_register_header_check_a(file_stat_t *f);
void rust_anything_register_header_check_bin(file_stat_t *f);
void rust_anything_register_header_check_kdb(file_stat_t *f);

#endif /* BATCH155_RS_H */
