/* C API of the Rust port of `src/file_fdb.c` + `src/file_fds.c` + `src/file_fh10.c` + `src/file_fh5.c`. */
#ifndef BATCH20_RS_H
#define BATCH20_RS_H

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

extern const file_hint_t file_hint_fdb;
extern const file_hint_t file_hint_fds;
extern const file_hint_t file_hint_fh10;
extern const file_hint_t file_hint_fh5;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_fdb(void);
header_check_fn rust_anything_header_check_fds(void);
header_check_fn rust_anything_header_check_fh10(void);
header_check_fn rust_anything_header_check_fh5(void);
file_check_fn rust_anything_file_check_fh5(void);
void rust_anything_register_header_check_fdb(file_stat_t *f);
void rust_anything_register_header_check_fds(file_stat_t *f);
void rust_anything_register_header_check_fh10(file_stat_t *f);
void rust_anything_register_header_check_fh5(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_fdb_obj;
extern const file_hint_t rust_anything_file_hint_fds_obj;
extern const file_hint_t rust_anything_file_hint_fh10_obj;
extern const file_hint_t rust_anything_file_hint_fh5_obj;

#endif /* BATCH20_RS_H */
